//! Endpoint orchestration for the GPUStack v2.2.3 Worker control plane.

use std::{collections::HashSet, time::Duration};

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use url::Url;

use crate::{
    ClientError, SecretToken,
    http::{ByteStream, HttpRequest, HttpResponse, Method, StreamResponse, Transport},
    types::{
        ErrorResponse, ModelCreate, ModelFileCreate, ModelFilePublic, ModelFileUpdate,
        ModelInstancePublic, ModelInstanceUpdate, ModelPublic, Paginated, ServerVersion,
        WorkerCreate, WorkerPublic, WorkerRegistrationPublic, WorkerStatusReport, WorkerUpdate,
    },
    watch::WatchConnection,
};

const JSON_CONTENT_TYPE: &str = "application/json";
const EVENT_STREAM_CONTENT_TYPE: &str = "text/event-stream";
const OCTET_STREAM_CONTENT_TYPE: &str = "application/octet-stream";
const MAX_ERROR_PREVIEW_CHARS: usize = 1024;
const BUFFERED_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Typed GPUStack client with a replaceable transport for offline contract tests.
pub struct ServerClient<T> {
    base_url: Url,
    transport: T,
    buffered_timeout: Duration,
}

pub enum InferenceResponse {
    Buffered(Value),
    Streaming(ByteStream),
}

impl<T: Transport> ServerClient<T> {
    pub fn new(base_url: Url, transport: T) -> Result<Self, ClientError> {
        validate_base_url(&base_url)?;
        Ok(Self {
            base_url,
            transport,
            buffered_timeout: BUFFERED_REQUEST_TIMEOUT,
        })
    }

    pub fn with_timeout(
        base_url: Url,
        transport: T,
        buffered_timeout: Duration,
    ) -> Result<Self, ClientError> {
        validate_base_url(&base_url)?;
        Ok(Self {
            base_url,
            transport,
            buffered_timeout,
        })
    }

    pub async fn version(&self) -> Result<ServerVersion, ClientError> {
        let response = self
            .transport
            .execute(self.request(Method::Get, "version", None, None, JSON_CONTENT_TYPE)?)
            .await?;
        self.decode_json(response, "Server version", None)
    }

