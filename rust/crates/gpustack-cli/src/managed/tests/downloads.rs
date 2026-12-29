//! CLI contract tests drive the actual argument parser and typed HTTP client.

use super::*;

const REPO: &str = "BAAI/bge-small-zh-v1.5";
const DOWNLOAD: &str =
    "download --source model_scope --model-id BAAI/bge-small-zh-v1.5 --worker node";

fn record(state: &str, progress: u64) -> Value {
    let mut file = json!({
        "id": 51, "worker_id": 101, "owner_principal_id": 9, "cluster_id": 7,
        "source": "model_scope", "model_scope_model_id": REPO,
        "state": state, "download_progress": progress, "resolved_paths": [],
        "created_at": "2026-12-22T12:00:00Z", "updated_at": "2026-12-22T12:01:00Z",
        "is_lora": false, "cleanup_on_delete": false, "generation": 1
    });
    match state {
        "ready" => {
            file["resolved_paths"] = json!(["/srv/cache/pinned/model"]);
            file["size"] = json!(5_000_000_001_u64);
        }
        "error" => file["state_message"] = json!("ModelScope SHA-256 mismatch"),
        _ => (),
    }
    file
}

fn page(items: Vec<Value>) -> Value {
    let total = items.len();
    json!({"items":items,"pagination":{"page":-1,"total":total,"perPage":100,"totalPage":1}})
}

fn worker() -> Value {
    json!({"id":101,"name":"node","cluster_id":7,"owner_principal_id":9,"labels":{}})
}

fn respond(mock: &MockTransport, value: Value) {
    mock.push_json(200, serde_json::to_vec(&value).unwrap());
}

fn duplicate(mock: &MockTransport, files: Value) {
    respond(mock, page(vec![worker()]));
    mock.push_json(
        409,
        br#"{"code":409,"reason":"AlreadyExists","message":"duplicate"}"#,
    );
    respond(mock, files);
}

fn parse(command: &str) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(
        ["gpustack-rs", "model", "file"]
            .into_iter()
            .chain(command.split_whitespace()),
    )
}

async fn invoke(
    mock: &MockTransport,
    command: &str,
    events: &mut Vec<String>,
) -> Result<Execution, ManagedError> {
    let cli = parse(command).unwrap();
    let Command::Model(args) = cli.command else {
        unreachable!()
    };
    let client = ServerClient::new(
        Url::parse("http://example.invalid/base/").unwrap(),
        mock.clone(),
    )
    .unwrap();
    let token = SecretToken::new("operator-secret").unwrap();
    run_model_command(
        cli.output,
        Duration::from_secs(cli.timeout),
        &client,
        &token,
        args,
        Some(&mut |event| events.push(event.event_line())),
    )
    .await
}

#[test]
fn download_accepts_only_whole_modelscope_repositories() {
    for repo in [
        "org",
        "../repo",
        "/org/repo",
        "a//b",
        "org/repo/file",
        "org/.",
        "a/b?x",
        "a/b#x",
        "https://example.invalid/a",
        "a/b\\c",
    ] {
        assert!(parse(&DOWNLOAD.replace(REPO, repo)).is_err(), "{repo}");
    }
    for arg in [
        "--local-path /tmp/model",
        "--local-dir /tmp",
        "--revision main",
        "--gpu 0",
        "--image image",
        "--token secret",
        "--file abc",
    ] {
        assert!(parse(&format!("{DOWNLOAD} {arg}")).is_err(), "{arg}");
    }
    assert!(parse(&DOWNLOAD.replace("model_scope", "huggingface")).is_err());
    assert!(parse(&DOWNLOAD.replace("--worker node", "")).is_err());
    assert!(parse("cancel 51").is_err());
}

