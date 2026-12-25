use std::{
    collections::VecDeque,
    fs,
    future::Future,
    os::unix::fs::{PermissionsExt, symlink},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
    time::Duration,
};

use reqwest::{Body, Request, Response};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tokio::time::{sleep, timeout};

use super::*;

const REPO: &str = "org/model.v1";
const HEAD: &str = "1234567890abcdef1234567890abcdef12345678";

fn root() -> TempDir {
    tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap()
}

fn response(status: u16, headers: &[(&str, &str)], body: impl Into<Body>) -> Response {
    let mut builder = http::Response::builder().status(status);
    for (key, value) in headers {
        builder = builder.header(*key, *value);
    }
    builder.body(body.into()).unwrap().into()
}

fn data(payload: Value) -> Response {
    response(
        200,
        &[],
        json!({"Code":200, "Success":true, "Data":payload}).to_string(),
    )
}

fn history() -> Response {
    data(json!({"Commit":[{"Id":HEAD}]}))
}

fn blob(path: &str, bytes: &str) -> Value {
    json!({"Type":"blob", "Path":path, "Size":bytes.len(),
        "Sha256":format!("{:x}", Sha256::digest(bytes))})
}

fn hub<F, Fut>(serve: F) -> ModelScope
where
    F: Fn(Request) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Response>> + Send + 'static,
{
    let mut hub = ModelScope::new(2).unwrap();
    hub.http.stub = Some(Box::new(move |request| Box::pin(serve(request))));
    hub
}

fn scripted(responses: Vec<Response>) -> (ModelScope, Arc<Mutex<Vec<Request>>>) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = requests.clone();
    let responses = Mutex::new(VecDeque::from(responses));
    let client = hub(move |request| {
        log.lock().unwrap().push(request);
        let response = responses
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected HTTP request");
        async move { Ok(response) }
    });
    (client, requests)
}

async fn pin(root: &Path, files: Value) -> Pin {
    let (hub, _) = scripted(vec![history(), data(json!({"Files":files}))]);
    hub.resolve(root, REPO).await.unwrap()
}

fn location(root: &Path, pin: &Pin) -> PathBuf {
    root.join(pin.key().unwrap())
}

#[tokio::test]
async fn resolves_master_once_and_reuses_a_verified_nested_tree_offline() {
    let dir = root();
    let root = dir.path();
    let path = "1_Pooling/中文 +#&?.json";
    let (hub, requests) = scripted(vec![
        history(),
        data(json!({"Files":[
            {"Type":"tree", "Path":"1_Pooling"}, blob(path, "abcdef"), blob("empty", "")
        ]})),
        response(200, &[], "abcdef"),
    ]);
    let pin = hub.resolve(root, REPO).await.unwrap();
    assert_eq!(pin.commit, HEAD);
    let base = location(root, &pin);
    assert!(base.join("manifest.json").is_file());
    assert!(!base.join("model").exists());
    let progress = Mutex::new(Vec::new());
    let result = hub
        .download(root, &pin, |event| {
            assert!(!base.join("model").exists());
            assert_eq!(event.total_bytes, 6);
            if event.path == path {
                progress.lock().unwrap().push(event.offset);
            }
        })
        .await
        .unwrap();
    assert_eq!(*progress.lock().unwrap(), [0, 6]);
    assert_eq!(result.size, 6);
    assert_eq!(result.files, 2);
    assert!(!result.reused);
    assert_eq!(result.directory, base.join("model"));
    assert_eq!(fs::read(result.directory.join(path)).unwrap(), b"abcdef");
    assert_eq!(
        fs::metadata(result.directory.join("empty")).unwrap().len(),
        0
    );
    assert!(!base.join("partial").exists());
    let roundtrip = serde_json::from_slice(&serde_json::to_vec(&pin).unwrap()).unwrap();
    assert!(hub.download(root, &roundtrip, |_| {}).await.unwrap().reused);

    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(
        requests[0].url().as_str(),
        "https://modelscope.cn/api/v1/models/org/model.v1/commits?Ref=master&PageNumber=1&PageSize=1"
    );
    assert_eq!(
        requests[1].url().path(),
        "/api/v1/models/org/model.v1/repo/files"
    );
    assert_eq!(
        requests[1].url().query().unwrap(),
        format!("Revision={HEAD}&Recursive=True")
    );
    assert_eq!(requests[2].url().path(), "/api/v1/models/org/model.v1/repo");
    assert_eq!(
        requests[2].url().query_pairs().collect::<Vec<_>>(),
        vec![
            ("Revision".into(), HEAD.into()),
            ("FilePath".into(), path.into())
        ]
    );
    assert_eq!(requests[2].headers()["accept-encoding"], "identity");
    assert!(!requests[2].headers().contains_key("authorization"));
}

