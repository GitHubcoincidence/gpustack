//! Managed instance initialization and shared desired-state dispatch.

use std::collections::BTreeSet;
use std::future::Future;
use std::net::IpAddr;
use std::sync::Arc;

use gpustack_client::http::Transport;
use gpustack_client::types::{
    ModelFilePublic, ModelFileUpdate, ModelInstancePublic, ModelInstanceState, ModelInstanceUpdate,
};
use gpustack_client::{ClientError, SecretToken, ServerClient};
use tokio::sync::watch;

use crate::control::DesiredState;

use super::file_manager::ModelFileManager;
use super::model_file::LocalModelResolver;
use super::port::{ManagedPortAllocator, PortAllocationError, PortProbe};
use super::runtime::managed_gpu_indexes_in_scope;

const PUBLIC_MESSAGE_LIMIT: usize = 512;

pub trait ManagedApi: Send + Sync + 'static {
    fn get_model_instance<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        instance_id: i64,
    ) -> impl Future<Output = Result<ModelInstancePublic, ClientError>> + Send + 'a;

    fn list_model_instances<'a>(
        &'a self,
        worker_token: &'a SecretToken,
    ) -> impl Future<Output = Result<Vec<ModelInstancePublic>, ClientError>> + Send + 'a;

    fn update_model_instance<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        worker_id: i64,
        instance_id: i64,
        update: &'a ModelInstanceUpdate,
    ) -> impl Future<Output = Result<ModelInstancePublic, ClientError>> + Send + 'a;

    fn get_model_file<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        model_file_id: i64,
    ) -> impl Future<Output = Result<ModelFilePublic, ClientError>> + Send + 'a;

    fn update_model_file<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        worker_id: i64,
        model_file_id: i64,
        update: &'a ModelFileUpdate,
    ) -> impl Future<Output = Result<ModelFilePublic, ClientError>> + Send + 'a;
}