#[tokio::test]
async fn create_sends_only_file_identity_and_returns_without_polling() {
    let mock = MockTransport::default();
    respond(&mock, page(vec![worker()]));
    respond(&mock, record("downloading", 0));
    let mut events = Vec::new();
    let result = invoke(&mock, &format!("{DOWNLOAD} --output json"), &mut events)
        .await
        .unwrap();
    assert_eq!(result.exit_code, EXIT_SUCCESS);
    assert!(events.is_empty());
    let output: Value = serde_json::from_str(&result.output).unwrap();
    assert_eq!(output["id"], 51);
    assert_eq!(output["model_scope_model_id"], REPO);
    let requests = mock.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, Method::Get);
    assert_eq!(
        requests[0].url.as_str(),
        "http://example.invalid/base/v2/workers?page=-1"
    );
    let create = &requests[1];
    assert_eq!(create.method, Method::Post);
    assert_eq!(create.url.path(), "/base/v2/model-files");
    assert_eq!(create.accept, "application/json");
    let body: Value = serde_json::from_slice(create.body.as_deref().unwrap()).unwrap();
    assert_eq!(
        body,
        json!({"worker_id":101,"source":"model_scope","model_scope_model_id":REPO})
    );
    assert!(requests.iter().all(|request| {
        request
            .authorization
            .as_ref()
            .unwrap()
            .constant_time_matches("operator-secret")
    }));
    assert!(!format!("{requests:?}").contains("operator-secret"));
}

#[tokio::test(start_paused = true)]
async fn wait_follows_only_the_returned_id_and_emits_changes_separately_from_json() {
    let mock = MockTransport::default();
    respond(&mock, worker());
    for percent in [0, 37, 37, 99] {
        respond(&mock, record("downloading", percent));
    }
    respond(&mock, record("ready", 100));
    let mut events = Vec::new();
    let result = invoke(
        &mock,
        &format!("{} --wait --output json", DOWNLOAD.replace("node", "101")),
        &mut events,
    )
    .await
    .unwrap();
    assert_eq!(
        events,
        [
            "model_file=51 state=downloading progress=0%",
            "model_file=51 state=downloading progress=37%",
            "model_file=51 state=downloading progress=99%",
            "model_file=51 state=ready progress=100%",
        ]
    );
    let output: Value = serde_json::from_str(&result.output).unwrap();
    assert_eq!(output["size"], 5_000_000_001_u64);
    assert_eq!(output["resolved_paths"], json!(["/srv/cache/pinned/model"]));
    let requests = mock.requests();
    assert_eq!(requests.len(), 6);
    assert_eq!(requests[0].url.path(), "/base/v2/workers/101");
    assert!(
        requests[2..]
            .iter()
            .all(|r| r.method == Method::Get && r.url.path() == "/base/v2/model-files/51")
    );
}

#[tokio::test]
async fn duplicate_recovers_one_authorized_exact_match_and_fetches_fresh_state() {
    let mock = MockTransport::default();
    let mut records = vec![record("downloading", 37)];
    for (field, value) in [
        ("worker_id", json!(102)),
        ("cluster_id", json!(8)),
        ("owner_principal_id", json!(10)),
        ("model_scope_model_id", json!("other/name")),
        ("local_dir", json!("/tmp")),
        ("is_lora", json!(true)),
        ("model_scope_file_path", json!("a")),
        ("revision", json!("master")),
    ] {
        let mut other = record("downloading", 1);
        other["id"] = json!(records.len() + 100);
        other[field] = value;
        records.push(other);
    }
    duplicate(&mock, page(records));
    respond(&mock, record("ready", 100));
    let output = invoke(&mock, &format!("{DOWNLOAD} --wait"), &mut vec![])
        .await
        .unwrap()
        .output;
    assert!(output.contains("state: ready"));
    assert!(output.contains("5000000001"));
    assert!(output.contains(REPO));
    let requests = mock.requests();
    assert_eq!(requests.len(), 4);
    assert_eq!(
        requests.iter().filter(|r| r.method == Method::Post).count(),
        1
    );
    assert_eq!(requests[2].url.query(), Some("page=-1&worker_id=101"));
    assert_eq!(requests[3].url.path(), "/base/v2/model-files/51");
}

#[tokio::test]
async fn list_rejects_a_truncated_model_file_snapshot() {
    let mock = MockTransport::default();
    respond(&mock, page(vec![worker()]));
    let mut partial = page(vec![record("downloading", 37)]);
    partial["pagination"]["total"] = json!(2);
    respond(&mock, partial);

    let err = invoke(&mock, "list --worker node --output json", &mut vec![])
        .await
        .unwrap_err();
    assert!(err.is_control_plane());
    assert_eq!(mock.requests().len(), 2);
}