    pub async fn register(
        &self,
        registration_token: &SecretToken,
        worker: &WorkerCreate,
    ) -> Result<WorkerRegistrationPublic, ClientError> {
        let body = encode_json(worker, "Worker registration request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                "v2/workers",
                Some(registration_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(
            response,
            "Worker registration response",
            Some(registration_token),
        )
    }

    pub async fn me(&self, worker_token: &SecretToken) -> Result<WorkerPublic, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                "v2/workers?me=true",
                Some(worker_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        let mut workers: Paginated<WorkerPublic> =
            self.decode_json(response, "current Worker response", Some(worker_token))?;
        if workers.items.len() != 1 {
            return Err(ClientError::Contract(format!(
                "expected exactly one current Worker, got {}",
                workers.items.len()
            )));
        }
        Ok(workers.items.remove(0))
    }

    pub async fn heartbeat(&self, worker_token: &SecretToken) -> Result<(), ClientError> {
        let body = b"{}".to_vec();
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                "v2/worker-heartbeat",
                Some(worker_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.expect_no_content(response, "Worker heartbeat", worker_token)
    }

    pub async fn report_status(
        &self,
        worker_token: &SecretToken,
        status: &WorkerStatusReport,
    ) -> Result<(), ClientError> {
        let body = encode_json(status, "Worker status request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                "v2/worker-status",
                Some(worker_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.expect_no_content(response, "Worker status", worker_token)
    }

    pub async fn list_models(
        &self,
        worker_token: &SecretToken,
    ) -> Result<Paginated<ModelPublic>, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                "v2/models?page=-1",
                Some(worker_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Model full sync", Some(worker_token))
    }

    pub async fn list_inference_models(
        &self,
        operator_token: &SecretToken,
    ) -> Result<Value, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                "v1/models",
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "OpenAI model list", Some(operator_token))
    }

    pub async fn chat_completions(
        &self,
        operator_token: &SecretToken,
        body: &Value,
        streaming: bool,
    ) -> Result<InferenceResponse, ClientError> {
        self.openai_inference(
            operator_token,
            "v1/chat/completions",
            "chat completion",
            body,
            streaming,
        )
        .await
    }

    pub async fn completions(
        &self,
        operator_token: &SecretToken,
        body: &Value,
        streaming: bool,
    ) -> Result<InferenceResponse, ClientError> {
        self.openai_inference(
            operator_token,
            "v1/completions",
            "completion",
            body,
            streaming,
        )
        .await
    }

    pub async fn embeddings(
        &self,
        operator_token: &SecretToken,
        body: &Value,
    ) -> Result<Value, ClientError> {
        let body = encode_json(body, "OpenAI embedding request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                "v1/embeddings",
                Some(operator_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "embedding response", Some(operator_token))
    }

    pub async fn model_instance_logs(
        &self,
        operator_token: &SecretToken,
        instance_id: i64,
        tail: i64,
        follow: bool,
        previous: bool,
    ) -> Result<ByteStream, ClientError> {
        let tail = tail.to_string();
        let query = encoded_query(&[
            ("tail", tail.as_str()),
            ("follow", if follow { "true" } else { "false" }),
            ("previous", if previous { "true" } else { "false" }),
        ]);
        let mut request = self.request(
            Method::Get,
            &format!("v2/model-instances/{instance_id}/logs?{query}"),
            Some(operator_token),
            None,
            OCTET_STREAM_CONTENT_TYPE,
        )?;
        if follow {
            request.timeout = None;
        }
        let response = self.transport.open_stream(request).await?;
        self.successful_stream(response, operator_token)
    }

    pub async fn search_models(
        &self,
        operator_token: &SecretToken,
        search: &str,
    ) -> Result<Paginated<ModelPublic>, ClientError> {
        let query = encoded_query(&[("page", "-1"), ("search", search)]);
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/models?{query}"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Model search response", Some(operator_token))
    }

    pub async fn get_model(
        &self,
        operator_token: &SecretToken,
        model_id: i64,
    ) -> Result<ModelPublic, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/models/{model_id}"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Model response", Some(operator_token))
    }

    pub async fn create_model(
        &self,
        operator_token: &SecretToken,
        model: &ModelCreate,
    ) -> Result<ModelPublic, ClientError> {
        match (
            model.source.0.as_str(),
            model.local_path.as_deref(),
            model.model_scope_model_id.as_deref(),
        ) {
            ("local_path", Some(path), None) if !path.is_empty() => {}
            ("model_scope", None, Some(id))
                if crate::types::is_model_scope_repository(id)
                    && model.cluster_id.is_some_and(|id| id > 0) => {}
            _ => {
                return Err(ClientError::Contract(
                    "invalid or mixed model create source".into(),
                ));
            }
        }
        let body = encode_json(model, "Model create request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                "v2/models",
                Some(operator_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        let created: ModelPublic =
            self.decode_json(response, "Model create response", Some(operator_token))?;
        if let Some(repository) = model.model_scope_model_id.as_deref()
            && (created.id <= 0
                || created.name != model.name
                || created.model_scope_repository().ok() != Some(repository)
                || created
                    .extensions
                    .get("cluster_id")
                    .and_then(|id| id.as_i64())
                    != model.cluster_id
                || created
                    .extensions
                    .get("owner_principal_id")
                    .and_then(|id| id.as_i64())
                    .is_none_or(|id| id <= 0)
                || created.backend.as_deref() != Some("vLLM")
                || !model
                    .categories
                    .iter()
                    .all(|c| created.categories.contains(c))
                || !model.backend_parameters.iter().all(|p| {
                    created
                        .backend_parameters
                        .as_ref()
                        .is_some_and(|args| args.contains(p))
                }))
        {
            return Err(ClientError::Contract(format!(
                "ModelScope creation response mismatch for model {}",
                created.id
            )));
        }
        Ok(created)
    }

    pub async fn delete_model(
        &self,
        operator_token: &SecretToken,
        model_id: i64,
    ) -> Result<(), ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Delete,
                &format!("v2/models/{model_id}"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.expect_success(response, operator_token)
    }

    pub async fn list_model_instances(
        &self,
        worker_token: &SecretToken,
    ) -> Result<Paginated<ModelInstancePublic>, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                "v2/model-instances?page=-1",
                Some(worker_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "ModelInstance full sync", Some(worker_token))
    }

    pub async fn list_model_instances_for_model(
        &self,
        operator_token: &SecretToken,
        model_id: i64,
    ) -> Result<Paginated<ModelInstancePublic>, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/model-instances?page=-1&model_id={model_id}"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(
            response,
            "ModelInstance status response",
            Some(operator_token),
        )
    }

