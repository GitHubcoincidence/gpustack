//! Offline endpoint and transport behavior tests for `ServerClient`.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use futures_util::stream;
use gpustack_client::{
    ClientError, SecretToken, ServerClient,
    http::{HttpRequest, HttpResponse, StreamResponse, Transport, TransportError},
    types::{
        ModelFileState, ModelFileUpdate, ModelInstanceUpdate, ModelSource, WorkerCreate,
        WorkerStatusReport,
    },
    watch::WatchEvent,
};
use serde_json::{Value, json};
use url::Url;

const VERSION: &str = include_str!("../../../fixtures/server-v2.2.3/live-version.response.json");
const WORKER_REGISTER_REQUEST: &str =
    include_str!("../../../fixtures/server-v2.2.3/worker-register.request.json");
const WORKER_REGISTER_RESPONSE: &str =
    include_str!("../../../fixtures/server-v2.2.3/worker-register.response.json");
const WORKERS_ME: &str = include_str!("../../../fixtures/server-v2.2.3/workers-me.response.json");
const WORKER_STATUS: &str =
    include_str!("../../../fixtures/server-v2.2.3/worker-status.request.json");
const MODELS_FULL_SYNC: &str =
    include_str!("../../../fixtures/server-v2.2.3/models-full-sync.response.json");
const MODEL_INSTANCES_FULL_SYNC: &str =
    include_str!("../../../fixtures/server-v2.2.3/model-instances-full-sync.response.json");
const MODEL_INSTANCE_UPDATE: &str =
    include_str!("../../../fixtures/server-v2.2.3/model-instance-update.request.json");
const MODEL_FILES_FULL_SYNC: &str =
    include_str!("../../../fixtures/server-v2.2.3/model-files-full-sync.response.json");
const MODEL_FILE_UPDATE: &str =
    include_str!("../../../fixtures/server-v2.2.3/model-file-update.request.json");
const MODEL_INSTANCE_WATCH: &str =
    include_str!("../../../fixtures/server-v2.2.3/model-instance-watch.ndjson");
const MODEL_FILE_WATCH: &str =
    include_str!("../../../fixtures/server-v2.2.3/model-file-watch.ndjson");
const EMBEDDING_REQUEST: &str =
    include_str!("../../../fixtures/m8emb/embeddings-multiple.request.json");
const EMBEDDING_FLOAT_RESPONSE: &str =
    include_str!("../../../fixtures/m8emb/embeddings-float.response.json");

#[derive(Clone, Default)]
struct MockTransport {
    state: Arc<Mutex<MockState>>,
}

#[derive(Default)]
struct MockState {
    requests: Vec<HttpRequest>,
    responses: VecDeque<Result<HttpResponse, TransportError>>,
    streams: VecDeque<Result<StreamResponse, TransportError>>,
}

impl MockTransport {
    fn push_response(&self, status: u16, body: impl Into<Vec<u8>>) {
        self.state
            .lock()
            .expect("mock lock")
            .responses
            .push_back(Ok(HttpResponse {
                status,
                content_type: Some("application/json".to_owned()),
                body: body.into(),
            }));
    }

    fn push_stream(&self, chunks: Vec<Vec<u8>>) {
        let chunks = chunks.into_iter().map(Ok);
        self.state
            .lock()
            .expect("mock lock")
            .streams
            .push_back(Ok(StreamResponse {
                status: 200,
                content_type: Some("text/event-stream; charset=utf-8".to_owned()),
                chunks: Box::pin(stream::iter(chunks)),
                error_body: None,
            }));
    }

    fn requests(&self) -> Vec<HttpRequest> {
        self.state.lock().expect("mock lock").requests.clone()
    }
}

impl Transport for MockTransport {
    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        {
            let mut state = self.state.lock().expect("mock lock");
            state.requests.push(request);
            state
                .responses
                .pop_front()
                .unwrap_or_else(|| Err(TransportError::Request("missing mock response".to_owned())))
        }
    }

    async fn open_stream(&self, request: HttpRequest) -> Result<StreamResponse, TransportError> {
        {
            let mut state = self.state.lock().expect("mock lock");
            state.requests.push(request);
            state
                .streams
                .pop_front()
                .unwrap_or_else(|| Err(TransportError::Request("missing mock stream".to_owned())))
        }
    }
}