#[tokio::test]
async fn duplicate_with_no_unique_visible_match_never_resets_or_reposts() {
    let first = record("ready", 100);
    let mut second = first.clone();
    second["id"] = json!(52);
    let mut partial = page(vec![first.clone()]);
    partial["pagination"]["total"] = json!(2);
    for list in [page(vec![]), page(vec![first.clone(), second]), partial] {
        let mock = MockTransport::default();
        duplicate(&mock, list);
        assert!(invoke(&mock, DOWNLOAD, &mut vec![]).await.is_err());
        assert_eq!(mock.requests().len(), 3);
    }
}

#[tokio::test]
async fn unsupported_creation_and_other_server_errors_have_no_fallback_writes() {
    for (code, reason) in [
        (405, "MethodNotAllowed"),
        (409, "Conflict"),
        (403, "Forbidden"),
        (404, "NotFound"),
        (500, "InternalError"),
    ] {
        let mock = MockTransport::default();
        respond(&mock, page(vec![worker()]));
        mock.push_json(
            code,
            json!({"code":code,"reason":reason,"message":"operator-secret"}).to_string(),
        );
        let err = invoke(&mock, DOWNLOAD, &mut vec![]).await.unwrap_err();
        assert!(err.is_control_plane());
        assert!(!err.to_string().contains("operator-secret"));
        if code == 405 {
            assert!(err.to_string().contains("POST /v2/model-files"));
        }
        assert_eq!(mock.requests().len(), 2);
    }
}

#[tokio::test(start_paused = true)]
async fn timeout_preserves_the_task_and_status_wait_resumes_without_creation() {
    let mock = MockTransport::default();
    respond(&mock, page(vec![worker()]));
    respond(&mock, record("downloading", 0));
    respond(&mock, record("downloading", 37));
    respond(&mock, record("downloading", 37));
    let mut events = Vec::new();
    let err = invoke(
        &mock,
        &format!("{DOWNLOAD} --timeout 2 --wait"),
        &mut events,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, ManagedError::DownloadTimeout(51)));
    assert!(err.to_string().contains("status 51 --wait"));
    assert!(events.first().unwrap().contains("model_file=51"));
    assert!(mock.requests()[2..].iter().all(|r| r.method == Method::Get));
    let resumed = MockTransport::default();
    respond(&resumed, record("downloading", 37));
    respond(&resumed, record("ready", 100));
    let output = invoke(&resumed, "status 51 --wait", &mut vec![])
        .await
        .unwrap()
        .output;
    assert!(output.contains("download_progress: 100%"));
    assert!(output.contains("/srv/cache/pinned/model"));
    assert_eq!(resumed.requests().len(), 2);
    assert!(resumed.requests().iter().all(|r| r.method == Method::Get));
}

#[tokio::test(start_paused = true)]
async fn stopped_wait_drops_the_reader_without_a_delete_or_reset() {
    let mock = MockTransport::default();
    respond(&mock, record("downloading", 37));
    let mut events = Vec::new();
    {
        let future = invoke(&mock, "status 51 --wait", &mut events);
        tokio::pin!(future);
        tokio::select! {
            result = &mut future => panic!("unexpected result {result:?}"),
            _ = tokio::time::sleep(Duration::from_millis(10)) => (),
        }
    }
    assert_eq!(events.len(), 1);
    assert_eq!(mock.requests().len(), 1);
    assert_eq!(mock.requests()[0].method, Method::Get);
}

