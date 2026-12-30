//! Fake Server, Docker and health boundaries, real on-disk task and manifest checks.
use super::*;
use crate::managed::file_manager::tests::published_file;
use std::path::PathBuf;

async fn remote(embedding: bool) -> (Fixture, PathBuf) {
    from_transfer(embedding, false).await
}

async fn from_transfer(embedding: bool, join: bool) -> (Fixture, PathBuf) {
    let mut f = Fixture::new(true);
    f.coordinator.downloads = Some(Verifier::new(&f.data_dir, "https://server", "worker-uuid"));
    let repo = if embedding {
        "BAAI/bge-small-zh-v1.5"
    } else {
        "Qwen/Qwen2.5-0.5B-Instruct"
    };
    let file = published_file(&f.data_dir, repo, join).await;
    let path = PathBuf::from(&file.resolved_paths[0]);
    {
        let mut api = f.api.state.lock().unwrap();
        let model = &mut api.model;
        model.local_path = None;
        model.source.0 = "model_scope".into();
        model
            .extensions
            .insert("model_scope_model_id".into(), repo.into());
        model
            .extensions
            .insert("owner_principal_id".into(), 1.into());
        model.extensions.insert("cluster_id".into(), 4.into());
        if embedding {
            model.categories = vec!["embedding".into()];
            model.backend_parameters = Some(vec!["--runner=pooling".into()]);
        }
        let instance = api.instance.as_mut().unwrap();
        instance.local_path = None;
        instance.source.0 = "model_scope".into();
        instance.cluster_id = Some(4);
        instance.model_scope_model_id = Some(repo.into());
        instance.download_progress = Some(100.0);
        instance.resolved_path = Some(file.resolved_paths[0].clone());
        api.files = vec![file];
    }
    f.sync_desired_instance();
    (f, path)
}

#[tokio::test]
async fn ready_reuse_mounts_the_verified_directory_read_only_and_waits_for_health() {
    for embedding in [false, true] {
        let (mut f, path) = remote(embedding).await;
        let result = f.create().await;
        assert!(
            matches!(
                result,
                ManagedRuntimeOutcome::Starting { created: true, .. }
            ),
            "{result:?}"
        );
        assert!(f.registry.route(301).unwrap().is_none());
        assert!(f.api.state.lock().unwrap().updates.is_empty());
        let result = f.create().await;
        assert!(
            matches!(result, ManagedRuntimeOutcome::Running { .. }),
            "{result:?}"
        );
        f.set_running();
        assert!(matches!(
            f.create().await,
            ManagedRuntimeOutcome::Noop { .. }
        ));
        assert!(f.registry.route(301).unwrap().is_some());
        let runtime = f.runtime.state.lock().unwrap();
        assert_eq!(runtime.created_specs.len(), 1);
        assert_eq!(runtime.starts, 1);
        let spec = &runtime.created_specs[0];
        assert!(
            spec.mounts
                .iter()
                .any(|m| m.source == path && m.target == path && m.read_only)
        );
        assert!(spec.command.iter().any(|arg| arg == path.to_str().unwrap()));
        assert_eq!(
            spec.command.iter().any(|arg| arg.contains("pooling")),
            embedding
        );
        let api = f.api.state.lock().unwrap();
        assert_eq!(api.updates.len(), 1);
        let update = &api.updates[0];
        assert_eq!(update.state.0, "running");
        assert_eq!(update.source.0, "model_scope");
        assert_eq!(
            update.model_scope_model_id,
            api.files[0].model_scope_model_id
        );
        assert!(update.local_path.is_none());
    }
}

#[tokio::test]
async fn replacement_instance_reuses_the_published_model_after_runtime_cleanup() {
    let (mut f, path) = remote(true).await;
    let artifact = path.join("model.bin");
    let original = fs::read(&artifact).unwrap();
    let mut replacement = f.desired.model_instances[&301].clone();
    f.start_and_promote().await;
    f.api.state.lock().unwrap().instance = None;
    f.desired.model_instances.remove(&301);

    // Instance cleanup must leave the verified repository available to other consumers.
    assert_eq!(
        f.create().await,
        ManagedRuntimeOutcome::Deleted {
            container_removed: true
        }
    );
    assert!(f.registry.route(301).unwrap().is_none());
    assert!(!f.data_dir.join("managed/manifests/301.json").exists());
    assert!(!f.data_dir.join("managed/cache/301").exists());
    assert!(!f.log_dir.join("serve/301.0.log").exists());
    assert_eq!(fs::read(&artifact).unwrap(), original);

    replacement.id = 302;
    replacement.name = "replacement".into();
    f.api.state.lock().unwrap().instance = Some(replacement.clone());
    f.desired.model_instances.insert(302, replacement);
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Starting { created: true, .. }
    ));
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Running { .. }
    ));
    assert!(f.registry.route(302).unwrap().is_some());
    assert!(f.registry.route(301).unwrap().is_none());
    let runtime = f.runtime.state.lock().unwrap();
    assert_eq!((runtime.starts, runtime.stops, runtime.removes), (2, 1, 1));
    assert!(
        runtime.created_specs[1]
            .mounts
            .iter()
            .any(|m| m.source == path && m.target == path && m.read_only)
    );
}