#[tokio::test]
async fn invalid_repository_and_unconfirmed_commits_never_reach_file_listing() {
    let dir = root();
    let (hub, _) = scripted(vec![]);
    for repo in [
        "",
        "../repo",
        "user/",
        "a/b/c",
        "a/b#bad",
        "https://host",
        "a/b%2f",
        "a/..",
    ] {
        assert!(matches!(
            hub.resolve(dir.path(), repo).await,
            Err(Error::Repository)
        ));
    }
    for resp in [
        data(json!({"Commit":[]})),
        data(json!({"Commit":[{"Id":"master"}]})),
        data(json!({"Commit":[{"Id":"1234abcd"}]})),
        response(
            200,
            &[],
            r#"{"Code":200,"Success":false,"Data":{"Commit":[]}}"#,
        ),
        response(206, &[], "{}"),
    ] {
        let (hub, _) = scripted(vec![resp]);
        assert!(matches!(
            hub.resolve(dir.path(), REPO).await,
            Err(Error::Metadata)
        ));
    }
    assert!(ModelScope::new(0).is_err());
    assert!(ModelScope::new(17).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn rejects_incomplete_and_unsafe_manifests_before_staging() {
    let dir = root();
    let mut cases = vec![
        json!([]),
        json!([blob("x", "a"), blob("x", "a")]),
        json!([blob("x/y", "a"), blob("x", "a")]),
        json!([{"Type":"link","Path":"x"}]),
        json!([{"Type":"blob","Path":"x","Size":1}]),
        json!([{"Type":"blob","Path":"x","Size":1,"Sha256":"00"}]),
        json!({"Files":[blob("x","a")],"TotalCount":2}),
        json!({"Files":[blob("x","a")],"HasMore":true}),
    ];
    for path in [
        "", "/escape", "x/../y", "./x", "x//y", "x/", "x\\y", "C:/x", "x\n", "x\0y",
    ] {
        cases.push(json!([blob(path, "a")]));
    }
    let mut huge = blob("large", "x");
    huge["Size"] = json!(i64::MAX);
    cases.push(json!([huge, blob("x", "a")]));
    for listing in cases {
        let (hub, _) = scripted(vec![history(), data(listing)]);
        assert!(hub.resolve(dir.path(), REPO).await.is_err());
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

async fn staged(dir: &TempDir) -> (Pin, PathBuf) {
    let pin = pin(dir.path(), json!([blob("file", "abcdef")])).await;
    let file = location(dir.path(), &pin).join("partial/file");
    fs::write(&file, b"abc").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    (pin, file)
}

#[tokio::test]
async fn validated_range_appends_and_full_response_restarts() {
    for resp in [
        response(
            206,
            &[("content-range", "bytes 3-5/6"), ("content-length", "3")],
            "def",
        ),
        response(200, &[("content-length", "6")], "abcdef"),
    ] {
        let dir = root();
        let (pin, path) = staged(&dir).await;
        let (hub, requests) = scripted(vec![resp]);
        let result = hub.download(dir.path(), &pin, |_| {}).await.unwrap();
        assert_eq!(fs::read(result.directory.join("file")).unwrap(), b"abcdef");
        assert!(!path.exists());
        assert_eq!(requests.lock().unwrap()[0].headers()["range"], "bytes=3-");
    }
}

#[tokio::test]
async fn invalid_range_or_length_never_appends_or_truncates() {
    let dir = root();
    let (pin, path) = staged(&dir).await;
    for resp in [
        response(206, &[], "def"),
        response(206, &[("content-range", "bytes 2-5/6")], "cdef"),
        response(206, &[("content-range", "bytes 3-4/6")], "de"),
        response(206, &[("content-range", "bytes 3-5/7")], "def"),
        response(
            206,
            &[
                ("content-range", "bytes 3-5/6"),
                ("content-range", "bytes 3-5/6"),
            ],
            "def",
        ),
        response(
            206,
            &[("content-range", "bytes 3-5/6"), ("content-length", "4")],
            "def",
        ),
        response(206, &[("content-range", "bytes 3-5/6")], "defg"),
        response(200, &[("content-range", "bytes 0-5/6")], "abcdef"),
        response(200, &[("content-encoding", "gzip")], "abcdef"),
        response(200, &[("content-length", "5")], "abcde"),
        response(416, &[], ""),
    ] {
        let (hub, requests) = scripted(vec![resp]);
        assert!(matches!(
            hub.download(dir.path(), &pin, |_| {}).await,
            Err(Error::Range | Error::Length | Error::Status(416))
        ));
        assert_eq!(requests.lock().unwrap().len(), 1);
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        assert!(!location(dir.path(), &pin).join("model").exists());
    }
}

#[tokio::test]
async fn interrupted_stream_resumes_from_flushed_offset() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("x", "abcdef")])).await;
    let body = Body::wrap_stream(stream::iter([
        Ok("abc"),
        Err(std::io::Error::other("signed URL is private")),
    ]));
    let (hub, requests) = scripted(vec![
        response(200, &[], body),
        response(206, &[("content-range", "bytes 3-5/6")], "def"),
    ]);
    let published = hub.download(dir.path(), &pin, |_| {}).await.unwrap();
    assert_eq!(fs::read(published.directory.join("x")).unwrap(), b"abcdef");
    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].headers()["range"], "bytes=3-");
}

