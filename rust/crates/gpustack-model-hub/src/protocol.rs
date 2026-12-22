use std::time::Duration;

use reqwest::{
    Client, Response,
    header::{ACCEPT_ENCODING, RANGE},
    redirect, retry,
};
use serde::{Deserialize, de::DeserializeOwned};
use url::Url;

use crate::{
    Error, Result,
    manifest::{self, MAX_METADATA, Manifest, RemoteEntry},
};

#[cfg(test)]
pub type Stub = Box<
    dyn Fn(reqwest::Request) -> futures_util::future::BoxFuture<'static, Result<Response>>
        + Send
        + Sync,
>;

pub struct Http {
    client: Client,
    #[cfg(test)]
    pub stub: Option<Stub>,
}

fn allowed_redirect(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && url.domain().is_some_and(|host| {
            host == "modelscope.cn"
                || host.ends_with(".modelscope.cn")
                || host.ends_with(".aliyuncs.com")
        })
}

impl Http {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(60))
            .user_agent(concat!("gpustack-model-hub/", env!("CARGO_PKG_VERSION")))
            .referer(false)
            .retry(retry::never())
            .redirect(redirect::Policy::custom(|attempt| {
                if attempt.previous().len() <= 5 && allowed_redirect(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .map_err(|_| Error::Transport)?;
        Ok(Self {
            client,
            #[cfg(test)]
            stub: None,
        })
    }

    pub async fn get(&self, url: &Url, offset: u64) -> Result<Response> {
        let mut request = self
            .client
            .get(url.clone())
            .header(ACCEPT_ENCODING, "identity");
        if offset != 0 {
            request = request.header(RANGE, format!("bytes={offset}-"));
        }
        let request = request.build().map_err(|_| Error::Transport)?;
        // Never expose a signed CDN URL or user-controlled response body in errors.
        #[cfg(not(test))]
        let response = self
            .client
            .execute(request)
            .await
            .map_err(|_| Error::Transport)?;
        #[cfg(test)]
        let response = self.stub.as_ref().expect("tests require a transport stub")(request).await?;
        match response.status().as_u16() {
            200 | 206 => Ok(response),
            status => Err(Error::Status(status)),
        }
    }

    async fn metadata<T: DeserializeOwned>(&self, url: &Url) -> Result<T> {
        for attempt in 0.. {
            match self.read_metadata(url).await {
                Ok(bytes) => {
                    let envelope: Envelope<T> =
                        serde_json::from_slice(&bytes).map_err(|_| Error::Metadata)?;
                    if envelope.code != 200 || envelope.success == Some(false) {
                        return Err(Error::Metadata);
                    }
                    return Ok(envelope.data);
                }
                Err(error) => retry_after(error, attempt).await?,
            }
        }
        unreachable!()
    }

    async fn read_metadata(&self, url: &Url) -> Result<Vec<u8>> {
        let mut response = self.get(url, 0).await?;
        if response.status() != 200 || response.headers().contains_key("content-range") {
            return Err(Error::Metadata);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Transport)? {
            if chunk.len() > MAX_METADATA - body.len() {
                return Err(Error::Metadata);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    pub async fn resolve(&self, repository: &str) -> Result<Manifest> {
        manifest::validate_repository(repository)?;
        let mut url = endpoint(repository, "commits")?;
        url.query_pairs_mut().extend_pairs([
            ("Ref", "master"),
            ("PageNumber", "1"),
            ("PageSize", "1"),
        ]);
        let history: History = self.metadata(&url).await?;
        let [head] = history.commit.as_slice() else {
            return Err(Error::Metadata);
        };
        manifest::validate_commit(&head.id)?;
        // A file's last-change revision may predate the repository head.
        let mut url = endpoint(repository, "repo/files")?;
        url.query_pairs_mut()
            .extend_pairs([("Revision", head.id.as_str()), ("Recursive", "True")]);
        let files = match self.metadata(&url).await? {
            Listing::Wrapped {
                files,
                total_count,
                has_more,
            } => {
                if has_more == Some(true) || total_count.is_some_and(|n| n != files.len()) {
                    return Err(Error::Metadata);
                }
                files
            }
            Listing::Flat(files) => files,
        };
        Manifest::from_listing(repository, head.id.clone(), files)
    }
}

pub fn endpoint(repository: &str, resource: &str) -> Result<Url> {
    Url::parse(&format!(
        "https://modelscope.cn/api/v1/models/{repository}/{resource}"
    ))
    .map_err(|_| Error::Repository)
}

pub async fn retry_after(error: Error, attempt: usize) -> Result<()> {
    if attempt >= 2
        || !matches!(
            error,
            Error::Transport | Error::Status(408 | 429 | 500..=599)
        )
    {
        return Err(error);
    }
    tokio::time::sleep(Duration::from_millis(250 << attempt)).await;
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Envelope<T> {
    code: u16,
    success: Option<bool>,
    data: T,
}

#[derive(Deserialize)]
struct History {
    #[serde(rename = "Commit")]
    commit: Vec<Commit>,
}

#[derive(Deserialize)]
struct Commit {
    #[serde(rename = "Id")]
    id: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Listing {
    Wrapped {
        #[serde(rename = "Files")]
        files: Vec<RemoteEntry>,
        #[serde(rename = "TotalCount")]
        total_count: Option<usize>,
        #[serde(rename = "HasMore")]
        has_more: Option<bool>,
    },
    Flat(Vec<RemoteEntry>),
}

#[test]
fn redirects_are_restricted_to_https_delivery_hosts() {
    for (url, expected) in [
        ("https://www.modelscope.cn/", true),
        ("https://bucket.oss-cn-beijing.aliyuncs.com/", true),
        ("https://modelscope.cn.example.org/", false),
        ("https://127.0.0.1/", false),
        ("http://www.modelscope.cn/", false),
        ("https://user@modelscope.cn/", false),
    ] {
        assert_eq!(allowed_redirect(&Url::parse(url).unwrap()), expected);
    }
}
