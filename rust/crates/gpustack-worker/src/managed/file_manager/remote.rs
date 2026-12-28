//! Server-authorized ModelScope jobs. A watch event can wake work, but only
//! a fresh resource read can authorize a download or a full replacement PUT.

use std::{collections::BTreeSet, sync::Arc, time::Duration};

use futures_util::{StreamExt, stream::FuturesUnordered};
use gpustack_client::types::{ModelFilePublic, ModelFileState, ModelFileUpdate};
use gpustack_model_hub::{Error, Published};
use tokio::{
    sync::watch,
    time::{Instant, MissedTickBehavior},
};

use super::{
    DesiredState, ManagedApi, ManagedOutcome, ManagedResult, ManagedTarget, ModelFileManager,
    storage::Store,
    transfer::{Hub, Pool},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Job {
    pub id: i64,
    pub created: String,
    pub worker: i64,
    pub owner: i64,
    pub cluster: Option<i64>,
    pub repo: String,
    // A reset invalidates the writer but keeps the same pinned repository snapshot.
    download_attempt: Option<i64>,
    generation: Option<serde_json::Value>,
}

impl Job {
    pub(super) fn from_file(worker: i64, file: &ModelFilePublic) -> Option<Self> {
        if file.state.0 != "downloading"
            || !file.resolved_paths.is_empty()
            || !(0.0..=99.0).contains(&file.download_progress.unwrap_or_default())
        {
            return None;
        }
        Self::identity(worker, file)
    }

    pub(super) fn identity(worker: i64, file: &ModelFilePublic) -> Option<Self> {
        if file.worker_id != Some(worker)
            || worker <= 0
            || file.id <= 0
            || file.created_at.trim().is_empty()
            || file.source.0 != "model_scope"
            || file
                .extensions
                .get("revision")
                .is_some_and(|v| !v.is_null())
            || file
                .extensions
                .get("model_scope_revision")
                .is_some_and(|v| !v.is_null())
        {
            return None;
        }
        let owner = file.owner_principal_id.filter(|&value| value > 0)?;
        let cluster = match file.extensions.get("cluster_id") {
            Some(value) => Some(value.as_i64().filter(|&id| id > 0)?),
            None => None,
        };
        let update = ModelFileUpdate::from(file);
        Some(Self {
            id: file.id,
            worker,
            owner,
            cluster,
            created: file.created_at.clone(),
            repo: update.model_scope_repository().ok()?.to_owned(),
            download_attempt: file.download_attempt,
            generation: file.extensions.get("generation").cloned(),
        })
    }

    fn current(&self, snapshot: &DesiredState) -> bool {
        snapshot
            .model_files
            .get(&self.id)
            .and_then(|f| Self::from_file(self.worker, f))
            .as_ref()
            == Some(self)
    }
}

fn stopped() -> ManagedOutcome {
    ManagedOutcome::Noop {
        reason: "ModelScope assignment changed or ended",
    }
}

fn unavailable() -> ManagedOutcome {
    ManagedOutcome::Failed {
        message: "ModelScope file authorization or status write failed".to_owned(),
    }
}

const GENERIC_DOWNLOAD_ERROR: &str = "ModelScope download failed";

fn failure(error: &Error) -> &'static str {
    match error {
        Error::InsufficientSpace => "insufficient disk space for model snapshot",
        Error::Digest => "ModelScope SHA-256 mismatch",
        Error::Length => "ModelScope file size mismatch",
        Error::Cache | Error::Path => "invalid ModelScope cache, pin or path",
        Error::Io(_) => "ModelScope cache I/O failed",
        Error::Repository | Error::Metadata => "invalid ModelScope repository or metadata",
        _ => GENERIC_DOWNLOAD_ERROR,
    }
}

type Outcome<T> = Result<T, ManagedOutcome>;