impl<T> ManagedApi for ServerClient<T>
where
    T: Transport + 'static,
{
    fn get_model_instance<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        instance_id: i64,
    ) -> impl Future<Output = Result<ModelInstancePublic, ClientError>> + Send + 'a {
        ServerClient::get_model_instance(self, worker_token, instance_id)
    }

    async fn list_model_instances(
        &self,
        worker_token: &SecretToken,
    ) -> Result<Vec<ModelInstancePublic>, ClientError> {
        ServerClient::list_model_instances(self, worker_token)
            .await
            .map(|page| page.items)
    }

    fn update_model_instance<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        worker_id: i64,
        instance_id: i64,
        update: &'a ModelInstanceUpdate,
    ) -> impl Future<Output = Result<ModelInstancePublic, ClientError>> + Send + 'a {
        ServerClient::update_assigned_model_instance(
            self,
            worker_token,
            worker_id,
            instance_id,
            update,
        )
    }

    fn get_model_file<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        model_file_id: i64,
    ) -> impl Future<Output = Result<ModelFilePublic, ClientError>> + Send + 'a {
        ServerClient::get_model_file(self, worker_token, model_file_id)
    }

    fn update_model_file<'a>(
        &'a self,
        worker_token: &'a SecretToken,
        worker_id: i64,
        model_file_id: i64,
        update: &'a ModelFileUpdate,
    ) -> impl Future<Output = Result<ModelFilePublic, ClientError>> + Send + 'a {
        ServerClient::update_assigned_model_file(
            self,
            worker_token,
            worker_id,
            model_file_id,
            update,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ManagedTarget {
    ModelInstance(i64),
    ModelFile(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagedOutcome {
    InstanceInitialized { port: u16, reused: bool },
    InstanceErrored { message: String },
    ModelFileReady { path_count: usize, size: u64 },
    ModelFileErrored { message: String },
    Noop { reason: &'static str },
    Failed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedResult {
    pub target: ManagedTarget,
    pub observed_state: Option<String>,
    pub outcome: ManagedOutcome,
}

pub struct ManagedCoordinator<A, P> {
    instances: InstanceCoordinator<A, P>,
    files: ModelFileManager<A>,
}

pub(crate) struct InstanceCoordinator<A, P> {
    api: Arc<A>,
    worker_token: SecretToken,
    worker_id: i64,
    worker_ip: IpAddr,
    ports: ManagedPortAllocator<P>,
}

impl<A: ManagedApi, P: PortProbe> ManagedCoordinator<A, P> {
    pub fn new(
        api: A,
        worker_token: SecretToken,
        worker_id: i64,
        worker_ip: IpAddr,
        resolver: LocalModelResolver,
        ports: ManagedPortAllocator<P>,
    ) -> Self {
        let api = Arc::new(api);
        Self {
            files: ModelFileManager::new(
                Arc::clone(&api),
                worker_token.clone(),
                worker_id,
                resolver,
            ),
            instances: InstanceCoordinator {
                api,
                worker_token,
                worker_id,
                worker_ip,
                ports,
            },
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn with_downloads(
        mut self,
        data_dir: &std::path::Path,
        server: &str,
        uuid: &str,
    ) -> Self {
        self.files.enable_downloads(data_dir, server, uuid);
        self
    }

    // Consuming the combined driver prevents it from writing alongside the two supervised tasks.
    pub(crate) fn into_parts(self) -> (InstanceCoordinator<A, P>, ModelFileManager<A>) {
        (self.instances, self.files)
    }

    pub async fn reconcile_snapshot(&self, desired: &DesiredState) -> Vec<ManagedResult> {
        let mut results = Vec::new();
        for (target, state) in Self::targets(desired) {
            let mut result = self.reconcile(target).await;
            result.observed_state = Some(state);
            results.push(result);
        }
        results
    }

    pub async fn reconcile_targets<I>(&self, targets: I) -> Vec<ManagedResult>
    where
        I: IntoIterator<Item = ManagedTarget>,
    {
        let unique = targets.into_iter().collect::<BTreeSet<_>>();
        let mut results = Vec::with_capacity(unique.len());
        for target in unique {
            results.push(self.reconcile(target).await);
        }
        results
    }

    fn targets(desired: &DesiredState) -> Vec<(ManagedTarget, String)> {
        InstanceCoordinator::<A, P>::targets(desired)
            .into_iter()
            .map(|(id, state)| (ManagedTarget::ModelInstance(id), state))
            .chain(
                ModelFileManager::<A>::targets(desired)
                    .into_iter()
                    .map(|(id, state)| (ManagedTarget::ModelFile(id), state)),
            )
            .collect()
    }

    async fn reconcile(&self, target: ManagedTarget) -> ManagedResult {
        match target {
            ManagedTarget::ModelInstance(id) => self.instances.reconcile(id).await,
            ManagedTarget::ModelFile(id) => self.files.reconcile(id).await,
        }
    }

    pub async fn run(
        &self,
        desired: watch::Receiver<DesiredState>,
        shutdown: watch::Receiver<bool>,
        observe: impl FnMut(ManagedResult),
    ) {
        run_revisions(
            desired,
            shutdown,
            Self::targets,
            |target| self.reconcile(target),
            observe,
        )
        .await;
    }
}

// Copy only the IDs and observed states while holding the watch borrow. All
// Server reads, filesystem work and writes happen after releasing that borrow.
pub(super) async fn run_revisions<T, Fut>(
    mut desired: watch::Receiver<DesiredState>,
    mut shutdown: watch::Receiver<bool>,
    targets: fn(&DesiredState) -> Vec<(T, String)>,
    reconcile: impl Fn(T) -> Fut,
    mut observe: impl FnMut(ManagedResult),
) where
    Fut: Future<Output = ManagedResult>,
{
    let mut last_revision = None;
    loop {
        if *shutdown.borrow() {
            return;
        }
        let batch = {
            let snapshot = desired.borrow_and_update();
            if last_revision == Some(snapshot.revision) {
                Vec::new()
            } else {
                last_revision = Some(snapshot.revision);
                targets(&snapshot)
            }
        };
        for (id, state) in batch {
            let mut result = tokio::select! {
                biased;
                _ = shutdown.wait_for(|stop| *stop) => return,
                result = reconcile(id) => result,
            };
            result.observed_state = Some(state);
            observe(result);
        }
        tokio::select! {
            _ = shutdown.wait_for(|stop| *stop) => return,
            changed = desired.changed() => {
                if changed.is_err() {
                    return;
                }
            }
        }
    }
}

impl<A: ManagedApi, P: PortProbe> InstanceCoordinator<A, P> {
    pub(crate) async fn run(
        &self,
        desired: watch::Receiver<DesiredState>,
        shutdown: watch::Receiver<bool>,
        observe: impl FnMut(ManagedResult),
    ) {
        run_revisions(
            desired,
            shutdown,
            Self::targets,
            |id| self.reconcile(id),
            observe,
        )
        .await;
    }

    fn targets(snapshot: &DesiredState) -> Vec<(i64, String)> {
        snapshot
            .model_instances
            .iter()
            .map(|(&id, instance)| (id, instance.state.0.clone()))
            .collect()
    }

    async fn reconcile(&self, id: i64) -> ManagedResult {
        ManagedResult {
            target: ManagedTarget::ModelInstance(id),
            observed_state: None,
            outcome: self.reconcile_instance(id).await,
        }
    }

    async fn reconcile_instance(&self, id: i64) -> ManagedOutcome {
        let observed = match self.api.get_model_instance(&self.worker_token, id).await {
            Ok(instance) => instance,
            Err(error) => return failed(error),
        };
        if let Some(outcome) = self.instance_precondition(&observed) {
            return outcome;
        }

        let authoritative = match self.api.list_model_instances(&self.worker_token).await {
            Ok(instances) => instances,
            Err(error) => return failed(error),
        };
        let latest = match self.api.get_model_instance(&self.worker_token, id).await {
            Ok(instance) => instance,
            Err(error) => return failed(error),
        };
        if let Some(outcome) = self.instance_precondition(&latest) {
            return outcome;
        }
        if latest.id != id || !same_instance_inputs(&observed, &latest) {
            return ManagedOutcome::Noop {
                reason: "ModelInstance inputs changed during refresh",
            };
        }

        match self
            .ports
            .assign(&latest, self.worker_id, self.worker_ip, &authoritative)
        {
            Ok(assignment) => {
                let mut update = ModelInstanceUpdate::from(&latest);
                update.state = ModelInstanceState("initializing".to_owned());
                update.port = Some(assignment.port);
                update.ports = Some(vec![assignment.port]);
                match self
                    .api
                    .update_model_instance(&self.worker_token, self.worker_id, id, &update)
                    .await
                {
                    Ok(_) => ManagedOutcome::InstanceInitialized {
                        port: assignment.port,
                        reused: assignment.reused,
                    },
                    Err(error) => failed(error),
                }
            }
            Err(error) => self.report_instance_port_error(id, &latest, error).await,
        }
    }

    async fn report_instance_port_error(
        &self,
        id: i64,
        latest: &ModelInstancePublic,
        error: PortAllocationError,
    ) -> ManagedOutcome {
        let message = public_message("Managed service port allocation failed", &error);
        let mut update = ModelInstanceUpdate::from(latest);
        update.state = ModelInstanceState("error".to_owned());
        update.state_message = Some(message.clone());
        match self
            .api
            .update_model_instance(&self.worker_token, self.worker_id, id, &update)
            .await
        {
            Ok(_) => ManagedOutcome::InstanceErrored { message },
            Err(error) => failed(error),
        }
    }

    fn instance_precondition(&self, instance: &ModelInstancePublic) -> Option<ManagedOutcome> {
        if instance.worker_id != Some(self.worker_id) {
            return Some(ManagedOutcome::Noop {
                reason: "ModelInstance is assigned to another Worker",
            });
        }
        if instance.state.0 != "scheduled" {
            return Some(ManagedOutcome::Noop {
                reason: "ModelInstance state is not scheduled",
            });
        }
        let worker_ip = instance
            .worker_ip
            .as_deref()
            .and_then(|value| value.parse::<IpAddr>().ok());
        if worker_ip != Some(self.worker_ip) {
            return Some(ManagedOutcome::Noop {
                reason: "ModelInstance Worker IP does not match this Worker",
            });
        }
        if instance.validate_source_for_worker(self.worker_id).is_err()
            || instance.draft_model_source.is_some()
            || instance.mounted_loras.as_ref().is_some_and(|loras| {
                // The Server represents an absent LoRA selection as an empty array.
                loras.as_array().is_none_or(|items| !items.is_empty())
            })
            || !managed_gpu_indexes_in_scope(instance.gpu_indexes.as_deref())
        {
            return Some(ManagedOutcome::Noop {
                reason: "ModelInstance is outside the R1 Managed scope",
            });
        }
        None
    }
}

pub(super) fn same_instance_inputs(
    left: &ModelInstancePublic,
    right: &ModelInstancePublic,
) -> bool {
    left.state == right.state && same_instance_assignment(left, right)
}

pub(super) fn same_instance_assignment(
    left: &ModelInstancePublic,
    right: &ModelInstancePublic,
) -> bool {
    left.id == right.id
        && left.created_at == right.created_at
        && left.worker_id == right.worker_id
        && left.owner_principal_id == right.owner_principal_id
        && left.cluster_id == right.cluster_id
        && left.model_name == right.model_name
        && left.model_scope_model_id == right.model_scope_model_id
        && left.resolved_path == right.resolved_path
        && left.download_progress == right.download_progress
        && left.model_id == right.model_id
        && left.source == right.source
        && left.backend == right.backend
        && left.local_path == right.local_path
        && left.distributed_servers == right.distributed_servers
        && left.draft_model_source == right.draft_model_source
        && left.mounted_loras == right.mounted_loras
        && left.gpu_addresses == right.gpu_addresses
        && left.gpu_indexes == right.gpu_indexes
        && left.worker_name == right.worker_name
        && left.worker_ifname == right.worker_ifname
        && left.worker_ip == right.worker_ip
        && left.port == right.port
        && left.ports == right.ports
}

pub(super) fn public_message(prefix: &str, error: &impl std::fmt::Display) -> String {
    format!("{prefix}: {error}")
        .chars()
        .take(PUBLIC_MESSAGE_LIMIT)
        .collect()
}

pub(super) fn failed(error: ClientError) -> ManagedOutcome {
    ManagedOutcome::Failed {
        message: public_message("Managed reconciliation request failed", &error),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, VecDeque};
    use std::fs;
    use std::io;
    use std::net::SocketAddr;
    use std::ops::RangeInclusive;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use gpustack_client::types::{ModelFileState, Paginated};

    use super::*;

    #[derive(Clone)]
    struct FakeApi {
        file_read_started: Option<Arc<tokio::sync::Notify>>,
        state: Arc<Mutex<FakeState>>,
    }

    struct FakeState {
        instance: ModelInstancePublic,
        model_file: ModelFilePublic,
        listed_instances: Vec<ModelInstancePublic>,
        instance_reads: VecDeque<ModelInstancePublic>,
        model_file_reads: VecDeque<ModelFilePublic>,
        instance_updates: Vec<ModelInstanceUpdate>,
        model_file_updates: Vec<ModelFileUpdate>,
        get_instance_count: usize,
        get_model_file_count: usize,
    }

    impl FakeApi {
        fn new(instance: ModelInstancePublic, model_file: ModelFilePublic) -> Self {
            let listed_instances = vec![instance.clone()];
            Self {
                file_read_started: None,
                state: Arc::new(Mutex::new(FakeState {
                    instance,
                    model_file,
                    listed_instances,
                    instance_reads: VecDeque::new(),
                    model_file_reads: VecDeque::new(),
                    instance_updates: Vec::new(),
                    model_file_updates: Vec::new(),
                    get_instance_count: 0,
                    get_model_file_count: 0,
                })),
            }
        }
    }

    impl ManagedApi for FakeApi {
        async fn get_model_instance(
            &self,
            _worker_token: &SecretToken,
            _instance_id: i64,
        ) -> Result<ModelInstancePublic, ClientError> {
            let mut state = self.state.lock().expect("fake lock");
            state.get_instance_count += 1;
            Ok(state
                .instance_reads
                .pop_front()
                .unwrap_or_else(|| state.instance.clone()))
        }

        async fn list_model_instances(
            &self,
            _worker_token: &SecretToken,
        ) -> Result<Vec<ModelInstancePublic>, ClientError> {
            Ok(self
                .state
                .lock()
                .expect("fake lock")
                .listed_instances
                .clone())
        }

        async fn update_model_instance(
            &self,
            _worker_token: &SecretToken,
            _worker_id: i64,
            _instance_id: i64,
            update: &ModelInstanceUpdate,
        ) -> Result<ModelInstancePublic, ClientError> {
            let mut state = self.state.lock().expect("fake lock");
            state.instance_updates.push(update.clone());
            state.instance.state = update.state.clone();
            state.instance.state_message = update.state_message.clone();
            state.instance.port = update.port;
            state.instance.ports = update.ports.clone();
            Ok(state.instance.clone())
        }

        async fn get_model_file(
            &self,
            _worker_token: &SecretToken,
            _model_file_id: i64,
        ) -> Result<ModelFilePublic, ClientError> {
            if let Some(started) = &self.file_read_started {
                started.notify_one();
                std::future::pending::<()>().await;
            }
            let mut state = self.state.lock().expect("fake lock");
            state.get_model_file_count += 1;
            Ok(state
                .model_file_reads
                .pop_front()
                .unwrap_or_else(|| state.model_file.clone()))
        }

        async fn update_model_file(
            &self,
            _worker_token: &SecretToken,
            _worker_id: i64,
            _model_file_id: i64,
            update: &ModelFileUpdate,
        ) -> Result<ModelFilePublic, ClientError> {
            let mut state = self.state.lock().expect("fake lock");
            state.model_file_updates.push(update.clone());
            state.model_file.state = update.state.clone();
            state.model_file.state_message = update.state_message.clone();
            state.model_file.download_progress = update.download_progress;
            state.model_file.resolved_paths = update.resolved_paths.clone();
            state.model_file.size = update.size;
            Ok(state.model_file.clone())
        }
    }

    #[derive(Default)]
    struct FakeProbe;

    impl PortProbe for FakeProbe {
        fn is_available(&self, _address: SocketAddr) -> io::Result<bool> {
            Ok(true)
        }
    }

    fn fixtures() -> (ModelInstancePublic, ModelFilePublic) {
        let mut instance =
            serde_json::from_slice::<Paginated<ModelInstancePublic>>(include_bytes!(
                "../../../../fixtures/server-v2.2.3/model-instances-full-sync.response.json"
            ))
            .expect("instance fixture")
            .items
            .remove(0);
        instance.worker_ip = Some("127.0.0.1".to_owned());
        let model_file = serde_json::from_slice::<Paginated<ModelFilePublic>>(include_bytes!(
            "../../../../fixtures/server-v2.2.3/model-files-full-sync.response.json"
        ))
        .expect("ModelFile fixture")
        .items
        .remove(0);
        (instance, model_file)
    }

    fn coordinator(
        api: FakeApi,
        range: RangeInclusive<u16>,
    ) -> ManagedCoordinator<FakeApi, FakeProbe> {
        ManagedCoordinator::new(
            api,
            SecretToken::new("worker-token").expect("token"),
            101,
            "127.0.0.1".parse().expect("IP"),
            LocalModelResolver::new(),
            ManagedPortAllocator::new(range, FakeProbe).expect("port allocator"),
        )
    }

    #[tokio::test]
    async fn deduplicates_and_idempotently_initializes_an_instance() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let first = worker
            .reconcile_targets([
                ManagedTarget::ModelInstance(301),
                ManagedTarget::ModelInstance(301),
            ])
            .await;
        let second = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(first.len(), 1);
        assert_eq!(
            first[0].outcome,
            ManagedOutcome::InstanceInitialized {
                port: 40_000,
                reused: false
            }
        );
        assert!(matches!(second[0].outcome, ManagedOutcome::Noop { .. }));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.instance_updates.len(), 1);
        assert_eq!(state.instance_updates[0].state.0, "initializing");
        assert_eq!(state.instance_updates[0].ports, Some(vec![40_000]));
        assert_eq!(state.get_instance_count, 3);
    }

    #[tokio::test]
    async fn modelscope_initialization_preserves_repository_and_does_not_create_a_file() {
        let (mut instance, file) = fixtures();
        instance.source.0 = "model_scope".into();
        instance.model_scope_model_id = Some("org/model".into());
        instance.local_path = None;
        let api = FakeApi::new(instance.clone(), file.clone());
        let worker = coordinator(api.clone(), 40000..=40003);
        worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;
        {
            let state = api.state.lock().unwrap();
            assert_eq!(state.instance_updates.len(), 1);
            let update = &state.instance_updates[0];
            assert_eq!(update.state.0, "initializing");
            assert_eq!(update.port, Some(40000));
            assert_eq!(update.model_scope_model_id, instance.model_scope_model_id);
            assert_eq!(update.source, instance.source);
            assert!(update.local_path.is_none() && update.resolved_path.is_none());
            assert!(state.model_file_updates.is_empty());
            assert_eq!(state.get_model_file_count, 0);
        }
        for field in [
            "repo", "owner", "cluster", "path", "source", "revision", "id",
        ] {
            let mut changed = instance.clone();
            match field {
                "repo" => changed.model_scope_model_id = Some("org/other".into()),
                "owner" => changed.owner_principal_id += 1,
                "cluster" => changed.cluster_id = Some(3),
                "path" => changed.local_path = Some("/tmp".into()),
                "source" => changed.model_scope_file_path = Some("model.bin".into()),
                "revision" => {
                    changed.extensions.insert("revision".into(), "main".into());
                }
                _ => changed.id = 302,
            }
            let api = FakeApi::new(instance.clone(), file.clone());
            api.state
                .lock()
                .unwrap()
                .instance_reads
                .extend([instance.clone(), changed]);
            coordinator(api.clone(), 40000..=40003)
                .reconcile_targets([ManagedTarget::ModelInstance(301)])
                .await;
            assert!(
                api.state.lock().unwrap().instance_updates.is_empty(),
                "{field}"
            );
        }
    }

    #[tokio::test]
    async fn initializes_an_instance_with_the_server_single_worker_envelope() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        instance.distributed_servers = Some(serde_json::json!({
            "download_model_files": true,
            "mode": "initialize_later",
            "subordinate_workers": null
        }));
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(
            result[0].outcome,
            ManagedOutcome::InstanceInitialized {
                port: 40_000,
                reused: false
            }
        );
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.instance_updates.len(), 1);
        assert_eq!(state.instance_updates[0].state.0, "initializing");
    }

    #[tokio::test]
    async fn initializes_an_instance_with_a_canonical_dual_gpu_assignment() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        instance.gpu_indexes = Some(vec![0, 1]);
        instance.gpu_addresses = Some(vec!["worker:0".to_string(), "worker:1".to_string()]);
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(
            result[0].outcome,
            ManagedOutcome::InstanceInitialized {
                port: 40_000,
                reused: false
            }
        );
        assert_eq!(
            api.state.lock().expect("fake lock").instance_updates[0].gpu_indexes,
            Some(vec![0, 1])
        );
    }

    #[tokio::test]
    async fn rejects_a_noncanonical_dual_gpu_assignment() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        instance.gpu_indexes = Some(vec![1, 0]);
        instance.gpu_addresses = Some(vec!["worker:1".to_string(), "worker:0".to_string()]);
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(
            result[0].outcome,
            ManagedOutcome::Noop {
                reason: "ModelInstance is outside the R1 Managed scope"
            }
        );
        assert!(
            api.state
                .lock()
                .expect("fake lock")
                .instance_updates
                .is_empty()
        );
    }

    #[tokio::test]
    async fn initializes_an_instance_with_the_server_empty_lora_selection() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        instance.mounted_loras = Some(serde_json::json!([]));
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(
            result[0].outcome,
            ManagedOutcome::InstanceInitialized {
                port: 40_000,
                reused: false
            }
        );
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.instance_updates.len(), 1);
        assert_eq!(state.instance_updates[0].state.0, "initializing");
    }

    #[tokio::test]
    async fn rejects_an_instance_with_mounted_loras() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        instance.mounted_loras = Some(serde_json::json!([{"model_id": 202}]));
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(
            result[0].outcome,
            ManagedOutcome::Noop {
                reason: "ModelInstance is outside the R1 Managed scope"
            }
        );
        assert!(
            api.state
                .lock()
                .expect("fake lock")
                .instance_updates
                .is_empty()
        );
    }

    #[tokio::test]
    async fn rejects_an_instance_with_subordinate_workers() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        instance.distributed_servers = Some(serde_json::json!({
            "download_model_files": true,
            "mode": "initialize_later",
            "subordinate_workers": [{"worker_id": 202}]
        }));
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert_eq!(
            result[0].outcome,
            ManagedOutcome::Noop {
                reason: "ModelInstance is outside the R1 Managed scope"
            }
        );
        assert!(
            api.state
                .lock()
                .expect("fake lock")
                .instance_updates
                .is_empty()
        );
    }

    #[tokio::test]
    async fn stops_when_instance_assignment_changes_during_refresh() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        let mut moved = instance.clone();
        moved.worker_id = Some(202);
        let api = FakeApi::new(instance.clone(), model_file);
        {
            let mut state = api.state.lock().expect("fake lock");
            state.instance_reads = VecDeque::from([instance, moved]);
        }
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        assert!(matches!(result[0].outcome, ManagedOutcome::Noop { .. }));
        assert!(
            api.state
                .lock()
                .expect("fake lock")
                .instance_updates
                .is_empty()
        );
    }

    #[tokio::test]
    async fn reports_port_exhaustion_as_an_instance_error() {
        let root = tempfile::tempdir().expect("model root");
        let (mut instance, model_file) = fixtures();
        instance.local_path = Some(root.path().to_string_lossy().into_owned());
        let mut other = instance.clone();
        other.id = 302;
        other.port = Some(40_000);
        other.ports = Some(vec![40_000]);
        let api = FakeApi::new(instance.clone(), model_file);
        api.state.lock().expect("fake lock").listed_instances = vec![instance, other];
        let worker = coordinator(api.clone(), 40_000..=40_000);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelInstance(301)])
            .await;

        let ManagedOutcome::InstanceErrored { message } = &result[0].outcome else {
            panic!("expected ModelInstance error")
        };
        assert!(message.contains("no Managed service port is available"));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.instance_updates.len(), 1);
        assert_eq!(state.instance_updates[0].state.0, "error");
        assert_eq!(state.instance_updates[0].port, None);
    }

    #[tokio::test]
    async fn resolves_a_model_file_and_writes_ready_once() {
        let root = tempfile::tempdir().expect("model root");
        let first = root.path().join("model-00001-of-00002.safetensors");
        let second = root.path().join("model-00002-of-00002.safetensors");
        fs::write(&first, b"123").expect("first shard");
        fs::write(&second, b"4567").expect("second shard");
        let (instance, mut model_file) = fixtures();
        model_file.local_path = Some(first.to_string_lossy().into_owned());
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let first_result = worker
            .reconcile_targets([ManagedTarget::ModelFile(401), ManagedTarget::ModelFile(401)])
            .await;
        let second_result = worker
            .reconcile_targets([ManagedTarget::ModelFile(401)])
            .await;

        assert_eq!(
            first_result[0].outcome,
            ManagedOutcome::ModelFileReady {
                path_count: 2,
                size: 7
            }
        );
        assert!(matches!(
            second_result[0].outcome,
            ManagedOutcome::Noop { .. }
        ));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.model_file_updates.len(), 1);
        assert_eq!(state.model_file_updates[0].state.0, "ready");
        assert_eq!(state.model_file_updates[0].download_progress, Some(100.0));
        assert_eq!(state.model_file_updates[0].size, Some(7));
        assert_eq!(state.get_model_file_count, 3);
    }

    #[tokio::test]
    async fn reports_a_redacted_bounded_model_file_error() {
        let root = tempfile::tempdir().expect("model root");
        let missing = root.path().join("secret-model-name-that-must-not-leak");
        let (instance, mut model_file) = fixtures();
        model_file.local_path = Some(missing.to_string_lossy().into_owned());
        let api = FakeApi::new(instance, model_file);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelFile(401)])
            .await;

        let ManagedOutcome::ModelFileErrored { message } = &result[0].outcome else {
            panic!("expected ModelFile error")
        };
        assert!(message.len() <= PUBLIC_MESSAGE_LIMIT);
        assert!(!message.contains("secret-model-name"));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.model_file_updates.len(), 1);
        assert_eq!(state.model_file_updates[0].state.0, "error");
    }

    #[tokio::test]
    async fn stops_when_model_file_assignment_changes_during_resolution() {
        let root = tempfile::tempdir().expect("model root");
        let model = root.path().join("model.safetensors");
        fs::write(&model, b"weights").expect("model file");
        let (instance, mut model_file) = fixtures();
        model_file.local_path = Some(model.to_string_lossy().into_owned());
        let mut moved = model_file.clone();
        moved.worker_id = Some(202);
        let api = FakeApi::new(instance, model_file.clone());
        api.state.lock().expect("fake lock").model_file_reads = VecDeque::from([model_file, moved]);
        let worker = coordinator(api.clone(), 40_000..=40_003);

        let result = worker
            .reconcile_targets([ManagedTarget::ModelFile(401)])
            .await;

        assert!(matches!(result[0].outcome, ManagedOutcome::Noop { .. }));
        assert!(
            api.state
                .lock()
                .expect("fake lock")
                .model_file_updates
                .is_empty()
        );
    }

    #[tokio::test]
    async fn file_only_snapshot_uses_latest_fields_and_does_not_rewrite_ready() {
        let root = tempfile::tempdir().expect("model directory");
        fs::write(root.path().join("weights"), b"abc").expect("weights");
        let (instance, mut file) = fixtures();
        file.local_path = Some(root.path().display().to_string());
        let api = FakeApi::new(instance, file.clone());
        let mut latest = file.clone();
        latest.cleanup_on_delete = None;
        latest.state_message = Some("preparing".to_owned());
        {
            let mut state = api.state.lock().expect("fake lock");
            state.model_file_reads = VecDeque::from([file.clone(), latest.clone()]);
        }
        let mut expected = ModelFileUpdate::from(&latest);
        expected.state = ModelFileState("ready".to_owned());
        expected.state_message = None;
        expected.resolved_paths = vec![root.path().canonicalize().unwrap().display().to_string()];
        expected.download_progress = Some(100.0);
        expected.size = Some(3);
        let desired = DesiredState {
            model_files: BTreeMap::from([(file.id, file)]),
            ..DesiredState::default()
        };
        let worker = coordinator(api.clone(), 40_000..=40_003);
        let first = worker.reconcile_snapshot(&desired).await;
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].observed_state.as_deref(), Some("downloading"));
        // A repeated watch snapshot can lag behind the authoritative GET.
        let replay = worker.reconcile_snapshot(&desired).await;
        assert!(matches!(replay[0].outcome, ManagedOutcome::Noop { .. }));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.model_file_updates, [expected]);
        assert_eq!(state.get_instance_count, 0);
        assert!(state.instance_updates.is_empty());
    }

    #[tokio::test]
    async fn file_rejects_foreign_terminal_and_unsupported_inputs_before_resolution() {
        let (instance, file) = fixtures();
        for case in [
            "foreign",
            "unassigned",
            "ready",
            "error",
            "remote",
            "lora",
            "missing",
        ] {
            let mut observed = file.clone();
            match case {
                "foreign" => observed.worker_id = Some(202),
                "unassigned" => observed.worker_id = None,
                "ready" | "error" => observed.state = ModelFileState(case.to_owned()),
                "remote" => observed.source.0 = "model_scope".to_owned(),
                "lora" => observed.is_lora = true,
                "missing" => observed.local_path = None,
                _ => unreachable!(),
            }
            let api = FakeApi::new(instance.clone(), observed);
            let worker = coordinator(api.clone(), 40_000..=40_003);
            let results = worker
                .reconcile_targets([ManagedTarget::ModelFile(file.id)])
                .await;
            assert!(
                matches!(results[0].outcome, ManagedOutcome::Noop { .. }),
                "{case}"
            );
            let state = api.state.lock().expect("fake lock");
            assert_eq!(state.get_model_file_count, 1, "{case}");
            assert!(state.model_file_updates.is_empty(), "{case}");
        }
    }

    #[tokio::test]
    async fn changed_file_inputs_suppress_both_success_and_error_writes() {
        let root = tempfile::tempdir().expect("model directory");
        let (instance, mut file) = fixtures();
        for path in [root.path().to_path_buf(), root.path().join("missing")] {
            file.local_path = Some(path.display().to_string());
            let mut latest = file.clone();
            latest.local_path = Some(root.path().join("replacement").display().to_string());
            let api = FakeApi::new(instance.clone(), file.clone());
            api.state.lock().expect("fake lock").model_file_reads =
                VecDeque::from([file.clone(), latest]);
            let worker = coordinator(api.clone(), 40_000..=40_003);
            let results = worker
                .reconcile_targets([ManagedTarget::ModelFile(file.id)])
                .await;
            assert!(matches!(results[0].outcome, ManagedOutcome::Noop { .. }));
            let state = api.state.lock().expect("fake lock");
            assert_eq!(state.get_model_file_count, 2);
            assert!(state.model_file_updates.is_empty());
        }
    }

    #[tokio::test]
    async fn incomplete_shards_never_publish_partial_paths() {
        let root = tempfile::tempdir().expect("model directory");
        let path = root.path().join("model-00001-of-00002.safetensors");
        fs::write(&path, b"partial").expect("one shard");
        let (instance, mut file) = fixtures();
        file.local_path = Some(path.display().to_string());
        let api = FakeApi::new(instance, file.clone());
        let worker = coordinator(api.clone(), 40_000..=40_003);
        let results = worker
            .reconcile_targets([ManagedTarget::ModelFile(file.id)])
            .await;
        assert!(matches!(
            results[0].outcome,
            ManagedOutcome::ModelFileErrored { .. }
        ));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.model_file_updates.len(), 1);
        let update = &state.model_file_updates[0];
        assert_eq!(update.state.0, "error");
        assert!(update.resolved_paths.is_empty());
        assert_ne!(update.download_progress, Some(100.0));
        assert!(
            !update
                .state_message
                .as_deref()
                .unwrap()
                .contains("safetensors")
        );
    }

    #[tokio::test]
    async fn refreshed_file_must_match_resource_and_tenant_before_writeback() {
        let root = tempfile::tempdir().expect("model directory");
        let (instance, mut file) = fixtures();
        file.local_path = Some(root.path().display().to_string());
        let mut other_id = file.clone();
        other_id.id += 1;
        let mut other_owner = file.clone();
        other_owner.owner_principal_id = Some(999);
        for refreshed in [other_id, other_owner] {
            let api = FakeApi::new(instance.clone(), file.clone());
            api.state.lock().expect("fake lock").model_file_reads =
                VecDeque::from([file.clone(), refreshed]);
            let worker = coordinator(api.clone(), 40_000..=40_003);
            let result = worker
                .reconcile_targets([ManagedTarget::ModelFile(file.id)])
                .await;
            assert!(matches!(
                result[0].outcome,
                ManagedOutcome::Noop { .. } | ManagedOutcome::Failed { .. }
            ));
            let state = api.state.lock().expect("fake lock");
            assert_eq!(state.get_model_file_count, 2);
            assert!(state.model_file_updates.is_empty());
        }
    }

    #[tokio::test]
    async fn stalled_file_read_does_not_block_instance_updates_or_shutdown() {
        let (instance, file) = fixtures();
        let mut api = FakeApi::new(instance.clone(), file.clone());
        let started = Arc::new(tokio::sync::Notify::new());
        api.file_read_started = Some(Arc::clone(&started));
        let worker = coordinator(api.clone(), 40_000..=40_003);
        let (desired, rx) = watch::channel(DesiredState {
            model_files: BTreeMap::from([(file.id, file)]),
            ..DesiredState::default()
        });
        let mut supervisor = crate::supervisor::WorkerSupervisor::new();
        let mut results = crate::run::supervise_preparation(&mut supervisor, worker, rx);

        // Deliver an instance only after the file request is known to be stuck.
        let progress = async {
            started.notified().await;
            desired.send_modify(|snapshot| {
                snapshot.model_instances.insert(instance.id, instance);
                snapshot.revision += 1;
            });
            let result = results.recv().await.expect("instance result");
            assert!(matches!(
                result.outcome,
                ManagedOutcome::InstanceInitialized { .. }
            ));
            assert_eq!(result.observed_state.as_deref(), Some("scheduled"));
        };
        tokio::select! {
            exit = supervisor.next_exit() => panic!("unexpected exit: {:?}", exit.map(|e| e.name)),
            result = tokio::time::timeout(Duration::from_secs(2), progress) => result.expect("instance progress"),
        }
        let exits = supervisor
            .shutdown(Duration::from_secs(1))
            .await
            .expect("shutdown");
        assert_eq!(exits.len(), 2);
        assert!(exits.iter().all(|exit| exit.result.is_ok()));
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.instance_updates.len(), 1);
        assert!(state.model_file_updates.is_empty());
    }

    #[tokio::test]
    async fn supervised_file_manager_is_the_only_writer_across_snapshot_replays() {
        let root = tempfile::tempdir().expect("model directory");
        let (instance, mut file) = fixtures();
        file.local_path = Some(root.path().display().to_string());
        let api = FakeApi::new(instance, file.clone());
        let worker = coordinator(api.clone(), 40_000..=40_003);
        let (desired, rx) = watch::channel(DesiredState {
            model_files: BTreeMap::from([(file.id, file)]),
            ..DesiredState::default()
        });
        let mut supervisor = crate::supervisor::WorkerSupervisor::new();
        let mut results = crate::run::supervise_preparation(&mut supervisor, worker, rx);
        let progress = async {
            let first = results.recv().await.expect("initial result");
            assert_eq!(first.target, ManagedTarget::ModelFile(401));
            assert_eq!(first.observed_state.as_deref(), Some("downloading"));
            assert!(matches!(
                first.outcome,
                ManagedOutcome::ModelFileReady { .. }
            ));
            desired.send_modify(|state| state.revision += 1);
            let replay = results.recv().await.expect("replay result");
            assert!(matches!(replay.outcome, ManagedOutcome::Noop { .. }));
        };
        tokio::select! {
            exit = supervisor.next_exit() => panic!("unexpected exit: {:?}", exit.map(|e| e.name)),
            result = tokio::time::timeout(Duration::from_secs(2), progress) => result.expect("file progress"),
        }
        supervisor
            .shutdown(Duration::from_secs(1))
            .await
            .expect("shutdown");
        let state = api.state.lock().expect("fake lock");
        assert_eq!(state.get_model_file_count, 3);
        assert_eq!(state.model_file_updates.len(), 1);
        assert!(state.instance_updates.is_empty());
    }

    #[tokio::test]
    async fn starting_and_ready_resources_never_write() {
        let (mut instance, mut model_file) = fixtures();
        instance.state = ModelInstanceState("starting".to_owned());
        model_file.state = ModelFileState("ready".to_owned());
        let api = FakeApi::new(instance.clone(), model_file.clone());
        let worker = coordinator(api.clone(), 40_000..=40_003);
        let desired = DesiredState {
            models: BTreeMap::new(),
            model_instances: BTreeMap::from([(instance.id, instance)]),
            model_files: BTreeMap::from([(model_file.id, model_file)]),
            revision: 1,
        };

        let results = worker.reconcile_snapshot(&desired).await;

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].observed_state.as_deref(), Some("starting"));
        assert_eq!(results[1].observed_state.as_deref(), Some("ready"));
        assert!(
            results
                .iter()
                .all(|result| matches!(result.outcome, ManagedOutcome::Noop { .. }))
        );
        let state = api.state.lock().expect("fake lock");
        assert!(state.instance_updates.is_empty());
        assert!(state.model_file_updates.is_empty());
    }

    #[tokio::test]
    async fn run_observes_desired_state_and_stops_on_shutdown() {
        let (mut instance, mut model_file) = fixtures();
        instance.state = ModelInstanceState("starting".to_owned());
        model_file.state = ModelFileState("ready".to_owned());
        let api = FakeApi::new(instance.clone(), model_file.clone());
        let worker = coordinator(api, 40_000..=40_003);
        let desired = DesiredState {
            models: BTreeMap::new(),
            model_instances: BTreeMap::from([(instance.id, instance)]),
            model_files: BTreeMap::from([(model_file.id, model_file)]),
            revision: 7,
        };
        let (_desired_tx, desired_rx) = watch::channel(desired);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let (result_tx, mut result_rx) = tokio::sync::mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            worker
                .run(desired_rx, shutdown_rx, |result| {
                    let _ = result_tx.send(result);
                })
                .await;
        });

        let first = tokio::time::timeout(Duration::from_secs(1), result_rx.recv())
            .await
            .expect("first result timeout")
            .expect("first result");
        let second = tokio::time::timeout(Duration::from_secs(1), result_rx.recv())
            .await
            .expect("second result timeout")
            .expect("second result");
        shutdown_tx.send_replace(true);
        tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .expect("coordinator shutdown timeout")
            .expect("coordinator task");

        assert_eq!(first.observed_state.as_deref(), Some("starting"));
        assert_eq!(second.observed_state.as_deref(), Some("ready"));
        assert!(matches!(first.outcome, ManagedOutcome::Noop { .. }));
        assert!(matches!(second.outcome, ManagedOutcome::Noop { .. }));
    }
}
