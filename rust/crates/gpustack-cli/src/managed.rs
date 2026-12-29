//! Operator context, Managed model, and Worker maintenance CLI orchestration.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::mem::size_of;
use std::path::PathBuf;
use std::time::Duration;

use clap::{Args, Subcommand, ValueEnum};
use futures_util::StreamExt;
use gpustack_client::http::{ByteStream, Transport};
use gpustack_client::types::{
    GpuSelector, ModelCreate, ModelFilePublic, ModelInstancePublic, ModelPublic, ModelSource,
    WorkerMaintenance, WorkerPublic, WorkerUpdate,
};
use gpustack_client::watch::{WatchConnection, WatchEvent};
use gpustack_client::{
    ClientError, Context, ContextStore, ContextStoreError, InferenceResponse, SecretToken,
    ServerClient,
};
use serde::Serialize;
use serde_json::{Value, json};
use thiserror::Error;
use tokio::time::Instant;
use url::Url;

use crate::{EXIT_SUCCESS, Execution, OutputFormat};

mod files;
pub use files::{ModelFileArgs, ModelFileSubcommand};
#[cfg(test)]
use files::{ModelFileDeleteArgs, ModelFileListArgs, ModelFileSelectorArgs};

pub(crate) type ServerStreamSink<'a> = &'a mut dyn FnMut(&[u8]);