impl<A: ManagedApi> ModelFileManager<A> {
    pub(super) async fn run_remote<H: Hub>(
        &self,
        store: &Store,
        hub: H,
        mut desired: watch::Receiver<DesiredState>,
        mut shutdown: watch::Receiver<bool>,
        mut observe: impl FnMut(ManagedResult),
    ) {
        let pool = Pool::new(hub);
        let mut active = BTreeSet::new();
        let mut tasks = FuturesUnordered::new();
        let mut refresh = true;
        loop {
            if *shutdown.borrow() {
                return;
            }
            if refresh {
                let subscription = desired.clone();
                let snapshot = desired.borrow_and_update();
                for (&id, file) in &snapshot.model_files {
                    if !active.contains(&id)
                        && let Some(job) = Job::from_file(self.worker_id, file)
                        && job.id == id
                    {
                        active.insert(id);
                        tasks.push(self.drive(store, &pool, job, subscription.clone()));
                    }
                }
                refresh = false;
            }
            tokio::select! {
                biased;
                _ = shutdown.wait_for(|stop| *stop) => return,
                Some((job,outcome)) = tasks.next(), if !tasks.is_empty() => {
                    active.remove(&job.id);
                    observe(ManagedResult { target: ManagedTarget::ModelFile(job.id),
                        observed_state: Some("downloading".to_owned()), outcome });
                    // A replacement can arrive while its predecessor is being cancelled.
                    if !job.current(&desired.borrow()) {
                        refresh = true;
                    }
                }
                changed = desired.changed() => {
                    if changed.is_err() { return; }
                    refresh = true;
                }
            }
        }
    }

    async fn drive<H: Hub>(
        &self,
        store: &Store,
        pool: &Pool<H>,
        job: Job,
        mut desired: watch::Receiver<DesiredState>,
    ) -> (Job, ManagedOutcome) {
        let outcome = tokio::select! {
            biased;
            _ = desired.wait_for(|snapshot| !job.current(snapshot)) => stopped(),
            result = self.execute(store, pool, &job) => result.unwrap_or_else(|outcome| outcome),
        };
        (job, outcome)
    }

    async fn refresh(&self, job: &Job, floor: f64) -> Outcome<ModelFilePublic> {
        let latest = self
            .api
            .get_model_file(&self.worker_token, job.id)
            .await
            .map_err(|_| unavailable())?;
        if Job::from_file(self.worker_id, &latest).as_ref() != Some(job)
            || latest.download_progress.unwrap_or_default() < floor
        {
            return Err(stopped());
        }
        Ok(latest)
    }

    async fn refresh_progress(&self, job: &Job, floor: f64) -> Outcome<f64> {
        Ok(self
            .refresh(job, floor)
            .await?
            .download_progress
            .unwrap_or_default())
    }

    async fn execute<H: Hub>(
        &self,
        store: &Store,
        pool: &Pool<H>,
        job: &Job,
    ) -> Outcome<ManagedOutcome> {
        let mut floor = self.refresh_progress(job, 0.0).await?;
        let result = self.transfer(store, pool, job, &mut floor).await?;
        if matches!(&result, Err(e) if matches!(e.as_ref(),Error::Busy)) {
            return Err(ManagedOutcome::Failed {
                message: "ModelScope cache is busy, awaiting reconciliation".to_owned(),
            });
        }
        // A finished transfer is only local evidence. Authorization and
        // untouched replacement fields must come from a new Server read.
        let latest = self.refresh(job, floor).await?;
        let mut update = ModelFileUpdate::from(&latest);
        let outcome = match result {
            Ok(published) => {
                let path = published.directory.to_str().ok_or_else(unavailable)?;
                update.state = ModelFileState("ready".to_owned());
                update.size = Some(i64::try_from(published.size).map_err(|_| unavailable())?);
                update.download_progress = Some(100.0);
                update.state_message = None;
                update.resolved_paths = vec![path.to_owned()];
                ManagedOutcome::ModelFileReady {
                    path_count: 1,
                    size: published.size,
                }
            }
            Err(error) => {
                let message = failure(&error).to_owned();
                update.state = ModelFileState("error".to_owned());
                update.download_progress = Some(latest.download_progress.unwrap_or_default());
                update.size = None;
                update.resolved_paths.clear();
                update.state_message = Some(message.clone());
                ManagedOutcome::ModelFileErrored { message }
            }
        };
        self.write(job, &update).await?;
        Ok(outcome)
    }

