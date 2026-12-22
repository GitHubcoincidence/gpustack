use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{File, Permissions},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
};

use rustix::{
    fs::{Dir, FlockOperation, Mode, OFlags, RenameFlags, flock, mkdirat, openat, renameat_with},
    io::Errno,
    process::geteuid,
};
use sha2::{Digest, Sha256};

use crate::{
    Error, Pin, Result, blocking,
    manifest::{Entry, MAX_METADATA, Manifest},
};

#[derive(PartialEq, Eq)]
struct Stamp {
    dev: u64,
    inode: u64,
    length: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl Stamp {
    fn read(file: &File) -> Result<Self> {
        let meta = file.metadata()?;
        Ok(Self {
            dev: meta.dev(),
            inode: meta.ino(),
            length: meta.len(),
            modified: (meta.mtime(), meta.mtime_nsec()),
            changed: (meta.ctime(), meta.ctime_nsec()),
        })
    }
}

/// An in-memory digest memo bound to one pin and one published tree.
pub struct VerifiedSnapshot {
    pin: Pin,
    directory: PathBuf,
    size: u64,
    stamps: BTreeMap<String, Stamp>,
}

impl VerifiedSnapshot {
    pub fn directory(&self) -> &Path {
        &self.directory
    }
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// Check the published tree without creating, downloading or promoting files.
/// Reopen every path on each pass, rehashing only objects whose identity changed.
pub async fn verify_published(
    root: &Path,
    pin: &Pin,
    previous: Option<std::sync::Arc<VerifiedSnapshot>>,
) -> Result<VerifiedSnapshot> {
    let (root, pin) = (root.to_owned(), pin.clone());
    blocking(move || {
        let cache = Cache::open(&root, &pin)?;
        if !cache.published {
            return Err(Error::Cache);
        }
        let directory = cache.path.join("model");
        let prior = previous
            .as_deref()
            .filter(|p| p.pin == pin && p.directory == directory);
        let stamps = cache.verify(prior)?;
        cache.check_location("model")?;
        load(&cache.snapshot, &pin)?;
        Ok(VerifiedSnapshot {
            pin,
            directory,
            size: cache.manifest.size()?,
            stamps,
        })
    })
    .await
}

pub struct Cache {
    pub manifest: Manifest,
    pub published: bool,
    path: PathBuf,
    pin: Pin,
    snapshot: File,
    tree: File,
}

impl From<Errno> for Error {
    fn from(e: Errno) -> Self {
        Self::Io(e.into())
    }
}

fn lock(file: &File) -> Result<()> {
    match flock(file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(()),
        Err(Errno::AGAIN) => Err(Error::Busy),
        Err(e) => Err(e.into()),
    }
}

fn private_directory(dir: File) -> Result<File> {
    let meta = dir.metadata()?;
    if !meta.is_dir() || meta.uid() != geteuid().as_raw() || meta.mode() & 0o077 != 0 {
        return Err(Error::Cache);
    }
    Ok(dir)
}

fn same_directory(original: &File, current: &File) -> Result<()> {
    let a = original.metadata()?;
    let b = current.metadata()?;
    if (a.dev(), a.ino()) != (b.dev(), b.ino()) {
        return Err(Error::Cache);
    }
    Ok(())
}

fn root_dir(root: &Path) -> Result<File> {
    if !root.is_absolute() || root.canonicalize()? != root {
        return Err(Error::Cache);
    }
    private_directory(File::open(root)?)
}

// Every untrusted component is opened relative to its pinned parent. A
// pre-existing symlink must never turn a resume or verification into an escape.
fn child(parent: &File, name: &str, create: bool) -> Result<File> {
    if create {
        match mkdirat(parent, name, Mode::RWXU) {
            Ok(()) => parent.sync_all()?,
            Err(Errno::EXIST) => (),
            Err(e) => return Err(e.into()),
        }
    }
    let dir = openat(
        parent,
        name,
        OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    private_directory(dir.into())
}

fn regular(parent: &File, name: &str, access: OFlags) -> Result<File> {
    let file = File::from(openat(
        parent,
        name,
        access | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY,
        Mode::RUSR | Mode::WUSR,
    )?);
    let meta = file.metadata()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.uid() != geteuid().as_raw()
        || meta.mode() & 0o022 != 0
    {
        return Err(Error::Cache);
    }
    Ok(file)
}

fn names(dir: &File) -> Result<BTreeSet<String>> {
    let mut result = BTreeSet::new();
    for entry in Dir::read_from(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_str().map_err(|_| Error::Cache)?;
        if !matches!(name, "." | "..") {
            result.insert(name.to_owned());
        }
    }
    Ok(result)
}

fn load(dir: &File, pin: &Pin) -> Result<Manifest> {
    let mut bytes = Vec::new();
    regular(dir, "manifest.json", OFlags::RDONLY)?
        .take(MAX_METADATA as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_METADATA {
        return Err(Error::Cache);
    }
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|_| Error::Cache)?;
    if manifest.pin(&bytes) != *pin {
        return Err(Error::Cache);
    }
    manifest.validate()?;
    Ok(manifest)
}

impl Cache {
    pub fn store(root: &Path, manifest: &Manifest) -> Result<Pin> {
        let base = root_dir(root)?;
        let bytes = serde_json::to_vec(manifest).map_err(|_| Error::Metadata)?;
        if bytes.len() > MAX_METADATA {
            return Err(Error::Metadata);
        }
        let pin = manifest.pin(&bytes);
        let key = pin.key()?;
        // Install the manifest and its empty staging area as one unit. Never
        // adopt an unrelated directory just because its name matches a pin.
        let tmp = tempfile::Builder::new()
            .prefix(".pin-")
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in(root)?;
        let dir = private_directory(File::open(tmp.path())?)?;
        let mut file = regular(
            &dir,
            "manifest.json",
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL,
        )?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        child(&dir, "partial", true)?;
        match renameat_with(
            &base,
            tmp.path().file_name().ok_or(Error::Cache)?,
            &base,
            &key,
            RenameFlags::NOREPLACE,
        ) {
            Ok(()) => {
                let _ = tmp.keep();
                base.sync_all()?;
            }
            Err(Errno::EXIST) => {
                load(&child(&base, &key, false)?, &pin)?;
            }
            Err(e) => return Err(e.into()),
        }
        Ok(pin)
    }

    pub fn open(root: &Path, pin: &Pin) -> Result<Self> {
        let key = pin.key()?;
        let snapshot = child(&root_dir(root)?, &key, false)?;
        lock(&snapshot)?;
        let manifest = load(&snapshot, pin)?;
        let entries = names(&snapshot)?;
        let published = entries.contains("model");
        let name = if published { "model" } else { "partial" };
        if entries.len() != 2 || !entries.contains(name) {
            return Err(Error::Cache);
        }
        let tree = child(&snapshot, name, false)?;
        Ok(Self {
            manifest,
            published,
            path: root.join(key),
            pin: pin.clone(),
            snapshot,
            tree,
        })
    }

    pub fn remaining_bytes(&self) -> Result<u64> {
        if self.published {
            return Ok(0);
        }
        let mut remaining = self.manifest.size()?;
        for entry in &self.manifest.files {
            let existing = || -> Result<u64> {
                let mut components = entry.path.split('/');
                let name = components.next_back().ok_or(Error::Path)?;
                let mut dir = self.tree.try_clone()?;
                for component in components {
                    dir = child(&dir, component, false)?;
                }
                Ok(regular(&dir, name, OFlags::RDONLY)?.metadata()?.len())
            };
            match existing() {
                Ok(length) if length <= entry.size => remaining -= length,
                Ok(_) => return Err(Error::Length),
                Err(Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => return Err(error),
            }
        }
        Ok(remaining)
    }

    pub async fn stage(&self, path: &str) -> Result<File> {
        let mut dir = self.tree.try_clone()?;
        let path = path.to_owned();
        blocking(move || {
            let mut components = path.split('/');
            let leaf = components.next_back().ok_or(Error::Path)?;
            for component in components {
                dir = child(&dir, component, true)?;
            }
            let file = regular(&dir, leaf, OFlags::RDWR | OFlags::CREATE)?;
            // A cancelled async write may still hold its descriptor in Tokio's
            // blocking pool. Do not let a new transfer race that write.
            lock(&file)?;
            dir.sync_all()?;
            Ok(file)
        })
        .await
    }

    pub async fn finish(self) -> Result<PathBuf> {
        let cache = blocking(move || {
            self.verify(None)?;
            // The pinned descriptors protect I/O, but the runtime receives a
            // pathname. Reject a replacement of either directory or the pin.
            self.check_location(if self.published { "model" } else { "partial" })?;
            load(&self.snapshot, &self.pin)?;
            Ok(self)
        })
        .await?;
        // Keep publication out of the detached verification job so dropping
        // the future during a long hash pass cannot publish a partial result.
        if !cache.published {
            renameat_with(
                &cache.snapshot,
                "partial",
                &cache.snapshot,
                "model",
                RenameFlags::NOREPLACE,
            )?;
            return blocking(move || {
                cache.snapshot.sync_all()?;
                cache.check_location("model")?;
                Ok(cache.path.join("model"))
            })
            .await;
        }
        Ok(cache.path.join("model"))
    }

    fn check_location(&self, name: &str) -> Result<()> {
        let root = root_dir(self.path.parent().ok_or(Error::Cache)?)?;
        same_directory(&self.snapshot, &child(&root, &self.pin.key()?, false)?)?;
        same_directory(&self.tree, &child(&self.snapshot, name, false)?)
    }

    fn verify(&self, previous: Option<&VerifiedSnapshot>) -> Result<BTreeMap<String, Stamp>> {
        // Match the entire tree, including extra files that a backend could load
        // implicitly. Never copy local cache metadata into the model directory.
        let mut expected = BTreeMap::new();
        for entry in &self.manifest.files {
            for (i, _) in entry.path.match_indices('/') {
                expected.insert(&entry.path[..i], None);
            }
            expected.insert(&entry.path, Some(entry));
        }
        let mut stamps = BTreeMap::new();
        self.check_tree(&self.tree, "", &mut expected, previous, &mut stamps)?;
        if !expected.is_empty() {
            return Err(Error::Cache);
        }
        Ok(stamps)
    }

    fn check_tree(
        &self,
        dir: &File,
        prefix: &str,
        expected: &mut BTreeMap<&str, Option<&Entry>>,
        previous: Option<&VerifiedSnapshot>,
        stamps: &mut BTreeMap<String, Stamp>,
    ) -> Result<()> {
        for name in names(dir)? {
            let path = format!("{prefix}{name}");
            let Some(entry) = expected.remove(path.as_str()).ok_or(Error::Cache)? else {
                self.check_tree(
                    &child(dir, &name, false)?,
                    &format!("{path}/"),
                    expected,
                    previous,
                    stamps,
                )?;
                continue;
            };
            let access = if self.published {
                OFlags::RDONLY
            } else {
                OFlags::RDWR
            };
            let mut file = regular(dir, &name, access)?;
            lock(&file)?;
            let stamp = Stamp::read(&file)?;
            if stamp.length != entry.size {
                return Err(Error::Length);
            }
            if previous.and_then(|p| p.stamps.get(&path)) == Some(&stamp) {
                stamps.insert(path, stamp);
                continue;
            }
            let mut hash = Sha256::new();
            std::io::copy(&mut file, &mut hash)?;
            if stamp != Stamp::read(&file)? {
                return Err(Error::Cache);
            }
            stamps.insert(path, stamp);
            if format!("{:x}", hash.finalize()) != entry.sha256 {
                // A published tree may be mounted by a live model. Discard bad
                // bytes only in staging so the next attempt can start cleanly.
                if !self.published {
                    file.set_len(0)?;
                    file.sync_all()?;
                }
                return Err(Error::Digest);
            }
        }
        Ok(())
    }
}