#[derive(Debug, Args)]
pub struct ContextArgs {
    #[command(subcommand)]
    pub command: ContextSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum ContextSubcommand {
    /// Add a named Server URL and token-file reference.
    Add(ContextAddArgs),
    /// Select the default context for Managed commands.
    Use(ContextNameArgs),
    /// List configured contexts without reading their tokens.
    List,
    /// Remove a context without deleting its referenced token file.
    Remove(ContextRemoveArgs),
}

#[derive(Debug, Args)]
pub struct ContextAddArgs {
    /// Unique local context name.
    pub name: String,
    /// GPUStack Server base URL.
    #[arg(long)]
    pub server_url: Url,
    /// Absolute path to a permission-restricted operator token file.
    #[arg(long)]
    pub token_file: PathBuf,
    /// Make this context active immediately.
    #[arg(long = "use")]
    pub use_now: bool,
}

#[derive(Debug, Args)]
pub struct ContextNameArgs {
    /// Existing context name.
    pub name: String,
}

#[derive(Debug, Args)]
pub struct ContextRemoveArgs {
    /// Existing context name.
    pub name: String,
    /// Skip the interactive confirmation.
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct ModelArgs {
    #[command(subcommand)]
    pub command: ModelSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum ModelSubcommand {
    /// Deploy a vLLM model from --local-path or --source model_scope with --model-id.
    Deploy(ModelDeployArgs),
    /// List Server-managed models visible to the active context.
    List,
    /// Get a model by numeric ID or exact name.
    Get(ModelSelectorArgs),
    /// Show a model and all of its ModelInstance states.
    Status(ModelSelectorArgs),
    /// Stream logs for the model's single R1 ModelInstance through Server.
    Logs(ModelLogsArgs),
    /// Pre-download models and inspect Server ModelFile records.
    File(ModelFileArgs),
    /// Delete a model by numeric ID or exact name.
    Delete(ModelDeleteArgs),
}

#[derive(Debug, Args)]
pub struct ModelLogsArgs {
    /// Numeric Model ID or exact Model name.
    pub model: String,
    /// Number of trailing lines, or -1 for all current-session logs.
    #[arg(long, default_value_t = -1)]
    pub tail: i64,
    /// Continue streaming appended log bytes.
    #[arg(long)]
    pub follow: bool,
    /// Request the previous restart without falling back to the current session.
    #[arg(long)]
    pub previous: bool,
}

#[derive(Debug, Args)]
pub struct InferenceArgs {
    #[command(subcommand)]
    pub command: InferenceSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum InferenceSubcommand {
    /// List models with ready Server inference routes.
    Models,
    /// Send an OpenAI-compatible chat completion through Server.
    Chat(InferenceRequestArgs),
    /// Send an OpenAI-compatible text completion through Server.
    Completion(InferenceRequestArgs),
    /// Generate text embeddings through Server.
    Embeddings(InferenceEmbeddingsArgs),
}

#[derive(Debug, Args)]
pub struct InferenceRequestArgs {
    /// Server-routed model name.
    #[arg(long)]
    pub model: String,
    /// User prompt text.
    #[arg(long)]
    pub prompt: String,
    /// Maximum number of output tokens.
    #[arg(long)]
    pub max_tokens: Option<u32>,
    /// Emit Server-Sent Events incrementally.
    #[arg(long)]
    pub stream: bool,
}

#[derive(Debug, Args)]
pub struct InferenceEmbeddingsArgs {
    /// Server-routed embedding model name.
    #[arg(long)]
    pub model: String,
    /// Input text; repeat the option to embed multiple texts in one request.
    #[arg(long, required = true)]
    pub input: Vec<String>,
    /// Select the OpenAI-compatible vector encoding.
    #[arg(long, value_enum)]
    pub encoding_format: Option<EmbeddingEncodingFormat>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum EmbeddingEncodingFormat {
    Float,
    Base64,
}

impl EmbeddingEncodingFormat {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Base64 => "base64",
        }
    }
}

#[derive(Debug, Args)]
pub struct ModelDeployArgs {
    /// Unique Managed model name.
    pub name: String,
    /// Declare the model as a supported non-LLM category.
    #[arg(long, value_enum)]
    pub category: Option<ManagedModelCategory>,
    /// Select vLLM's runner explicitly, or let vLLM detect it.
    #[arg(long, value_enum, default_value = "auto")]
    pub runner: ManagedVllmRunner,
    /// Exact target Worker name.
    #[arg(long)]
    pub worker: String,
    /// Absolute model path shared by the Worker and vLLM container.
    #[arg(long, required_unless_present = "source", conflicts_with_all = ["source", "model_id"])]
    pub local_path: Option<PathBuf>,
    /// Deploy a complete public repository through the Server.
    #[arg(long, requires = "model_id", value_parser = ["model_scope"])]
    pub source: Option<String>,
    /// ModelScope repository in namespace/name form.
    #[arg(long, requires = "source", value_parser = files::repository)]
    pub model_id: Option<String>,
    /// Immutable Runner image (repository@sha256:<digest> or local sha256:<image-id>).
    #[arg(long)]
    pub image: String,
    /// GPU index on the selected Worker; pass once or twice.
    #[arg(long = "gpu", required = true)]
    pub gpu_indexes: Vec<u32>,
    /// Must equal the number of selected GPUs.
    #[arg(long)]
    pub tensor_parallel_size: Option<u32>,
    /// Maximum vLLM model context length.
    #[arg(long)]
    pub max_model_len: Option<u32>,
    /// Fraction of GPU memory vLLM may reserve, in (0, 1].
    #[arg(long)]
    pub gpu_memory_utilization: Option<f64>,
    /// vLLM model data type.
    #[arg(long, value_enum)]
    pub dtype: Option<ManagedDtype>,
    /// Allow model repository code to execute inside vLLM.
    #[arg(long)]
    pub trust_remote_code: bool,
    /// Force vLLM eager execution.
    #[arg(long)]
    pub enforce_eager: bool,
    /// Follow ModelInstance states until all run or any fails.
    #[arg(long)]
    pub wait: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ManagedModelCategory {
    Embedding,
}

impl ManagedModelCategory {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Embedding => "embedding",
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ManagedVllmRunner {
    Auto,
    Pooling,
}

impl ManagedVllmRunner {
    const fn backend_parameter(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::Pooling => Some("--runner=pooling"),
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ManagedDtype {
    Auto,
    Half,
    Float16,
    Bfloat16,
    Float,
    Float32,
}

impl ManagedDtype {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Half => "half",
            Self::Float16 => "float16",
            Self::Bfloat16 => "bfloat16",
            Self::Float => "float",
            Self::Float32 => "float32",
        }
    }
}

#[derive(Debug, Args)]
pub struct ModelSelectorArgs {
    /// Numeric Model ID or exact Model name.
    pub model: String,
}

#[derive(Debug, Args)]
pub struct ModelDeleteArgs {
    /// Numeric Model ID or exact Model name.
    pub model: String,
    /// Skip the interactive confirmation.
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Args)]
pub struct WorkerSelectorArgs {
    /// Numeric Worker ID or exact Worker name.
    pub worker: String,
}

#[derive(Debug, Args)]
pub struct WorkerMaintenanceArgs {
    #[command(subcommand)]
    pub command: WorkerMaintenanceSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum WorkerMaintenanceSubcommand {
    /// Prevent new scheduling onto the exact Worker.
    Enable(MaintenanceEnableArgs),
    /// Make the exact Worker schedulable again.
    Disable(MaintenanceDisableArgs),
}

#[derive(Debug, Args)]
pub struct MaintenanceEnableArgs {
    /// Numeric Worker ID or exact Worker name.
    pub worker: String,
    /// Operator-visible reason for maintenance.
    #[arg(long)]
    pub message: Option<String>,
}

#[derive(Debug, Args)]
pub struct MaintenanceDisableArgs {
    /// Numeric Worker ID or exact Worker name.
    pub worker: String,
    /// Skip the interactive confirmation.
    #[arg(long)]
    pub yes: bool,
}

pub fn run_context_command(
    output_format: OutputFormat,
    store: &ContextStore,
    arguments: ContextArgs,
) -> Result<Execution, ManagedError> {
    match arguments.command {
        ContextSubcommand::Add(arguments) => {
            let context = Context {
                name: arguments.name,
                server_url: arguments.server_url,
                token_file: arguments.token_file,
            };
            store.add(context.clone(), arguments.use_now)?;
            render_context(output_format, &context, store.resolve(None).ok().as_ref())
        }
        ContextSubcommand::Use(arguments) => {
            let context = store.use_context(&arguments.name)?;
            render_context(output_format, &context, Some(&context))
        }
        ContextSubcommand::List => {
            let snapshot = store.snapshot()?;
            render_context_list(
                output_format,
                snapshot.active.as_deref(),
                &snapshot.contexts,
            )
        }
        ContextSubcommand::Remove(arguments) => {
            if !arguments.yes {
                return Err(ManagedError::ConfirmationRequired(
                    "context remove requires confirmation or --yes",
                ));
            }
            let context = store.remove(&arguments.name)?;
            render_removed_context(output_format, &context)
        }
    }
}

#[cfg(test)]
pub async fn run_model_command<T: Transport>(
    output_format: OutputFormat,
    timeout: Duration,
    client: &ServerClient<T>,
    token: &SecretToken,
    arguments: ModelArgs,
    transition_sink: Option<&mut dyn FnMut(ModelProgress<'_>)>,
) -> Result<Execution, ManagedError> {
    run_model_command_with_stream(
        output_format,
        timeout,
        client,
        token,
        arguments,
        transition_sink,
        None,
    )
    .await
}

pub async fn run_model_command_with_stream<T: Transport>(
    output_format: OutputFormat,
    timeout: Duration,
    client: &ServerClient<T>,
    token: &SecretToken,
    arguments: ModelArgs,
    transition_sink: Option<&mut dyn FnMut(ModelProgress<'_>)>,
    stream_sink: Option<ServerStreamSink<'_>>,
) -> Result<Execution, ManagedError> {
    match arguments.command {
        ModelSubcommand::Deploy(arguments) => {
            let wait = arguments.wait;
            let prepared = prepare_model_create(arguments)?;
            let worker_selector = prepared.worker_selector.clone();
            let worker = resolve_worker(client, token, &worker_selector).await?;
            let mut request = bind_model_create_to_worker(prepared, &worker)?;
            // Manual GPU IDs are validated within a cluster by the Server, so
            // the request must carry the cluster of the uniquely resolved Worker.
            request.cluster_id = Some(
                worker
                    .cluster_id
                    .ok_or_else(|| ManagedError::WorkerClusterUnavailable(worker.name.clone()))?,
            );
            // Establish the watch before creation so short-lived states such as
            // PENDING cannot disappear between the POST response and polling.
            let instance_watch = if wait {
                Some(client.watch_model_instances(token).await?)
            } else {
                None
            };
            let mut model = client
                .create_model(token, &request)
                .await
                .map_err(|e| files::public_error(e.into(), token))?;
            prepare_model_output(&mut model);
            if wait {
                let mut transition_sink = transition_sink;
                if request.model_scope_model_id.is_some()
                    && let Some(sink) = transition_sink.as_mut()
                {
                    sink(ModelProgress::Created(model.id));
                }
                let (instances, transitions) = wait_for_model(
                    client,
                    token,
                    &model,
                    worker.id,
                    timeout,
                    instance_watch.expect("wait mode opens an instance watch"),
                    transition_sink,
                )
                .await?;
                render_model_deploy(output_format, &model, &instances, &transitions)
            } else {
                render_model_deploy(output_format, &model, &[], &[])
            }
        }
        ModelSubcommand::List => {
            let mut models = client.list_models(token).await?.items;
            models.iter_mut().for_each(prepare_model_output);
            render_models(output_format, &models)
        }
        ModelSubcommand::Get(arguments) => {
            let mut model = resolve_model(client, token, &arguments.model).await?;
            prepare_model_output(&mut model);
            render_model(output_format, &model)
        }
        ModelSubcommand::Status(arguments) => {
            let mut model = resolve_model(client, token, &arguments.model).await?;
            prepare_model_output(&mut model);
            let mut instances = client
                .list_model_instances_for_model(token, model.id)
                .await?
                .items;
            for instance in &mut instances {
                prepare_instance_output(instance, token);
            }
            render_model_status(output_format, &model, &instances)
        }
        ModelSubcommand::Logs(arguments) => {
            if arguments.tail < -1 {
                return Err(ManagedError::InvalidArgument(
                    "model logs --tail must be -1 or a non-negative integer".to_owned(),
                ));
            }
            let model = resolve_model(client, token, &arguments.model).await?;
            let instances = client
                .list_model_instances_for_model(token, model.id)
                .await?
                .items;
            let [instance] = instances.as_slice() else {
                return Err(ManagedError::ModelLogInstanceCount {
                    model: model.name,
                    count: instances.len(),
                });
            };
            let stream = client
                .model_instance_logs(
                    token,
                    instance.id,
                    arguments.tail,
                    arguments.follow,
                    arguments.previous,
                )
                .await?;
            render_stream(stream, stream_sink).await
        }
        ModelSubcommand::File(arguments) => files::run(
            output_format,
            timeout,
            client,
            token,
            arguments.command,
            transition_sink,
        )
        .await
        .map_err(|error| files::public_error(error, token)),
        ModelSubcommand::Delete(arguments) => {
            if !arguments.yes {
                return Err(ManagedError::ConfirmationRequired(
                    "model delete requires confirmation or --yes",
                ));
            }
            let model = resolve_model(client, token, &arguments.model).await?;
            client.delete_model(token, model.id).await?;
            render_deleted_model(output_format, &model)
        }
    }
}

pub async fn run_inference_command<T: Transport>(
    output_format: OutputFormat,
    client: &ServerClient<T>,
    token: &SecretToken,
    arguments: InferenceArgs,
    stream_sink: Option<ServerStreamSink<'_>>,
) -> Result<Execution, ManagedError> {
    match arguments.command {
        InferenceSubcommand::Models => {
            let models = client.list_inference_models(token).await?;
            render_openai_json(output_format, &models)
        }
        InferenceSubcommand::Chat(arguments) => {
            let (body, streaming) = inference_body(arguments, true)?;
            render_inference_response(
                output_format,
                client.chat_completions(token, &body, streaming).await?,
                stream_sink,
            )
            .await
        }
        InferenceSubcommand::Completion(arguments) => {
            let (body, streaming) = inference_body(arguments, false)?;
            render_inference_response(
                output_format,
                client.completions(token, &body, streaming).await?,
                stream_sink,
            )
            .await
        }
        InferenceSubcommand::Embeddings(arguments) => {
            let body = embeddings_body(arguments)?;
            let response = client.embeddings(token, &body).await?;
            render_embeddings_response(output_format, &response)
        }
    }
}

fn inference_body(
    arguments: InferenceRequestArgs,
    chat: bool,
) -> Result<(Value, bool), ManagedError> {
    if arguments.model.trim().is_empty() || arguments.prompt.is_empty() {
        return Err(ManagedError::InvalidArgument(
            "inference model and prompt must be non-empty".to_owned(),
        ));
    }
    if arguments.max_tokens == Some(0) {
        return Err(ManagedError::InvalidArgument(
            "inference --max-tokens must be positive".to_owned(),
        ));
    }
    let mut body = if chat {
        json!({
            "model": arguments.model,
            "messages": [{"role": "user", "content": arguments.prompt}],
            "stream": arguments.stream,
        })
    } else {
        json!({
            "model": arguments.model,
            "prompt": arguments.prompt,
            "stream": arguments.stream,
        })
    };
    if let Some(max_tokens) = arguments.max_tokens {
        body["max_tokens"] = json!(max_tokens);
    }
    Ok((body, arguments.stream))
}

fn embeddings_body(arguments: InferenceEmbeddingsArgs) -> Result<Value, ManagedError> {
    if arguments.model.trim().is_empty()
        || arguments.input.is_empty()
        || arguments.input.iter().any(String::is_empty)
    {
        return Err(ManagedError::InvalidArgument(
            "embedding model and every --input must be non-empty".to_owned(),
        ));
    }
    let input = if arguments.input.len() == 1 {
        Value::String(arguments.input.into_iter().next().expect("one input"))
    } else {
        json!(arguments.input)
    };
    let mut body = json!({
        "model": arguments.model,
        "input": input,
    });
    if let Some(encoding_format) = arguments.encoding_format {
        body["encoding_format"] = json!(encoding_format.as_str());
    }
    Ok(body)
}

async fn render_inference_response(
    output_format: OutputFormat,
    response: InferenceResponse,
    stream_sink: Option<ServerStreamSink<'_>>,
) -> Result<Execution, ManagedError> {
    match response {
        InferenceResponse::Buffered(value) => render_openai_json(output_format, &value),
        InferenceResponse::Streaming(stream) => render_stream(stream, stream_sink).await,
    }
}

async fn render_stream(
    mut stream: ByteStream,
    mut stream_sink: Option<ServerStreamSink<'_>>,
) -> Result<Execution, ManagedError> {
    let mut buffered = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(ClientError::Transport)?;
        if let Some(sink) = stream_sink.as_mut() {
            sink(&chunk);
        } else {
            buffered.extend_from_slice(&chunk);
        }
    }
    success(String::from_utf8_lossy(&buffered).into_owned())
}

fn render_openai_json(
    output_format: OutputFormat,
    value: &Value,
) -> Result<Execution, ManagedError> {
    let mut output = match output_format {
        OutputFormat::Json => serde_json::to_string(value)?,
        OutputFormat::Table => serde_json::to_string_pretty(value)?,
    };
    output.push('\n');
    success(output)
}

fn render_embeddings_response(
    output_format: OutputFormat,
    value: &Value,
) -> Result<Execution, ManagedError> {
    if output_format == OutputFormat::Json {
        return render_openai_json(output_format, value);
    }

    let model = value
        .get("model")
        .and_then(Value::as_str)
        .ok_or_else(|| embedding_response_error("model must be a string"))?;
    let data = value
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| embedding_response_error("data must be an array"))?;
    let usage = value
        .get("usage")
        .and_then(Value::as_object)
        .ok_or_else(|| embedding_response_error("usage must be an object"))?;
    let prompt_tokens = usage
        .get("prompt_tokens")
        .and_then(Value::as_u64)
        .ok_or_else(|| embedding_response_error("usage.prompt_tokens must be an integer"))?;
    let total_tokens = usage
        .get("total_tokens")
        .and_then(Value::as_u64)
        .ok_or_else(|| embedding_response_error("usage.total_tokens must be an integer"))?;

    let mut output = format!(
        "model: {}\nusage.prompt_tokens: {prompt_tokens}\nusage.total_tokens: {total_tokens}\nINDEX\tDIMENSION\tENCODING\tPREVIEW\n",
        table_value(model)
    );
    for item in data {
        let index = item
            .get("index")
            .and_then(Value::as_u64)
            .ok_or_else(|| embedding_response_error("data index must be an integer"))?;
        let embedding = item
            .get("embedding")
            .ok_or_else(|| embedding_response_error("data item is missing embedding"))?;
        let (dimension, encoding, preview) = embedding_summary(embedding)?;
        writeln!(
            output,
            "{index}\t{dimension}\t{encoding}\t{}",
            table_value(&preview)
        )
        .expect("write to String");
    }
    success(output)
}

fn embedding_summary(embedding: &Value) -> Result<(usize, &'static str, String), ManagedError> {
    if let Some(values) = embedding.as_array() {
        if !values.iter().all(Value::is_number) {
            return Err(embedding_response_error(
                "float embedding contains a non-number",
            ));
        }
        let preview_values = values.iter().take(4).collect::<Vec<_>>();
        let mut preview = serde_json::to_string(&preview_values)?;
        if values.len() > preview_values.len() {
            preview.pop();
            preview.push_str(",...]");
        }
        return Ok((values.len(), "float", preview));
    }
    if let Some(encoded) = embedding.as_str() {
        let dimension = base64_float_dimension(encoded)
            .ok_or_else(|| embedding_response_error("base64 embedding is invalid"))?;
        let mut preview = encoded.chars().take(24).collect::<String>();
        if encoded.len() > preview.len() {
            preview.push_str("...");
        }
        return Ok((dimension, "base64", preview));
    }
    Err(embedding_response_error(
        "embedding must be a float array or base64 string",
    ))
}

fn base64_float_dimension(encoded: &str) -> Option<usize> {
    let bytes = encoded.as_bytes();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return None;
    }
    let padding = bytes.iter().rev().take_while(|byte| **byte == b'=').count();
    if padding > 2
        || !bytes[..bytes.len() - padding]
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/'))
        || !bytes[bytes.len() - padding..]
            .iter()
            .all(|byte| *byte == b'=')
    {
        return None;
    }
    // OpenAI base64 embeddings encode a contiguous float32 byte array.
    let decoded_bytes = bytes
        .len()
        .checked_div(4)?
        .checked_mul(3)?
        .checked_sub(padding)?;
    (decoded_bytes > 0 && decoded_bytes.is_multiple_of(size_of::<f32>()))
        .then_some(decoded_bytes / size_of::<f32>())
}

fn embedding_response_error(message: &str) -> ManagedError {
    ManagedError::Client(ClientError::Contract(format!(
        "invalid embedding response: {message}"
    )))
}

pub async fn run_worker_get_command<T: Transport>(
    output_format: OutputFormat,
    client: &ServerClient<T>,
    token: &SecretToken,
    arguments: WorkerSelectorArgs,
) -> Result<Execution, ManagedError> {
    let worker = resolve_worker(client, token, &arguments.worker).await?;
    render_worker(output_format, &worker)
}

pub async fn run_worker_maintenance_command<T: Transport>(
    output_format: OutputFormat,
    client: &ServerClient<T>,
    token: &SecretToken,
    arguments: WorkerMaintenanceArgs,
) -> Result<Execution, ManagedError> {
    let (selector, enabled, message) = match arguments.command {
        WorkerMaintenanceSubcommand::Enable(arguments) => {
            let message = arguments
                .message
                .unwrap_or_else(|| "enabled by gpustack-rs operator CLI".to_owned());
            if message.trim().is_empty() || message.chars().any(char::is_control) {
                return Err(ManagedError::InvalidArgument(
                    "maintenance message must be non-empty and contain no control characters"
                        .to_owned(),
                ));
            }
            (arguments.worker, true, Some(message))
        }
        WorkerMaintenanceSubcommand::Disable(arguments) => {
            if !arguments.yes {
                return Err(ManagedError::ConfirmationRequired(
                    "disabling Worker maintenance requires confirmation or --yes",
                ));
            }
            (arguments.worker, false, None)
        }
    };
    let before = resolve_worker(client, token, &selector).await?;
    let mut update = WorkerUpdate::from(&before);
    update.maintenance = Some(WorkerMaintenance { enabled, message });
    let after = client.update_worker(token, before.id, &update).await?;
    render_maintenance_change(output_format, &before, &after)
}

struct PreparedModelCreate {
    request: ModelCreate,
    worker_selector: String,
    gpu_indexes: Vec<u32>,
}

fn prepare_model_create(arguments: ModelDeployArgs) -> Result<PreparedModelCreate, ManagedError> {
    if arguments.name.trim().is_empty()
        || arguments.name.trim() != arguments.name
        || arguments.name.chars().any(char::is_control)
    {
        return Err(ManagedError::InvalidArgument(
            "model name must be non-empty without surrounding whitespace".to_owned(),
        ));
    }
    if arguments.worker.trim().is_empty()
        || arguments.worker.trim() != arguments.worker
        || arguments.worker.contains(':')
        || arguments.worker.chars().any(char::is_control)
    {
        return Err(ManagedError::InvalidArgument(
            "Worker name must be non-empty, trimmed, and contain no ':'".to_owned(),
        ));
    }
    if arguments
        .local_path
        .as_ref()
        .is_some_and(|path| !path.is_absolute())
    {
        return Err(ManagedError::InvalidArgument(
            "--local-path must be absolute".to_owned(),
        ));
    }
    // Reject unusable images before a Model POST can trigger a repository download.
    gpustack_worker::runner::require_immutable_digest(&arguments.image).map_err(|_| {
        ManagedError::InvalidArgument(
            "--image requires repository@sha256:<digest> or sha256:<image-id> with 64 hex digits"
                .to_owned(),
        )
    })?;
    let mut gpu_indexes = arguments.gpu_indexes.clone();
    gpu_indexes.sort_unstable();
    let unique: BTreeSet<u32> = gpu_indexes.iter().copied().collect();
    if unique.len() != gpu_indexes.len() || !(1..=2).contains(&unique.len()) {
        return Err(ManagedError::InvalidArgument(
            "R1 requires one or two distinct --gpu indexes".to_owned(),
        ));
    }
    let tensor_parallel_size = arguments
        .tensor_parallel_size
        .unwrap_or(gpu_indexes.len() as u32);
    if tensor_parallel_size != gpu_indexes.len() as u32 {
        return Err(ManagedError::InvalidArgument(
            "--tensor-parallel-size must equal the number of selected GPUs".to_owned(),
        ));
    }
    if arguments
        .gpu_memory_utilization
        .is_some_and(|value| !(0.0..=1.0).contains(&value) || value == 0.0)
    {
        return Err(ManagedError::InvalidArgument(
            "--gpu-memory-utilization must be greater than 0 and at most 1".to_owned(),
        ));
    }

    let mut backend_parameters = vec![format!("--tensor-parallel-size={tensor_parallel_size}")];
    if let Some(parameter) = arguments.runner.backend_parameter() {
        backend_parameters.push(parameter.to_owned());
    }
    if let Some(value) = arguments.max_model_len {
        backend_parameters.push(format!("--max-model-len={value}"));
    }
    if let Some(value) = arguments.gpu_memory_utilization {
        backend_parameters.push(format!("--gpu-memory-utilization={value}"));
    }
    if let Some(value) = arguments.dtype {
        backend_parameters.push(format!("--dtype={}", value.as_str()));
    }
    if arguments.trust_remote_code {
        backend_parameters.push("--trust-remote-code".to_owned());
    }
    if arguments.enforce_eager {
        backend_parameters.push("--enforce-eager".to_owned());
    }

    let worker_selector = arguments.worker;
    let categories = arguments
        .category
        .into_iter()
        .map(|category| category.as_str().to_owned())
        .collect();
    Ok(PreparedModelCreate {
        request: ModelCreate {
            cluster_id: None,
            name: arguments.name,
            source: ModelSource(arguments.source.unwrap_or_else(|| "local_path".into())),
            categories,
            local_path: arguments.local_path.map(|p| p.display().to_string()),
            model_scope_model_id: arguments.model_id,
            replicas: 1,
            backend: "vLLM".to_owned(),
            image_name: arguments.image,
            worker_selector: BTreeMap::new(),
            gpu_selector: GpuSelector {
                // GPU IDs require the Server-reported accelerator type, which
                // is resolved only after local CLI validation succeeds.
                gpu_ids: Vec::new(),
                gpus_per_replica: tensor_parallel_size,
            },
            backend_parameters,
            distributed_inference_across_workers: false,
            // Server exposes the route only after a healthy instance reaches
            // RUNNING, so enabling it here does not bypass Worker readiness.
            enable_model_route: true,
        },
        worker_selector,
        gpu_indexes,
    })
}

fn bind_model_create_to_worker(
    mut prepared: PreparedModelCreate,
    worker: &WorkerPublic,
) -> Result<ModelCreate, ManagedError> {
    let backend = selected_accelerator_backend(worker, &prepared.gpu_indexes)?;
    prepared
        .request
        .worker_selector
        .insert("worker-name".to_owned(), worker.name.clone());
    prepared.request.gpu_selector.gpu_ids = prepared
        .gpu_indexes
        .iter()
        .map(|index| format!("{}:{backend}:{index}", worker.name))
        .collect();
    Ok(prepared.request)
}

fn selected_accelerator_backend(
    worker: &WorkerPublic,
    gpu_indexes: &[u32],
) -> Result<String, ManagedError> {
    let devices = worker
        .status
        .as_ref()
        .and_then(|status| status.get("gpu_devices"))
        .and_then(Value::as_array)
        .ok_or_else(|| {
            ManagedError::InvalidArgument(format!(
                "Worker '{}' has no GPU device inventory",
                worker.name
            ))
        })?;
    let mut selected_backends = BTreeSet::new();
    for index in gpu_indexes {
        let matches: Vec<&Value> = devices
            .iter()
            .filter(|device| device.get("index").and_then(Value::as_u64) == Some(u64::from(*index)))
            .collect();
        if matches.len() != 1 {
            return Err(ManagedError::InvalidArgument(format!(
                "Worker '{}' must report exactly one GPU with index {index}",
                worker.name
            )));
        }
        let backend = matches[0]
            .get("type")
            .and_then(Value::as_str)
            .filter(|backend| {
                !backend.is_empty()
                    && backend.trim() == *backend
                    && !backend.contains(':')
                    && !backend.chars().any(char::is_control)
            })
            .ok_or_else(|| {
                ManagedError::InvalidArgument(format!(
                    "Worker '{}' GPU {index} has no valid accelerator type",
                    worker.name
                ))
            })?;
        selected_backends.insert(backend.to_owned());
    }
    if selected_backends.len() != 1 {
        return Err(ManagedError::InvalidArgument(format!(
            "Worker '{}' selected GPUs use more than one accelerator type",
            worker.name
        )));
    }
    Ok(selected_backends
        .into_iter()
        .next()
        .expect("one selected accelerator type"))
}

async fn resolve_model<T: Transport>(
    client: &ServerClient<T>,
    token: &SecretToken,
    selector: &str,
) -> Result<ModelPublic, ManagedError> {
    if let Ok(id) = selector.parse::<i64>() {
        return client.get_model(token, id).await.map_err(Into::into);
    }
    let exact: Vec<ModelPublic> = client
        .search_models(token, selector)
        .await?
        .items
        .into_iter()
        .filter(|model| model.name == selector)
        .collect();
    match exact.as_slice() {
        [model] => Ok(model.clone()),
        [] => Err(ManagedError::NotFound("Model", selector.to_owned())),
        _ => Err(ManagedError::Ambiguous("Model", selector.to_owned())),
    }
}

async fn resolve_worker<T: Transport>(
    client: &ServerClient<T>,
    token: &SecretToken,
    selector: &str,
) -> Result<WorkerPublic, ManagedError> {
    if let Ok(id) = selector.parse::<i64>() {
        if id <= 0 {
            return Err(ManagedError::InvalidArgument(
                "Worker ID must be a positive integer".to_owned(),
            ));
        }
        let worker = client.get_worker(token, id).await?;
        if worker.id != id {
            return Err(
                ClientError::Contract("Server returned a different Worker ID".into()).into(),
            );
        }
        return Ok(worker);
    }
    let page = client.list_workers(token).await?;
    let complete = page.pagination.total == page.items.len() as u64;
    let exact: Vec<WorkerPublic> = page
        .items
        .into_iter()
        .filter(|worker| worker.name == selector)
        .collect();
    match exact.as_slice() {
        // Duplicate names already prove ambiguity. A partial page cannot prove uniqueness.
        [_] | [] if !complete => {
            Err(ClientError::Contract("incomplete Worker list for exact name lookup".into()).into())
        }
        [worker] => Ok(worker.clone()),
        [] => Err(ManagedError::NotFound("Worker", selector.to_owned())),
        _ => Err(ManagedError::Ambiguous("Worker", selector.to_owned())),
    }
}

async fn wait_for_model<T: Transport>(
    client: &ServerClient<T>,
    token: &SecretToken,
    model: &ModelPublic,
    worker_id: i64,
    timeout: Duration,
    mut instance_watch: WatchConnection<ModelInstancePublic>,
    mut transition_sink: Option<&mut dyn FnMut(ModelProgress<'_>)>,
) -> Result<(Vec<ModelInstancePublic>, Vec<ModelTransition>), ManagedError> {
    let deadline = Instant::now() + timeout.max(Duration::from_secs(1));
    let model_id = model.id;
    let validate = |instance: &ModelInstancePublic| -> Result<(), ClientError> {
        if model.source.0 == "model_scope" && instance.state.0 == "running" {
            model.validate_model_scope_instance(instance, worker_id)?;
        }
        Ok(())
    };
    let check_snapshot = |items: &mut [ModelInstancePublic]| -> Result<(), ManagedError> {
        for instance in items.iter_mut() {
            validate(instance)?;
            prepare_instance_output(instance, token);
        }
        if items.iter().any(|i| i.state.0 == "error") {
            return Err(ManagedError::ModelFailed {
                states: summarize_states(items),
            });
        }
        Ok(())
    };
    let mut last_states = BTreeMap::<i64, String>::new();
    let mut last_progress = BTreeMap::new();
    let mut transitions = Vec::new();
    let mut latest_instances = Vec::new();
    let mut poll = tokio::time::interval(Duration::from_millis(500));
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let deadline_sleep = tokio::time::sleep_until(deadline);
    tokio::pin!(deadline_sleep);

    loop {
        tokio::select! {
            _ = &mut deadline_sleep => {
                return Err(ManagedError::WaitTimeout {
                    states: summarize_states(&latest_instances),
                });
            }
            _ = poll.tick() => {
                latest_instances = client
                    .list_model_instances_for_model(token, model_id)
                    .await?
                    .items;
                check_snapshot(&mut latest_instances)?;
                if observed_running(&latest_instances, &last_states) {
                    return Ok((latest_instances, transitions));
                }
            }
            event = instance_watch.next_event() => {
                match event? {
                    Some(WatchEvent::Created(instance) | WatchEvent::Updated(instance))
                        if instance.model_id == model_id =>
                    {
                        validate(&instance)?;
                        let mut instance = instance;
                        prepare_instance_output(&mut instance, token);
                        let transition = ModelTransition::from(&instance);
                        let changed = transition.download_progress.is_some_and(|percent| {
                            last_progress.insert(instance.id, percent) != Some(percent)
                        });
                        if changed || last_states.get(&instance.id) != Some(&instance.state.0) {
                            last_states.insert(instance.id, instance.state.0.clone());
                            if let Some(sink) = transition_sink.as_mut() {
                                sink(ModelProgress::Instance(&transition));
                            }
                            transitions.push(transition);
                        }
                        if observed_running(&latest_instances, &last_states) {
                            return Ok((latest_instances, transitions));
                        }
                    }
                    Some(WatchEvent::Deleted { id }) if last_states.contains_key(&id) => {
                        return Err(ManagedError::ModelFailed {
                            states: format!("instance {id} was deleted while waiting"),
                        });
                    }
                    Some(WatchEvent::Unknown { id }) => {
                        return Err(ClientError::Watch(format!(
                            "model instance watch returned unknown event for {id}"
                        )).into());
                    }
                    Some(WatchEvent::Created(_) | WatchEvent::Updated(_))
                    | Some(WatchEvent::Deleted { .. })
                    | Some(WatchEvent::Heartbeat) => {}
                    None => {
                        latest_instances = client
                            .list_model_instances_for_model(token, model_id)
                            .await?
                            .items;
                        check_snapshot(&mut latest_instances)?;
                        if observed_running(&latest_instances, &last_states) {
                            return Ok((latest_instances, transitions));
                        }
                        return Err(ClientError::Watch(
                            "model instance watch ended while waiting".to_owned(),
                        ).into());
                    }
                }
            }
        }
    }
}

fn observed_running(
    instances: &[ModelInstancePublic],
    last_states: &BTreeMap<i64, String>,
) -> bool {
    !instances.is_empty()
        && instances.iter().all(|instance| {
            instance.state.0 == "running"
                && last_states
                    .get(&instance.id)
                    .is_some_and(|state| state == "running")
        })
}

fn summarize_states(instances: &[ModelInstancePublic]) -> String {
    if instances.is_empty() {
        return "no instances".to_owned();
    }
    instances
        .iter()
        .map(|instance| format!("{}={}", instance.id, table_value(&instance.state.0)))
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Serialize)]
struct ContextView<'a> {
    name: &'a str,
    server_url: &'a Url,
    token_file: &'a PathBuf,
    active: bool,
}

fn context_view<'a>(context: &'a Context, active: Option<&Context>) -> ContextView<'a> {
    ContextView {
        name: &context.name,
        server_url: &context.server_url,
        token_file: &context.token_file,
        active: active.is_some_and(|active| active.name == context.name),
    }
}

fn render_context(
    output_format: OutputFormat,
    context: &Context,
    active: Option<&Context>,
) -> Result<Execution, ManagedError> {
    let view = context_view(context, active);
    let output = match output_format {
        OutputFormat::Json => to_json(&view)?,
        OutputFormat::Table => format!(
            "name: {}\nserver_url: {}\ntoken_file: {}\nactive: {}\n",
            table_value(view.name),
            view.server_url,
            table_value(&view.token_file.display().to_string()),
            view.active
        ),
    };
    success(output)
}

fn render_context_list(
    output_format: OutputFormat,
    active: Option<&str>,
    contexts: &[Context],
) -> Result<Execution, ManagedError> {
    let views: Vec<ContextView<'_>> = contexts
        .iter()
        .map(|context| ContextView {
            name: &context.name,
            server_url: &context.server_url,
            token_file: &context.token_file,
            active: active == Some(context.name.as_str()),
        })
        .collect();
    let output = match output_format {
        OutputFormat::Json => to_json(&views)?,
        OutputFormat::Table => {
            let mut output = String::from("ACTIVE\tNAME\tSERVER\tTOKEN_FILE\n");
            for view in views {
                writeln!(
                    output,
                    "{}\t{}\t{}\t{}",
                    if view.active { "*" } else { "" },
                    table_value(view.name),
                    view.server_url,
                    table_value(&view.token_file.display().to_string())
                )
                .expect("write to String");
            }
            output
        }
    };
    success(output)
}

#[derive(Serialize)]
struct RemovedContextView<'a> {
    removed: bool,
    name: &'a str,
}