    pub async fn list_workers_by_name(
        &self,
        operator_token: &SecretToken,
        name: &str,
    ) -> Result<Paginated<WorkerPublic>, ClientError> {
        let query = encoded_query(&[("page", "-1"), ("name", name)]);
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/workers?{query}"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Worker search response", Some(operator_token))
    }

    pub async fn list_workers(
        &self,
        operator_token: &SecretToken,
    ) -> Result<Paginated<WorkerPublic>, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                "v2/workers?page=-1",
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Worker list response", Some(operator_token))
    }

    pub async fn get_worker(
        &self,
        operator_token: &SecretToken,
        worker_id: i64,
    ) -> Result<WorkerPublic, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/workers/{worker_id}"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Worker response", Some(operator_token))
    }

    pub async fn update_worker(
        &self,
        operator_token: &SecretToken,
        worker_id: i64,
        update: &WorkerUpdate,
    ) -> Result<WorkerPublic, ClientError> {
        let body = encode_json(update, "Worker update request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Put,
                &format!("v2/workers/{worker_id}"),
                Some(operator_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "Worker update response", Some(operator_token))
    }

    pub async fn get_model_instance(
        &self,
        worker_token: &SecretToken,
        instance_id: i64,
    ) -> Result<ModelInstancePublic, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/model-instances/{instance_id}"),
                Some(worker_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "ModelInstance response", Some(worker_token))
    }

    pub async fn create_model_file(
        &self,
        operator_token: &SecretToken,
        file: &ModelFileCreate,
    ) -> Result<ModelFilePublic, ClientError> {
        let body = encode_json(file, "ModelFile create request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                "v2/model-files",
                Some(operator_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "ModelFile create response", Some(operator_token))
    }

    /// Reset an existing failed download without creating a second resource.
    pub async fn reset_model_file(
        &self,
        operator_token: &SecretToken,
        id: i64,
    ) -> Result<ModelFilePublic, ClientError> {
        if id <= 0 {
            return Err(ClientError::Contract("invalid ModelFile ID".into()));
        }
        let response = self
            .transport
            .execute(self.request(
                Method::Post,
                &format!("v2/model-files/{id}/reset"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "ModelFile reset response", Some(operator_token))
    }

    pub async fn list_model_files(
        &self,
        worker_token: &SecretToken,
        worker_id: i64,
    ) -> Result<Paginated<ModelFilePublic>, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/model-files?page=-1&worker_id={worker_id}"),
                Some(worker_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        let page: Paginated<ModelFilePublic> =
            self.decode_json(response, "ModelFile full sync", Some(worker_token))?;
        // A page=-1 response replaces the Worker's ID-indexed snapshot. Check it
        // before local filtering so missing files cannot look like removals.
        if page.pagination.total != page.items.len() as u64 {
            return Err(ClientError::Contract("incomplete ModelFile list".into()));
        }
        let mut ids = HashSet::with_capacity(page.items.len());
        if page.items.iter().any(|file| !ids.insert(file.id)) {
            return Err(ClientError::Contract(
                "duplicate ModelFile ID in list".into(),
            ));
        }
        Ok(page)
    }

    pub async fn get_model_file(
        &self,
        worker_token: &SecretToken,
        model_file_id: i64,
    ) -> Result<ModelFilePublic, ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Get,
                &format!("v2/model-files/{model_file_id}"),
                Some(worker_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        let file: ModelFilePublic =
            self.decode_json(response, "ModelFile response", Some(worker_token))?;
        if file.id != model_file_id {
            return Err(ClientError::Contract(
                "Server returned a different ModelFile ID".into(),
            ));
        }
        Ok(file)
    }

    /// Deletes the Server record while forcing Worker-side model data preservation.
    pub async fn delete_model_file_metadata(
        &self,
        operator_token: &SecretToken,
        model_file_id: i64,
    ) -> Result<(), ClientError> {
        let response = self
            .transport
            .execute(self.request(
                Method::Delete,
                &format!("v2/model-files/{model_file_id}?cleanup=false"),
                Some(operator_token),
                None,
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.expect_success(response, operator_token)
    }

    /// Performs a full update only after checking Worker ownership and R1 scope.
    pub async fn update_assigned_model_instance(
        &self,
        worker_token: &SecretToken,
        worker_id: i64,
        instance_id: i64,
        update: &ModelInstanceUpdate,
    ) -> Result<ModelInstancePublic, ClientError> {
        update.validate_for_worker(worker_id)?;
        let body = encode_json(update, "ModelInstance update request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Put,
                &format!("v2/model-instances/{instance_id}"),
                Some(worker_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        let saved: ModelInstancePublic = self.decode_json(
            response,
            "ModelInstance update response",
            Some(worker_token),
        )?;
        if update.source.0 == "model_scope" {
            // The controller may already have advanced INITIALIZING by the time the PUT returns.
            saved.validate_source_for_worker(worker_id)?;
            if saved.id != instance_id
                || saved.model_id != update.model_id
                || saved.model_name != update.model_name
                || saved.source != update.source
                || saved.model_scope_model_id != update.model_scope_model_id
                || saved.cluster_id != update.cluster_id
                || saved.owner_principal_id != update.owner_principal_id
                || (update.state.0 == "running"
                    && (saved.state != update.state
                        || saved.port != update.port
                        || saved.resolved_path != update.resolved_path))
            {
                return Err(ClientError::Contract(
                    "ModelScope instance update response mismatch".into(),
                ));
            }
        }
        Ok(saved)
    }

    /// Performs a full update only after checking Worker ownership and R1 scope.
    ///
    /// Callers must refresh the public object with `get_model_file` before
    /// constructing this body because v2.2.3 has neither patch nor ETag updates.
    pub async fn update_assigned_model_file(
        &self,
        worker_token: &SecretToken,
        worker_id: i64,
        model_file_id: i64,
        update: &ModelFileUpdate,
    ) -> Result<ModelFilePublic, ClientError> {
        update.validate_for_worker(worker_id)?;
        let body = encode_json(update, "ModelFile update request")?;
        let response = self
            .transport
            .execute(self.request(
                Method::Put,
                &format!("v2/model-files/{model_file_id}"),
                Some(worker_token),
                Some(body),
                JSON_CONTENT_TYPE,
            )?)
            .await?;
        self.decode_json(response, "ModelFile update response", Some(worker_token))
    }

    pub async fn watch_models(
        &self,
        worker_token: &SecretToken,
    ) -> Result<WatchConnection<ModelPublic>, ClientError> {
        self.open_watch("v2/models?watch=true", worker_token).await
    }

    pub async fn watch_model_instances(
        &self,
        worker_token: &SecretToken,
    ) -> Result<WatchConnection<ModelInstancePublic>, ClientError> {
        self.open_watch("v2/model-instances?watch=true", worker_token)
            .await
    }

    pub async fn watch_model_files(
        &self,
        worker_token: &SecretToken,
        worker_id: i64,
    ) -> Result<WatchConnection<ModelFilePublic>, ClientError> {
        self.open_watch(
            &format!("v2/model-files?watch=true&worker_id={worker_id}"),
            worker_token,
        )
        .await
    }

    async fn open_watch<R: DeserializeOwned>(
        &self,
        path_and_query: &str,
        token: &SecretToken,
    ) -> Result<WatchConnection<R>, ClientError> {
        let response = self
            .transport
            .open_stream(self.request(
                Method::Get,
                path_and_query,
                Some(token),
                None,
                EVENT_STREAM_CONTENT_TYPE,
            )?)
            .await?;
        if !(200..300).contains(&response.status) {
            // Streaming error responses are buffered by the transport so they
            // pass through the same redaction and API-error mapping as normal calls.
            return Err(map_error_response(
                HttpResponse {
                    status: response.status,
                    content_type: response.content_type,
                    body: response.error_body.unwrap_or_default(),
                },
                Some(token),
            ));
        }
        if !response
            .content_type
            .as_deref()
            .is_some_and(|value| value.starts_with(EVENT_STREAM_CONTENT_TYPE))
        {
            return Err(ClientError::Contract(format!(
                "watch response must use {EVENT_STREAM_CONTENT_TYPE}"
            )));
        }
        Ok(WatchConnection::new(response.chunks))
    }

    async fn openai_inference(
        &self,
        operator_token: &SecretToken,
        path: &'static str,
        context: &'static str,
        body: &Value,
        streaming: bool,
    ) -> Result<InferenceResponse, ClientError> {
        let body = encode_json(body, "OpenAI inference request")?;
        if streaming {
            let response = self
                .transport
                .open_stream(self.request(
                    Method::Post,
                    path,
                    Some(operator_token),
                    Some(body),
                    EVENT_STREAM_CONTENT_TYPE,
                )?)
                .await?;
            let content_type = response.content_type.clone();
            let stream = self.successful_stream(response, operator_token)?;
            if !content_type
                .as_deref()
                .is_some_and(|value| value.starts_with(EVENT_STREAM_CONTENT_TYPE))
            {
                return Err(ClientError::Contract(format!(
                    "streaming {context} response must use {EVENT_STREAM_CONTENT_TYPE}"
                )));
            }
            Ok(InferenceResponse::Streaming(stream))
        } else {
            let response = self
                .transport
                .execute(self.request(
                    Method::Post,
                    path,
                    Some(operator_token),
                    Some(body),
                    JSON_CONTENT_TYPE,
                )?)
                .await?;
            self.decode_json(response, context, Some(operator_token))
                .map(InferenceResponse::Buffered)
        }
    }

    fn successful_stream(
        &self,
        response: StreamResponse,
        token: &SecretToken,
    ) -> Result<ByteStream, ClientError> {
        if !(200..300).contains(&response.status) {
            return Err(map_error_response(
                HttpResponse {
                    status: response.status,
                    content_type: response.content_type,
                    body: response.error_body.unwrap_or_default(),
                },
                Some(token),
            ));
        }
        Ok(response.chunks)
    }

    fn request(
        &self,
        method: Method,
        path_and_query: &str,
        token: Option<&SecretToken>,
        body: Option<Vec<u8>>,
        accept: &'static str,
    ) -> Result<HttpRequest, ClientError> {
        let url = append_path_and_query(&self.base_url, path_and_query)?;
        Ok(HttpRequest {
            method,
            url,
            authorization: token.cloned(),
            accept,
            body,
            timeout: (accept != EVENT_STREAM_CONTENT_TYPE).then_some(self.buffered_timeout),
        })
    }

    fn decode_json<R: DeserializeOwned>(
        &self,
        response: HttpResponse,
        context: &'static str,
        token: Option<&SecretToken>,
    ) -> Result<R, ClientError> {
        if !(200..300).contains(&response.status) {
            return Err(map_error_response(response, token));
        }
        serde_json::from_slice(&response.body)
            .map_err(|source| ClientError::Decode { context, source })
    }

    fn expect_no_content(
        &self,
        response: HttpResponse,
        context: &'static str,
        token: &SecretToken,
    ) -> Result<(), ClientError> {
        if response.status != 204 {
            return Err(map_error_response(response, Some(token)));
        }
        if !response.body.is_empty() {
            return Err(ClientError::Contract(format!(
                "{context} returned a body with HTTP 204"
            )));
        }
        Ok(())
    }

    fn expect_success(
        &self,
        response: HttpResponse,
        token: &SecretToken,
    ) -> Result<(), ClientError> {
        if !(200..300).contains(&response.status) {
            return Err(map_error_response(response, Some(token)));
        }
        Ok(())
    }
}

fn encoded_query(pairs: &[(&str, &str)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs.iter().copied())
        .finish()
}

fn validate_base_url(url: &Url) -> Result<(), ClientError> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(ClientError::InvalidBaseUrl("scheme must be http or https"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(ClientError::InvalidBaseUrl("user info is forbidden"));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(ClientError::InvalidBaseUrl(
            "query parameters and fragments are forbidden",
        ));
    }
    Ok(())
}

fn append_path_and_query(base: &Url, path_and_query: &str) -> Result<Url, ClientError> {
    // URL::join treats a leading slash as an instruction to discard any base
    // path. Explicit assembly preserves deployments hosted below a path prefix.
    let (path, query) = path_and_query
        .split_once('?')
        .map_or((path_and_query, None), |(path, query)| (path, Some(query)));
    let mut url = base.clone();
    let base_path = base.path().trim_end_matches('/');
    url.set_path(&format!("{base_path}/{}", path.trim_start_matches('/')));
    url.set_query(query);
    Ok(url)
}

fn encode_json<T: Serialize>(value: &T, context: &'static str) -> Result<Vec<u8>, ClientError> {
    serde_json::to_vec(value).map_err(|source| ClientError::Encode { context, source })
}

fn map_error_response(response: HttpResponse, token: Option<&SecretToken>) -> ClientError {
    if let Ok(error) = serde_json::from_slice::<ErrorResponse>(&response.body) {
        let message = token.map_or(error.message.clone(), |token| token.redact(&error.message));
        let reason = token.map_or(error.reason.clone(), |token| token.redact(&error.reason));
        return ClientError::Api {
            status: response.status,
            code: error.code,
            reason,
            message,
        };
    }

    // Unknown bodies are diagnostic only. Bound them before inclusion in an
    // error and redact the active token even when the body is not valid JSON.
    let preview = String::from_utf8_lossy(&response.body);
    let preview: String = preview.chars().take(MAX_ERROR_PREVIEW_CHARS).collect();
    let body_preview = token.map_or(preview.clone(), |token| token.redact(&preview));
    ClientError::UnknownResponse {
        status: response.status,
        body_preview,
    }
}
