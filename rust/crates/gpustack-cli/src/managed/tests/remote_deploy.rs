use super::*;

fn parse(source: &str) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(
        "gpustack-rs model deploy demo --worker node --gpu 0 --image"
            .split_whitespace()
            .chain([RUNNER_IMAGE])
            .chain(source.split_whitespace()),
    )
}

#[test]
fn source_is_exclusive_and_requires_a_whole_modelscope_repository() {
    let help = parse("--help").unwrap_err().to_string();
    assert!(
        help.lines()
            .next()
            .unwrap()
            .contains("--source model_scope")
    );
    for args in [
        "",
        "--source model_scope",
        "--model-id a/b",
        "--source model_scope --model-id org/../repo",
        "--source hugging_face --model-id org/repo",
        "--local-path /models/a --source model_scope --model-id org/repo",
    ] {
        assert!(parse(args).is_err(), "{args}");
    }
}

async fn deploy(
    repo: &str,
    embedding: bool,
    states: &[&str],
    wrong_worker: bool,
) -> Result<Vec<String>, ManagedError> {
    let extra = if embedding {
        "--category embedding --runner pooling"
    } else {
        ""
    };
    let Command::Model(args) = parse(&format!(
        "--source model_scope --model-id {repo} --wait {extra}"
    ))
    .unwrap()
    .command
    else {
        unreachable!()
    };
    let mock = MockTransport::default();
    mock.push_json(200, worker_page_with_cluster("node", Some(7)));
    let mut page: Value = serde_json::from_str(INSTANCE_PAGE).unwrap();
    let instance = &mut page["items"][0];
    for (k, v) in json!({"worker_id":101,"model_id":201,"model_name":"demo","owner_principal_id":9,
        "cluster_id":7,"source":"model_scope","model_scope_model_id":repo,"backend":"vLLM",
        "local_path":null,"resolved_path":null})
    .as_object()
    .unwrap()
    {
        instance[k] = v.clone();
    }
    instance["state_message"] = json!("https://cdn.invalid/secret?signature=private");
    instance["signed_url"] = json!("https://cdn.invalid/secret");
    let mut events = Vec::new();
    for state in states {
        instance["state"] = json!(state);
        if matches!(*state, "starting" | "running") {
            instance["download_progress"] = json!(100);
            instance["resolved_path"] = json!("/srv/pinned/model");
        } else if *state == "downloading" {
            instance["download_progress"] = json!(42);
        }
        if wrong_worker && *state == "running" {
            instance["worker_id"] = json!(102);
        }
        events.push(format!("{}\n\n", json!({"type":2,"id":301,"data":instance})).into_bytes());
    }
    mock.push_owned_stream("text/event-stream", events);
    let mut params = vec!["--tensor-parallel-size=1"];
    let mut categories = Vec::new();
    if embedding {
        params.push("--runner=pooling");
        categories.push("embedding");
    }
    mock.push_json(
        200,
        serde_json::to_vec(&json!({"id":201,"name":"demo","source":"model_scope",
        "model_scope_model_id":repo,"cluster_id":7,"owner_principal_id":9,"backend":"vLLM",
        "backend_parameters":params,"categories":categories,"signed_url":"https://cdn.invalid/secret"}))
        .unwrap(),
    );
    mock.push_json(200, serde_json::to_vec(&page).unwrap());
    let client =
        ServerClient::new(Url::parse("http://example.invalid/").unwrap(), mock.clone()).unwrap();
    let mut observed = Vec::new();
    let result = run_model_command(
        OutputFormat::Json,
        Duration::from_secs(2),
        &client,
        &SecretToken::new("operator-secret").unwrap(),
        args,
        Some(&mut |event| observed.push(event.event_line())),
    )
    .await;
    let requests = mock.requests();
    let writes: Vec<_> = requests.iter().filter(|r| r.body.is_some()).collect();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].url.path(), "/v2/models");
    assert!(
        requests
            .iter()
            .all(|r| !r.url.path().contains("model-files"))
    );
    let body: Value = serde_json::from_slice(writes[0].body.as_ref().unwrap()).unwrap();
    assert_eq!(body["source"], "model_scope");
    assert_eq!(body["image_name"], RUNNER_IMAGE);
    assert_eq!(body["model_scope_model_id"], repo);
    assert_eq!(body["cluster_id"], 7);
    assert_eq!(body["worker_selector"]["worker-name"], "node");
    assert_eq!(body["gpu_selector"]["gpu_ids"], json!(["node:cuda:0"]));
    assert_eq!(body["backend_parameters"], json!(params));
    assert_eq!(
        body["categories"].as_array().cloned().unwrap_or_default(),
        categories
    );
    assert!(body.get("local_path").is_none() && body.get("model_scope_file_path").is_none());
    assert_eq!(observed[0], "model=201 created");
    assert!(!observed.join(" ").contains("cdn.invalid"));
    let output = result?.output;
    assert!(!output.contains("cdn.invalid"));
    Ok(observed)
}