fn render_removed_context(
    output_format: OutputFormat,
    context: &Context,
) -> Result<Execution, ManagedError> {
    let view = RemovedContextView {
        removed: true,
        name: &context.name,
    };
    let output = match output_format {
        OutputFormat::Json => to_json(&view)?,
        OutputFormat::Table => format!("removed: true\nname: {}\n", table_value(&context.name)),
    };
    success(output)
}

// A remote resource can carry arbitrary Server extensions, including storage URLs.
fn prepare_model_output(model: &mut ModelPublic) {
    if model.source.0 == "model_scope" {
        model.env = None;
        model.extensions.retain(|k, v| match k.as_str() {
            "model_scope_model_id" => v
                .as_str()
                .is_some_and(gpustack_client::types::is_model_scope_repository),
            "cluster_id" | "owner_principal_id" | "replicas" | "ready_replicas" => v.is_number(),
            _ => false,
        });
    }
}

fn prepare_instance_output(instance: &mut ModelInstancePublic, token: &SecretToken) {
    if instance.source.0 == "model_scope" {
        instance
            .extensions
            .retain(|k, v| k == "model_file_id" && v.is_number());
        if let Some(message) = &mut instance.state_message {
            *message = files::safe_diagnostic(message, token);
        }
    }
}

fn model_location(model: &ModelPublic) -> &str {
    if model.source.0 == "model_scope" {
        model.model_scope_repository().unwrap_or("-")
    } else {
        model.local_path.as_deref().unwrap_or("-")
    }
}

