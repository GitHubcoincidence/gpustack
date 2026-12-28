//! Drive the real scheduler against an authoritative Server double and a
//! controllable transfer boundary. No network, GPU or persistent state.

use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
    time::Duration,
};

use gpustack_client::{
    ClientError,
    types::{ModelInstancePublic, ModelInstanceUpdate, ModelSource},
};
use gpustack_model_hub::{Error, Pin, Progress, Published};
use sha2::{Digest, Sha256};
use tokio::{
    sync::{Semaphore, mpsc},
    time::{sleep, timeout},
};

use super::{
    storage::{Budget, Store},
    transfer::{Hub, Meter},
    *,
};

mod reliability;

fn file(id: i64, repo: &str) -> ModelFilePublic {
    serde_json::from_value(serde_json::json!({
        "id":id, "created_at":"2026-12-22T00:00:00Z", "updated_at":"now",
        "source":"model_scope","model_scope_model_id":repo,"state":"downloading",
        "owner_principal_id":1,"worker_id":42,"cluster_id":4,"is_lora":false,
        "resolved_paths":[],"download_progress":0.0
    }))
    .unwrap()
}

#[derive(Default)]
struct Server {
    records: Mutex<BTreeMap<i64, ModelFilePublic>>,
    writes: Mutex<Vec<(i64, ModelFileUpdate)>>,
    reads: AtomicUsize,
    reject: AtomicUsize,
    highest_read_id: AtomicUsize,
    reply_change: Mutex<Option<&'static str>>,
    reset_on_ready: std::sync::atomic::AtomicBool,
}

impl Server {
    fn snapshot(&self) -> DesiredState {
        DesiredState {
            model_files: self.records.lock().unwrap().clone(),
            ..Default::default()
        }
    }
    fn change(&self, id: i64, f: impl FnOnce(&mut ModelFilePublic)) {
        f(self.records.lock().unwrap().get_mut(&id).unwrap());
    }
}

impl ManagedApi for Server {
    async fn get_model_instance(
        &self,
        _: &SecretToken,
        _: i64,
    ) -> Result<ModelInstancePublic, ClientError> {
        unreachable!()
    }
    async fn list_model_instances(
        &self,
        _: &SecretToken,
    ) -> Result<Vec<ModelInstancePublic>, ClientError> {
        unreachable!()
    }
    async fn update_model_instance(
        &self,
        _: &SecretToken,
        _: i64,
        _: i64,
        _: &ModelInstanceUpdate,
    ) -> Result<ModelInstancePublic, ClientError> {
        unreachable!()
    }

    async fn get_model_file(
        &self,
        _: &SecretToken,
        id: i64,
    ) -> Result<ModelFilePublic, ClientError> {
        self.reads.fetch_add(1, SeqCst);
        self.highest_read_id.fetch_max(id as usize, SeqCst);
        self.records
            .lock()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or_else(|| ClientError::Contract("deleted".into()))
    }

