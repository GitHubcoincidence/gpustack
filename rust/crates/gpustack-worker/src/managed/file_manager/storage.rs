//! Private task pins and per-process admission for concurrent snapshots.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use gpustack_model_hub::{Error, Pin};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::remote::Job;

const MAX_RECORD: u64 = 8192;
const DISK_MARGIN: u64 = 64 * 1024 * 1024;

#[derive(Clone)]
pub(super) struct Store {
    managed: PathBuf,
    worker: String,
}

#[derive(Clone)]
pub(super) struct Task {
    pub root: PathBuf,
    pub pin: Option<Pin>,
    record: PathBuf,
    identity: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    identity: String,
    pin: Pin,
}

fn digest(input: &[u8]) -> String {
    format!("{:x}", Sha256::digest(input))
}

fn private(path: &Path) -> Result<(), Error> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir()
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Err(Error::Cache);
    }
    Ok(())
}

fn child(parent: &Path, name: &str, create: bool) -> Result<PathBuf, Error> {
    let path = parent.join(name);
    if create {
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => File::open(parent)?.sync_all()?,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error.into()),
        }
    }
    private(&path)?;
    Ok(path)
}

impl Store {
    pub fn new(data_dir: &Path, server: &str, uuid: &str) -> Self {
        Self {
            managed: data_dir.join("managed"),
            worker: digest(format!("{server}\0{uuid}").as_bytes()),
        }
    }

    pub async fn load(&self, job: &Job) -> Result<Task, Error> {
        self.lookup(job, true).await
    }

    pub async fn lookup(&self, job: &Job, create: bool) -> Result<Task, Error> {
        let store = self.clone();
        let job = job.clone();
        tokio::task::spawn_blocking(move || store.open(&job, create))
            .await
            .map_err(|_| Error::Task)?
    }

    fn open(&self, job: &Job, create: bool) -> Result<Task, Error> {
        if !self.managed.is_absolute() || self.managed.canonicalize()? != self.managed {
            return Err(Error::Cache);
        }
        private(&self.managed)?;
        let base = child(&self.managed, "model-scope", create)?;
        let scope = digest(
            &serde_json::to_vec(&(&self.worker, job.worker, job.owner, job.cluster))
                .map_err(|_| Error::Cache)?,
        );
        let root = child(&base, &scope, create)?;
        // The stable resource identity survives reset. A new resource with a
        // different creation time must resolve master independently.
        let identity = digest(
            &serde_json::to_vec(&(&scope, job.id, &job.created, &job.repo))
                .map_err(|_| Error::Cache)?,
        );
        let record = root.join(format!("task-{identity}.json"));
        let pin = match OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&record)
        {
            Ok(file) => {
                let meta = file.metadata()?;
                if !meta.is_file()
                    || meta.nlink() != 1
                    || meta.uid() != rustix::process::geteuid().as_raw()
                    || meta.mode() & 0o077 != 0
                    || meta.len() > MAX_RECORD
                {
                    return Err(Error::Cache);
                }
                let data: Record =
                    serde_json::from_reader(file.take(MAX_RECORD + 1)).map_err(|_| Error::Cache)?;
                if data.identity != identity || data.pin.repository != job.repo {
                    return Err(Error::Cache);
                }
                Some(data.pin)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        Ok(Task {
            root,
            pin,
            record,
            identity,
        })
    }
}

impl Task {
    pub async fn persist(&self, pin: &Pin) -> Result<(), Error> {
        let task = self.clone();
        let pin = pin.clone();
        tokio::task::spawn_blocking(move || {
            private(&task.root)?;
            let mut temp = tempfile::NamedTempFile::new_in(&task.root)?;
            let record = Record {
                identity: task.identity,
                pin,
            };
            let bytes = serde_json::to_vec(&record).map_err(|_| Error::Cache)?;
            temp.write_all(&bytes)?;
            temp.as_file().sync_all()?;
            temp.persist_noclobber(task.record)
                .map_err(|err| Error::Io(err.error))?;
            File::open(task.root)?.sync_all()?;
            Ok(())
        })
        .await
        .map_err(|_| Error::Task)?
    }
}

#[derive(Clone, Default)]
pub(super) struct Budget(Arc<Mutex<u64>>);

pub(super) struct Reservation(Budget, u64);

impl Budget {
    pub fn reserve(&self, root: &Path, bytes: u64) -> Result<Reservation, Error> {
        let stats = rustix::fs::statvfs(root)?;
        let block = if stats.f_frsize == 0 {
            stats.f_bsize
        } else {
            stats.f_frsize
        };
        self.admit(stats.f_bavail.saturating_mul(block), bytes)
    }

    // Conservative admission counts each active transfer's original reservation.
    // Filesystem writes can still fail if other processes consume free space.
    fn admit(&self, free: u64, bytes: u64) -> Result<Reservation, Error> {
        let mut active = self.0.lock().expect("disk budget");
        if bytes > free.saturating_sub(DISK_MARGIN).saturating_sub(*active) {
            return Err(Error::InsufficientSpace);
        }
        *active += bytes;
        Ok(Reservation(self.clone(), bytes))
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        *self.0.0.lock().expect("disk budget") -= self.1;
    }
}

#[test]
fn admission_reserves_remaining_bytes_until_release_and_allows_cache_hits() {
    let budget = Budget::default();
    let first = budget.admit(DISK_MARGIN + 100, 80).unwrap();
    assert!(matches!(
        budget.admit(DISK_MARGIN + 100, 21),
        Err(Error::InsufficientSpace)
    ));
    drop(first);
    let _next = budget.admit(DISK_MARGIN + 100, 100).unwrap();
    assert!(budget.admit(0, 0).is_ok());
}