fn render_models(
    output_format: OutputFormat,
    models: &[ModelPublic],
) -> Result<Execution, ManagedError> {
    let output = match output_format {
        OutputFormat::Json => to_json(&models)?,
        OutputFormat::Table => {
            let mut output = if models.iter().any(|m| m.source.0 == "model_scope") {
                String::from("ID\tNAME\tSOURCE\tBACKEND\tPATH_OR_REPOSITORY\n")
            } else {
                String::from("ID\tNAME\tSOURCE\tBACKEND\tLOCAL_PATH\n")
            };
            for model in models {
                writeln!(
                    output,
                    "{}\t{}\t{}\t{}\t{}",
                    model.id,
                    table_value(&model.name),
                    table_value(&model.source.0),
                    table_value(model.backend.as_deref().unwrap_or("unknown")),
                    table_value(model_location(model))
                )
                .expect("write to String");
            }
            output
        }
    };
    success(output)
}

fn render_model(
    output_format: OutputFormat,
    model: &ModelPublic,
) -> Result<Execution, ManagedError> {
    let output = match output_format {
        OutputFormat::Json => to_json(model)?,
        OutputFormat::Table => format!(
            "id: {}\nname: {}\nsource: {}\nbackend: {}\n{}: {}\nimage: {}\n",
            model.id,
            table_value(&model.name),
            table_value(&model.source.0),
            table_value(model.backend.as_deref().unwrap_or("unknown")),
            if model.source.0 == "model_scope" {
                "model_scope_model_id"
            } else {
                "local_path"
            },
            table_value(model_location(model)),
            table_value(model.image_name.as_deref().unwrap_or("-"))
        ),
    };
    success(output)
}

#[derive(Serialize)]
struct ModelStatusView<'a> {
    model: &'a ModelPublic,
    instances: &'a [ModelInstancePublic],
}

fn render_model_status(
    output_format: OutputFormat,
    model: &ModelPublic,
    instances: &[ModelInstancePublic],
) -> Result<Execution, ManagedError> {
    let output = match output_format {
        OutputFormat::Json => to_json(&ModelStatusView { model, instances })?,
        OutputFormat::Table => {
            let mut output = format!(
                "model_id: {}\nmodel_name: {}\n",
                model.id,
                table_value(&model.name)
            );
            writeln!(output, "INSTANCE_ID\tNAME\tSTATE\tWORKER\tPORT\tMESSAGE")
                .expect("write to String");
            for instance in instances {
                writeln!(
                    output,
                    "{}\t{}\t{}\t{}\t{}\t{}",
                    instance.id,
                    table_value(&instance.name),
                    table_value(&instance.state.0),
                    table_value(instance.worker_name.as_deref().unwrap_or("-")),
                    instance
                        .port
                        .map_or_else(|| "-".to_owned(), |port| port.to_string()),
                    table_value(instance.state_message.as_deref().unwrap_or(""))
                )
                .expect("write to String");
            }
            output
        }
    };
    success(output)
}

pub enum ModelProgress<'a> {
    Created(i64),
    Instance(&'a ModelTransition),
    File(&'a ModelFilePublic),
}

impl ModelProgress<'_> {
    pub fn event_line(&self) -> String {
        match self {
            Self::Created(id) => format!("model={id} created"),
            Self::Instance(transition) => transition.event_line(),
            Self::File(file) => format!(
                "model_file={} state={} progress={}%",
                file.id,
                table_value(&file.state.0),
                file.download_progress.unwrap_or_default()
            ),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelTransition {
    instance_id: i64,
    instance_name: String,
    state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    download_progress: Option<f64>,
    state_message: Option<String>,
}

impl From<&ModelInstancePublic> for ModelTransition {
    fn from(instance: &ModelInstancePublic) -> Self {
        Self {
            instance_id: instance.id,
            instance_name: instance.name.clone(),
            state: instance.state.0.clone(),
            download_progress: instance.download_progress.filter(|_| {
                instance.source.0 == "model_scope" && instance.state.0 == "downloading"
            }),
            state_message: instance.state_message.clone(),
        }
    }
}

impl ModelTransition {
    #[must_use]
    pub fn event_line(&self) -> String {
        let message = self
            .state_message
            .as_deref()
            .filter(|message| !message.is_empty())
            .map_or_else(String::new, |message| {
                format!(" message={}", table_value(message))
            });
        let progress = self
            .download_progress
            .map(|percent| format!(" progress={percent}%"))
            .unwrap_or_default();
        format!(
            "model_instance={} name={} state={}{progress}{}",
            self.instance_id,
            table_value(&self.instance_name),
            table_value(&self.state),
            message
        )
    }
}

#[derive(Serialize)]
struct ModelDeployView<'a> {
    model: &'a ModelPublic,
    instances: &'a [ModelInstancePublic],
    transitions: &'a [ModelTransition],
}

fn render_model_deploy(
    output_format: OutputFormat,
    model: &ModelPublic,
    instances: &[ModelInstancePublic],
    transitions: &[ModelTransition],
) -> Result<Execution, ManagedError> {
    if matches!(output_format, OutputFormat::Json) {
        return success(to_json(&ModelDeployView {
            model,
            instances,
            transitions,
        })?);
    }
    let mut output = format!(
        "created: true\nmodel_id: {}\nname: {}\n",
        model.id,
        table_value(&model.name)
    );
    for transition in transitions {
        writeln!(
            output,
            "transition: instance={} state={}",
            transition.instance_id,
            table_value(&transition.state)
        )
        .expect("write to String");
    }
    success(output)
}

#[derive(Serialize)]
struct DeletedModelView<'a> {
    deleted: bool,
    id: i64,
    name: &'a str,
}

fn render_deleted_model(
    output_format: OutputFormat,
    model: &ModelPublic,
) -> Result<Execution, ManagedError> {
    let view = DeletedModelView {
        deleted: true,
        id: model.id,
        name: &model.name,
    };
    let output = match output_format {
        OutputFormat::Json => to_json(&view)?,
        OutputFormat::Table => format!(
            "deleted: true\nid: {}\nname: {}\n",
            model.id,
            table_value(&model.name)
        ),
    };
    success(output)
}

#[derive(Serialize)]
struct WorkerView<'a> {
    id: i64,
    name: &'a str,
    hostname: Option<&'a str>,
    ip: Option<&'a str>,
    ifname: Option<&'a str>,
    port: Option<u64>,
    metrics_port: Option<u64>,
    state: Option<&'a str>,
    state_message: Option<&'a str>,
    unreachable: Option<bool>,
    heartbeat_time: Option<&'a str>,
    maintenance: Option<&'a WorkerMaintenance>,
    worker_version: Option<&'a str>,
    labels: &'a BTreeMap<String, String>,
    gpu_count: Option<usize>,
    status: Option<&'a serde_json::Value>,
}

fn worker_view(worker: &WorkerPublic) -> WorkerView<'_> {
    // Worker responses flatten provider fields, so operator output must use an explicit safe list.
    WorkerView {
        id: worker.id,
        name: &worker.name,
        hostname: worker
            .extensions
            .get("hostname")
            .and_then(|value| value.as_str()),
        ip: worker.extensions.get("ip").and_then(|value| value.as_str()),
        ifname: worker
            .extensions
            .get("ifname")
            .and_then(|value| value.as_str()),
        port: worker
            .extensions
            .get("port")
            .and_then(|value| value.as_u64()),
        metrics_port: worker
            .extensions
            .get("metrics_port")
            .and_then(|value| value.as_u64()),
        state: worker
            .extensions
            .get("state")
            .and_then(|value| value.as_str()),
        state_message: worker
            .extensions
            .get("state_message")
            .and_then(|value| value.as_str()),
        unreachable: worker
            .extensions
            .get("unreachable")
            .and_then(|value| value.as_bool()),
        heartbeat_time: worker
            .extensions
            .get("heartbeat_time")
            .and_then(|value| value.as_str()),
        maintenance: worker.maintenance.as_ref(),
        worker_version: worker.worker_version.as_deref(),
        labels: &worker.labels,
        gpu_count: worker
            .status
            .as_ref()
            .and_then(|status| status.get("gpu_devices"))
            .and_then(|gpu_devices| gpu_devices.as_array())
            .map(Vec::len),
        status: worker.status.as_ref(),
    }
}

fn render_worker(
    output_format: OutputFormat,
    worker: &WorkerPublic,
) -> Result<Execution, ManagedError> {
    let view = worker_view(worker);
    let output = match output_format {
        OutputFormat::Json => to_json(&view)?,
        OutputFormat::Table => {
            let labels = view
                .labels
                .iter()
                .map(|(key, value)| format!("{}={}", table_value(key), table_value(value)))
                .collect::<Vec<_>>()
                .join(",");
            let status = view
                .status
                .map(serde_json::to_string)
                .transpose()?
                .unwrap_or_else(|| "-".to_owned());
            format!(
                "id: {}\nname: {}\nhostname: {}\nip: {}\nifname: {}\nport: {}\nmetrics_port: {}\nstate: {}\nstate_message: {}\nunreachable: {}\nheartbeat_time: {}\nmaintenance_enabled: {}\nmaintenance_message: {}\nworker_version: {}\nlabels: {}\ngpu_count: {}\nstatus: {}\n",
                view.id,
                table_value(view.name),
                table_value(view.hostname.unwrap_or("-")),
                table_value(view.ip.unwrap_or("-")),
                table_value(view.ifname.unwrap_or("-")),
                view.port
                    .map_or_else(|| "-".to_owned(), |port| port.to_string()),
                view.metrics_port
                    .map_or_else(|| "-".to_owned(), |port| port.to_string()),
                table_value(view.state.unwrap_or("-")),
                table_value(view.state_message.unwrap_or("-")),
                view.unreachable
                    .map_or_else(|| "-".to_owned(), |unreachable| unreachable.to_string()),
                table_value(view.heartbeat_time.unwrap_or("-")),
                view.maintenance.map_or_else(
                    || "-".to_owned(),
                    |maintenance| maintenance.enabled.to_string()
                ),
                table_value(
                    view.maintenance
                        .and_then(|maintenance| maintenance.message.as_deref())
                        .unwrap_or("-"),
                ),
                table_value(view.worker_version.unwrap_or("-")),
                labels,
                view.gpu_count
                    .map_or_else(|| "-".to_owned(), |count| count.to_string()),
                table_value(&status)
            )
        }
    };
    success(output)
}

