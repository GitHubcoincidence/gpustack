//! Verify assignment changes, cache reuse and failure isolation across asynchronous transfers.
use super::*;

#[tokio::test]
async fn queued_assignment_is_rechecked_before_resolve_and_fetch() {
    for pinned in [true, false] {
        let f = Fixture::new(vec![file(1, "org/one"), file(2, "org/two")]);
        let mut running = f.start(f.server.snapshot());
        f.started(2).await;

        let queued = file(3, "org/queued");
        if pinned {
            let job = remote::Job::from_file(42, &queued).unwrap();
            let task = f.store.load(&job).await.unwrap();
            task.persist(&tiny_snapshot("org/queued").0).await.unwrap();
        }
        f.server.records.lock().unwrap().insert(3, queued);
        running.desired.send_replace(f.server.snapshot());
        until(|| f.server.highest_read_id.load(SeqCst) == 3).await;

        // Both slots are occupied. Lose the reassignment event, then free the slots.
        f.server.change(3, |r| r.worker_id = Some(99));
        f.release(3);
        for _ in 0..3 {
            let event = running.next().await;
            if event.target == ManagedTarget::ModelFile(3) {
                assert!(matches!(event.outcome, ManagedOutcome::Noop { .. }));
            } else {
                assert!(matches!(
                    event.outcome,
                    ManagedOutcome::ModelFileReady { .. }
                ));
            }
        }
        running.shutdown().await;
        assert_eq!(f.backend.resolves.load(SeqCst), 2, "pinned={pinned}");
        assert_eq!(
            f.backend.fetches.lock().unwrap().len(),
            2,
            "pinned={pinned}"
        );
        assert!(
            f.server
                .writes
                .lock()
                .unwrap()
                .iter()
                .all(|(id, _)| *id != 3)
        );
    }
}

