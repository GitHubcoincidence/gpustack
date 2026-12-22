use reqwest::{
    Response,
    header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_RANGE, HeaderName},
};
use tokio::{
    fs::File,
    io::{AsyncSeekExt, AsyncWriteExt, SeekFrom},
};
use url::Url;

use crate::{
    Error, Progress, Result,
    cache::Cache,
    manifest::Entry,
    protocol::{Http, endpoint, retry_after},
};

impl Http {
    pub async fn transfer(
        &self,
        cache: &Cache,
        entry: &Entry,
        total_bytes: u64,
        progress: &(impl Fn(Progress<'_>) + Sync),
    ) -> Result<()> {
        let manifest = &cache.manifest;
        let mut url = endpoint(&manifest.repository, "repo")?;
        url.query_pairs_mut().extend_pairs([
            ("Revision", manifest.commit.as_str()),
            ("FilePath", entry.path.as_str()),
        ]);
        let mut file = File::from_std(cache.stage(&entry.path).await?);
        let report = |offset| {
            progress(Progress {
                path: &entry.path,
                offset,
                total_bytes,
            })
        };
        for attempt in 0.. {
            let offset = file.seek(SeekFrom::End(0)).await?;
            report(offset);
            if offset > entry.size {
                return Err(Error::Length);
            }
            // This also covers empty files. Length is only a transfer shortcut;
            // the complete tree is always hashed before first use and reuse.
            if offset == entry.size {
                file.sync_all().await?;
                return Ok(());
            }
            let result = self
                .receive(&url, &mut file, offset, entry.size, &report)
                .await;
            file.flush().await?;
            match result {
                Ok(()) => {
                    file.sync_all().await?;
                    return Ok(());
                }
                Err(error) => retry_after(error, attempt).await?,
            }
        }
        unreachable!()
    }

    async fn receive(
        &self,
        url: &Url,
        file: &mut File,
        offset: u64,
        size: u64,
        report: &impl Fn(u64),
    ) -> Result<()> {
        let mut response = self.get(url, offset).await?;
        let mut written = start_offset(&response, offset, size)?;
        // Only a validated full response may replace the existing prefix.
        if written != offset {
            file.set_len(0).await?;
            file.rewind().await?;
            report(0);
        }
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Transport)? {
            if chunk.len() as u64 > size - written {
                return Err(Error::Length);
            }
            file.write_all(&chunk).await?;
            written += chunk.len() as u64;
            report(written);
        }
        if written != size {
            return Err(Error::Length);
        }
        Ok(())
    }
}

fn single(response: &Response, name: HeaderName) -> Result<Option<&str>> {
    let mut values = response.headers().get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(Error::Range);
    }
    first
        .map(|v| v.to_str().map_err(|_| Error::Range))
        .transpose()
}

fn start_offset(response: &Response, offset: u64, size: u64) -> Result<u64> {
    if single(response, CONTENT_ENCODING)?.is_some_and(|v| !v.eq_ignore_ascii_case("identity")) {
        return Err(Error::Range);
    }
    let start = match (response.status().as_u16(), single(response, CONTENT_RANGE)?) {
        (200, None) => 0,
        (206, Some(range))
            if offset != 0 && range == format!("bytes {offset}-{}/{size}", size - 1) =>
        {
            offset
        }
        _ => return Err(Error::Range),
    };
    if single(response, CONTENT_LENGTH)?.is_some_and(|v| v.parse::<u64>() != Ok(size - start)) {
        return Err(Error::Length);
    }
    Ok(start)
}
