//! Bind a Server assignment to an independently verified, Worker-owned snapshot.

use gpustack_client::types::{ModelFilePublic, ModelFileUpdate, ModelInstancePublic};
use gpustack_model_hub::{Error, Pin, VerifiedSnapshot, verify_published};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use super::super::reconciler::ManagedRuntimeError as Failure;
use super::{remote::Job, storage::Store};

#[derive(PartialEq, Eq)]
pub(in crate::managed) struct Admission {
    job: Job,
    pin: Pin,
    instance_id: i64,
    created: String,
    directory: PathBuf,
}

impl Admission {
    pub(in crate::managed) fn directory(&self, instance: &ModelInstancePublic) -> Option<PathBuf> {
        (instance.id == self.instance_id
            && instance.created_at == self.created
            && instance.worker_id == Some(self.job.worker)
            && instance.owner_principal_id == self.job.owner
            && instance.cluster_id == self.job.cluster
            && instance.model_scope_model_id.as_ref() == Some(&self.job.repo)
            && instance.resolved_path.as_deref() == self.directory.to_str())
        .then(|| self.directory.clone())
    }
}

pub(in crate::managed) struct Verifier {
    store: Store,
    verified: Mutex<BTreeMap<i64, Arc<VerifiedSnapshot>>>,
}

fn invalid() -> Failure {
    Failure::InvalidSnapshot(
        "ModelScope file does not match a unique ready assignment and pinned directory".into(),
    )
}

fn cache_error(error: Error) -> Failure {
    match error {
        Error::Busy | Error::Task => {
            Failure::Environment("ModelScope snapshot temporarily unavailable".into())
        }
        Error::Io(e) if matches!(e.raw_os_error(), Some(libc::ELOOP | libc::ENOTDIR)) => invalid(),
        Error::Io(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Failure::Environment("cannot read ModelScope cache".into())
        }
        _ => invalid(),
    }
}

impl Verifier {
    pub(in crate::managed) fn new(data: &Path, server: &str, uuid: &str) -> Self {
        Self {
            store: Store::new(data, server, uuid),
            verified: Mutex::new(BTreeMap::new()),
        }
    }

    pub(in crate::managed) fn retain(&self, instances: &BTreeMap<i64, ModelInstancePublic>) {
        self.verified
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|id, _| instances.contains_key(id));
    }

    pub(in crate::managed) async fn admit(
        &self,
        worker: i64,
        instance: &ModelInstancePublic,
        files: &[ModelFilePublic],
    ) -> Result<Admission, Failure> {
        // A full Worker list can include other tenants. Require uniqueness before
        // examining readiness, so a second in-flight task cannot be overlooked.
        let mut candidates = files.iter().filter_map(|f| {
            let job = Job::identity(worker, f)?;
            (job.owner == instance.owner_principal_id
                && job.cluster == instance.cluster_id
                && Some(&job.repo) == instance.model_scope_model_id.as_ref())
            .then_some((f, job))
        });
        let (file, job) = candidates.next().ok_or_else(invalid)?;
        if candidates.next().is_some()
            || file.state.0 != "ready"
            || ModelFileUpdate::from(file)
                .validate_for_worker(worker)
                .is_err()
            || instance.download_progress != Some(100.0)
            || file.resolved_paths.first() != instance.resolved_path.as_ref()
            || instance
                .extensions
                .get("model_file_id")
                .is_some_and(|id| !id.is_null() && id.as_i64() != Some(file.id))
        {
            return Err(invalid());
        }
        let task = self.store.lookup(&job, false).await.map_err(cache_error)?;
        let pin = task.pin.ok_or_else(invalid)?;
        let previous = self
            .verified
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&instance.id)
            .cloned();
        let snapshot = verify_published(&task.root, &pin, previous)
            .await
            .map_err(cache_error)?;
        let directory = snapshot.directory().to_owned();
        if directory.to_str() != instance.resolved_path.as_deref()
            || i64::try_from(snapshot.size()).ok() != file.size
            || self
                .store
                .lookup(&job, false)
                .await
                .map_err(cache_error)?
                .pin
                .as_ref()
                != Some(&pin)
        {
            return Err(invalid());
        }
        self.verified
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(instance.id, Arc::new(snapshot));
        Ok(Admission {
            job,
            pin,
            instance_id: instance.id,
            created: instance.created_at.clone(),
            directory,
        })
    }
}