    async fn update_model_file(
        &self,
        _: &SecretToken,
        worker: i64,
        id: i64,
        update: &ModelFileUpdate,
    ) -> Result<ModelFilePublic, ClientError> {
        update.validate_for_worker(worker).unwrap();
        if self.reject.swap(0, SeqCst) > 0 {
            return Err(ClientError::Contract("private server details".into()));
        }
        let mut records = self.records.lock().unwrap();
        let record = records.get_mut(&id).unwrap();
        assert_eq!(record.worker_id, Some(worker));
        assert_eq!(update.model_scope_model_id, record.model_scope_model_id);
        // Simulate a reset committed after the last GET but before the conditional PUT.
        if update.state.0 == "ready" && self.reset_on_ready.swap(false, SeqCst) {
            record.download_attempt = Some(record.download_attempt.unwrap() + 1);
            record.download_progress = Some(0.0);
            return Err(ClientError::Api {
                status: 409,
                code: 409,
                reason: "Conflict".into(),
                message: "stale attempt".into(),
            });
        }
        assert_eq!(update.download_attempt, record.download_attempt);
        assert_eq!(record.state.0, "downloading");
        self.writes.lock().unwrap().push((id, update.clone()));
        record.state = update.state.clone();
        record.download_progress = update.download_progress;
        record.size = update.size;
        record.state_message = update.state_message.clone();
        record.resolved_paths = update.resolved_paths.clone();
        let mut reply = record.clone();
        match self.reply_change.lock().unwrap().take() {
            Some("redacted") => reply.state_message = Some("ModelScope download failed".into()),
            Some("redacted_wrong_attempt") => {
                reply.state_message = Some("ModelScope download failed".into());
                reply.download_attempt = Some(3);
            }
            Some("empty_message") => reply.state_message = None,
            Some("untrusted_message") => {
                reply.state_message = Some("private server details".into())
            }
            Some("destination") => reply.local_dir = Some("/other".into()),
            Some("file") => reply.model_scope_file_path = Some("file".into()),
            Some("revision") => {
                reply.extensions.insert("revision".into(), "other".into());
            }
            Some("attempt") => reply.download_attempt = Some(1),
            Some("cleanup") => reply.cleanup_on_delete = Some(true),
            Some("owner") => reply.owner_principal_id = Some(2),
            None => (),
            Some(_) => unreachable!(),
        }
        Ok(reply)
    }
}

// Model offsets above 4 GiB without allocating weight files in the test process.
const BYTE_UNIT: u64 = 123_456_789;
const SNAPSHOT_BYTES: u64 = 100 * BYTE_UNIT;

struct Backend {
    resolves: AtomicUsize,
    fetches: Mutex<Vec<(PathBuf, Pin)>>,
    active: AtomicUsize,
    peak: AtomicUsize,
    permits: Semaphore,
    error: Mutex<Option<Error>>,
}

struct Live<'a>(&'a Backend);

impl Drop for Live<'_> {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, SeqCst);
    }
}

impl Hub for Arc<Backend> {
    async fn resolve(&self, _: PathBuf, repository: String) -> Result<Pin, Error> {
        self.resolves.fetch_add(1, SeqCst);
        Ok(Pin {
            commit: "a".repeat(40),
            manifest_sha256: format!("{:x}", Sha256::digest(&repository)),
            repository,
        })
    }
    async fn fetch(
        &self,
        root: PathBuf,
        pin: Pin,
        meter: Meter,
        _: Budget,
    ) -> Result<Published, Error> {
        let current = self.active.fetch_add(1, SeqCst) + 1;
        self.peak.fetch_max(current, SeqCst);
        let _guard = Live(self);
        self.fetches
            .lock()
            .unwrap()
            .push((root.clone(), pin.clone()));
        // Replayed offsets and restarted files must not inflate progress.
        for (path, offset) in [("a", 25), ("a", 25), ("b", 12), ("a", 0), ("a", 25)] {
            meter.report(Progress {
                path,
                offset: offset * BYTE_UNIT,
                total_bytes: SNAPSHOT_BYTES,
            });
        }
        self.permits.acquire().await.unwrap().forget();
        if let Some(error) = self.error.lock().unwrap().take() {
            return Err(error);
        }
        let directory = root.join(pin.manifest_sha256);
        fs::create_dir_all(&directory)?;
        Ok(Published {
            directory,
            size: SNAPSHOT_BYTES,
            files: 2,
            reused: false,
        })
    }
}

struct Fixture {
    _root: tempfile::TempDir,
    store: Store,
    server: Arc<Server>,
    backend: Arc<Backend>,
}

struct Running {
    desired: watch::Sender<DesiredState>,
    stop: watch::Sender<bool>,
    events: mpsc::UnboundedReceiver<ManagedResult>,
    handle: tokio::task::JoinHandle<()>,
}

impl Running {
    async fn next(&mut self) -> ManagedResult {
        timeout(Duration::from_secs(4), self.events.recv())
            .await
            .unwrap()
            .unwrap()
    }

    async fn shutdown(self) {
        self.stop.send_replace(true);
        timeout(Duration::from_secs(2), self.handle)
            .await
            .unwrap()
            .unwrap();
    }
}