    async fn transfer<H: Hub>(
        &self,
        store: &Store,
        pool: &Pool<H>,
        job: &Job,
        floor: &mut f64,
    ) -> Outcome<Result<Arc<Published>, Arc<Error>>> {
        let task = match store.load(job).await {
            Ok(task) => task,
            Err(error) => return Ok(Err(Arc::new(error))),
        };
        // Joining a live transfer needs no additional slot. A new producer must
        // recheck its assignment after waiting, even if Watch missed a change.
        let (pin, (mut download, progress)) = if let Some(pin) = &task.pin
            && let Some(existing) = pool.join(&task.root, pin)
        {
            *floor = self.refresh_progress(job, *floor).await?;
            (pin.clone(), existing)
        } else {
            let slot = pool.acquire().await;
            *floor = self.refresh_progress(job, *floor).await?;
            let pin = match task.pin {
                Some(pin) => pin,
                // Progress without a pin must never silently follow a newer master.
                None if *floor > 0.0 => return Ok(Err(Arc::new(Error::Cache))),
                None => {
                    let pin = match pool
                        .resolve(task.root.clone(), job.repo.clone(), &slot)
                        .await
                    {
                        Ok(pin) => pin,
                        Err(error) => return Ok(Err(Arc::new(error))),
                    };
                    if let Err(error) = task.persist(&pin).await {
                        return Ok(Err(Arc::new(error)));
                    }
                    *floor = self.refresh_progress(job, *floor).await?;
                    pin
                }
            };
            let subscription = pool.subscribe(task.root, pin.clone(), slot);
            (pin, subscription)
        };
        let mut tick = tokio::time::interval_at(
            Instant::now() + Duration::from_millis(250),
            Duration::from_secs(1),
        );
        tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
        // Poll the latest cumulative value, never queue one PUT per chunk.
        // Recheck a stalled transfer too, in case the watch missed a delete.
        let mut checked = Instant::now();
        loop {
            tokio::select! {
                result = &mut download => {
                    // Only publish a snapshot whose task pin can still be recovered.
                    if result.is_ok()
                        && !matches!(store.load(job).await, Ok(saved) if saved.pin.as_ref() == Some(&pin))
                    {
                        return Ok(Err(Arc::new(Error::Cache)));
                    }
                    return Ok(result);
                }
                _ = tick.tick() => {
                    let percent = f64::from(*progress.borrow());
                    if percent <= *floor && checked.elapsed() < Duration::from_secs(5) { continue; }
                    let latest = self.refresh(job, *floor).await?;
                    checked = Instant::now();
                    *floor = latest.download_progress.unwrap_or_default();
                    if percent > *floor {
                        let mut update = ModelFileUpdate::from(&latest);
                        update.download_progress = Some(percent);
                        update.state_message = None;
                        update.resolved_paths.clear();
                        self.write(job, &update).await?;
                        *floor = percent;
                    }
                }
            }
        }
    }

    async fn write(&self, job: &Job, update: &ModelFileUpdate) -> Outcome<()> {
        update
            .validate_for_worker(self.worker_id)
            .map_err(|_| unavailable())?;
        let result = self
            .api
            .update_model_file(&self.worker_token, self.worker_id, job.id, update)
            .await
            .map_err(|_| unavailable())?;
        let mut acknowledged = ModelFileUpdate::from(&result);
        // The Server can redact a terminal error. Keep our sanitized diagnosis
        // and require every other field to match, including the attempt.
        if update.state.0 == "error"
            && acknowledged.state_message.as_deref() == Some(GENERIC_DOWNLOAD_ERROR)
        {
            acknowledged.state_message.clone_from(&update.state_message);
        }
        if Job::identity(self.worker_id, &result).as_ref() != Some(job) || &acknowledged != update {
            return Err(unavailable());
        }
        Ok(())
    }
}