#[tokio::test]
async fn cold_and_join_wait_for_server_handoff_before_starting() {
    for progress in [0.0, 33.0] {
        let (mut f, path) = from_transfer(false, progress > 0.0).await;
        for state in ["initializing", "downloading"] {
            {
                let mut api = f.api.state.lock().unwrap();
                let instance = api.instance.as_mut().unwrap();
                instance.download_progress = Some(progress);
                instance.resolved_path = None;
            }
            f.set_state(state);
            assert!(
                f.coordinator
                    .reconcile_snapshot(&f.desired)
                    .await
                    .is_empty()
            );
        }
        assert!(f.runtime.state.lock().unwrap().created_specs.is_empty());
        assert!(f.api.state.lock().unwrap().updates.is_empty());
        {
            let mut api = f.api.state.lock().unwrap();
            let instance = api.instance.as_mut().unwrap();
            instance.download_progress = Some(100.0);
            instance.resolved_path = Some(path.display().to_string());
        }
        f.set_state("starting");
        f.start_and_promote().await;
    }
}

#[tokio::test]
async fn refuse_unproven_or_ambiguous_files_before_docker() {
    for defect in [
        "missing",
        "duplicate",
        "foreign",
        "cluster",
        "worker",
        "repo",
        "wrong-id",
        "model-owner",
        "model-repo",
        "progress",
        "size",
        "state",
        "generation",
        "path",
        "partial",
        "extra",
        "missing-pin",
        "symlink",
        "digest",
    ] {
        let (mut f, path) = remote(false).await;
        {
            let mut api = f.api.state.lock().unwrap();
            let file = &mut api.files[0];
            match defect {
                "missing" => api.files.clear(),
                "duplicate" => {
                    let mut second = file.clone();
                    second.id += 1;
                    second.state.0 = "downloading".into();
                    api.files.push(second);
                }
                "foreign" => file.owner_principal_id = Some(9),
                "cluster" => {
                    file.extensions.insert("cluster_id".into(), 8.into());
                }
                "worker" => file.worker_id = Some(201),
                "repo" => file.model_scope_model_id = Some("other/repo".into()),
                "wrong-id" => {
                    api.instance
                        .as_mut()
                        .unwrap()
                        .extensions
                        .insert("model_file_id".into(), 52.into());
                }
                "model-owner" => {
                    api.model
                        .extensions
                        .insert("owner_principal_id".into(), 9.into());
                }
                "model-repo" => {
                    api.model
                        .extensions
                        .insert("model_scope_model_id".into(), "org/other".into());
                }
                "progress" => api.instance.as_mut().unwrap().download_progress = Some(99.0),
                "size" => file.size = Some(4),
                "state" => file.state.0 = "downloading".into(),
                "generation" => file.created_at.push('1'),
                "path" => {
                    let forged = f.data_dir.display().to_string();
                    file.resolved_paths = vec![forged.clone()];
                    api.instance.as_mut().unwrap().resolved_path = Some(forged);
                }
                "partial" => fs::rename(&path, path.with_file_name("partial")).unwrap(),
                "extra" => fs::write(path.join("extra.py"), b"").unwrap(),
                "missing-pin" => {
                    let dir = path.parent().unwrap().parent().unwrap();
                    let record = fs::read_dir(dir)
                        .unwrap()
                        .flatten()
                        .find(|e| e.file_name().to_string_lossy().starts_with("task-"))
                        .unwrap();
                    fs::remove_file(record.path()).unwrap();
                }
                "symlink" => {
                    let artifact = path.join("model.bin");
                    fs::remove_file(&artifact).unwrap();
                    std::os::unix::fs::symlink("missing", &artifact).unwrap();
                }
                _ => fs::write(path.join("model.bin"), b"bad").unwrap(),
            }
        }
        f.sync_desired_instance();
        let outcome = f.create().await;
        assert!(
            matches!(outcome, ManagedRuntimeOutcome::Errored { .. }),
            "{defect} {outcome:?}"
        );
        assert!(
            f.runtime.state.lock().unwrap().created_specs.is_empty(),
            "{defect}"
        );
        assert!(f.registry.route(301).unwrap().is_none());
        if defect == "partial" {
            assert!(!path.exists());
        }
    }
}

#[tokio::test]
async fn recheck_cached_bytes_before_promotion_and_do_not_trust_replaced_file() {
    let (f, path) = remote(false).await;
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Starting { .. }
    ));
    let replacement = path.join("replacement");
    fs::write(&replacement, b"bad").unwrap();
    fs::rename(&replacement, path.join("model.bin")).unwrap();
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Errored { .. }
    ));
    assert!(f.registry.route(301).unwrap().is_none());
    assert_eq!(fs::read(path.join("model.bin")).unwrap(), b"bad");
}