#[tokio::test]
async fn mismatched_put_response_never_confirms_a_publication() {
    for change in [
        "destination",
        "file",
        "revision",
        "attempt",
        "cleanup",
        "owner",
        "redacted",
    ] {
        let f = Fixture::new(vec![file(1, "org/model")]);
        f.server.change(1, |r| {
            r.download_attempt = Some(0);
            r.cleanup_on_delete = Some(false);
        });
        *f.server.reply_change.lock().unwrap() = Some(change);
        let mut running = f.start(f.server.snapshot());
        f.release(1);
        let event = running.next().await;
        running.shutdown().await;
        assert!(
            matches!(event.outcome, ManagedOutcome::Failed { .. }),
            "{change}: {event:?}"
        );
        assert_eq!(f.server.writes.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn a_pinned_follower_joins_at_capacity_and_finishes_after_the_leader_leaves() {
    let f = Fixture::new(vec![file(1, "org/model"), file(2, "org/other")]);
    let mut running = f.start(f.server.snapshot());
    f.started(2).await;
    let follower = file(3, "org/model");
    let pin = f
        .backend
        .fetches
        .lock()
        .unwrap()
        .iter()
        .find(|(_, pin)| pin.repository == "org/model")
        .unwrap()
        .1
        .clone();
    let job = remote::Job::from_file(42, &follower).unwrap();
    f.store
        .load(&job)
        .await
        .unwrap()
        .persist(&pin)
        .await
        .unwrap();
    f.server.records.lock().unwrap().insert(3, follower);
    running.desired.send_replace(f.server.snapshot());
    until(|| f.server.snapshot().model_files[&3].download_progress == Some(37.0)).await;

    f.server.records.lock().unwrap().remove(&1);
    running.desired.send_replace(f.server.snapshot());
    let cancelled = running.next().await;
    assert_eq!(cancelled.target, ManagedTarget::ModelFile(1));
    assert!(matches!(cancelled.outcome, ManagedOutcome::Noop { .. }));
    assert_eq!(f.backend.active.load(SeqCst), 2);
    f.release(2);
    for _ in 0..2 {
        assert!(matches!(
            running.next().await.outcome,
            ManagedOutcome::ModelFileReady { .. }
        ));
    }
    running.shutdown().await;
    let state = f.server.snapshot();
    assert_eq!(state.model_files[&3].state.0, "ready");
    assert_eq!(state.model_files[&2].state.0, "ready");
    assert_eq!(f.backend.fetches.lock().unwrap().len(), 2);
    assert_eq!(f.backend.peak.load(SeqCst), 2);
    assert!(
        f.server
            .writes
            .lock()
            .unwrap()
            .iter()
            .all(|(id, update)| *id != 1 || update.state.0 == "downloading")
    );
}

#[tokio::test]
async fn reset_during_a_transfer_reuses_the_pin_but_only_the_new_attempt_can_publish() {
    let mut original = file(1, "org/model");
    original.download_attempt = Some(0);
    let f = Fixture::new(vec![original]);
    let mut running = f.start(f.server.snapshot());
    until(|| f.server.snapshot().model_files[&1].download_progress == Some(37.0)).await;
    f.server.change(1, |r| {
        r.download_attempt = Some(1);
        r.download_progress = Some(0.0);
    });
    running.desired.send_replace(f.server.snapshot());
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::Noop { .. }
    ));
    f.started(2).await;
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    running.shutdown().await;
    assert_eq!(f.backend.resolves.load(SeqCst), 1);
    let fetches = f.backend.fetches.lock().unwrap();
    assert_eq!(fetches[0], fetches[1]);
    let writes = f.server.writes.lock().unwrap();
    let terminal: Vec<_> = writes
        .iter()
        .filter(|(_, u)| u.state.0 != "downloading")
        .collect();
    assert_eq!(terminal.len(), 1);
    assert_eq!(terminal[0].1.download_attempt, Some(1));
}

#[tokio::test]
async fn restart_with_a_deleted_assignment_keeps_the_cache_and_skips_network() {
    let original = file(1, "org/model");
    let f = Fixture::new(vec![original.clone()]);
    let model = publish(&f.store, &original).await;
    let stale = f.server.snapshot();
    f.server.records.lock().unwrap().clear();
    let mut running = f.start(stale);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::Failed { .. }
    ));
    running.desired.send_replace(f.server.snapshot());
    running.shutdown().await;
    assert_eq!(fs::read(model.join("model.bin")).unwrap(), b"abc");
    assert!(f.server.writes.lock().unwrap().is_empty());
    assert_eq!(f.backend.resolves.load(SeqCst), 0);
    assert!(f.backend.fetches.lock().unwrap().is_empty());
}

#[tokio::test]
async fn equal_repositories_with_different_commits_never_share_a_transfer() {
    let f = Fixture::new(vec![file(1, "org/model"), file(2, "org/model")]);
    let mut running = f.start(DesiredState::default());
    for record in f.server.snapshot().model_files.values() {
        let job = remote::Job::from_file(42, record).unwrap();
        let mut pin = tiny_snapshot(&job.repo).0;
        if record.id == 2 {
            pin.commit = "c".repeat(40);
            pin.manifest_sha256 = "d".repeat(64);
        }
        f.store
            .load(&job)
            .await
            .unwrap()
            .persist(&pin)
            .await
            .unwrap();
    }
    running.desired.send_replace(f.server.snapshot());
    f.started(2).await;
    f.release(2);
    for _ in 0..2 {
        assert!(matches!(
            running.next().await.outcome,
            ManagedOutcome::ModelFileReady { .. }
        ));
    }
    running.shutdown().await;
    let state = f.server.snapshot();
    assert_ne!(
        state.model_files[&1].resolved_paths,
        state.model_files[&2].resolved_paths
    );
    assert_eq!(f.backend.resolves.load(SeqCst), 0);
}