#[derive(Serialize)]
struct MaintenanceView<'a> {
    worker_id: i64,
    worker_name: &'a str,
    before: Option<&'a WorkerMaintenance>,
    after: Option<&'a WorkerMaintenance>,
}

fn render_maintenance_change(
    output_format: OutputFormat,
    before: &WorkerPublic,
    after: &WorkerPublic,
) -> Result<Execution, ManagedError> {
    let view = MaintenanceView {
        worker_id: after.id,
        worker_name: &after.name,
        before: before.maintenance.as_ref(),
        after: after.maintenance.as_ref(),
    };
    let output = match output_format {
        OutputFormat::Json => to_json(&view)?,
        OutputFormat::Table => format!(
            "worker_id: {}\nworker_name: {}\nbefore_enabled: {}\nafter_enabled: {}\n",
            after.id,
            table_value(&after.name),
            before
                .maintenance
                .as_ref()
                .is_some_and(|value| value.enabled),
            after
                .maintenance
                .as_ref()
                .is_some_and(|value| value.enabled)
        ),
    };
    success(output)
}

fn to_json(value: &impl Serialize) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(value).map(|output| format!("{output}\n"))
}

fn table_value(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                write!(escaped, "\\u{{{:04x}}}", character as u32).expect("write to String");
            }
            character => escaped.push(character),
        }
    }
    escaped
}

fn success(output: String) -> Result<Execution, ManagedError> {
    Ok(Execution {
        output,
        exit_code: EXIT_SUCCESS,
    })
}