#[tokio::test(start_paused = true)]
async fn download_attempt_is_bound_to_wait_and_advanced_only_by_reset() {
    let with_attempt = |state, progress, attempt| {
        let mut file = record(state, progress);
        file["download_attempt"] = json!(attempt);
        file
    };
    let mock = MockTransport::default();
    respond(&mock, with_attempt("downloading", 0, 0));
    respond(&mock, with_attempt("ready", 100, 1));
    assert!(
        invoke(&mock, "status 51 --wait", &mut vec![])
            .await
            .is_err()
    );

    for next in [Some(2), Some(1), None] {
        let mock = MockTransport::default();
        respond(&mock, with_attempt("error", 37, 2));
        respond(
            &mock,
            next.map_or_else(
                || record("downloading", 0),
                |n| with_attempt("downloading", 0, n),
            ),
        );
        assert!(invoke(&mock, "retry 51", &mut vec![]).await.is_err());
    }

    let mock = MockTransport::default();
    respond(&mock, with_attempt("error", 37, 0));
    respond(&mock, with_attempt("downloading", 0, 1));
    respond(&mock, with_attempt("ready", 100, 1));
    let result = invoke(&mock, "retry 51 --wait --output json", &mut vec![])
        .await
        .unwrap();
    let ready: Value = serde_json::from_str(&result.output).unwrap();
    assert_eq!(ready["download_attempt"], 1);
}

#[tokio::test(start_paused = true)]
async fn worker_error_stops_wait_and_explicit_retry_resets_only_the_same_id() {
    let mock = MockTransport::default();
    respond(&mock, record("downloading", 37));
    respond(&mock, record("error", 37));
    let err = invoke(&mock, "status 51 --wait", &mut vec![])
        .await
        .unwrap_err();
    assert!(matches!(err, ManagedError::DownloadFailed(51)));
    assert!(err.is_control_plane());
    assert!(mock.requests().iter().all(|r| r.method == Method::Get));
    respond(&mock, record("error", 37));
    let mut reset = record("downloading", 0);
    reset["generation"] = json!(2);
    respond(&mock, reset);
    let mut ready = record("ready", 100);
    ready["generation"] = json!(2);
    respond(&mock, ready);
    let mut events = Vec::new();
    let result = invoke(&mock, "retry 51 --wait", &mut events).await.unwrap();
    assert!(result.output.contains("state: ready"));
    assert!(events[0].ends_with("progress=0%"));
    let requests = mock.requests();
    assert_eq!(requests.len(), 5);
    assert_eq!(requests[3].method, Method::Post);
    assert_eq!(requests[3].url.path(), "/base/v2/model-files/51/reset");
    assert!(requests[3].body.is_none());
    assert!(
        requests[3]
            .authorization
            .as_ref()
            .unwrap()
            .constant_time_matches("operator-secret")
    );
    assert_eq!(
        requests.iter().filter(|r| r.method != Method::Get).count(),
        1
    );
}

#[tokio::test]
async fn retry_refuses_local_active_and_unassigned_records_and_bad_reset_responses() {
    let mut unassigned = record("error", 3);
    unassigned["worker_id"] = Value::Null;
    let local: Value = serde_json::from_slice(&item_from_page(MODEL_FILE_PAGE)).unwrap();
    for file in [
        unassigned,
        record("downloading", 2),
        record("ready", 100),
        local,
    ] {
        let command = format!("retry {}", file["id"]);
        let mock = MockTransport::default();
        respond(&mock, file);
        assert!(invoke(&mock, &command, &mut vec![]).await.is_err());
        assert_eq!(mock.requests().len(), 1);
        assert_eq!(mock.requests()[0].method, Method::Get);
    }
    for (field, value) in [
        ("id", json!(52)),
        ("created_at", json!("other")),
        ("worker_id", json!(102)),
        ("download_progress", json!(15)),
        ("resolved_paths", json!(["/old"])),
        ("state_message", json!("stale")),
        ("model_scope_model_id", json!("other/repo")),
        ("owner_principal_id", json!(22)),
    ] {
        let mock = MockTransport::default();
        respond(&mock, record("error", 37));
        let mut reset = record("downloading", 0);
        reset[field] = value;
        respond(&mock, reset);
        assert!(
            invoke(&mock, "retry 51", &mut vec![]).await.is_err(),
            "{field}"
        );
        assert_eq!(mock.requests().len(), 2);
    }
}