fn json_item_from_page(raw: &str) -> Vec<u8> {
    let page: Value = serde_json::from_str(raw).expect("page JSON");
    serde_json::to_vec(&page["items"][0]).expect("item JSON")
}

fn model_file_update_response() -> Vec<u8> {
    let page: Value = serde_json::from_str(MODEL_FILES_FULL_SYNC).expect("ModelFile page JSON");
    let mut item = page["items"][0].clone();
    let update: Value = serde_json::from_str(MODEL_FILE_UPDATE).expect("ModelFile update JSON");
    for (field, value) in update.as_object().expect("ModelFile update object") {
        item[field.as_str()] = value.clone();
    }
    serde_json::to_vec(&item).expect("ModelFile response JSON")
}

#[tokio::test]
async fn client_uses_the_frozen_control_plane_contract() {
    let transport = MockTransport::default();
    transport.push_response(200, VERSION);
    transport.push_response(200, WORKER_REGISTER_RESPONSE);
    transport.push_response(200, WORKERS_ME);
    transport.push_response(204, Vec::new());
    transport.push_response(204, Vec::new());
    transport.push_response(200, WORKERS_ME);
    transport.push_response(200, MODELS_FULL_SYNC);
    transport.push_response(200, MODEL_INSTANCES_FULL_SYNC);
    transport.push_response(200, json_item_from_page(MODEL_INSTANCES_FULL_SYNC));
    transport.push_response(200, MODEL_FILES_FULL_SYNC);
    transport.push_response(200, json_item_from_page(MODEL_FILES_FULL_SYNC));
    transport.push_response(200, json_item_from_page(MODEL_INSTANCES_FULL_SYNC));
    transport.push_response(200, model_file_update_response());
    transport.push_stream(vec![
        MODEL_INSTANCE_WATCH.as_bytes()[..47].to_vec(),
        MODEL_INSTANCE_WATCH.as_bytes()[47..].to_vec(),
    ]);
    transport.push_stream(vec![MODEL_FILE_WATCH.as_bytes().to_vec()]);

    let client = ServerClient::new(
        Url::parse("http://127.0.0.1/base/").expect("base URL"),
        transport.clone(),
    )
    .expect("client");
    let registration_token = SecretToken::new("registration-secret").expect("token");
    let worker_token = SecretToken::new("worker-secret").expect("token");
    let worker: WorkerCreate = serde_json::from_str(WORKER_REGISTER_REQUEST).expect("WorkerCreate");
    let status: WorkerStatusReport =
        serde_json::from_str(WORKER_STATUS).expect("WorkerStatusReport");
    let update: ModelInstanceUpdate =
        serde_json::from_str(MODEL_INSTANCE_UPDATE).expect("ModelInstanceUpdate");
    let model_file_update: ModelFileUpdate =
        serde_json::from_str(MODEL_FILE_UPDATE).expect("ModelFileUpdate");

    client
        .version()
        .await
        .expect("version")
        .verify_compatible_version()
        .expect("baseline");
    let registration = client
        .register(&registration_token, &worker)
        .await
        .expect("register");
    assert_ne!(registration.worker_uuid, worker.worker_uuid);
    assert_eq!(
        registration.worker_uuid,
        "00000000-0000-4000-8000-000000000002"
    );
    assert_eq!(client.me(&worker_token).await.expect("me").id, 101);
    client.heartbeat(&worker_token).await.expect("heartbeat");
    client
        .report_status(&worker_token, &status)
        .await
        .expect("status");
    assert_eq!(
        client
            .list_workers(&worker_token)
            .await
            .expect("workers")
            .items[0]
            .id,
        101
    );
    assert_eq!(
        client
            .list_models(&worker_token)
            .await
            .expect("models")
            .pagination
            .page,
        -1
    );
    assert_eq!(
        client
            .list_model_instances(&worker_token)
            .await
            .expect("model instances")
            .items[0]
            .id,
        301
    );
    assert_eq!(
        client
            .get_model_instance(&worker_token, 301)
            .await
            .expect("model instance")
            .worker_id,
        Some(101)
    );
    assert_eq!(
        client
            .list_model_files(&worker_token, 101)
            .await
            .expect("model files")
            .items[0]
            .id,
        401
    );
    assert_eq!(
        client
            .get_model_file(&worker_token, 401)
            .await
            .expect("model file")
            .worker_id,
        Some(101)
    );
    client
        .update_assigned_model_instance(&worker_token, 101, 301, &update)
        .await
        .expect("update assigned ModelInstance");
    assert_eq!(
        client
            .update_assigned_model_file(&worker_token, 101, 401, &model_file_update)
            .await
            .expect("update assigned ModelFile")
            .state
            .0,
        "ready"
    );

    let mut watch = client
        .watch_model_instances(&worker_token)
        .await
        .expect("watch");
    assert!(matches!(
        watch.next_event().await.expect("created event"),
        Some(WatchEvent::Created(instance)) if instance.id == 301
    ));
    assert_eq!(
        watch.next_event().await.expect("deleted event"),
        Some(WatchEvent::Deleted { id: 301 })
    );
    assert_eq!(watch.next_event().await.expect("end of stream"), None);

    let mut model_file_watch = client
        .watch_model_files(&worker_token, 101)
        .await
        .expect("ModelFile watch");
    assert!(matches!(
        model_file_watch.next_event().await.expect("created event"),
        Some(WatchEvent::Created(model_file)) if model_file.id == 401
    ));
    assert!(matches!(
        model_file_watch.next_event().await.expect("updated event"),
        Some(WatchEvent::Updated(model_file)) if model_file.state.0 == "ready"
    ));
    assert_eq!(
        model_file_watch.next_event().await.expect("deleted event"),
        Some(WatchEvent::Deleted { id: 401 })
    );
    assert_eq!(
        model_file_watch.next_event().await.expect("end of stream"),
        None
    );

    let requests = transport.requests();
    let paths_and_queries: Vec<String> = requests
        .iter()
        .map(|request| {
            let query = request
                .url
                .query()
                .map(|query| format!("?{query}"))
                .unwrap_or_default();
            format!("{}{query}", request.url.path())
        })
        .collect();
    assert_eq!(
        paths_and_queries,
        [
            "/base/version",
            "/base/v2/workers",
            "/base/v2/workers?me=true",
            "/base/v2/worker-heartbeat",
            "/base/v2/worker-status",
            "/base/v2/workers?page=-1",
            "/base/v2/models?page=-1",
            "/base/v2/model-instances?page=-1",
            "/base/v2/model-instances/301",
            "/base/v2/model-files?page=-1&worker_id=101",
            "/base/v2/model-files/401",
            "/base/v2/model-instances/301",
            "/base/v2/model-files/401",
            "/base/v2/model-instances?watch=true",
            "/base/v2/model-files?watch=true&worker_id=101",
        ]
    );
    assert!(requests[0].authorization.is_none());
    assert!(
        requests[1..]
            .iter()
            .all(|request| request.authorization.is_some())
    );
    assert!(
        requests[..13]
            .iter()
            .all(|request| request.timeout.is_some())
    );
    assert!(
        requests[13..]
            .iter()
            .all(|request| request.timeout.is_none())
    );
    assert_eq!(
        serde_json::from_slice::<Value>(requests[3].body.as_deref().expect("heartbeat body"))
            .expect("heartbeat JSON"),
        json!({})
    );
    let request_debug = format!("{requests:?}");
    assert!(!request_debug.contains("registration-secret"));
    assert!(!request_debug.contains("worker-secret"));
}

