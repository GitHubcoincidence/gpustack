//! Reconcile Server-assigned files independently of instance initialization.

use std::path::PathBuf;
use std::sync::Arc;

use gpustack_client::SecretToken;
use gpustack_client::types::{ModelFilePublic, ModelFileState, ModelFileUpdate};
use tokio::sync::watch;

use crate::control::DesiredState;

use super::coordinator::{
    ManagedApi, ManagedOutcome, ManagedResult, ManagedTarget, failed, public_message, run_revisions,
};
use super::model_file::{LocalModelResolver, ResolveError, ResolvedModelFile};

#[cfg(target_os = "linux")]
pub(super) mod admission;
#[cfg(target_os = "linux")]
mod remote;
#[cfg(target_os = "linux")]
mod storage;
#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests;
#[cfg(target_os = "linux")]
mod transfer;

pub(crate) struct ModelFileManager<A> {
    #[cfg(target_os = "linux")]
    downloads: Option<storage::Store>,
    api: Arc<A>,
    worker_token: SecretToken,
    worker_id: i64,
    resolver: LocalModelResolver,
}

impl<A: ManagedApi> ModelFileManager<A> {
    pub(super) fn new(
        api: Arc<A>,
        worker_token: SecretToken,
        worker_id: i64,
        resolver: LocalModelResolver,
    ) -> Self {
        Self {
            #[cfg(target_os = "linux")]
            downloads: None,
            api,
            worker_token,
            worker_id,
            resolver,
        }
    }

    pub(crate) async fn run(
        &self,
        desired: watch::Receiver<DesiredState>,
        shutdown: watch::Receiver<bool>,
        observe: impl FnMut(ManagedResult) + Clone,
    ) {
        #[cfg(target_os = "linux")]
        if let Some(store) = &self.downloads {
            self.run_with_hub(store, transfer::ProductionHub, desired, shutdown, observe)
                .await;
            return;
        }
        run_revisions(
            desired,
            shutdown,
            Self::targets,
            |id| self.reconcile(id),
            observe,
        )
        .await;
    }

    #[cfg(target_os = "linux")]
    async fn run_with_hub<H: transfer::Hub>(
        &self,
        store: &storage::Store,
        hub: H,
        desired: watch::Receiver<DesiredState>,
        shutdown: watch::Receiver<bool>,
        observe: impl FnMut(ManagedResult) + Clone,
    ) {
        let local = run_revisions(
            desired.clone(),
            shutdown.clone(),
            |snapshot| {
                snapshot
                    .model_files
                    .iter()
                    .filter(|(_, f)| f.source.is_local_path())
                    .map(|(&id, file)| (id, file.state.0.clone()))
                    .collect()
            },
            |id| self.reconcile(id),
            observe.clone(),
        );
        let remote = self.run_remote(store, hub, desired, shutdown, observe);
        tokio::select! { _ = local => (), _ = remote => () }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn enable_downloads(
        &mut self,
        data_dir: &std::path::Path,
        server: &str,
        uuid: &str,
    ) {
        self.downloads = Some(storage::Store::new(data_dir, server, uuid));
    }

    pub(super) fn targets(snapshot: &DesiredState) -> Vec<(i64, String)> {
        snapshot
            .model_files
            .iter()
            .map(|(&id, file)| (id, file.state.0.clone()))
            .collect()
    }

    pub(super) async fn reconcile(&self, id: i64) -> ManagedResult {
        ManagedResult {
            target: ManagedTarget::ModelFile(id),
            observed_state: None,
            outcome: self.prepare(id).await,
        }
    }

    async fn prepare(&self, id: i64) -> ManagedOutcome {
        let observed = match self.api.get_model_file(&self.worker_token, id).await {
            Ok(model_file) => model_file,
            Err(error) => return failed(error),
        };
        if let Some(outcome) = self.model_file_precondition(id, &observed) {
            return outcome;
        }

        let path = PathBuf::from(observed.local_path.as_deref().unwrap_or_default());
        let resolver = self.resolver;
        let resolution = tokio::task::spawn_blocking(move || resolver.resolve(&path)).await;
        let resolution = match resolution {
            Ok(result) => result,
            Err(_) => {
                return ManagedOutcome::Failed {
                    message: "local model resolver task failed".to_owned(),
                };
            }
        };

        // Resolution can outlive an assignment. Recheck ownership and build the
        // full replacement from fresh fields even when resolution failed.
        let latest = match self.api.get_model_file(&self.worker_token, id).await {
            Ok(model_file) => model_file,
            Err(error) => return failed(error),
        };
        if let Some(outcome) = self.model_file_precondition(id, &latest) {
            return outcome;
        }
        if !same_model_file_inputs(&observed, &latest) {
            return ManagedOutcome::Noop {
                reason: "ModelFile inputs changed during refresh",
            };
        }

        let mut update = ModelFileUpdate::from(&latest);
        let outcome = match resolution.and_then(resolved_wire_values) {
            Ok((resolved, paths)) => {
                update.state = ModelFileState("ready".to_owned());
                update.state_message = None;
                update.download_progress = Some(100.0);
                update.resolved_paths = paths;
                update.size = Some(resolved.size as i64);
                ManagedOutcome::ModelFileReady {
                    path_count: resolved.paths.len(),
                    size: resolved.size,
                }
            }
            Err(error) => {
                let message = public_message("Local model resolution failed", &error);
                update.state = ModelFileState("error".to_owned());
                update.state_message = Some(message.clone());
                ManagedOutcome::ModelFileErrored { message }
            }
        };
        // An outcome describes a committed Server update, not just local resolution.
        match self
            .api
            .update_model_file(&self.worker_token, self.worker_id, id, &update)
            .await
        {
            Ok(_) => outcome,
            Err(error) => failed(error),
        }
    }

    fn model_file_precondition(
        &self,
        id: i64,
        model_file: &ModelFilePublic,
    ) -> Option<ManagedOutcome> {
        if model_file.id != id {
            return Some(ManagedOutcome::Failed {
                message: "ModelFile response does not match the requested ID".to_owned(),
            });
        }
        if model_file.worker_id != Some(self.worker_id) {
            return Some(ManagedOutcome::Noop {
                reason: "ModelFile is assigned to another Worker",
            });
        }
        if model_file.state.0 != "downloading" {
            return Some(ManagedOutcome::Noop {
                reason: "ModelFile state is not downloading",
            });
        }
        if !model_file.source.is_local_path()
            || model_file.local_path.as_deref().is_none_or(str::is_empty)
            || model_file.is_lora
        {
            return Some(ManagedOutcome::Noop {
                reason: "ModelFile is outside the R1 Managed scope",
            });
        }
        None
    }
}

fn same_model_file_inputs(left: &ModelFilePublic, right: &ModelFilePublic) -> bool {
    left.worker_id == right.worker_id
        && left.owner_principal_id == right.owner_principal_id
        && left.state == right.state
        && left.source == right.source
        && left.local_path == right.local_path
        && left.is_lora == right.is_lora
        && left.base_model == right.base_model
}

fn resolved_wire_values(
    resolved: ResolvedModelFile,
) -> Result<(ResolvedModelFile, Vec<String>), ResolveError> {
    if resolved.size > i64::MAX as u64 {
        return Err(ResolveError::SizeOverflow);
    }
    let paths = resolved
        .paths
        .iter()
        .map(|path| {
            path.to_str()
                .map(str::to_owned)
                .ok_or(ResolveError::NonUtf8Path)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((resolved, paths))
}
