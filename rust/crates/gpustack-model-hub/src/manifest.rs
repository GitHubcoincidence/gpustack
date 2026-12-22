use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Error, Pin, Result};

pub(crate) const MAX_METADATA: usize = 16 * 1024 * 1024;

pub fn validate_repository(id: &str) -> Result<()> {
    let valid = |s: &str| {
        (1..=255).contains(&s.len())
            && !matches!(s, "." | "..")
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    };
    match id.split_once('/') {
        Some((org, name)) if valid(org) && valid(name) => Ok(()),
        _ => Err(Error::Repository),
    }
}

fn hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn validate_commit(value: &str) -> Result<()> {
    if !hex(value, 40) {
        return Err(Error::Metadata);
    }
    Ok(())
}

fn validate_path(path: &str) -> Result<()> {
    if path.len() > 4095
        || path.contains(['\\', ':'])
        || path.chars().any(char::is_control)
        || path.split('/').count() > 64
        || path
            .split('/')
            .any(|part| part.len() > 255 || matches!(part, "" | "." | ".."))
    {
        return Err(Error::Path);
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub repository: String,
    pub commit: String,
    pub files: Vec<Entry>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct RemoteEntry {
    path: String,
    #[serde(rename = "Type")]
    kind: String,
    size: Option<u64>,
    sha256: Option<String>,
}

impl Manifest {
    pub fn from_listing(
        repository: &str,
        commit: String,
        listing: Vec<RemoteEntry>,
    ) -> Result<Self> {
        let mut files = Vec::new();
        let mut seen = BTreeSet::new();
        for item in listing {
            validate_path(&item.path)?;
            if !seen.insert(item.path.clone()) {
                return Err(Error::Path);
            }
            match item.kind.as_str() {
                "tree" => continue,
                "blob" => files.push(Entry {
                    path: item.path,
                    size: item.size.ok_or(Error::Metadata)?,
                    sha256: item.sha256.ok_or(Error::Metadata)?.to_ascii_lowercase(),
                }),
                _ => return Err(Error::Metadata),
            }
        }
        files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let manifest = Self {
            repository: repository.to_owned(),
            commit,
            files,
        };
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn size(&self) -> Result<u64> {
        self.files.iter().try_fold(0u64, |total, f| {
            total
                .checked_add(f.size)
                .filter(|&n| n <= i64::MAX as u64)
                .ok_or(Error::Length)
        })
    }

    pub fn validate(&self) -> Result<()> {
        validate_repository(&self.repository)?;
        validate_commit(&self.commit)?;
        if self.files.is_empty() {
            return Err(Error::Metadata);
        }
        self.size()?;
        // Sorted paths allow a single pass over duplicates and file/directory collisions.
        let mut seen = BTreeSet::new();
        for f in &self.files {
            validate_path(&f.path)?;
            if !hex(&f.sha256, 64) {
                return Err(Error::Metadata);
            }
            let path = f.path.as_str();
            if seen.last().is_some_and(|&last| last >= path)
                || path
                    .match_indices('/')
                    .any(|(i, _)| seen.contains(&path[..i]))
            {
                return Err(Error::Path);
            }
            seen.insert(path);
        }
        Ok(())
    }

    pub fn pin(&self, bytes: &[u8]) -> Pin {
        Pin {
            repository: self.repository.clone(),
            commit: self.commit.clone(),
            manifest_sha256: format!("{:x}", Sha256::digest(bytes)),
        }
    }
}

impl Pin {
    pub(crate) fn key(&self) -> Result<String> {
        validate_repository(&self.repository)?;
        validate_commit(&self.commit)?;
        if !hex(&self.manifest_sha256, 64) {
            return Err(Error::Cache);
        }
        // This name is independent of the listing: a different manifest at the
        // same immutable revision must conflict, never select a different cache.
        let identity = format!("model_scope\0{}\0{}", self.repository, self.commit);
        Ok(format!("ms-{:x}", Sha256::digest(identity)))
    }
}