#[tokio::test]
async fn model_file_full_sync_requires_every_distinct_record_even_beyond_one_page() {
    let transport = MockTransport::default();
    let client = ServerClient::new(
        Url::parse("http://example.invalid/").unwrap(),
        transport.clone(),
    )
    .unwrap();
    let token = SecretToken::new("worker-secret").unwrap();
    let mut page: Value = serde_json::from_str(MODEL_FILES_FULL_SYNC).unwrap();
    let mut file = page["items"][0].clone();
    for id in 402..=501 {
        file["id"] = json!(id);
        page["items"].as_array_mut().unwrap().push(file.clone());
    }
    page["pagination"]["total"] = json!(101);
    page["pagination"]["totalPage"] = json!(2);
    transport.push_response(200, page.to_string());
    let complete = client.list_model_files(&token, 101).await.unwrap();
    assert_eq!(complete.items.len(), 101);
    assert_eq!(complete.items[100].id, 501);

    // A repeated ID also hides a missing file when the snapshot is indexed by ID.
    page["items"][100]["id"] = json!(401);
    transport.push_response(200, page.to_string());
    assert!(matches!(
        client.list_model_files(&token, 101).await,
        Err(ClientError::Contract(_))
    ));

    page["items"].as_array_mut().unwrap().pop();
    for total in [101, 99] {
        page["pagination"]["total"] = json!(total);
        transport.push_response(200, page.to_string());
        assert!(matches!(
            client.list_model_files(&token, 101).await,
            Err(ClientError::Contract(_))
        ));
    }
}