#[tokio::test]
async fn a_remote_digest_failure_leaves_a_local_file_ready_and_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let weights = dir.path().join("model.bin");
    fs::write(&weights, b"local").unwrap();
    let mut local = file(2, "org/model");
    local.source.0 = "local_path".into();
    local.model_scope_model_id = None;
    local.local_path = Some(dir.path().to_str().unwrap().into());
    let f = Fixture::new(vec![file(1, "org/model"), local]);
    *f.backend.error.lock().unwrap() = Some(Error::Digest);
    let mut running = f.start(f.server.snapshot());
    f.started(1).await;
    let event = running.next().await;
    assert_eq!(event.target, ManagedTarget::ModelFile(2));
    assert!(matches!(
        event.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    let ready = f.server.snapshot().model_files[&2].clone();
    f.release(1);
    let error = running.next().await;
    assert_eq!(error.target, ManagedTarget::ModelFile(1));
    assert!(matches!(
        error.outcome,
        ManagedOutcome::ModelFileErrored { .. }
    ));
    let latest = f.server.snapshot();
    assert_eq!(latest.model_files[&2], ready);
    assert_eq!(fs::read(&weights).unwrap(), b"local");
    assert!(latest.model_files[&1].resolved_paths.is_empty());
    running.shutdown().await;
}

#[tokio::test]
async fn rejected_late_ready_waits_for_full_sync_and_reuses_the_pin() {
    let mut original = file(1, "org/model");
    original.download_attempt = Some(0);
    let f = Fixture::new(vec![original]);
    f.server.reset_on_ready.store(true, SeqCst);
    let mut running = f.start(f.server.snapshot());
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::Failed { .. }
    ));
    let next = f.server.snapshot();
    assert_eq!(next.model_files[&1].download_attempt, Some(1));
    assert!(next.model_files[&1].resolved_paths.is_empty());
    assert_eq!(next.model_files[&1].state.0, "downloading");
    running.desired.send_replace(next);
    f.release(1);
    assert!(matches!(
        running.next().await.outcome,
        ManagedOutcome::ModelFileReady { .. }
    ));
    running.shutdown().await;
    assert_eq!(f.backend.resolves.load(SeqCst), 1);
    let writes = f.server.writes.lock().unwrap();
    let mut ready = writes.iter().filter(|(_, u)| u.state.0 == "ready");
    assert_eq!(ready.next().unwrap().1.download_attempt, Some(1));
    assert!(ready.next().is_none());
}

#[tokio::test]
async fn redacted_error_acknowledgement_keeps_the_workers_safe_diagnosis() {
    let f = Fixture::new(vec![file(1, "org/model")]);
    *f.backend.error.lock().unwrap() = Some(Error::Cache);
    *f.server.reply_change.lock().unwrap() = Some("redacted");
    let mut running = f.start(f.server.snapshot());
    f.release(1);
    let event = running.next().await;
    running.shutdown().await;
    let ManagedOutcome::ModelFileErrored { message } = event.outcome else {
        panic!("expected a confirmed file error, got {:?}", event.outcome);
    };
    assert_eq!(message, "invalid ModelScope cache, pin or path");
    let writes = f.server.writes.lock().unwrap();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].1.state_message.as_ref(), Some(&message));
}

#[tokio::test]
async fn redacted_error_does_not_excuse_changed_attempts_or_arbitrary_messages() {
    for change in [
        "redacted_wrong_attempt",
        "empty_message",
        "untrusted_message",
    ] {
        let f = Fixture::new(vec![file(1, "org/model")]);
        f.server.change(1, |r| r.download_attempt = Some(2));
        *f.backend.error.lock().unwrap() = Some(Error::Cache);
        *f.server.reply_change.lock().unwrap() = Some(change);
        let mut running = f.start(f.server.snapshot());
        f.release(1);
        let event = running.next().await;
        running.shutdown().await;
        let ManagedOutcome::Failed { message } = event.outcome else {
            panic!("unexpected acknowledgement for {change}");
        };
        assert!(!message.contains("private server details"));
    }
}