#[tokio::test(start_paused = true)]
async fn wait_refuses_task_replacement_progress_regression_and_invalid_ready() {
    for (field, value) in [
        ("id", json!(52)),
        ("worker_id", json!(102)),
        ("cluster_id", json!(2)),
        ("created_at", json!("later")),
        ("owner_principal_id", json!(11)),
        ("model_scope_model_id", json!("foo/other")),
        ("generation", json!(2)),
        ("revision", json!("master")),
        ("download_progress", json!(99)),
        ("resolved_paths", json!(["/"])),
        ("resolved_paths", json!(["/a/../b"])),
        ("resolved_paths", json!([])),
        ("size", Value::Null),
        ("size", json!(-1)),
    ] {
        let mock = MockTransport::default();
        respond(&mock, record("downloading", 37));
        let mut next = record("ready", 100);
        next[field] = value;
        respond(&mock, next);
        let mut events = Vec::new();
        let err = invoke(&mock, "status 51 --wait", &mut events)
            .await
            .unwrap_err();
        assert!(
            matches!(err, ManagedError::Client(ClientError::Contract(_))),
            "{field}: {err}"
        );
        assert_eq!(events.len(), 1);
        assert_eq!(mock.requests().len(), 2);
    }
    let mock = MockTransport::default();
    respond(&mock, record("downloading", 37));
    respond(&mock, record("downloading", 3));
    let err = invoke(&mock, "status 51 --wait", &mut vec![])
        .await
        .unwrap_err();
    assert!(err.to_string().contains("attempt changed"));
}

