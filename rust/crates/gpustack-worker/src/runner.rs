//! Runner selection contracts kept separate from image materialization.

use thiserror::Error;

use crate::accelerator::AcceleratorBackend;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerPlatform {
    pub os: String,
    pub architecture: String,
}

impl RunnerPlatform {
    pub fn host_linux() -> Result<Self, RunnerResolveError> {
        let architecture = match std::env::consts::ARCH {
            "x86_64" => "amd64",
            "aarch64" => "arm64",
            architecture => {
                return Err(RunnerResolveError::UnsupportedHostArchitecture(
                    architecture.to_owned(),
                ));
            }
        };
        Ok(Self {
            os: "linux".to_owned(),
            architecture: architecture.to_owned(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct RunnerResolveRequest<'a> {
    pub explicit_image: Option<&'a str>,
    pub accelerator_backend: &'a AcceleratorBackend,
    pub backend_variant: Option<&'a str>,
    pub runtime_version: Option<&'a str>,
    pub service: &'a str,
    pub service_version: Option<&'a str>,
    pub platform: RunnerPlatform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerSource {
    Explicit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerCandidate {
    pub image: String,
    pub source: RunnerSource,
    pub service_version: Option<String>,
    pub platform: RunnerPlatform,
}

pub trait RunnerResolver: Send + Sync {
    fn resolve(
        &self,
        request: &RunnerResolveRequest<'_>,
    ) -> Result<RunnerCandidate, RunnerResolveError>;
}

#[derive(Debug, Default)]
pub struct ExplicitRunnerResolver;

impl RunnerResolver for ExplicitRunnerResolver {
    fn resolve(
        &self,
        request: &RunnerResolveRequest<'_>,
    ) -> Result<RunnerCandidate, RunnerResolveError> {
        if request.service.trim().is_empty() {
            return Err(RunnerResolveError::InvalidService);
        }
        let image = request
            .explicit_image
            .ok_or(RunnerResolveError::MissingExplicitImage)?;
        require_immutable_digest(image)?;
        Ok(RunnerCandidate {
            image: image.to_owned(),
            source: RunnerSource::Explicit,
            service_version: request.service_version.map(str::to_owned),
            platform: request.platform.clone(),
        })
    }
}

pub fn require_immutable_digest(image: &str) -> Result<(), RunnerResolveError> {
    if image.trim() != image || image.chars().any(char::is_control) {
        return Err(RunnerResolveError::InvalidImage);
    }
    let digest = image
        .rsplit_once("@sha256:")
        .map(|(_, digest)| digest)
        .or_else(|| image.strip_prefix("sha256:"));
    if digest.is_none_or(|digest| {
        digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    }) {
        return Err(RunnerResolveError::InvalidImage);
    }
    Ok(())
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RunnerResolveError {
    #[error("Runner resolution requires an explicit image in the current stage")]
    MissingExplicitImage,
    #[error("Runner image must use an immutable SHA-256 digest")]
    InvalidImage,
    #[error("Runner service must be non-empty")]
    InvalidService,
    #[error("Runner platform does not support host architecture {0}")]
    UnsupportedHostArchitecture(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMAGE: &str =
        "runner@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn request<'a>(
        backend: &'a AcceleratorBackend,
        explicit_image: Option<&'a str>,
    ) -> RunnerResolveRequest<'a> {
        RunnerResolveRequest {
            explicit_image,
            accelerator_backend: backend,
            backend_variant: None,
            runtime_version: Some("13.0"),
            service: "vllm",
            service_version: None,
            platform: RunnerPlatform {
                os: "linux".to_owned(),
                architecture: "amd64".to_owned(),
            },
        }
    }

    #[test]
    fn explicit_resolution_preserves_the_existing_digest() {
        let backend = AcceleratorBackend::cuda();
        let candidate = ExplicitRunnerResolver
            .resolve(&request(&backend, Some(IMAGE)))
            .expect("explicit Runner");

        assert_eq!(candidate.image, IMAGE);
        assert_eq!(candidate.source, RunnerSource::Explicit);
        assert_eq!(candidate.platform.architecture, "amd64");
    }

    #[test]
    fn explicit_resolution_accepts_a_local_immutable_image_id() {
        let backend = AcceleratorBackend::dtk();
        let image_id = format!("sha256:{}", "b".repeat(64));

        let candidate = ExplicitRunnerResolver
            .resolve(&request(&backend, Some(&image_id)))
            .expect("explicit local Runner");

        assert_eq!(candidate.image, image_id);
        assert_eq!(candidate.source, RunnerSource::Explicit);
    }

    #[test]
    fn explicit_resolution_fails_closed_without_an_immutable_image() {
        let backend = AcceleratorBackend::cuda();
        assert_eq!(
            ExplicitRunnerResolver.resolve(&request(&backend, None)),
            Err(RunnerResolveError::MissingExplicitImage)
        );
        assert_eq!(
            ExplicitRunnerResolver.resolve(&request(&backend, Some("runner:latest"))),
            Err(RunnerResolveError::InvalidImage)
        );
        assert_eq!(
            ExplicitRunnerResolver.resolve(&request(&backend, Some("sha256:short"))),
            Err(RunnerResolveError::InvalidImage)
        );
    }
}