#[tokio::test]
async fn retries_are_bounded_and_http_errors_do_not_include_response_bodies() {
    let dir = root();
    let (hub, requests) = scripted(vec![
        response(429, &[], "secret"),
        response(503, &[], "secret"),
        response(500, &[], "secret"),
    ]);
    let error = hub.resolve(dir.path(), REPO).await.unwrap_err();
    assert_eq!(error.to_string(), "ModelScope HTTP status 500");
    assert_eq!(requests.lock().unwrap().len(), 3);
    let (hub, _) = scripted(vec![response(404, &[], "secret")]);
    assert!(matches!(
        hub.resolve(dir.path(), REPO).await,
        Err(Error::Status(404))
    ));
}

#[tokio::test]
async fn incomplete_files_cannot_publish_and_a_corrupt_prefix_can_be_recovered() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("file", "abcdef")])).await;
    let cache = location(dir.path(), &pin);
    let path = cache.join("partial/file");
    let (hub, log) = scripted(vec![
        response(200, &[], "xxx"),
        response(206, &[("content-range", "bytes 3-5/6")], "def"),
        response(200, &[], "abcdef"),
    ]);
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Length)
    ));
    assert_eq!(fs::read(&path).unwrap(), b"xxx");
    assert!(!cache.join("model").exists());
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Digest)
    ));
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
    assert!(!cache.join("model").exists());
    hub.download(dir.path(), &pin, |_| {}).await.unwrap();
    let log = log.lock().unwrap();
    assert_eq!(log[1].headers()["range"], "bytes=3-");
    assert!(!log[2].headers().contains_key("range"));
}

#[tokio::test]
async fn published_corruption_is_rejected_without_network_or_repair() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("file", "abc")])).await;
    let (hub, _) = scripted(vec![response(200, &[], "abc")]);
    let published = hub.download(dir.path(), &pin, |_| {}).await.unwrap();
    let path = published.directory.join("file");
    fs::write(&path, b"xyz").unwrap();
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Digest)
    ));
    assert_eq!(fs::read(&path).unwrap(), b"xyz");
    fs::write(&path, b"x").unwrap();
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Length)
    ));
    assert_eq!(fs::read(&path).unwrap(), b"x");
}

#[tokio::test]
async fn rejects_unlisted_files_and_an_existing_publication_target() {
    let dir = root();
    let (pin, path) = staged(&dir).await;
    let base = location(dir.path(), &pin);
    let extra = path.with_file_name("other");
    fs::write(&extra, b"owned elsewhere").unwrap();
    let (hub, _) = scripted(vec![response(
        206,
        &[("content-range", "bytes 3-5/6")],
        "def",
    )]);
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Cache)
    ));
    assert_eq!(fs::read(extra).unwrap(), b"owned elsewhere");
    assert!(!base.join("model").exists());
    fs::create_dir(base.join("model")).unwrap();
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Cache)
    ));
    assert!(path.exists());
}