#[tokio::test]
async fn cold_join_and_preloaded_deploy_observe_instance_only() {
    for states in [
        &[
            "pending",
            "scheduled",
            "initializing",
            "downloading",
            "starting",
            "running",
        ][..],
        &["downloading", "starting", "running"],
        &["initializing", "starting", "running"],
    ] {
        let embedding = states[0] != "pending";
        let repo = if embedding {
            "BAAI/bge-small-zh-v1.5"
        } else {
            "Qwen/Qwen2.5-0.5B-Instruct"
        };
        let observed = deploy(repo, embedding, states, false).await.unwrap();
        assert_eq!(observed.len(), states.len() + 1);
        if states.contains(&"downloading") {
            assert!(observed.iter().any(|line| line.contains("progress=42%")));
        }
        for (line, state) in observed.iter().skip(1).zip(states) {
            assert!(line.contains(state), "{line}");
        }
    }
}

#[tokio::test]
async fn remote_wait_rejects_foreign_running_and_file_failure() {
    assert!(matches!(
        deploy("org/repo", false, &["running"], true).await,
        Err(ManagedError::Client(ClientError::Contract(_)))
    ));
    assert!(matches!(
        deploy("org/repo", false, &["downloading", "error"], false).await,
        Err(ManagedError::ModelFailed { .. })
    ));
}

#[tokio::test]
async fn nonwaiting_deploy_checks_repository_response_without_opening_a_watch_or_replaying() {
    for returned in ["org/repo", "org/unrelated"] {
        let Command::Model(args) = parse("--source model_scope --model-id org/repo")
            .unwrap()
            .command
        else {
            unreachable!()
        };
        let mock = MockTransport::default();
        mock.push_json(200, worker_page_with_cluster("node", Some(7)));
        mock.push_json(
            200,
            serde_json::to_vec(&json!({
                "id":201,"name":"demo","source":"model_scope","model_scope_model_id":returned,
                "cluster_id":7,"owner_principal_id":9,"backend":"vLLM",
                "backend_parameters":["--tensor-parallel-size=1"]
            }))
            .unwrap(),
        );
        let client =
            ServerClient::new(Url::parse("http://example.invalid/").unwrap(), mock.clone())
                .unwrap();
        let result = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &SecretToken::new("operator-secret").unwrap(),
            args,
            None,
        )
        .await;
        assert_eq!(mock.requests().len(), 2);
        if returned == "org/repo" {
            let value: Value = serde_json::from_str(&result.unwrap().output).unwrap();
            assert_eq!(value["model"]["id"], 201);
            assert_eq!(value["model"]["model_scope_model_id"], returned);
        } else {
            assert!(matches!(
                result,
                Err(ManagedError::Client(ClientError::Contract(_)))
            ));
        }
    }
}