async fn until(check: impl Fn() -> bool) {
    timeout(Duration::from_secs(4), async {
        while !check() {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("condition did not converge");
}

impl Fixture {
    fn new(files: Vec<ModelFilePublic>) -> Self {
        let root = tempfile::tempdir().unwrap();
        let managed = root.path().join("managed");
        fs::create_dir(&managed).unwrap();
        fs::set_permissions(&managed, fs::Permissions::from_mode(0o700)).unwrap();
        let store = Store::new(root.path(), "https://server", "worker-uuid");
        Self {
            _root: root,
            store,
            server: Arc::new(Server {
                records: Mutex::new(files.into_iter().map(|f| (f.id, f)).collect()),
                ..Default::default()
            }),
            backend: Arc::new(Backend {
                resolves: AtomicUsize::new(0),
                fetches: Mutex::default(),
                active: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
                permits: Semaphore::new(0),
                error: Mutex::default(),
            }),
        }
    }

    fn start(&self, snapshot: DesiredState) -> Running {
        let (desired, rx) = watch::channel(snapshot);
        let (stop, shutdown) = watch::channel(false);
        let (tx, events) = mpsc::unbounded_channel();
        let manager = ModelFileManager::new(
            self.server.clone(),
            SecretToken::new("fake").unwrap(),
            42,
            LocalModelResolver::new(),
        );
        let store = self.store.clone();
        let backend = self.backend.clone();
        let handle = tokio::spawn(async move {
            manager
                .run_with_hub(&store, backend, rx, shutdown, move |r| {
                    tx.send(r).unwrap();
                })
                .await
        });
        Running {
            desired,
            stop,
            events,
            handle,
        }
    }

    async fn started(&self, n: usize) {
        until(|| self.backend.fetches.lock().unwrap().len() >= n).await;
    }

    fn release(&self, n: usize) {
        self.backend.permits.add_permits(n);
    }
}

#[tokio::test]
async fn replay_and_byte_progress_use_one_transfer_and_one_publication() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    f.server.change(1, |r| r.download_attempt = Some(1));
    let mut running = f.start(f.server.snapshot());
    f.started(1).await;
    for _ in 0..8 {
        running.desired.send_modify(|s| s.revision += 1);
    }
    until(|| !f.server.writes.lock().unwrap().is_empty()).await;
    running.desired.send_replace(f.server.snapshot());
    f.server
        .change(1, |record| record.cleanup_on_delete = Some(false));
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileReady {
            size: SNAPSHOT_BYTES,
            path_count: 1
        }
    ));
    running.shutdown().await;
    assert_eq!(f.backend.fetches.lock().unwrap().len(), 1);
    let writes = f.server.writes.lock().unwrap();
    assert_eq!(writes.len(), 2);
    assert_eq!(writes[0].1.download_progress, Some(37.0));
    assert!(writes[0].1.resolved_paths.is_empty());
    assert_eq!(writes[1].1.download_progress, Some(100.0));
    assert_eq!(writes[1].1.cleanup_on_delete, Some(false));
    let encoded = serde_json::to_vec(&writes[1].1).unwrap();
    let decoded: ModelFileUpdate = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(decoded.size, Some(12_345_678_900));
    assert!(PathBuf::from(&writes[1].1.resolved_paths[0]).is_dir());
}

#[tokio::test]
async fn shared_snapshot_survives_one_deletion_and_stops_at_last_consumer() {
    let f = Fixture::new(vec![file(1, "org/model"), file(2, "org/model")]);
    let mut running = f.start(f.server.snapshot());
    until(|| f.server.writes.lock().unwrap().len() == 2).await;
    assert_eq!(f.backend.fetches.lock().unwrap().len(), 1);
    for id in [1, 2] {
        f.server.records.lock().unwrap().remove(&id);
        running.desired.send_replace(f.server.snapshot());
        let event = running.next().await;
        assert_eq!(event.target, ManagedTarget::ModelFile(id));
        assert!(matches!(event.outcome, ManagedOutcome::Noop { .. }));
        assert_eq!(f.backend.active.load(SeqCst), 2 - id as usize);
    }
    running.shutdown().await;
    assert!(
        f.server
            .writes
            .lock()
            .unwrap()
            .iter()
            .all(|(_, u)| u.state.0 == "downloading")
    );
}