#[tokio::test]
async fn publication_never_replaces_a_target_created_during_transfer() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("file", "abc")])).await;
    let base = location(dir.path(), &pin);
    let (hub, _) = scripted(vec![response(200, &[], "abc")]);
    let result = hub
        .download(dir.path(), &pin, |event| {
            if event.offset == 3 {
                fs::create_dir(base.join("model")).unwrap();
            }
        })
        .await;
    assert!(matches!(result, Err(Error::Io(e)) if e.kind()==std::io::ErrorKind::AlreadyExists));
    assert!(base.join("partial/file").exists());
    assert!(!base.join("model/file").exists());
}

#[tokio::test]
async fn cached_metadata_and_scope_must_match_the_original_pin() {
    let dir = root();
    let listing = json!([blob("x", "a")]);
    let original = pin(dir.path(), listing.clone()).await;
    assert_eq!(pin(dir.path(), listing).await, original);
    let (hub, _) = scripted(vec![history(), data(json!([blob("x", "b")]))]);
    assert!(matches!(
        hub.resolve(dir.path(), REPO).await,
        Err(Error::Cache)
    ));
    let mut changed = original.clone();
    changed.commit = "a".repeat(40);
    assert_ne!(changed.key().unwrap(), original.key().unwrap());
    assert!(hub.download(dir.path(), &changed, |_| {}).await.is_err());
    changed.repository = "another/model".into();
    changed.commit = HEAD.into();
    assert_ne!(changed.key().unwrap(), original.key().unwrap());
    let other = root();
    assert!(hub.download(other.path(), &original, |_| {}).await.is_err());
    let manifest = location(dir.path(), &original).join("manifest.json");
    let mut bytes = fs::read(&manifest).unwrap();
    bytes.push(b' ');
    fs::write(manifest, bytes).unwrap();
    assert!(matches!(
        hub.download(dir.path(), &original, |_| {}).await,
        Err(Error::Cache)
    ));
}

#[tokio::test]
async fn linked_paths_never_touch_an_external_file() {
    let outside = root();
    let target = outside.path().join("x");
    fs::write(&target, b"abc").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    for link in ["directory", "leaf", "hardlink", "snapshot", "manifest"] {
        let dir = root();
        let name = if link == "directory" { "dir/x" } else { "x" };
        let pin = pin(dir.path(), json!([blob(name, "abcdef")])).await;
        let base = location(dir.path(), &pin);
        let file = base.join("partial/x");
        match link {
            "directory" => symlink(outside.path(), base.join("partial/dir")).unwrap(),
            "leaf" => symlink(&target, &file).unwrap(),
            "hardlink" => fs::hard_link(&target, &file).unwrap(),
            "snapshot" => {
                fs::rename(&base, dir.path().join("moved")).unwrap();
                symlink(dir.path().join("moved"), &base).unwrap();
            }
            "manifest" => {
                fs::rename(base.join("manifest.json"), dir.path().join("moved")).unwrap();
                symlink(dir.path().join("moved"), base.join("manifest.json")).unwrap();
            }
            _ => unreachable!(),
        }
        let (hub, _) = scripted(vec![]);
        assert!(hub.download(dir.path(), &pin, |_| {}).await.is_err());
        assert_eq!(fs::read(&target).unwrap(), b"abc");
        assert!(!base.join("model").exists());
    }
}

#[tokio::test]
async fn foreign_or_shared_cache_paths_cannot_be_adopted() {
    let dir = root();
    let files = json!([blob("x", "a")]);
    let identity = pin(dir.path(), files.clone()).await;
    let other = root();
    let target = location(other.path(), &identity);
    fs::create_dir(&target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o700)).unwrap();
    let (hub, _) = scripted(vec![history(), data(files)]);
    assert!(hub.resolve(other.path(), REPO).await.is_err());
    assert_eq!(fs::read_dir(target).unwrap().count(), 0);
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o750)).unwrap();
    assert!(matches!(
        hub.download(dir.path(), &identity, |_| {}).await,
        Err(Error::Cache)
    ));
}