#[tokio::test]
async fn invalid_target_or_incomplete_worker_lookup_cannot_issue_post() {
    let mut partial = page(vec![worker()]);
    partial["pagination"]["total"] = json!(2);
    for response in [partial, page(vec![worker(), worker()]), page(vec![])] {
        let mock = MockTransport::default();
        respond(&mock, response);
        assert!(invoke(&mock, DOWNLOAD, &mut vec![]).await.is_err());
        assert_eq!(mock.requests().len(), 1);
    }
    let mock = MockTransport::default();
    respond(&mock, worker());
    assert!(
        invoke(&mock, &DOWNLOAD.replace("node", "102"), &mut vec![])
            .await
            .is_err()
    );
    assert_eq!(mock.requests().len(), 1);
    let mock = MockTransport::default();
    for command in ["status 0", "retry 0"] {
        assert!(invoke(&mock, command, &mut vec![]).await.is_err());
    }
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn assigned_worker_repository_and_scope_must_match_the_create_response() {
    for (field, value) in [
        ("worker_id", json!(108)),
        ("owner_principal_id", json!(4)),
        ("cluster_id", json!(2)),
        ("model_scope_model_id", json!("BAAI/other")),
        ("source", json!("local_path")),
        ("local_dir", json!("/unsafe")),
        ("model_scope_file_path", json!("x")),
        ("is_lora", json!(true)),
    ] {
        let mock = MockTransport::default();
        respond(&mock, page(vec![worker()]));
        let mut file = record("downloading", 0);
        file[field] = value;
        respond(&mock, file);
        assert!(
            invoke(&mock, DOWNLOAD, &mut vec![]).await.is_err(),
            "{field}"
        );
        assert_eq!(mock.requests().len(), 2);
    }
}

#[tokio::test]
async fn status_get_and_list_do_not_print_server_extensions_or_signed_urls() {
    let mut file = record("error", 37);
    file["provider_config"] = json!({"token":"sensitive-extra-field"});
    file["state_message"] = json!("download failed https://host/a?Signature=private-url");
    for command in [
        "status 51",
        "get 51 --output json",
        "list --worker node",
        "list --worker node --output json",
    ] {
        let mock = MockTransport::default();
        if command.starts_with("list") {
            respond(&mock, page(vec![worker()]));
            let mut foreign = record("downloading", 1);
            foreign["id"] = json!(52);
            foreign["worker_id"] = json!(204);
            foreign["model_scope_model_id"] = json!("foreign/file");
            let mut other_owner = file.clone();
            other_owner["id"] = json!(53);
            other_owner["owner_principal_id"] = json!(4);
            other_owner["model_scope_model_id"] = json!("foreign/file");
            respond(&mock, page(vec![foreign, other_owner, file.clone()]));
        } else {
            respond(&mock, file.clone());
        }
        let result = invoke(&mock, command, &mut vec![]).await.unwrap();
        assert!(result.output.contains(REPO));
        for secret in [
            "sensitive-extra-field",
            "private-url",
            "foreign/file",
            "provider_config",
        ] {
            assert!(!result.output.contains(secret));
        }
        if command.contains("json") {
            let _: Value = serde_json::from_str(&result.output).unwrap();
            assert!(result.output.contains("details redacted"));
        }
    }
    let mock = MockTransport::default();
    file["state_message"] = json!("checksum mismatch\noperator-secret");
    respond(&mock, file);
    let result = invoke(&mock, "status 51", &mut vec![]).await.unwrap();
    assert!(result.output.contains("checksum mismatch\\n"));
    assert!(!result.output.contains("operator-secret"));
}

#[tokio::test]
async fn remote_metadata_cannot_be_deleted_as_a_substitute_for_cancellation() {
    for file in [
        record("ready", 100),
        record("downloading", 37),
        record("error", 37),
    ] {
        let mock = MockTransport::default();
        respond(&mock, file);
        let err = invoke(&mock, "delete 51 --yes", &mut vec![])
            .await
            .unwrap_err();
        assert!(matches!(err, ManagedError::UnsafeModelFile(_)));
        assert_eq!(mock.requests().len(), 1);
        assert_eq!(mock.requests()[0].method, Method::Get);
    }
}

#[tokio::test]
async fn duplicate_error_is_not_success_or_an_implicit_reset() {
    let mock = MockTransport::default();
    duplicate(&mock, page(vec![record("error", 37)]));
    respond(&mock, record("error", 37));
    let err = invoke(&mock, DOWNLOAD, &mut vec![]).await.unwrap_err();
    assert!(matches!(err, ManagedError::DownloadFailed(51)));
    assert!(err.to_string().contains("retry 51"));
    assert_eq!(
        crate::CliError::from(err).exit_code(),
        crate::EXIT_CONTROL_PLANE
    );
    respond(&mock, record("error", 37));
    let output = invoke(&mock, "status 51", &mut vec![])
        .await
        .unwrap()
        .output;
    assert!(output.contains("SHA-256 mismatch"));
    assert!(mock.requests()[2..].iter().all(|r| r.method == Method::Get));
}

#[tokio::test]
async fn duplicate_lookup_rejects_reassignment_and_conflict_on_reset_is_final() {
    let mock = MockTransport::default();
    duplicate(&mock, page(vec![record("downloading", 37)]));
    let mut changed = record("ready", 100);
    changed["owner_principal_id"] = json!(4);
    respond(&mock, changed);
    let err = invoke(&mock, DOWNLOAD, &mut vec![]).await.unwrap_err();
    assert!(err.to_string().contains("reassigned"));
    assert_eq!(mock.requests().len(), 4);

    let mock = MockTransport::default();
    respond(&mock, record("error", 37));
    mock.push_json(
        409,
        br#"{"code":409,"reason":"Conflict","message":"state changed"}"#,
    );
    let err = invoke(&mock, "retry 51 --wait", &mut vec![])
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        ManagedError::Client(ClientError::Api { status: 409, .. })
    ));
    assert_eq!(mock.requests().len(), 2);
}

#[tokio::test]
async fn empty_405_and_lost_post_response_never_cause_ambiguous_resubmission() {
    for missing in [true, false] {
        let mock = MockTransport::default();
        respond(&mock, page(vec![worker()]));
        if missing {
            mock.push_json(405, Vec::new());
        }
        let err = invoke(&mock, DOWNLOAD, &mut vec![]).await.unwrap_err();
        if missing {
            assert!(err.to_string().contains("POST /v2/model-files"));
        } else {
            assert!(matches!(
                err,
                ManagedError::Client(ClientError::Transport(_))
            ));
        }
        assert_eq!(mock.requests().len(), 2);
    }
}

#[tokio::test]
async fn server_errors_do_not_echo_upstream_download_details() {
    for body in [
        json!({"code":502,"reason":"BadGateway","message":"https://example.invalid/?signature=private-value"}).to_string(),
        "<html>private-value</html>".into(),
    ] {
        let mock=MockTransport::default();
        mock.push_json(502,body);
        let err=invoke(&mock,"status 51",&mut vec![]).await.unwrap_err();
        assert!(err.to_string().contains("502"));
        assert!(!err.to_string().contains("private-value"));
    }
}