#[tokio::test]
async fn scopes_do_not_share_transfers_and_models_are_bounded() {
    let mut other = file(2, "org/model");
    other.owner_principal_id = Some(8);
    let mut cluster = file(3, "org/model");
    cluster
        .extensions
        .insert("cluster_id".into(), serde_json::json!(9));
    let f = Fixture::new(vec![file(1, "org/model"), other, cluster]);
    let mut running = f.start(f.server.snapshot());
    f.started(2).await;
    f.release(3);
    for _ in 0..3 {
        assert!(matches!(
            running.next().await.outcome,
            ManagedOutcome::ModelFileReady { .. }
        ));
    }
    running.shutdown().await;
    assert_eq!(f.backend.peak.load(SeqCst), 2);
    let roots = f
        .backend
        .fetches
        .lock()
        .unwrap()
        .iter()
        .map(|(p, _)| p.clone())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(roots.len(), 3);
}

#[tokio::test]
async fn restart_uses_original_pin_after_rechecking_the_assignment() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    let first = f.start(f.server.snapshot());
    f.started(1).await;
    first.shutdown().await;
    assert_eq!(f.backend.active.load(SeqCst), 0);
    let stale = f.server.snapshot();
    f.server.change(1, |r| r.worker_id = Some(77));
    let mut denied = f.start(stale);
    assert!(matches!(
        denied.next().await.outcome,
        ManagedOutcome::Noop { .. }
    ));
    denied.shutdown().await;
    assert_eq!(f.backend.fetches.lock().unwrap().len(), 1);
    f.server.change(1, |r| r.worker_id = Some(42));
    let mut resumed = f.start(f.server.snapshot());
    f.release(1);
    assert!(matches!(
        resumed.next().await.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    resumed.shutdown().await;
    assert_eq!(f.backend.resolves.load(SeqCst), 1);
    let fetches = f.backend.fetches.lock().unwrap();
    assert_eq!(fetches[0], fetches[1]);
}

#[tokio::test]
async fn terminal_writes_recheck_server_ownership_version_and_source_even_without_watch() {
    for change in [
        "worker",
        "owner",
        "cluster",
        "repo",
        "generation",
        "download_attempt",
        "state",
        "created",
        "source",
        "reset",
    ] {
        for fail in [false, true] {
            let f = Fixture::new(vec![file(1, "org/model")]);
            if change == "download_attempt" {
                f.server.change(1, |r| r.download_attempt = Some(0));
            }
            if change == "reset" {
                f.server.change(1, |r| {
                    r.extensions
                        .insert("generation".into(), serde_json::json!(1));
                });
            }
            let mut running = f.start(f.server.snapshot());
            f.started(1).await;
            if fail {
                *f.backend.error.lock().unwrap() = Some(Error::Digest);
            }
            f.server.change(1, |r| match change {
                "worker" => r.worker_id = Some(999),
                "owner" => r.owner_principal_id = Some(8),
                "cluster" => {
                    r.extensions
                        .insert("cluster_id".into(), serde_json::json!(5));
                }
                "repo" => r.model_scope_model_id = Some("other/model".into()),
                "generation" | "reset" => {
                    r.extensions
                        .insert("generation".into(), serde_json::json!(2));
                }
                "download_attempt" => r.download_attempt = Some(1),
                "state" => r.state.0 = "error".into(),
                "created" => r.created_at = "new".into(),
                "source" => r.source = ModelSource("local_path".into()),
                _ => unreachable!(),
            });
            f.release(1);
            assert!(
                matches!(running.next().await.outcome, ManagedOutcome::Noop { .. }),
                "{change}"
            );
            running.shutdown().await;
            assert!(f.server.writes.lock().unwrap().is_empty());
        }
    }
}

#[tokio::test]
async fn replacement_watch_cancels_old_job_and_starts_the_new_one() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    let mut running = f.start(f.server.snapshot());
    f.started(1).await;
    f.server
        .change(1, |r| r.model_scope_model_id = Some("new/model".into()));
    running.desired.send_replace(f.server.snapshot());
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::Noop { .. }
    ));
    f.started(2).await;
    assert_eq!(f.backend.active.load(SeqCst), 1);
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    running.shutdown().await;
    let writes = f.server.writes.lock().unwrap();
    assert_eq!(writes.len(), 1);
    assert_eq!(
        writes[0].1.model_scope_model_id.as_deref(),
        Some("new/model")
    );
}