#[tokio::test]
async fn only_one_transfer_can_own_a_snapshot() {
    let dir = root();
    let (pin, _) = staged(&dir).await;
    let owner = Cache::open(dir.path(), &pin).unwrap();
    let (hub, _) = scripted(vec![response(200, &[], "abcdef")]);
    assert!(matches!(
        hub.download(dir.path(), &pin, |_| {}).await,
        Err(Error::Busy)
    ));
    drop(owner);
    hub.download(dir.path(), &pin, |_| {}).await.unwrap();
}

#[tokio::test]
async fn concurrency_is_bounded_while_a_shared_subdirectory_is_populated() {
    let dir = root();
    let files: Vec<_> = (0..8).map(|n| blob(&format!("dir/{n}"), "abc")).collect();
    let pin = pin(dir.path(), json!(files)).await;
    let counts = Arc::new((AtomicUsize::new(0), AtomicUsize::new(0)));
    let metrics = counts.clone();
    let hub = hub(move |_| {
        let counts = metrics.clone();
        async move {
            let current = counts.0.fetch_add(1, SeqCst) + 1;
            counts.1.fetch_max(current, SeqCst);
            sleep(Duration::from_millis(30)).await;
            counts.0.fetch_sub(1, SeqCst);
            Ok(response(200, &[], "abc"))
        }
    });
    let published = timeout(
        Duration::from_secs(5),
        hub.download(dir.path(), &pin, |_| {}),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(published.files, 8);
    assert_eq!(counts.1.load(SeqCst), 2);
    assert_eq!(counts.0.load(SeqCst), 0);
}

#[tokio::test]
async fn download_can_run_on_a_supervised_tokio_task() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("file", "abc")])).await;
    let (hub, _) = scripted(vec![response(200, &[], "abc")]);
    let result = tokio::spawn(async move { hub.download(dir.path(), &pin, |_| {}).await })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.size, 3);
}

#[tokio::test]
async fn pin_or_directory_swap_during_transfer_prevents_publication() {
    for change in ["pin", "partial", "snapshot"] {
        let dir = root();
        let pin = pin(dir.path(), json!([blob("file", "abc")])).await;
        let base = location(dir.path(), &pin);
        let (hub, _) = scripted(vec![response(200, &[], "abc")]);
        let result = hub
            .download(dir.path(), &pin, |event| {
                if event.offset == 3 {
                    if change == "pin" {
                        fs::write(base.join("manifest.json"), b"{}").unwrap();
                    } else {
                        let path = if change == "partial" {
                            base.join("partial")
                        } else {
                            base.clone()
                        };
                        fs::rename(&path, dir.path().join("displaced")).unwrap();
                        fs::create_dir(&path).unwrap();
                        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
                    }
                }
            })
            .await;
        assert!(matches!(result, Err(Error::Cache)));
        assert!(!base.join("model").exists());
        assert!(!dir.path().join("displaced/model").exists());
    }
}