#[tokio::test]
async fn a_download_error_does_not_trigger_vllm_restart() {
    let (mut f, _) = remote(false).await;
    {
        let mut api = f.api.state.lock().unwrap();
        let instance = api.instance.as_mut().unwrap();
        instance.resolved_path = None;
        instance.download_progress = Some(33.0);
        instance.state_message = Some("ModelScope download failed".into());
    }
    f.set_state("error");
    assert!(
        f.coordinator
            .reconcile_snapshot(&f.desired)
            .await
            .is_empty()
    );
    assert!(f.runtime.state.lock().unwrap().created_specs.is_empty());
    assert!(f.api.state.lock().unwrap().updates.is_empty());
}

#[tokio::test]
async fn running_route_survives_temporary_api_failure_but_not_a_lost_assignment() {
    let (mut f, _) = remote(false).await;
    f.start_and_promote().await;
    f.fail_next_instance_read();
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Failed { .. }
    ));
    assert!(f.registry.route(301).unwrap().is_some());
    f.api.state.lock().unwrap().files.clear();
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Failed { .. }
    ));
    assert!(f.registry.route(301).unwrap().is_none());
    assert_eq!(f.runtime.state.lock().unwrap().starts, 1);
    assert_eq!(f.api.state.lock().unwrap().updates.len(), 1);
}

#[tokio::test]
async fn replayed_starting_keeps_the_verified_running_route() {
    let (mut f, _) = remote(true).await;
    let starting = f.desired.clone();
    f.start_and_promote().await;
    let route = f.registry.route(301).unwrap().unwrap();
    f.desired = starting;

    // The RUNNING write may commit before Watch replaces the STARTING snapshot.
    let replay = f.create().await;
    assert_eq!(
        f.registry.route(301).unwrap().as_ref(),
        Some(&route),
        "{replay:?}"
    );
    assert!(matches!(replay, ManagedRuntimeOutcome::Noop { .. }));
    assert_eq!(f.api.state.lock().unwrap().updates.len(), 1);
    assert_eq!(f.runtime.state.lock().unwrap().starts, 1);

    // The stale event must still go through file admission for a running route.
    f.api.state.lock().unwrap().files.clear();
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Failed { .. }
    ));
    assert!(f.registry.route(301).unwrap().is_none());
}

#[tokio::test]
async fn replayed_starting_does_not_keep_a_reassigned_route() {
    let (mut f, _) = remote(false).await;
    let starting = f.desired.clone();
    f.start_and_promote().await;
    f.desired = starting;
    f.api
        .state
        .lock()
        .unwrap()
        .instance
        .as_mut()
        .unwrap()
        .worker_id = Some(99);

    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Failed { .. }
    ));
    assert!(f.registry.route(301).unwrap().is_none());
    assert_eq!(f.api.state.lock().unwrap().updates.len(), 1);
    assert_eq!(f.runtime.state.lock().unwrap().starts, 1);
}

#[tokio::test]
async fn a_failed_remote_download_does_not_restart_or_unpublish_a_local_workload() {
    let mut f = Fixture::new(true);
    f.start_and_promote().await;
    let route = f.registry.route(301).unwrap().unwrap();
    let mut remote = f.desired.model_instances[&301].clone();
    remote.id = 302;
    remote.model_id = 202;
    remote.name = "remote-embedding".into();
    remote.model_name = "embedding".into();
    remote.source.0 = "model_scope".into();
    remote.model_scope_model_id = Some("BAAI/bge-small-zh-v1.5".into());
    remote.local_path = None;
    remote.resolved_path = None;
    remote.download_progress = Some(37.0);
    remote.port = Some(40_001);
    remote.ports = Some(vec![40_001]);
    for state in ["downloading", "error"] {
        remote.state.0 = state.into();
        f.desired.model_instances.insert(302, remote.clone());
        let results = f.coordinator.reconcile_snapshot(&f.desired).await;
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].instance_id, 301);
        assert!(matches!(
            results[0].outcome,
            ManagedRuntimeOutcome::Noop { .. }
        ));
        assert_eq!(f.registry.route(301).unwrap().as_ref(), Some(&route));
        assert!(f.registry.route(302).unwrap().is_none());
    }
    assert_eq!(f.api.state.lock().unwrap().updates.len(), 1);
    let runtime = f.runtime.state.lock().unwrap();
    assert_eq!((runtime.starts, runtime.stops, runtime.removes), (1, 0, 0));
}

#[tokio::test]
async fn corruption_after_publication_withdraws_the_route_without_destroying_the_workload() {
    let (mut f, path) = remote(true).await;
    f.start_and_promote().await;
    let artifact = path.join("model.bin");
    let replacement = path.join("replacement");
    fs::write(&replacement, b"bad").unwrap();
    fs::rename(replacement, &artifact).unwrap();
    assert!(matches!(
        f.create().await,
        ManagedRuntimeOutcome::Failed { .. }
    ));
    assert!(f.registry.route(301).unwrap().is_none());
    assert_eq!(fs::read(artifact).unwrap(), b"bad");
    assert_eq!(f.api.state.lock().unwrap().updates.len(), 1);
    let runtime = f.runtime.state.lock().unwrap();
    assert_eq!((runtime.starts, runtime.stops, runtime.removes), (1, 0, 0));
}