#[tokio::test]
async fn disk_and_transfer_errors_never_expose_a_path_or_retry_until_reset() {
    for error in [
        Error::InsufficientSpace,
        Error::Digest,
        Error::Io(std::io::Error::other("sensitive path")),
    ] {
        let f = Fixture::new(vec![file(1, "org/model")]);
        f.server.change(1, |r| r.download_attempt = Some(0));
        *f.backend.error.lock().unwrap() = Some(error);
        let mut running = f.start(f.server.snapshot());
        f.release(1);
        let ManagedOutcome::ModelFileErrored { message } = running.next().await.outcome else {
            panic!("expected file error")
        };
        assert!(!message.contains("sensitive"));
        {
            let writes = f.server.writes.lock().unwrap();
            assert_eq!(writes[0].1.state.0, "error");
            assert_eq!(writes[0].1.state_message.as_ref(), Some(&message));
            assert!(writes[0].1.resolved_paths.is_empty());
            assert!(writes[0].1.download_progress.unwrap() < 100.0);
        }
        let reads = f.server.reads.load(SeqCst);
        running.desired.send_modify(|state| state.revision += 1);
        until(|| f.server.reads.load(SeqCst) > reads).await;
        assert!(matches!(
            running.next().await.outcome,
            ManagedOutcome::Noop { .. }
        ));
        assert_eq!(f.backend.fetches.lock().unwrap().len(), 1);
        f.server.change(1, |r| {
            r.state.0 = "downloading".into();
            r.download_attempt = Some(1);
            r.state_message = None;
            r.download_progress = Some(0.0);
        });
        running.desired.send_replace(f.server.snapshot());
        f.release(1);
        assert!(matches!(
            running.next().await.outcome,
            ManagedOutcome::ModelFileReady { .. }
        ));
        running.shutdown().await;
        assert_eq!(f.backend.resolves.load(SeqCst), 1);
    }
}

#[tokio::test]
async fn failed_put_is_not_reported_as_ready_and_full_sync_retries_the_pin() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    let mut running = f.start(f.server.snapshot());
    f.server.reject.store(1, SeqCst);
    f.release(1);
    let ManagedOutcome::Failed { message } = running.next().await.outcome else {
        panic!("expected PUT failure")
    };
    assert!(!message.contains("private server"));
    assert!(f.server.writes.lock().unwrap().is_empty());
    running.desired.send_replace(f.server.snapshot());
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    running.shutdown().await;
    assert_eq!(f.backend.resolves.load(SeqCst), 1);
}

#[tokio::test]
async fn corrupted_or_missing_pin_after_reported_progress_never_tracks_new_master() {
    for missing in [false, true] {
        let f = Fixture::new(vec![file(1, "org/model")]);
        let first = f.start(f.server.snapshot());
        until(|| !f.server.writes.lock().unwrap().is_empty()).await;
        first.shutdown().await;
        let root = f.backend.fetches.lock().unwrap()[0].0.clone();
        let record = fs::read_dir(root).unwrap().next().unwrap().unwrap().path();
        assert_eq!(
            fs::metadata(&record).unwrap().permissions().mode() & 0o777,
            0o600
        );
        if missing {
            fs::remove_file(record).unwrap()
        } else {
            fs::write(record, b"bad pin").unwrap()
        }
        let mut resumed = f.start(f.server.snapshot());
        assert!(matches!(
            resumed.next().await.outcome,
            ManagedOutcome::ModelFileErrored { .. }
        ));
        resumed.shutdown().await;
        assert_eq!(f.backend.resolves.load(SeqCst), 1);
        assert_eq!(f.backend.fetches.lock().unwrap().len(), 1);
        let writes = f.server.writes.lock().unwrap();
        assert_eq!(writes[1].1.download_progress, Some(37.0));
        assert!(writes[1].1.resolved_paths.is_empty());
    }
}

