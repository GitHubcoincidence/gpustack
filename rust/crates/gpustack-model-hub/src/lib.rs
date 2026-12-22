//! Public ModelScope snapshots for Linux workers. No scheduler or GPU dependencies.
#![cfg(target_os = "linux")]

mod cache;
mod manifest;
mod protocol;
mod transfer;

use std::path::{Path, PathBuf};

use futures_util::{TryStreamExt, stream};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use cache::Cache;
pub use cache::{VerifiedSnapshot, verify_published};
use protocol::Http;

#[cfg(test)]
mod tests;

#[derive(Debug, Error)]
pub enum Error {
    #[error("file concurrency must be between 1 and 16")]
    Concurrency,
    #[error("invalid ModelScope repository ID")]
    Repository,
    #[error("invalid or incomplete ModelScope metadata")]
    Metadata,
    #[error("invalid or conflicting repository path")]
    Path,
    #[error("ModelScope transport failed")]
    Transport,
    #[error("ModelScope HTTP status {0}")]
    Status(u16),
    #[error("unexpected range or content encoding")]
    Range,
    #[error("file length mismatch")]
    Length,
    #[error("SHA-256 mismatch")]
    Digest,
    #[error("inconsistent snapshot identity or unsafe cache layout")]
    Cache,
    #[error("insufficient disk space for snapshot")]
    InsufficientSpace,
    #[error("snapshot is already in use")]
    Busy,
    #[error("cache I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("cache task stopped unexpectedly")]
    Task,
}

type Result<T> = std::result::Result<T, Error>;

/// Save this in the caller's authorized task record before starting a transfer.
/// It is an identity, not a capability. The caller supplies a trusted, scoped root.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pin {
    pub repository: String,
    pub commit: String,
    pub manifest_sha256: String,
}

#[derive(Debug)]
pub struct Published {
    pub directory: PathBuf,
    pub size: u64,
    pub files: usize,
    pub reused: bool,
}

/// Absolute offset in one staged file. A full restart can reduce the offset.
/// Even the final byte is not evidence of publication.
#[derive(Clone, Copy, Debug)]
pub struct Progress<'a> {
    pub path: &'a str,
    pub offset: u64,
    pub total_bytes: u64,
}

pub struct ModelScope {
    http: Http,
    parallelism: usize,
}

impl ModelScope {
    /// File concurrency is bounded per transfer. The caller bounds active models.
    pub fn new(parallelism: usize) -> Result<Self> {
        if !(1..=16).contains(&parallelism) {
            return Err(Error::Concurrency);
        }
        Ok(Self {
            http: Http::new()?,
            parallelism,
        })
    }

    /// Resolve master once and persist the full manifest in a private 0700 cache.
    pub async fn resolve(&self, root: &Path, repository: &str) -> Result<Pin> {
        let manifest = self.http.resolve(repository).await?;
        let root = root.to_owned();
        blocking(move || Cache::store(&root, &manifest)).await
    }

    /// Resume a pin without resolving master. Only verified snapshots yield paths.
    pub async fn download(
        &self,
        root: &Path,
        pin: &Pin,
        progress: impl Fn(Progress<'_>) + Sync,
    ) -> Result<Published> {
        self.download_with_budget(root, pin, progress, |_| Ok(()))
            .await
    }

    /// Admit a transfer under the snapshot lock. Keep the caller's reservation
    /// alive through publication and release it on error or cancellation.
    pub async fn download_with_budget<G: Send + 'static>(
        &self,
        root: &Path,
        pin: &Pin,
        progress: impl Fn(Progress<'_>) + Sync,
        reserve: impl FnOnce(u64) -> Result<G> + Send + 'static,
    ) -> Result<Published> {
        let (root, identity) = (root.to_owned(), pin.clone());
        let (cache, _reservation) = blocking(move || {
            let cache = Cache::open(&root, &identity)?;
            let reservation = reserve(cache.remaining_bytes()?)?;
            Ok((cache, reservation))
        })
        .await?;
        let total_bytes = cache.manifest.size()?;
        let files = cache.manifest.files.len();
        let reused = cache.published;
        if !reused {
            stream::iter(cache.manifest.files.iter().map(Ok))
                .try_for_each_concurrent(self.parallelism, |file| {
                    self.http.transfer(&cache, file, total_bytes, &progress)
                })
                .await?;
        }
        let directory = cache.finish().await?;
        Ok(Published {
            directory,
            size: total_bytes,
            files,
            reused,
        })
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| Error::Task)?
}