#[tokio::test]
async fn errors_are_bounded_and_redact_the_active_token() {
    let transport = MockTransport::default();
    let token = SecretToken::new("do-not-print-this").expect("token");
    transport.push_response(
        401,
        serde_json::to_vec(&json!({
            "code": 401,
            "reason": "Unauthorized",
            "message": "rejected do-not-print-this"
        }))
        .expect("error JSON"),
    );
    let client = ServerClient::new(Url::parse("http://127.0.0.1").expect("base URL"), transport)
        .expect("client");

    let error = client.heartbeat(&token).await.expect_err("401 response");
    assert!(matches!(error, ClientError::Api { status: 401, .. }));
    let rendered = error.to_string();
    assert!(!rendered.contains("do-not-print-this"));
    assert!(rendered.contains("<redacted-token>"));
}

#[tokio::test]
async fn embeddings_use_the_buffered_server_path_and_redact_operator_errors() {
    let transport = MockTransport::default();
    transport.push_response(200, EMBEDDING_FLOAT_RESPONSE);
    transport.push_response(
        401,
        serde_json::to_vec(&json!({
            "code": 401,
            "reason": "Unauthorized",
            "message": "rejected embedding-operator-secret"
        }))
        .expect("error JSON"),
    );
    let client = ServerClient::new(
        Url::parse("http://127.0.0.1/base/").expect("base URL"),
        transport.clone(),
    )
    .expect("client");
    let token = SecretToken::new("embedding-operator-secret").expect("token");
    let request: Value = serde_json::from_str(EMBEDDING_REQUEST).expect("embedding request");

    let response = client
        .embeddings(&token, &request)
        .await
        .expect("embedding response");
    assert_eq!(
        response,
        serde_json::from_str::<Value>(EMBEDDING_FLOAT_RESPONSE).expect("embedding response JSON")
    );

    let error = client
        .embeddings(&token, &request)
        .await
        .expect_err("embedding error");
    assert!(matches!(error, ClientError::Api { status: 401, .. }));
    assert!(!error.to_string().contains("embedding-operator-secret"));
    assert!(error.to_string().contains("<redacted-token>"));

    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, gpustack_client::http::Method::Post);
    assert_eq!(
        requests[0].url.as_str(),
        "http://127.0.0.1/base/v1/embeddings"
    );
    assert_eq!(requests[0].accept, "application/json");
    assert!(requests[0].timeout.is_some());
    assert_eq!(
        serde_json::from_slice::<Value>(requests[0].body.as_deref().expect("request body"))
            .expect("request JSON"),
        request
    );
    assert!(!format!("{requests:?}").contains("embedding-operator-secret"));
}

#[tokio::test]
async fn update_refuses_an_instance_assigned_to_another_worker() {
    let transport = MockTransport::default();
    let client = ServerClient::new(
        Url::parse("http://127.0.0.1").expect("base URL"),
        transport.clone(),
    )
    .expect("client");
    let token = SecretToken::new("worker-secret").expect("token");
    let update: ModelInstanceUpdate =
        serde_json::from_str(MODEL_INSTANCE_UPDATE).expect("ModelInstanceUpdate");

    let error = client
        .update_assigned_model_instance(&token, 999, 301, &update)
        .await
        .expect_err("assignment mismatch");
    assert!(matches!(error, ClientError::Contract(_)));
    assert!(transport.requests().is_empty());
}