#[derive(Debug, Error)]
pub enum ManagedError {
    #[error(transparent)]
    Context(#[from] ContextStoreError),
    #[error(transparent)]
    Client(#[from] ClientError),
    #[error("invalid CLI argument: {0}")]
    InvalidArgument(String),
    #[error("{0}")]
    ConfirmationRequired(&'static str),
    #[error("{0} '{1}' was not found")]
    NotFound(&'static str, String),
    #[error("{0} selector '{1}' is ambiguous")]
    Ambiguous(&'static str, String),
    #[error("Worker '{0}' has no cluster assignment required for manual GPU selection")]
    WorkerClusterUnavailable(String),
    #[error("Model entered error state while waiting: {states}")]
    ModelFailed { states: String },
    #[error("Model '{model}' has {count} ModelInstances; R1 logs require exactly one")]
    ModelLogInstanceCount { model: String, count: usize },
    #[error("timed out waiting for Model to run; last states: {states}")]
    WaitTimeout { states: String },
    #[error(
        "ModelFile {0} failed. Inspect with 'model file status {0}' and retry with 'model file retry {0}'"
    )]
    DownloadFailed(i64),
    #[error("timed out waiting for ModelFile {0}. Resume with 'model file status {0} --wait'")]
    DownloadTimeout(i64),
    #[error("refusing ModelFile deletion: {0}")]
    UnsafeModelFile(String),
    #[error("failed to serialize command output")]
    Serialization(#[from] serde_json::Error),
}

impl ManagedError {
    #[must_use]
    pub const fn is_control_plane(&self) -> bool {
        matches!(
            self,
            Self::Client(_)
                | Self::NotFound(_, _)
                | Self::Ambiguous(_, _)
                | Self::WorkerClusterUnavailable(_)
                | Self::ModelFailed { .. }
                | Self::ModelLogInstanceCount { .. }
                | Self::WaitTimeout { .. }
                | Self::DownloadFailed(_)
                | Self::DownloadTimeout(_)
                | Self::UnsafeModelFile(_)
        )
    }
}

#[cfg(test)]
mod tests {
    mod downloads;
    mod remote_deploy;

    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use clap::Parser;
    use futures_util::stream;
    use gpustack_client::http::{
        HttpRequest, HttpResponse, Method, StreamResponse, TransportError,
    };
    use serde_json::{Value, json};
    use tempfile::tempdir;

    use super::*;
    use crate::{Cli, Command, WorkerCommand};

    const RUNNER_IMAGE: &str =
        "runner@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const MODEL_PAGE: &str =
        include_str!("../../../fixtures/server-v2.2.3/models-full-sync.response.json");
    const INSTANCE_PAGE: &str =
        include_str!("../../../fixtures/server-v2.2.3/model-instances-full-sync.response.json");
    const MODEL_FILE_PAGE: &str =
        include_str!("../../../fixtures/server-v2.2.3/model-files-full-sync.response.json");
    const WORKERS_ME: &str =
        include_str!("../../../fixtures/server-v2.2.3/workers-me.response.json");
    const EMBEDDING_REQUEST: &str =
        include_str!("../../../fixtures/m8emb/embeddings-multiple.request.json");
    const EMBEDDING_FLOAT_RESPONSE: &str =
        include_str!("../../../fixtures/m8emb/embeddings-float.response.json");
    const EMBEDDING_BASE64_RESPONSE: &str =
        include_str!("../../../fixtures/m8emb/embeddings-base64.response.json");

    #[derive(Clone, Default)]
    struct MockTransport {
        state: Arc<Mutex<MockState>>,
    }

    #[derive(Default)]
    struct MockState {
        requests: Vec<HttpRequest>,
        responses: VecDeque<Result<HttpResponse, TransportError>>,
        streams: VecDeque<Result<StreamResponse, TransportError>>,
    }

    impl MockTransport {
        fn push_json(&self, status: u16, body: impl Into<Vec<u8>>) {
            self.state
                .lock()
                .expect("mock lock")
                .responses
                .push_back(Ok(HttpResponse {
                    status,
                    content_type: Some("application/json".to_owned()),
                    body: body.into(),
                }));
        }

        fn requests(&self) -> Vec<HttpRequest> {
            self.state.lock().expect("mock lock").requests.clone()
        }

        fn push_stream(&self, content_type: &str, chunks: Vec<&'static [u8]>) {
            let chunks = chunks
                .into_iter()
                .map(|chunk| Ok(chunk.to_vec()))
                .collect::<Vec<_>>();
            self.state
                .lock()
                .expect("mock lock")
                .streams
                .push_back(Ok(StreamResponse {
                    status: 200,
                    content_type: Some(content_type.to_owned()),
                    chunks: Box::pin(stream::iter(chunks)),
                    error_body: None,
                }));
        }

        fn push_owned_stream(&self, content_type: &str, chunks: Vec<Vec<u8>>) {
            let chunks = chunks.into_iter().map(Ok).collect::<Vec<_>>();
            self.state
                .lock()
                .expect("mock lock")
                .streams
                .push_back(Ok(StreamResponse {
                    status: 200,
                    content_type: Some(content_type.to_owned()),
                    chunks: Box::pin(stream::iter(chunks)),
                    error_body: None,
                }));
        }
    }

    impl Transport for MockTransport {
        async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
            let mut state = self.state.lock().expect("mock lock");
            state.requests.push(request);
            state
                .responses
                .pop_front()
                .unwrap_or_else(|| Err(TransportError::Request("missing response".to_owned())))
        }

        async fn open_stream(
            &self,
            request: HttpRequest,
        ) -> Result<StreamResponse, TransportError> {
            let mut state = self.state.lock().expect("mock lock");
            state.requests.push(request);
            state
                .streams
                .pop_front()
                .unwrap_or_else(|| Err(TransportError::Request("missing stream".to_owned())))
        }
    }

    fn item_from_page(raw: &str) -> Vec<u8> {
        let value: Value = serde_json::from_str(raw).expect("page JSON");
        serde_json::to_vec(&value["items"][0]).expect("item JSON")
    }

    fn worker_item_with_maintenance(enabled: bool) -> Vec<u8> {
        let mut value: Value = serde_json::from_str(WORKERS_ME).expect("Worker page JSON");
        value["items"][0]["maintenance"] = json!({
            "enabled": enabled,
            "message": enabled.then_some("planned maintenance")
        });
        serde_json::to_vec(&value["items"][0]).expect("Worker item JSON")
    }

    fn worker_page_with_cluster(name: &str, cluster_id: Option<i64>) -> Vec<u8> {
        worker_page_with_cluster_and_gpus(name, cluster_id, &[(0, "cuda"), (1, "cuda")])
    }

    fn worker_page_with_cluster_and_gpus(
        name: &str,
        cluster_id: Option<i64>,
        gpus: &[(u32, &str)],
    ) -> Vec<u8> {
        let mut value: Value = serde_json::from_str(WORKERS_ME).expect("Worker page JSON");
        value["items"][0]["name"] = json!(name);
        value["items"][0]["cluster_id"] = json!(cluster_id);
        value["items"][0]["status"]["gpu_devices"] = Value::Array(
            gpus.iter()
                .map(|(index, backend)| {
                    json!({
                        "index": index,
                        "type": backend,
                    })
                })
                .collect(),
        );
        serde_json::to_vec(&value).expect("Worker page JSON")
    }

    fn worker_with_cluster_and_gpus(
        name: &str,
        cluster_id: Option<i64>,
        gpus: &[(u32, &str)],
    ) -> WorkerPublic {
        let page: Value =
            serde_json::from_slice(&worker_page_with_cluster_and_gpus(name, cluster_id, gpus))
                .expect("Worker page JSON");
        serde_json::from_value(page["items"][0].clone()).expect("Worker response")
    }

    #[tokio::test]
    async fn deploy_rejects_mutable_images_before_contacting_the_server() {
        for (source, image) in [
            (
                "--source model_scope --model-id Qwen/Qwen2.5-0.5B-Instruct",
                "runner:v1",
            ),
            ("--local-path /models/demo", "runner@sha256:abcd"),
        ] {
            let Command::Model(arguments) = Cli::try_parse_from(
                "gpustack-rs model deploy demo --worker node --gpu 0 --wait --image"
                    .split_whitespace()
                    .chain([image])
                    .chain(source.split_whitespace()),
            )
            .unwrap()
            .command
            else {
                unreachable!()
            };
            let mock = MockTransport::default();
            let client =
                ServerClient::new(Url::parse("http://example.invalid/").unwrap(), mock.clone())
                    .unwrap();
            let error = run_model_command(
                OutputFormat::Json,
                Duration::from_secs(1),
                &client,
                &SecretToken::new("operator-secret").unwrap(),
                arguments,
                None,
            )
            .await
            .unwrap_err();
            assert!(mock.requests().is_empty());
            assert!(matches!(error, ManagedError::InvalidArgument(message)
                if message.contains("--image") && message.contains("sha256:")));
        }
    }

    #[test]
    fn complete_managed_command_surface_parses() {
        for command in [
            vec![
                "gpustack-rs",
                "context",
                "add",
                "prod",
                "--server-url",
                "http://127.0.0.1",
                "--token-file",
                "/run/secrets/operator",
            ],
            vec!["gpustack-rs", "context", "use", "prod"],
            vec!["gpustack-rs", "context", "list"],
            vec!["gpustack-rs", "context", "remove", "prod", "--yes"],
            vec![
                "gpustack-rs",
                "model",
                "deploy",
                "demo",
                "--worker",
                "rust-worker",
                "--local-path",
                "/models/demo",
                "--image",
                RUNNER_IMAGE,
                "--gpu",
                "0",
            ],
            vec!["gpustack-rs", "model", "list"],
            vec!["gpustack-rs", "model", "get", "demo"],
            vec!["gpustack-rs", "model", "status", "demo"],
            vec![
                "gpustack-rs",
                "model",
                "logs",
                "demo",
                "--tail",
                "20",
                "--follow",
            ],
            vec![
                "gpustack-rs",
                "model",
                "file",
                "list",
                "--worker",
                "rust-worker",
            ],
            vec!["gpustack-rs", "model", "file", "get", "401"],
            vec!["gpustack-rs", "model", "file", "delete", "401", "--yes"],
            vec!["gpustack-rs", "model", "delete", "demo", "--yes"],
            vec!["gpustack-rs", "inference", "models"],
            vec![
                "gpustack-rs",
                "inference",
                "chat",
                "--model",
                "demo",
                "--prompt",
                "hello",
                "--stream",
            ],
            vec![
                "gpustack-rs",
                "inference",
                "completion",
                "--model",
                "demo",
                "--prompt",
                "hello",
            ],
            vec![
                "gpustack-rs",
                "inference",
                "embeddings",
                "--model",
                "contract-embed",
                "--input",
                "hello",
                "--input",
                "world",
                "--encoding-format",
                "float",
            ],
            vec!["gpustack-rs", "worker", "get", "rust-worker"],
            vec![
                "gpustack-rs",
                "worker",
                "maintenance",
                "enable",
                "rust-worker",
            ],
            vec![
                "gpustack-rs",
                "worker",
                "maintenance",
                "disable",
                "rust-worker",
                "--yes",
            ],
        ] {
            Cli::try_parse_from(command).expect("parse managed command");
        }
    }

    #[tokio::test]
    async fn model_logs_resolves_one_instance_and_streams_only_through_server() {
        let transport = MockTransport::default();
        transport.push_json(200, item_from_page(MODEL_PAGE));
        transport.push_json(200, INSTANCE_PAGE);
        transport.push_stream("application/octet-stream", vec![b"first\n", b"second\n"]);
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base/").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let mut streamed = Vec::new();
        let mut sink = |chunk: &[u8]| streamed.extend_from_slice(chunk);

        let execution = run_model_command_with_stream(
            OutputFormat::Table,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::Logs(ModelLogsArgs {
                    model: "201".to_string(),
                    tail: 20,
                    follow: true,
                    previous: false,
                }),
            },
            None,
            Some(&mut sink),
        )
        .await
        .expect("model logs");

        assert!(execution.output.is_empty());
        assert_eq!(streamed, b"first\nsecond\n");
        let requests = transport.requests();
        assert_eq!(requests.len(), 3);
        assert_eq!(requests[0].url.path(), "/base/v2/models/201");
        assert_eq!(
            requests[1].url.as_str(),
            "http://127.0.0.1/base/v2/model-instances?page=-1&model_id=201"
        );
        assert_eq!(
            requests[2].url.as_str(),
            "http://127.0.0.1/base/v2/model-instances/301/logs?tail=20&follow=true&previous=false"
        );
        assert_eq!(requests[2].method, Method::Get);
        assert!(requests[2].timeout.is_none());
    }

    #[tokio::test]
    async fn inference_commands_use_server_openai_paths_and_preserve_stream_chunks() {
        let transport = MockTransport::default();
        transport.push_json(200, br#"{"object":"list","data":[]}"#);
        transport.push_json(200, br#"{"id":"chat-1","choices":[]}"#);
        transport.push_stream(
            "text/event-stream; charset=utf-8",
            vec![b"data: one\n\n", b"data: [DONE]\n\n"],
        );
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base/").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");

        let models = run_inference_command(
            OutputFormat::Json,
            &client,
            &token,
            InferenceArgs {
                command: InferenceSubcommand::Models,
            },
            None,
        )
        .await
        .expect("inference models");
        assert_eq!(models.output, "{\"data\":[],\"object\":\"list\"}\n");

        let buffered = run_inference_command(
            OutputFormat::Json,
            &client,
            &token,
            InferenceArgs {
                command: InferenceSubcommand::Chat(InferenceRequestArgs {
                    model: "contract-qwen".to_string(),
                    prompt: "hello".to_string(),
                    max_tokens: Some(8),
                    stream: false,
                }),
            },
            None,
        )
        .await
        .expect("buffered inference");
        assert_eq!(buffered.output, "{\"choices\":[],\"id\":\"chat-1\"}\n");

        let mut streamed = Vec::new();
        let mut sink = |chunk: &[u8]| streamed.extend_from_slice(chunk);
        run_inference_command(
            OutputFormat::Table,
            &client,
            &token,
            InferenceArgs {
                command: InferenceSubcommand::Completion(InferenceRequestArgs {
                    model: "contract-qwen".to_string(),
                    prompt: "Once".to_string(),
                    max_tokens: None,
                    stream: true,
                }),
            },
            Some(&mut sink),
        )
        .await
        .expect("streaming inference");
        assert_eq!(streamed, b"data: one\n\ndata: [DONE]\n\n");

        let requests = transport.requests();
        assert_eq!(requests[0].url.path(), "/base/v1/models");
        assert_eq!(requests[1].url.path(), "/base/v1/chat/completions");
        assert_eq!(requests[2].url.path(), "/base/v1/completions");
        assert_eq!(requests[1].method, Method::Post);
        let chat: Value =
            serde_json::from_slice(requests[1].body.as_deref().expect("chat request body"))
                .expect("chat request JSON");
        assert_eq!(chat["messages"][0]["role"], "user");
        assert_eq!(chat["max_tokens"], 8);
        assert_eq!(chat["stream"], false);
        let completion: Value = serde_json::from_slice(
            requests[2]
                .body
                .as_deref()
                .expect("completion request body"),
        )
        .expect("completion request JSON");
        assert_eq!(completion["prompt"], "Once");
        assert_eq!(completion["stream"], true);
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[tokio::test]
    async fn embedding_inference_uses_server_path_and_renders_float_and_base64() {
        let transport = MockTransport::default();
        transport.push_json(200, EMBEDDING_FLOAT_RESPONSE);
        transport.push_json(200, EMBEDDING_BASE64_RESPONSE);
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base/").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("embedding-operator-secret").expect("token");

        let json_output = run_inference_command(
            OutputFormat::Json,
            &client,
            &token,
            InferenceArgs {
                command: InferenceSubcommand::Embeddings(InferenceEmbeddingsArgs {
                    model: "contract-embed".to_string(),
                    input: vec!["hello".to_string(), "world".to_string()],
                    encoding_format: Some(EmbeddingEncodingFormat::Float),
                }),
            },
            None,
        )
        .await
        .expect("float embedding");
        assert_eq!(
            serde_json::from_str::<Value>(&json_output.output).expect("JSON output"),
            serde_json::from_str::<Value>(EMBEDDING_FLOAT_RESPONSE).expect("float response")
        );

        let table_output = run_inference_command(
            OutputFormat::Table,
            &client,
            &token,
            InferenceArgs {
                command: InferenceSubcommand::Embeddings(InferenceEmbeddingsArgs {
                    model: "contract-embed".to_string(),
                    input: vec!["hello".to_string()],
                    encoding_format: Some(EmbeddingEncodingFormat::Base64),
                }),
            },
            None,
        )
        .await
        .expect("base64 embedding");
        assert!(table_output.output.contains("model: contract-embed"));
        assert!(table_output.output.contains("usage.prompt_tokens: 1"));
        assert!(table_output.output.contains("0\t2\tbase64\tAACAPgAAAL8="));

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert!(
            requests
                .iter()
                .all(|request| request.url.path() == "/base/v1/embeddings")
        );
        assert!(
            requests
                .iter()
                .all(|request| request.method == Method::Post)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(
                requests[0].body.as_deref().expect("float request body")
            )
            .expect("float request JSON"),
            serde_json::from_str::<Value>(EMBEDDING_REQUEST).expect("request fixture")
        );
        assert_eq!(
            serde_json::from_slice::<Value>(
                requests[1].body.as_deref().expect("base64 request body")
            )
            .expect("base64 request JSON"),
            json!({
                "model": "contract-embed",
                "input": "hello",
                "encoding_format": "base64"
            })
        );
        assert!(!format!("{requests:?}").contains("embedding-operator-secret"));
    }

    #[test]
    fn embedding_table_limits_float_preview_and_reports_dimension() {
        let response = serde_json::from_str::<Value>(EMBEDDING_FLOAT_RESPONSE)
            .expect("float embedding response");

        let output = render_embeddings_response(OutputFormat::Table, &response)
            .expect("table output")
            .output;

        assert!(output.contains("usage.total_tokens: 4"));
        assert!(output.contains("0\t5\tfloat\t[0.1,-0.2,0.3,-0.4,...]"));
        assert!(output.contains("1\t5\tfloat\t[-0.5,0.4,-0.3,0.2,...]"));
    }

    #[test]
    fn embedding_arguments_fail_closed_before_transport() {
        assert!(
            Cli::try_parse_from([
                "gpustack-rs",
                "inference",
                "embeddings",
                "--model",
                "contract-embed"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "gpustack-rs",
                "inference",
                "embeddings",
                "--model",
                "contract-embed",
                "--input",
                "hello",
                "--encoding-format",
                "hex"
            ])
            .is_err()
        );
        let default_body = embeddings_body(InferenceEmbeddingsArgs {
            model: "contract-embed".to_string(),
            input: vec!["hello".to_string()],
            encoding_format: None,
        })
        .expect("default embedding request");
        assert_eq!(default_body["input"], "hello");
        assert!(default_body.get("encoding_format").is_none());
        for arguments in [
            InferenceEmbeddingsArgs {
                model: String::new(),
                input: vec!["hello".to_string()],
                encoding_format: None,
            },
            InferenceEmbeddingsArgs {
                model: "contract-embed".to_string(),
                input: Vec::new(),
                encoding_format: None,
            },
            InferenceEmbeddingsArgs {
                model: "contract-embed".to_string(),
                input: vec![String::new()],
                encoding_format: None,
            },
        ] {
            assert!(embeddings_body(arguments).is_err());
        }
    }

    #[test]
    fn table_values_escape_terminal_control_characters() {
        assert_eq!(
            table_value("safe\tline\n\u{001b}"),
            "safe\\tline\\n\\u{001b}"
        );
    }

    #[test]
    fn context_commands_persist_stable_state_without_credentials() {
        let temporary = tempdir().expect("temporary directory");
        let store = ContextStore::new(temporary.path().join("contexts.json"));
        let token_file = temporary.path().join("operator.token");

        let added = run_context_command(
            OutputFormat::Json,
            &store,
            ContextArgs {
                command: ContextSubcommand::Add(ContextAddArgs {
                    name: "test".to_owned(),
                    server_url: Url::parse("http://127.0.0.1/base").expect("URL"),
                    token_file: token_file.clone(),
                    use_now: true,
                }),
            },
        )
        .expect("add context");
        let added: Value = serde_json::from_str(&added.output).expect("add output JSON");
        assert_eq!(added["name"], "test");
        assert_eq!(added["active"], true);

        let selected = run_context_command(
            OutputFormat::Json,
            &store,
            ContextArgs {
                command: ContextSubcommand::Use(ContextNameArgs {
                    name: "test".to_owned(),
                }),
            },
        )
        .expect("use context");
        let selected: Value = serde_json::from_str(&selected.output).expect("use output JSON");
        assert_eq!(selected["active"], true);

        let listed = run_context_command(
            OutputFormat::Table,
            &store,
            ContextArgs {
                command: ContextSubcommand::List,
            },
        )
        .expect("list contexts");
        assert_eq!(
            listed.output,
            format!(
                "ACTIVE\tNAME\tSERVER\tTOKEN_FILE\n*\ttest\thttp://127.0.0.1/base\t{}\n",
                token_file.display()
            )
        );

        let error = run_context_command(
            OutputFormat::Json,
            &store,
            ContextArgs {
                command: ContextSubcommand::Remove(ContextRemoveArgs {
                    name: "test".to_owned(),
                    yes: false,
                }),
            },
        )
        .expect_err("remove confirmation");
        assert!(matches!(error, ManagedError::ConfirmationRequired(_)));
        assert_eq!(store.resolve(None).expect("context remains").name, "test");

        run_context_command(
            OutputFormat::Json,
            &store,
            ContextArgs {
                command: ContextSubcommand::Remove(ContextRemoveArgs {
                    name: "test".to_owned(),
                    yes: true,
                }),
            },
        )
        .expect("remove context");
        let stored = std::fs::read_to_string(store.path()).expect("read context store");
        assert!(!stored.contains("operator-secret"));
    }

    #[tokio::test]
    async fn deploy_builds_an_explicit_local_vllm_request_without_runtime_access() {
        let transport = MockTransport::default();
        transport.push_json(200, worker_page_with_cluster("rust-worker", Some(7)));
        transport.push_json(200, item_from_page(MODEL_PAGE));
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "demo",
            "--category",
            "embedding",
            "--runner",
            "pooling",
            "--worker",
            "rust-worker",
            "--local-path",
            "/models/demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "1",
            "--gpu",
            "0",
            "--max-model-len",
            "2048",
            "--enforce-eager",
        ])
        .expect("parse deploy");
        let Command::Model(arguments) = cli.command else {
            panic!("model command");
        };

        run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            arguments,
            None,
        )
        .await
        .expect("deploy");

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(
            requests[0].url.as_str(),
            "http://127.0.0.1/base/v2/workers?page=-1"
        );
        assert_eq!(requests[1].url.path(), "/base/v2/models");
        let body: Value =
            serde_json::from_slice(requests[1].body.as_deref().expect("request body"))
                .expect("request JSON");
        assert_eq!(body["cluster_id"], 7);
        assert_eq!(body["source"], "local_path");
        assert!(body.get("model_scope_model_id").is_none());
        assert_eq!(body["categories"], json!(["embedding"]));
        assert_eq!(body["worker_selector"]["worker-name"], "rust-worker");
        assert_eq!(
            body["gpu_selector"]["gpu_ids"],
            json!(["rust-worker:cuda:0", "rust-worker:cuda:1"])
        );
        assert_eq!(body["gpu_selector"]["gpus_per_replica"], 2);
        assert_eq!(body["enable_model_route"], true);
        assert_eq!(
            body["backend_parameters"],
            json!([
                "--tensor-parallel-size=2",
                "--runner=pooling",
                "--max-model-len=2048",
                "--enforce-eager"
            ])
        );
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[tokio::test]
    async fn deploy_uses_the_worker_reported_dtk_accelerator_type() {
        let transport = MockTransport::default();
        transport.push_json(
            200,
            worker_page_with_cluster_and_gpus("hygon-worker", Some(11), &[(0, "dtk")]),
        );
        transport.push_json(200, item_from_page(MODEL_PAGE));
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "dtk-demo",
            "--worker",
            "hygon-worker",
            "--local-path",
            "/models/dtk-demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "0",
        ])
        .expect("parse deploy");
        let Command::Model(arguments) = cli.command else {
            panic!("model command");
        };

        run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            arguments,
            None,
        )
        .await
        .expect("deploy");

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        let body: Value =
            serde_json::from_slice(requests[1].body.as_deref().expect("request body"))
                .expect("request JSON");
        assert_eq!(body["cluster_id"], 11);
        assert_eq!(body["worker_selector"]["worker-name"], "hygon-worker");
        assert_eq!(
            body["gpu_selector"]["gpu_ids"],
            json!(["hygon-worker:dtk:0"])
        );
    }

    #[tokio::test]
    async fn deploy_rejects_mixed_accelerator_types_before_model_creation() {
        let transport = MockTransport::default();
        transport.push_json(
            200,
            worker_page_with_cluster_and_gpus("mixed-worker", Some(12), &[(0, "cuda"), (1, "dtk")]),
        );
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "mixed-demo",
            "--worker",
            "mixed-worker",
            "--local-path",
            "/models/mixed-demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "0",
            "--gpu",
            "1",
        ])
        .expect("parse deploy");
        let Command::Model(arguments) = cli.command else {
            panic!("model command");
        };

        let error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            arguments,
            None,
        )
        .await
        .expect_err("mixed accelerator types");

        assert!(matches!(
            error,
            ManagedError::InvalidArgument(ref message)
                if message.contains("more than one accelerator type")
        ));
        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, Method::Get);
    }

    #[tokio::test]
    async fn deploy_rejects_an_unreported_gpu_index_before_model_creation() {
        let transport = MockTransport::default();
        transport.push_json(
            200,
            worker_page_with_cluster_and_gpus("hygon-worker", Some(11), &[(0, "dtk")]),
        );
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "missing-demo",
            "--worker",
            "hygon-worker",
            "--local-path",
            "/models/missing-demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "1",
        ])
        .expect("parse deploy");
        let Command::Model(arguments) = cli.command else {
            panic!("model command");
        };

        let error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            arguments,
            None,
        )
        .await
        .expect_err("unreported GPU index");

        assert!(matches!(
            error,
            ManagedError::InvalidArgument(ref message)
                if message.contains("exactly one GPU with index 1")
        ));
        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, Method::Get);
    }

    #[test]
    fn deploy_without_a_category_preserves_the_existing_llm_request_shape() {
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "demo",
            "--worker",
            "rust-worker",
            "--local-path",
            "/models/demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "0",
        ])
        .expect("parse deploy");
        let Command::Model(ModelArgs {
            command: ModelSubcommand::Deploy(arguments),
        }) = cli.command
        else {
            panic!("model deploy command");
        };

        let prepared = prepare_model_create(arguments).expect("prepared model create request");
        let worker = worker_with_cluster_and_gpus("rust-worker", Some(7), &[(0, "cuda")]);
        let request = bind_model_create_to_worker(prepared, &worker).expect("model create request");
        let value = serde_json::to_value(request).expect("serialize request");

        assert!(value.get("categories").is_none());
        assert_eq!(
            value["backend_parameters"],
            json!(["--tensor-parallel-size=1"])
        );
    }

    #[test]
    fn deploy_rejects_an_unsupported_vllm_runner() {
        let result = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "demo",
            "--runner",
            "generate",
            "--worker",
            "rust-worker",
            "--local-path",
            "/models/demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "0",
        ]);

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn deploy_rejects_a_worker_without_cluster_before_model_creation() {
        let transport = MockTransport::default();
        transport.push_json(200, worker_page_with_cluster("rust-worker-contract", None));
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "model",
            "deploy",
            "demo",
            "--worker",
            "rust-worker-contract",
            "--local-path",
            "/models/demo",
            "--image",
            RUNNER_IMAGE,
            "--gpu",
            "0",
        ])
        .expect("parse deploy");
        let Command::Model(arguments) = cli.command else {
            panic!("model command");
        };

        let error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            arguments,
            None,
        )
        .await
        .expect_err("Worker without cluster must be rejected");

        assert!(matches!(
            error,
            ManagedError::WorkerClusterUnavailable(name)
                if name == "rust-worker-contract"
        ));
        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, Method::Get);
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[tokio::test]
    async fn list_get_and_delete_use_managed_model_endpoints() {
        let transport = MockTransport::default();
        transport.push_json(200, MODEL_PAGE);
        transport.push_json(200, MODEL_PAGE);
        transport.push_json(200, item_from_page(MODEL_PAGE));
        transport.push_json(200, Vec::new());
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");

        let listed = run_model_command(
            OutputFormat::Table,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::List,
            },
            None,
        )
        .await
        .expect("list models");
        assert!(
            listed
                .output
                .starts_with("ID\tNAME\tSOURCE\tBACKEND\tLOCAL_PATH\n")
        );

        let fetched = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::Get(ModelSelectorArgs {
                    model: "contract-qwen".to_owned(),
                }),
            },
            None,
        )
        .await
        .expect("get model");
        let fetched: Value = serde_json::from_str(&fetched.output).expect("get output JSON");
        assert_eq!(fetched["id"], 201);

        let error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::Delete(ModelDeleteArgs {
                    model: "201".to_owned(),
                    yes: false,
                }),
            },
            None,
        )
        .await
        .expect_err("delete confirmation");
        assert!(matches!(error, ManagedError::ConfirmationRequired(_)));
        assert_eq!(transport.requests().len(), 2);

        let deleted = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::Delete(ModelDeleteArgs {
                    model: "201".to_owned(),
                    yes: true,
                }),
            },
            None,
        )
        .await
        .expect("delete model");
        let deleted: Value = serde_json::from_str(&deleted.output).expect("delete output JSON");
        assert_eq!(
            deleted,
            json!({"deleted": true, "id": 201, "name": "contract-qwen"})
        );

        let requests = transport.requests();
        assert_eq!(requests.len(), 4);
        assert_eq!(
            requests[0].url.as_str(),
            "http://127.0.0.1/base/v2/models?page=-1"
        );
        assert_eq!(
            requests[1].url.as_str(),
            "http://127.0.0.1/base/v2/models?page=-1&search=contract-qwen"
        );
        assert_eq!(requests[2].url.path(), "/base/v2/models/201");
        assert_eq!(requests[3].method, Method::Delete);
        assert_eq!(requests[3].url.path(), "/base/v2/models/201");
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[tokio::test]
    async fn model_file_get_and_delete_preserve_local_files() {
        let transport = MockTransport::default();
        let model_file = item_from_page(MODEL_FILE_PAGE);
        transport.push_json(200, model_file.clone());
        transport.push_json(200, model_file);
        transport.push_json(200, Vec::new());
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");

        let invalid_id_error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::Delete(ModelFileDeleteArgs {
                        model_file_id: 0,
                        yes: true,
                    }),
                }),
            },
            None,
        )
        .await
        .expect_err("zero ModelFile ID");
        assert!(matches!(invalid_id_error, ManagedError::InvalidArgument(_)));
        assert!(transport.requests().is_empty());

        let confirmation_error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::Delete(ModelFileDeleteArgs {
                        model_file_id: 401,
                        yes: false,
                    }),
                }),
            },
            None,
        )
        .await
        .expect_err("delete confirmation");
        assert!(matches!(
            confirmation_error,
            ManagedError::ConfirmationRequired(_)
        ));
        assert!(transport.requests().is_empty());

        let fetched = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::Get(ModelFileSelectorArgs { model_file_id: 401 }),
                }),
            },
            None,
        )
        .await
        .expect("get ModelFile");
        let fetched: Value = serde_json::from_str(&fetched.output).expect("ModelFile JSON");
        assert_eq!(fetched["id"], 401);
        assert_eq!(fetched["source"], "local_path");

        let deleted = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::Delete(ModelFileDeleteArgs {
                        model_file_id: 401,
                        yes: true,
                    }),
                }),
            },
            None,
        )
        .await
        .expect("delete ModelFile metadata");
        let deleted: Value = serde_json::from_str(&deleted.output).expect("delete JSON");
        assert_eq!(deleted["deleted"], true);
        assert_eq!(deleted["id"], 401);
        assert_eq!(deleted["local_files_preserved"], true);

        let requests = transport.requests();
        assert_eq!(requests.len(), 3);
        assert_eq!(requests[0].method, Method::Get);
        assert_eq!(requests[0].url.path(), "/base/v2/model-files/401");
        assert_eq!(requests[1].method, Method::Get);
        assert_eq!(requests[1].url.path(), "/base/v2/model-files/401");
        assert_eq!(requests[2].method, Method::Delete);
        assert_eq!(
            requests[2].url.as_str(),
            "http://127.0.0.1/base/v2/model-files/401?cleanup=false"
        );
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[tokio::test]
    async fn model_file_list_is_worker_scoped_sorted_and_stable() {
        let transport = MockTransport::default();
        transport.push_json(200, WORKERS_ME);

        let mut page: Value = serde_json::from_str(MODEL_FILE_PAGE).expect("ModelFile page JSON");
        let first = page["items"][0].clone();
        let mut second = first.clone();
        second["id"] = json!(402);
        second["local_path"] = json!("/srv/models/second");
        page["items"] = json!([second, first]);
        page["pagination"]["total"] = json!(2);
        transport.push_json(200, serde_json::to_vec(&page).expect("ModelFile page"));

        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let listed = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::List(ModelFileListArgs {
                        worker: "rust-worker-contract".to_owned(),
                    }),
                }),
            },
            None,
        )
        .await
        .expect("list ModelFiles");

        let listed: Value = serde_json::from_str(&listed.output).expect("ModelFile list JSON");
        assert_eq!(listed[0]["id"], 401);
        assert_eq!(listed[1]["id"], 402);
        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(
            requests[0].url.as_str(),
            "http://127.0.0.1/base/v2/workers?page=-1"
        );
        assert_eq!(
            requests[1].url.as_str(),
            "http://127.0.0.1/base/v2/model-files?page=-1&worker_id=101"
        );
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[tokio::test]
    async fn model_file_list_empty_table_is_successful() {
        let transport = MockTransport::default();
        transport.push_json(200, item_from_page(WORKERS_ME));
        transport.push_json(
            200,
            br#"{"items":[],"pagination":{"page":-1,"perPage":100,"total":0,"totalPage":0}}"#,
        );
        let client = ServerClient::new(Url::parse("http://127.0.0.1").expect("URL"), transport)
            .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let listed = run_model_command(
            OutputFormat::Table,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::List(ModelFileListArgs {
                        worker: "101".to_owned(),
                    }),
                }),
            },
            None,
        )
        .await
        .expect("empty ModelFile list");

        assert_eq!(
            listed.output,
            "ID\tWORKER_ID\tSOURCE\tSTATE\tLOCAL_PATH\tSIZE\tPROGRESS\tUPDATED_AT\n"
        );
    }

    #[tokio::test]
    async fn model_file_delete_rejects_non_local_sources_before_delete() {
        let transport = MockTransport::default();
        let mut model_file: Value =
            serde_json::from_str(MODEL_FILE_PAGE).expect("ModelFile page JSON");
        model_file["items"][0]["source"] = json!("huggingface");
        model_file["items"][0]["local_path"] = Value::Null;
        transport.push_json(
            200,
            serde_json::to_vec(&model_file["items"][0]).expect("ModelFile JSON"),
        );
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");

        let error = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            ModelArgs {
                command: ModelSubcommand::File(ModelFileArgs {
                    command: ModelFileSubcommand::Delete(ModelFileDeleteArgs {
                        model_file_id: 401,
                        yes: true,
                    }),
                }),
            },
            None,
        )
        .await
        .expect_err("non-local ModelFile must be rejected");
        assert!(matches!(error, ManagedError::UnsafeModelFile(_)));
        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, Method::Get);
    }

    #[tokio::test]
    async fn status_uses_typed_model_and_instance_queries() {
        let transport = MockTransport::default();
        transport.push_json(200, item_from_page(MODEL_PAGE));
        transport.push_json(200, INSTANCE_PAGE);
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let arguments = ModelArgs {
            command: ModelSubcommand::Status(ModelSelectorArgs {
                model: "201".to_owned(),
            }),
        };

        let execution = run_model_command(
            OutputFormat::Json,
            Duration::from_secs(1),
            &client,
            &token,
            arguments,
            None,
        )
        .await
        .expect("status");
        let output: Value = serde_json::from_str(&execution.output).expect("output JSON");
        assert_eq!(output["model"]["id"], 201);
        assert_eq!(output["instances"][0]["state"], "scheduled");
        let requests = transport.requests();
        assert_eq!(requests[0].url.path(), "/v2/models/201");
        assert_eq!(
            requests[1].url.as_str(),
            "http://127.0.0.1/v2/model-instances?page=-1&model_id=201"
        );
    }

    #[tokio::test]
    async fn deploy_wait_reports_each_observed_state_transition() {
        let transport = MockTransport::default();
        transport.push_json(200, worker_page_with_cluster("rust-worker", Some(7)));
        let instance: Value = serde_json::from_str::<Value>(INSTANCE_PAGE)
            .expect("instance page JSON")["items"][0]
            .clone();
        let watch_chunks = [
            "pending",
            "analyzing",
            "pending",
            "scheduled",
            "initializing",
            "downloading",
            "starting",
            "running",
        ]
        .into_iter()
        .enumerate()
        .map(|(index, state)| {
            let mut data = instance.clone();
            data["state"] = json!(state);
            let mut line = serde_json::to_vec(&json!({
                "type": if index == 0 { 1 } else { 2 },
                "data": data,
                "id": 301,
            }))
            .expect("watch event JSON");
            line.extend_from_slice(b"\n\n");
            line
        })
        .collect();
        transport.push_owned_stream("text/event-stream", watch_chunks);
        transport.push_json(200, item_from_page(MODEL_PAGE));
        let mut running: Value = serde_json::from_str(INSTANCE_PAGE).expect("instance page JSON");
        running["items"][0]["state"] = json!("running");
        transport.push_json(
            200,
            serde_json::to_vec(&running).expect("running instance page"),
        );
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let arguments = ModelArgs {
            command: ModelSubcommand::Deploy(ModelDeployArgs {
                name: "demo".to_owned(),
                category: None,
                runner: ManagedVllmRunner::Auto,
                worker: "rust-worker".to_owned(),
                local_path: Some(PathBuf::from("/models/demo")),
                source: None,
                model_id: None,
                image: RUNNER_IMAGE.strip_prefix("runner@").unwrap().to_owned(),
                gpu_indexes: vec![0],
                tensor_parallel_size: None,
                max_model_len: None,
                gpu_memory_utilization: None,
                dtype: None,
                trust_remote_code: false,
                enforce_eager: false,
                wait: true,
            }),
        };

        let mut observed = Vec::new();
        let execution = {
            let mut transition_sink = |progress: ModelProgress<'_>| {
                let ModelProgress::Instance(transition) = progress else {
                    panic!("expected instance event")
                };
                observed.push(transition.state.clone());
            };
            run_model_command(
                OutputFormat::Json,
                Duration::from_secs(2),
                &client,
                &token,
                arguments,
                Some(&mut transition_sink),
            )
            .await
            .expect("wait for model")
        };
        let output: Value = serde_json::from_str(&execution.output).expect("deploy output JSON");
        assert_eq!(
            output["transitions"]
                .as_array()
                .expect("transition array")
                .iter()
                .map(|transition| transition["state"].as_str().expect("state"))
                .collect::<Vec<_>>(),
            [
                "pending",
                "analyzing",
                "pending",
                "scheduled",
                "initializing",
                "downloading",
                "starting",
                "running",
            ]
        );
        assert_eq!(
            observed,
            [
                "pending",
                "analyzing",
                "pending",
                "scheduled",
                "initializing",
                "downloading",
                "starting",
                "running",
            ]
        );
        let requests = transport.requests();
        assert_eq!(requests[1].method, Method::Get);
        assert_eq!(requests[1].url.path(), "/v2/model-instances");
        assert_eq!(requests[2].method, Method::Post);
        assert_eq!(requests[2].url.path(), "/v2/models");
    }

    #[tokio::test]
    async fn maintenance_disable_requires_confirmation_before_transport() {
        let transport = MockTransport::default();
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let arguments = WorkerMaintenanceArgs {
            command: WorkerMaintenanceSubcommand::Disable(MaintenanceDisableArgs {
                worker: "rust-worker".to_owned(),
                yes: false,
            }),
        };

        let error = run_worker_maintenance_command(OutputFormat::Json, &client, &token, arguments)
            .await
            .expect_err("confirmation required");
        assert!(matches!(error, ManagedError::ConfirmationRequired(_)));
        assert!(transport.requests().is_empty());
    }

    #[tokio::test]
    async fn worker_get_uses_exact_resolution_and_a_safe_projection() {
        let transport = MockTransport::default();
        let mut page: Value = serde_json::from_str(WORKERS_ME).expect("Worker page JSON");
        page["items"][0]["name"] = json!("rust worker/α");
        page["items"][0]["heartbeat_time"] = json!("2026-10-24T01:02:03Z");
        page["items"][0]["provider_config"] = json!({"token": "provider-secret"});
        page["items"][0]["system_principal_id"] = json!(77);
        page["items"][0]["unknown_extension"] = json!("do-not-emit");
        let item = serde_json::to_vec(&page["items"][0]).expect("Worker item JSON");
        let mut other = page["items"][0].clone();
        other["id"] = json!(102);
        other["name"] = json!("different-worker");
        page["items"]
            .as_array_mut()
            .expect("Worker items")
            .push(other);
        page["pagination"]["total"] = json!(2);
        transport.push_json(200, serde_json::to_vec(&page).expect("Worker page"));
        transport.push_json(200, item);
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");

        let fetched = run_worker_get_command(
            OutputFormat::Json,
            &client,
            &token,
            WorkerSelectorArgs {
                worker: "rust worker/α".to_owned(),
            },
        )
        .await
        .expect("get Worker by exact name");
        let output: Value = serde_json::from_str(&fetched.output).expect("Worker JSON");
        assert_eq!(output["id"], 101);
        assert_eq!(output["hostname"], "contract-host");
        assert_eq!(output["gpu_count"], 0);
        assert_eq!(output["heartbeat_time"], "2026-10-24T01:02:03Z");
        for forbidden in [
            "extensions",
            "provider_config",
            "provider-secret",
            "system_principal_id",
            "unknown_extension",
            "worker_uuid",
            "operator-secret",
        ] {
            assert!(!fetched.output.contains(forbidden), "leaked {forbidden}");
        }

        let table = run_worker_get_command(
            OutputFormat::Table,
            &client,
            &token,
            WorkerSelectorArgs {
                worker: "101".to_owned(),
            },
        )
        .await
        .expect("get Worker by ID");
        assert!(table.output.contains("gpu_count: 0\n"));
        assert!(table.output.contains("status: {"));
        assert!(!table.output.contains("provider-secret"));

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        let query: BTreeMap<_, _> = requests[0].url.query_pairs().into_owned().collect();
        assert_eq!(query.get("page").map(String::as_str), Some("-1"));
        assert!(!query.contains_key("name"));
        assert_eq!(requests[1].url.path(), "/base/v2/workers/101");
    }

    #[tokio::test]
    async fn worker_get_rejects_missing_ambiguous_and_invalid_ids() {
        let transport = MockTransport::default();
        transport.push_json(
            200,
            br#"{"items":[],"pagination":{"page":-1,"perPage":100,"total":0,"totalPage":0}}"#,
        );
        let mut ambiguous: Value = serde_json::from_str(WORKERS_ME).expect("Worker page JSON");
        let original = ambiguous["items"][0].clone();
        let mut duplicate = original.clone();
        duplicate["id"] = json!(102);
        ambiguous["items"] = json!([original, duplicate]);
        transport.push_json(
            200,
            serde_json::to_vec(&ambiguous).expect("ambiguous Worker page"),
        );
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");

        let missing = run_worker_get_command(
            OutputFormat::Json,
            &client,
            &token,
            WorkerSelectorArgs {
                worker: "missing".to_owned(),
            },
        )
        .await
        .expect_err("missing Worker");
        assert!(matches!(missing, ManagedError::NotFound("Worker", _)));

        let ambiguous = run_worker_get_command(
            OutputFormat::Json,
            &client,
            &token,
            WorkerSelectorArgs {
                worker: "rust-worker-contract".to_owned(),
            },
        )
        .await
        .expect_err("ambiguous Worker");
        assert!(matches!(ambiguous, ManagedError::Ambiguous("Worker", _)));

        let invalid = run_worker_get_command(
            OutputFormat::Json,
            &client,
            &token,
            WorkerSelectorArgs {
                worker: "0".to_owned(),
            },
        )
        .await
        .expect_err("invalid Worker ID");
        assert!(matches!(invalid, ManagedError::InvalidArgument(_)));
        assert_eq!(transport.requests().len(), 2);
    }

    #[tokio::test]
    async fn worker_get_preserves_server_error_mapping_without_secret_leaks() {
        for status in [401, 403, 404, 500] {
            let transport = MockTransport::default();
            transport.push_json(status, br#"{"detail":"request rejected"}"#);
            let client = ServerClient::new(
                Url::parse("http://127.0.0.1").expect("URL"),
                transport.clone(),
            )
            .expect("client");
            let token = SecretToken::new("operator-secret").expect("token");

            let error = run_worker_get_command(
                OutputFormat::Json,
                &client,
                &token,
                WorkerSelectorArgs {
                    worker: "101".to_owned(),
                },
            )
            .await
            .expect_err("Server error");

            assert!(matches!(error, ManagedError::Client(_)));
            assert!(!error.to_string().contains("operator-secret"));
            assert!(!format!("{:?}", transport.requests()).contains("operator-secret"));
        }
    }

    #[tokio::test]
    async fn maintenance_enable_preserves_worker_name_and_labels() {
        let transport = MockTransport::default();
        transport.push_json(200, WORKERS_ME);
        transport.push_json(200, worker_item_with_maintenance(true));
        let client = ServerClient::new(
            Url::parse("http://127.0.0.1/base").expect("URL"),
            transport.clone(),
        )
        .expect("client");
        let token = SecretToken::new("operator-secret").expect("token");
        let arguments = WorkerMaintenanceArgs {
            command: WorkerMaintenanceSubcommand::Enable(MaintenanceEnableArgs {
                worker: "rust-worker-contract".to_owned(),
                message: Some("planned maintenance".to_owned()),
            }),
        };

        let execution =
            run_worker_maintenance_command(OutputFormat::Json, &client, &token, arguments)
                .await
                .expect("enable maintenance");
        let output: Value = serde_json::from_str(&execution.output).expect("maintenance JSON");
        assert_eq!(output["before"], Value::Null);
        assert_eq!(output["after"]["enabled"], true);

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(
            requests[0].url.as_str(),
            "http://127.0.0.1/base/v2/workers?page=-1"
        );
        assert_eq!(requests[1].method, Method::Put);
        assert_eq!(requests[1].url.path(), "/base/v2/workers/101");
        let update: Value =
            serde_json::from_slice(requests[1].body.as_deref().expect("update body"))
                .expect("update JSON");
        assert_eq!(update["name"], "rust-worker-contract");
        assert_eq!(update["labels"], json!({"arch": "x86_64", "os": "linux"}));
        assert_eq!(update["maintenance"]["enabled"], true);
        assert!(!format!("{requests:?}").contains("operator-secret"));
    }

    #[test]
    fn worker_maintenance_command_is_nested_under_worker() {
        let cli = Cli::try_parse_from([
            "gpustack-rs",
            "worker",
            "maintenance",
            "enable",
            "rust-worker",
        ])
        .expect("parse maintenance");
        let Command::Worker(worker) = cli.command else {
            panic!("worker command");
        };
        assert!(matches!(
            worker.command,
            WorkerCommand::Maintenance(WorkerMaintenanceArgs { .. })
        ));
    }
}