#[tokio::test]
async fn unsafe_task_root_cannot_escape_through_symlinks() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    let other = tempfile::tempdir().unwrap();
    symlink(other.path(), f._root.path().join("managed/model-scope")).unwrap();
    let mut running = f.start(f.server.snapshot());
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileErrored { .. }
    ));
    running.shutdown().await;
    assert_eq!(fs::read_dir(other.path()).unwrap().count(), 0);
    assert_eq!(f.backend.resolves.load(SeqCst), 0);
}

#[tokio::test]
async fn unsupported_source_or_ambiguous_identity_never_enters_the_download_pool() {
    let mut files = Vec::new();
    for id in 1..=9 {
        let mut record = file(id, "org/model");
        match id {
            1 => record.is_lora = true,
            2 => record.worker_id = Some(55),
            3 => record.owner_principal_id = None,
            4 => record.source.0 = "huggingface".into(),
            5 => record.model_scope_file_path = Some("one".into()),
            6 => record.local_path = Some("/another".into()),
            7 => record.local_dir = Some("/tmp".into()),
            8 => {
                record
                    .extensions
                    .insert("revision".into(), serde_json::json!("custom"));
            }
            _ => record.model_scope_model_id = Some("../bad".into()),
        }
        files.push(record);
    }
    files.push(file(10, "org/valid"));
    let f = Fixture::new(files);
    let mut running = f.start(f.server.snapshot());
    f.release(1);
    assert_eq!(running.next().await.target, ManagedTarget::ModelFile(10));
    running.shutdown().await;
    assert_eq!(f.backend.resolves.load(SeqCst), 1);
    assert_eq!(f.server.reads.load(SeqCst), 4);
}