#[tokio::test]
async fn model_file_update_rejects_unsupported_or_unowned_requests_before_transport() {
    let transport = MockTransport::default();
    let client = ServerClient::new(
        Url::parse("http://127.0.0.1").expect("base URL"),
        transport.clone(),
    )
    .expect("client");
    let token = SecretToken::new("worker-secret").expect("token");
    let update: ModelFileUpdate = serde_json::from_str(MODEL_FILE_UPDATE).expect("ModelFileUpdate");

    let error = client
        .update_assigned_model_file(&token, 999, 401, &update)
        .await
        .expect_err("assignment mismatch");
    assert!(matches!(error, ClientError::Contract(_)));

    let mut unsupported_source = update.clone();
    unsupported_source.source = ModelSource("huggingface".to_owned());
    let error = client
        .update_assigned_model_file(&token, 101, 401, &unsupported_source)
        .await
        .expect_err("unsupported source");
    assert!(matches!(error, ClientError::Contract(_)));

    let mut missing_local_path = update.clone();
    missing_local_path.local_path = Some(String::new());
    let error = client
        .update_assigned_model_file(&token, 101, 401, &missing_local_path)
        .await
        .expect_err("missing local path");
    assert!(matches!(error, ClientError::Contract(_)));

    let mut unsupported_state = update;
    unsupported_state.state = ModelFileState("future_state".to_owned());
    let error = client
        .update_assigned_model_file(&token, 101, 401, &unsupported_state)
        .await
        .expect_err("unsupported state");
    assert!(matches!(error, ClientError::Contract(_)));
    assert!(transport.requests().is_empty());
}

fn remote_update() -> ModelFileUpdate {
    let mut update: ModelFileUpdate = serde_json::from_str(MODEL_FILE_UPDATE).unwrap();
    update.source = ModelSource("model_scope".into());
    update.model_scope_model_id = Some("org/repo".into());
    update.local_path = None;
    update.resolved_paths = vec!["/private/cache/model".into()];
    update
}

#[test]
fn download_attempt_round_trips_for_remote_jobs_only() {
    let mut body: Value = serde_json::from_slice(&model_file_update_response()).unwrap();
    let put = |body: &Value| {
        let file: gpustack_client::types::ModelFilePublic =
            serde_json::from_value(body.clone()).unwrap();
        serde_json::to_value(ModelFileUpdate::from(&file)).unwrap()
    };
    body["download_attempt"] = json!(0);
    assert!(put(&body).get("download_attempt").is_none());
    body["source"] = json!("model_scope");
    body["local_path"] = Value::Null;
    body["model_scope_model_id"] = json!("org/repo");
    for attempt in [0, 1, 5_000_000_001_i64] {
        body["download_attempt"] = json!(attempt);
        assert_eq!(put(&body)["download_attempt"], attempt);
    }
    body.as_object_mut().unwrap().remove("download_attempt");
    assert!(put(&body).get("download_attempt").is_none());
}

#[tokio::test]
async fn modelscope_updates_preserve_the_remote_source_in_full_puts() {
    let transport = MockTransport::default();
    let client =
        ServerClient::new(Url::parse("http://127.0.0.1").unwrap(), transport.clone()).unwrap();
    let token = SecretToken::new("fake").unwrap();
    for (state, percent) in [("downloading", 37.0), ("error", 37.0), ("ready", 100.0)] {
        let mut update = remote_update();
        update.state = ModelFileState(state.into());
        update.download_progress = Some(percent);
        if state != "ready" {
            update.resolved_paths.clear();
        }
        if state == "error" {
            update.state_message = Some("checksum mismatch".into());
        }
        let mut body: Value = serde_json::from_slice(&model_file_update_response()).unwrap();
        let fields = serde_json::to_value(&update).unwrap();
        body.as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        transport.push_response(200, serde_json::to_vec(&body).unwrap());
        let saved = client
            .update_assigned_model_file(&token, 101, 401, &update)
            .await
            .unwrap();
        assert_eq!(ModelFileUpdate::from(&saved), update);
        let requests = transport.requests();
        let request = requests.last().unwrap();
        assert_eq!(request.url.path(), "/v2/model-files/401");
        let actual: Value = serde_json::from_slice(request.body.as_ref().unwrap()).unwrap();
        assert_eq!(actual, fields);
        assert!(actual["local_path"].is_null());
        assert!(actual["model_scope_file_path"].is_null());
    }
}

