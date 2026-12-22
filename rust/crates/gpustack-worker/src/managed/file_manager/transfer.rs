//! One physical transfer per authorized snapshot, shared by live consumers.

use std::{
    collections::BTreeMap,
    future::Future,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use futures_util::{
    FutureExt,
    future::{BoxFuture, Shared, WeakShared},
};
use gpustack_model_hub::{Error, ModelScope, Pin, Progress, Published};
use tokio::sync::{Semaphore, watch};

use super::storage::Budget;

pub(super) const MAX_MODELS: usize = 2;
const FILES_PER_MODEL: usize = 4;

#[derive(Default)]
struct Offsets {
    files: BTreeMap<String, u64>,
    bytes: u64,
}

pub(super) struct Meter {
    offsets: Mutex<Offsets>,
    tx: watch::Sender<u8>,
}

impl Meter {
    pub fn report(&self, event: Progress<'_>) {
        if event.total_bytes == 0 {
            return;
        }
        let mut state = self.offsets.lock().expect("file offsets");
        let last = state
            .files
            .insert(event.path.to_owned(), event.offset)
            .unwrap_or_default();
        state.bytes = state.bytes - last + event.offset;
        let percent = ((state.bytes as u128 * 100 / event.total_bytes as u128).min(99)) as u8;
        // A server may ignore Range and restart a file. Keep a high-water
        // mark for the wire while counting only the latest per-file offsets.
        self.tx.send_if_modified(|previous| {
            if percent <= *previous {
                return false;
            }
            *previous = percent;
            true
        });
    }
}

pub(super) trait Hub: Send + Sync + 'static {
    fn resolve(
        &self,
        root: PathBuf,
        repo: String,
    ) -> impl Future<Output = Result<Pin, Error>> + Send;
    fn fetch(
        &self,
        root: PathBuf,
        pin: Pin,
        meter: Meter,
        budget: Budget,
    ) -> impl Future<Output = Result<Published, Error>> + Send;
}

pub(super) struct ProductionHub;

impl Hub for ProductionHub {
    async fn resolve(&self, root: PathBuf, repo: String) -> Result<Pin, Error> {
        ModelScope::new(FILES_PER_MODEL)?
            .resolve(&root, &repo)
            .await
    }

    async fn fetch(
        &self,
        root: PathBuf,
        pin: Pin,
        meter: Meter,
        budget: Budget,
    ) -> Result<Published, Error> {
        let disk = root.clone();
        ModelScope::new(FILES_PER_MODEL)?
            .download_with_budget(
                &root,
                &pin,
                move |progress| meter.report(progress),
                move |bytes| budget.reserve(&disk, bytes),
            )
            .await
    }
}

type Transfer = BoxFuture<'static, Result<Arc<Published>, Arc<Error>>>;
type Subscription = (Shared<Transfer>, watch::Receiver<u8>);
type Snapshot = (PathBuf, String, String, String);
type Active = (WeakShared<Transfer>, watch::Receiver<u8>);

pub(super) struct Pool<H> {
    hub: Arc<H>,
    slots: Arc<Semaphore>,
    budget: Budget,
    active: Mutex<BTreeMap<Snapshot, Active>>,
}

impl<H: Hub> Pool<H> {
    pub fn new(hub: H) -> Self {
        Self {
            hub: Arc::new(hub),
            slots: Arc::new(Semaphore::new(MAX_MODELS)),
            budget: Budget::default(),
            active: Mutex::default(),
        }
    }

    pub async fn resolve(&self, root: PathBuf, repo: String) -> Result<Pin, Error> {
        let _slot = self.slots.acquire().await.expect("open download pool");
        self.hub.resolve(root, repo).await
    }

    pub fn subscribe(&self, root: PathBuf, pin: Pin) -> Subscription {
        let key = (
            root.clone(),
            pin.repository.clone(),
            pin.commit.clone(),
            pin.manifest_sha256.clone(),
        );
        let mut active = self.active.lock().expect("transfer table");
        active.retain(|_, (weak, _)| weak.upgrade().is_some());
        if let Some((weak, progress)) = active.get(&key)
            && let Some(transfer) = weak.upgrade()
        {
            return (transfer, progress.clone());
        }
        let (tx, rx) = watch::channel(0);
        let meter = Meter {
            offsets: Mutex::default(),
            tx,
        };
        let hub = Arc::clone(&self.hub);
        let slots = Arc::clone(&self.slots);
        let budget = self.budget.clone();
        let transfer = async move {
            let _slot = slots.acquire().await.expect("open download pool");
            hub.fetch(root, pin, meter, budget)
                .await
                .map(Arc::new)
                .map_err(Arc::new)
        }
        .boxed()
        .shared();
        // Only authorized consumers own the future. Removing the final one
        // drops the HTTP stream without leaving a detached download task.
        active.insert(
            key,
            (transfer.downgrade().expect("new transfer"), rx.clone()),
        );
        (transfer, rx)
    }
}

#[test]
fn progress_is_monotonic_and_never_claims_publication() {
    let (tx, rx) = watch::channel(0);
    let meter = Meter {
        offsets: Mutex::default(),
        tx,
    };
    for (path, offset, expected) in [("a", 25, 25), ("a", 0, 25), ("b", 40, 40), ("a", 60, 99)] {
        meter.report(Progress {
            path,
            offset,
            total_bytes: 100,
        });
        assert_eq!(*rx.borrow(), expected);
    }
}