#[tokio::test]
async fn blocked_remote_job_leaves_local_files_and_control_plane_live() {
    use crate::control::{ControlLoopConfig, WorkerControlPlane};
    use gpustack_client::{
        ServerClient,
        http::{HttpRequest, HttpResponse, StreamResponse, Transport, TransportError},
    };

    struct Heartbeats(Arc<AtomicUsize>);
    impl Transport for Heartbeats {
        async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
            match request.url.path() {
                "/v2/worker-heartbeat" | "/v2/worker-status" => {
                    if request.url.path() == "/v2/worker-heartbeat" {
                        self.0.fetch_add(1, SeqCst);
                    }
                    Ok(HttpResponse {
                        status: 204,
                        content_type: None,
                        body: vec![],
                    })
                }
                "/v2/models" | "/v2/model-instances" | "/v2/model-files" => {
                    let page = serde_json::json!({
                        "items": [],
                        "pagination": {"page":-1,"perPage":100,"total":0,"totalPage":0}
                    });
                    Ok(HttpResponse {
                        status: 200,
                        content_type: Some("application/json".into()),
                        body: serde_json::to_vec(&page).unwrap(),
                    })
                }
                _ => panic!("unexpected endpoint"),
            }
        }
        async fn open_stream(&self, _: HttpRequest) -> Result<StreamResponse, TransportError> {
            Ok(StreamResponse {
                status: 200,
                content_type: Some("text/event-stream".into()),
                chunks: Box::pin(futures_util::stream::pending()),
                error_body: None,
            })
        }
    }

    let f = Fixture::new(vec![file(1, "org/model")]);
    let mut running = f.start(f.server.snapshot());
    f.started(1).await;
    let beats = Arc::new(AtomicUsize::new(0));
    let client = ServerClient::new(
        "https://example.invalid".parse().unwrap(),
        Heartbeats(beats.clone()),
    )
    .unwrap();
    let (plane, _handle) = WorkerControlPlane::new(
        client,
        SecretToken::new("fake").unwrap(),
        42,
        ControlLoopConfig {
            heartbeat_interval: Duration::from_millis(10),
            ..Default::default()
        },
    )
    .unwrap();
    let (_status, rx) = watch::channel(
        serde_json::from_slice(include_bytes!(
            "../../../../../fixtures/server-v2.2.3/worker-status.request.json"
        ))
        .unwrap(),
    );
    let control = tokio::spawn(plane.run(rx, running.stop.subscribe()));
    let dir = tempfile::tempdir().unwrap();
    let mut local = file(2, "org/model");
    local.source.0 = "local_path".into();
    local.model_scope_model_id = None;
    local.local_path = Some(dir.path().to_string_lossy().into_owned());
    f.server.records.lock().unwrap().insert(2, local);
    let mut snapshot = f.server.snapshot();
    snapshot.revision = 1;
    running.desired.send_replace(snapshot);
    let event = running.next().await;
    assert_eq!(event.target, ManagedTarget::ModelFile(2));
    assert!(matches!(
        event.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    until(|| beats.load(SeqCst) >= 3).await;
    assert_eq!(f.backend.active.load(SeqCst), 1);
    running.shutdown().await;
    timeout(Duration::from_secs(2), control)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(f.backend.active.load(SeqCst), 0);
}

async fn publish(store: &Store, original: &ModelFilePublic) -> PathBuf {
    let job = remote::Job::from_file(original.worker_id.unwrap(), original).unwrap();
    let task = store.load(&job).await.unwrap();
    let (pin, manifest) = tiny_snapshot(&job.repo);
    task.persist(&pin).await.unwrap();
    install(&task.root, &pin, manifest)
}

fn tiny_snapshot(repo: &str) -> (Pin, Vec<u8>) {
    let commit = "b".repeat(40);
    let manifest = serde_json::to_vec(&serde_json::json!({
        "repository":repo,"commit":commit,
        "files":[{"path":"model.bin","size":3,"sha256":format!("{:x}",Sha256::digest(b"abc"))}]
    }))
    .unwrap();
    let pin = Pin {
        repository: repo.to_owned(),
        commit: commit.clone(),
        manifest_sha256: format!("{:x}", Sha256::digest(&manifest)),
    };
    (pin, manifest)
}

fn install(root: &std::path::Path, pin: &Pin, manifest: Vec<u8>) -> PathBuf {
    let key = Sha256::digest(format!("model_scope\0{}\0{}", pin.repository, pin.commit));
    let snapshot = root.join(format!("ms-{key:x}"));
    let model = snapshot.join("model");
    fs::create_dir_all(&model).unwrap();
    for dir in [&snapshot, &model] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let metadata = snapshot.join("manifest.json");
    let artifact = model.join("model.bin");
    fs::write(&metadata, manifest).unwrap();
    fs::write(&artifact, b"abc").unwrap();
    for path in [&metadata, &artifact] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
    model
}

// Only the external transfer is a double. The manager persists the pin,
// consumes the shared assignment and publishes ready via the fake Server.
struct TinyHub {
    transfers: Arc<AtomicUsize>,
    resume: Arc<Semaphore>,
}
impl Hub for TinyHub {
    async fn resolve(&self, _: PathBuf, repo: String) -> Result<Pin, Error> {
        Ok(tiny_snapshot(&repo).0)
    }
    async fn fetch(
        &self,
        root: PathBuf,
        pin: Pin,
        meter: Meter,
        _: Budget,
    ) -> Result<Published, Error> {
        self.transfers.fetch_add(1, SeqCst);
        meter.report(Progress {
            path: "model.bin",
            offset: 1,
            total_bytes: 3,
        });
        self.resume.acquire().await.unwrap().forget();
        let (_, manifest) = tiny_snapshot(&pin.repository);
        let directory = install(&root, &pin, manifest);
        Ok(Published {
            directory,
            size: 3,
            files: 1,
            reused: false,
        })
    }
}

pub(in crate::managed) async fn published_file(
    data: &std::path::Path,
    repo: &str,
    join: bool,
) -> ModelFilePublic {
    let store = Store::new(data, "https://server", "worker-uuid");
    let mut original = file(51, repo);
    original.worker_id = Some(101);
    let server = Arc::new(Server {
        records: Mutex::new(BTreeMap::from([(51, original)])),
        ..Default::default()
    });
    let manager = ModelFileManager::new(
        server.clone(),
        SecretToken::new("fake").unwrap(),
        101,
        LocalModelResolver::new(),
    );
    let transfers = Arc::new(AtomicUsize::new(0));
    let resume = Arc::new(Semaphore::new(usize::from(!join)));
    let hub = TinyHub {
        transfers: transfers.clone(),
        resume: resume.clone(),
    };
    let (desired, rx) = watch::channel(server.snapshot());
    let (stop, shutdown) = watch::channel(false);
    let (tx, mut events) = mpsc::unbounded_channel();
    let drive = manager.run_with_hub(&store, hub, rx, shutdown, move |r| {
        tx.send(r).unwrap();
    });
    let observe = async {
        if join {
            until(|| server.snapshot().model_files[&51].download_progress == Some(33.0)).await;
            let mut joined = server.snapshot();
            joined.revision += 1;
            desired.send_replace(joined);
            resume.add_permits(1);
        }
        let event = events.recv().await.unwrap();
        assert_eq!(
            event.outcome,
            ManagedOutcome::ModelFileReady {
                path_count: 1,
                size: 3
            }
        );
        stop.send_replace(true);
    };
    timeout(Duration::from_secs(5), async {
        tokio::join!(drive, observe);
    })
    .await
    .unwrap();
    assert_eq!(transfers.load(SeqCst), 1);
    let file = server.snapshot().model_files[&51].clone();
    assert_eq!(file.state.0, "ready");
    assert_eq!(file.download_progress, Some(100.0));
    file
}

#[tokio::test]
async fn production_cache_recovery_verifies_bytes_before_reporting_a_single_directory() {
    let mut original = file(1, "org/model");
    original.download_progress = Some(37.0);
    let f = Fixture::new(vec![original.clone()]);
    let model = publish(&f.store, &original).await;
    let artifact = model.join("model.bin");
    for valid in [true, false] {
        if !valid {
            fs::write(&artifact, b"bad").unwrap();
        }
        f.server.records.lock().unwrap().insert(1, original.clone());
        let mut manager = ModelFileManager::new(
            f.server.clone(),
            SecretToken::new("fake").unwrap(),
            42,
            LocalModelResolver::new(),
        );
        manager.enable_downloads(f._root.path(), "https://server", "worker-uuid");
        let (_keep, rx) = watch::channel(f.server.snapshot());
        let (stop, shutdown) = watch::channel(false);
        let (tx, mut events) = mpsc::unbounded_channel();
        let work = manager.run(rx, shutdown, move |r| {
            tx.send(r).unwrap();
        });
        let check = async {
            let event = events.recv().await.unwrap();
            if valid {
                assert_eq!(
                    event.outcome,
                    ManagedOutcome::ModelFileReady {
                        path_count: 1,
                        size: 3
                    }
                );
                let saved = f.server.snapshot();
                assert_eq!(
                    saved.model_files[&1].resolved_paths,
                    [model.to_str().unwrap()]
                );
                assert_eq!(saved.model_files[&1].download_progress, Some(100.0));
            } else {
                assert!(matches!(
                    event.outcome,
                    ManagedOutcome::ModelFileErrored { .. }
                ));
                assert!(
                    f.server.snapshot().model_files[&1]
                        .resolved_paths
                        .is_empty()
                );
                assert_eq!(fs::read(&artifact).unwrap(), b"bad");
            }
            stop.send_replace(true);
        };
        timeout(Duration::from_secs(4), async {
            tokio::join!(work, check);
        })
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn a_lost_task_pin_during_transfer_prevents_ready() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    let mut running = f.start(f.server.snapshot());
    f.started(1).await;
    let root = f.backend.fetches.lock().unwrap()[0].0.clone();
    let record = fs::read_dir(root).unwrap().next().unwrap().unwrap().path();
    fs::remove_file(record).unwrap();
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileErrored { .. }
    ));
    running.shutdown().await;
    let writes = f.server.writes.lock().unwrap();
    let last = &writes.last().unwrap().1;
    assert_eq!(last.state.0, "error");
    assert!(last.resolved_paths.is_empty());
}