#[tokio::test]
async fn cancelled_download_leaves_a_resumable_prefix_without_a_published_path() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("file", "abcdef")])).await;
    let base = location(dir.path(), &pin);
    let body = Body::wrap_stream(futures_util::StreamExt::chain(
        stream::iter([Ok::<_, std::io::Error>("abc")]),
        stream::pending(),
    ));
    let (hub, _) = scripted(vec![response(200, &[], body)]);
    let prefix = tokio::sync::Notify::new();
    {
        let transfer = hub.download(dir.path(), &pin, |event| {
            if event.offset == 3 {
                prefix.notify_one();
            }
        });
        tokio::select! {
            _ = prefix.notified() => (),
            _ = sleep(Duration::from_secs(3)) => panic!("progress timeout"),
            _ = transfer => panic!("stalled stream returned early"),
        }
    }
    assert!(!base.join("model").exists());
    // Tokio can finish an outstanding file write after the future is dropped.
    let (next, log) = scripted(vec![response(
        206,
        &[("content-range", "bytes 3-5/6")],
        "def",
    )]);
    timeout(Duration::from_secs(3), async {
        loop {
            match next.download(dir.path(), &pin, |_| {}).await {
                Err(Error::Busy) => sleep(Duration::from_millis(10)).await,
                result => break result.unwrap(),
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(log.lock().unwrap()[0].headers()["range"], "bytes=3-");
    assert_eq!(fs::read(base.join("model/file")).unwrap(), b"abcdef");
}

#[tokio::test]
async fn disk_budget_sees_only_remaining_bytes_and_rejection_precedes_http() {
    let dir = root();
    let (pin, path) = staged(&dir).await;
    let (hub, log) = scripted(vec![response(
        206,
        &[("content-range", "bytes 3-5/6")],
        "def",
    )]);
    let rejected = hub
        .download_with_budget(
            dir.path(),
            &pin,
            |_| {},
            |bytes| {
                assert_eq!(bytes, 3);
                Err::<(), _>(Error::InsufficientSpace)
            },
        )
        .await;
    assert!(matches!(rejected, Err(Error::InsufficientSpace)));
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(fs::read(&path).unwrap(), b"abc");
    hub.download(dir.path(), &pin, |_| {}).await.unwrap();
    let hit = hub
        .download_with_budget(
            dir.path(),
            &pin,
            |_| {},
            |bytes| {
                assert_eq!(bytes, 0);
                Ok(())
            },
        )
        .await
        .unwrap();
    assert!(hit.reused);
    assert_eq!(log.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn read_only_verification_never_promotes_partial_and_rechecks_changed_bytes() {
    let dir = root();
    let pin = pin(dir.path(), json!([blob("nested/file", "abc")])).await;
    assert!(matches!(
        verify_published(dir.path(), &pin, None).await,
        Err(Error::Cache)
    ));
    let (hub, _) = scripted(vec![response(200, &[], "abc")]);
    let published = hub.download(dir.path(), &pin, |_| {}).await.unwrap();
    let verified = verify_published(dir.path(), &pin, None).await.unwrap();
    assert_eq!(verified.directory(), published.directory);
    assert_eq!(verified.size(), 3);
    let memo = verify_published(dir.path(), &pin, Some(Arc::new(verified)))
        .await
        .unwrap();
    let file = published.directory.join("nested/file");
    fs::write(&file, b"bad").unwrap();
    assert!(matches!(
        verify_published(dir.path(), &pin, Some(Arc::new(memo))).await,
        Err(Error::Digest)
    ));
    assert_eq!(fs::read(&file).unwrap(), b"bad");
}

#[tokio::test]
async fn restart_after_exhausted_retries_resumes_only_missing_bytes_of_the_fixed_commit() {
    let dir = root();
    let pin = pin(
        dir.path(),
        json!([blob("a", "abc"), blob("nested/b", "abcdef")]),
    )
    .await;
    let base = location(dir.path(), &pin);
    let partial = base.join("partial");
    fs::write(partial.join("a"), b"abc").unwrap();
    fs::set_permissions(partial.join("a"), fs::Permissions::from_mode(0o600)).unwrap();
    let interrupted = Body::wrap_stream(stream::iter([
        Ok("ab"),
        Err(std::io::Error::other("connection interrupted")),
    ]));
    let (first, requests) = scripted(vec![
        response(200, &[], interrupted),
        response(503, &[], "unavailable"),
        response(503, &[], "unavailable"),
    ]);
    let error = first.download(dir.path(), &pin, |_| {}).await.unwrap_err();
    assert!(matches!(error, Error::Status(503)));
    drop(first);
    assert_eq!(requests.lock().unwrap().len(), 3);
    assert!(!base.join("model").exists());
    assert_eq!(fs::read(partial.join("nested/b")).unwrap(), b"ab");

    // A new client has only the serialized pin and the bytes left on disk.
    let restored: Pin = serde_json::from_slice(&serde_json::to_vec(&pin).unwrap()).unwrap();
    let (next, log) = scripted(vec![response(
        206,
        &[("content-range", "bytes 2-5/6")],
        "cdef",
    )]);
    let result = next
        .download_with_budget(
            dir.path(),
            &restored,
            |_| {},
            |remaining| {
                assert_eq!(remaining, 4);
                Ok(())
            },
        )
        .await
        .unwrap();
    assert_eq!(result.size, 9);
    assert_eq!(fs::read(result.directory.join("a")).unwrap(), b"abc");
    assert_eq!(
        fs::read(result.directory.join("nested/b")).unwrap(),
        b"abcdef"
    );
    let requests = log.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].headers()["range"], "bytes=2-");
    let query: std::collections::BTreeMap<_, _> = requests[0].url().query_pairs().collect();
    assert_eq!(query["Revision"], HEAD);
    assert_eq!(query["FilePath"], "nested/b");
}