#[test]
fn modelscope_rejects_conflicting_sources_and_premature_ready() {
    for change in [
        json!({"model_scope_model_id":null}),
        json!({"model_scope_model_id":"org/../repo"}),
        json!({"download_attempt":-1}),
        json!({"local_path":"/some/path"}),
        json!({"local_dir":"/tmp"}),
        json!({"model_scope_file_path":"a"}),
        json!({"is_lora":true}),
        json!({"huggingface_repo_id":"other/repo"}),
        json!({"worker_id":999}),
        json!({"state":"downloading"}),
        json!({"download_progress":99}),
        json!({"size":-1}),
        json!({"size":null}),
        json!({"resolved_paths":[]}),
        json!({"resolved_paths":["relative"]}),
        json!({"resolved_paths":["/"]}),
        json!({"resolved_paths":["/models/../other"]}),
        json!({"resolved_paths":["/models/a\nb"]}),
        json!({"resolved_paths":["/a","/b"]}),
        json!({"state":"error","download_progress":50,"resolved_paths":[]}),
    ] {
        let mut value = serde_json::to_value(remote_update()).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        let update: ModelFileUpdate = serde_json::from_value(value).unwrap();
        assert!(update.validate_for_worker(101).is_err(), "{change}");
    }
}

#[tokio::test]
async fn invalid_download_and_reset_arguments_cannot_reach_the_transport() {
    use gpustack_client::types::ModelFileCreate;
    for (worker, repo) in [
        (0, "org/model"),
        (-1, "org/model"),
        (101, "../../model"),
        (101, "org/repo/file"),
        (101, "a/.."),
    ] {
        assert!(ModelFileCreate::model_scope(worker, repo.to_owned()).is_err());
    }
    let transport = MockTransport::default();
    let client = ServerClient::new(
        Url::parse("http://example.invalid").unwrap(),
        transport.clone(),
    )
    .unwrap();
    let token = SecretToken::new("mock").unwrap();
    assert!(matches!(
        client.reset_model_file(&token, 0).await,
        Err(ClientError::Contract(_))
    ));
    assert!(transport.requests().is_empty());
}

#[tokio::test]
async fn modelscope_instance_full_put_retains_identity_and_requires_ready_before_running() {
    let transport = MockTransport::default();
    let client = ServerClient::new(
        Url::parse("http://example.invalid").unwrap(),
        transport.clone(),
    )
    .unwrap();
    let token = SecretToken::new("worker-secret").unwrap();
    let mut wire: Value = serde_json::from_str(MODEL_INSTANCE_UPDATE).unwrap();
    wire["source"] = json!("model_scope");
    wire["local_path"] = Value::Null;
    wire["model_scope_model_id"] = json!("org/repo");
    wire["state"] = json!("initializing");
    wire["port"] = json!(40000);
    wire["ports"] = json!([40000]);
    for state in ["initializing", "running"] {
        wire["state"] = json!(state);
        if state == "running" {
            for (progress, path) in [(99, "/srv/m"), (100, "/srv/../m"), (100, "relative")] {
                wire["download_progress"] = json!(progress);
                wire["resolved_path"] = json!(path);
                let invalid = serde_json::from_value(wire.clone()).unwrap();
                assert!(
                    client
                        .update_assigned_model_instance(&token, 101, 301, &invalid)
                        .await
                        .is_err()
                );
            }
            wire["download_progress"] = json!(100.0);
            wire["resolved_path"] = json!("/srv/m");
        }
        let update = serde_json::from_value(wire.clone()).unwrap();
        let mut response: Value =
            serde_json::from_slice(&json_item_from_page(MODEL_INSTANCES_FULL_SYNC)).unwrap();
        response
            .as_object_mut()
            .unwrap()
            .extend(wire.as_object().unwrap().clone());
        transport.push_response(200, serde_json::to_vec(&response).unwrap());
        client
            .update_assigned_model_instance(&token, 101, 301, &update)
            .await
            .unwrap();
        let requests = transport.requests();
        let actual: Value =
            serde_json::from_slice(requests.last().unwrap().body.as_ref().unwrap()).unwrap();
        assert_eq!(actual, wire);
    }
    assert_eq!(transport.requests().len(), 2);
    let update = serde_json::from_value(wire.clone()).unwrap();
    wire["owner_principal_id"] = json!(99);
    wire["id"] = json!(301);
    wire["created_at"] = json!("time");
    wire["updated_at"] = json!("time");
    transport.push_response(200, serde_json::to_vec(&wire).unwrap());
    assert!(matches!(
        client
            .update_assigned_model_instance(&token, 101, 301, &update)
            .await,
        Err(ClientError::Contract(_))
    ));
}
