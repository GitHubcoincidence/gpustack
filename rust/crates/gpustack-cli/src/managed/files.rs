//! Operator-side ModelFile commands. Only the target Worker reads or writes model data.

use gpustack_client::types::{ModelFileCreate, ModelFileUpdate, is_model_scope_repository};

use super::*;

#[derive(Debug, Args)]
pub struct ModelFileArgs {
    #[command(subcommand)]
    pub command: ModelFileSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum ModelFileSubcommand {
    /// Prepare a public ModelScope repository on one Worker without deploying it.
    Download(DownloadArgs),
    /// Inspect a download or resume waiting for its completion.
    Status(FileActionArgs),
    /// Reset a failed ModelScope download on the same Worker.
    Retry(FileActionArgs),
    /// List ModelFiles assigned to one exact Worker.
    List(ModelFileListArgs),
    /// Get a ModelFile by numeric ID.
    Get(ModelFileSelectorArgs),
    /// Delete local-path ModelFile metadata while preserving local files.
    Delete(ModelFileDeleteArgs),
}

#[derive(Debug, Args)]
pub struct DownloadArgs {
    /// Numeric Worker ID or exact Worker name.
    #[arg(long)]
    worker: String,
    /// Remote repository provider.
    #[arg(long, value_parser = ["model_scope"])]
    source: String,
    /// Public ModelScope repository in organization/name form.
    #[arg(long, value_parser = repository)]
    model_id: String,
    /// Report progress until ready or error. Stopping the wait keeps the task.
    #[arg(long)]
    wait: bool,
}

pub(super) fn repository(value: &str) -> Result<String, &'static str> {
    is_model_scope_repository(value)
        .then(|| value.to_owned())
        .ok_or("expected a public ModelScope repository in organization/name form")
}

#[derive(Debug, Args)]
pub struct FileActionArgs {
    /// Positive numeric ModelFile ID.
    model_file_id: i64,
    /// Wait for the download until the global timeout expires.
    #[arg(long)]
    wait: bool,
}

#[derive(Debug, Args)]
pub struct ModelFileListArgs {
    /// Numeric Worker ID or exact Worker name.
    #[arg(long)]
    pub worker: String,
}

#[derive(Debug, Args)]
pub struct ModelFileSelectorArgs {
    /// Positive numeric ModelFile ID.
    pub model_file_id: i64,
}

#[derive(Debug, Args)]
pub struct ModelFileDeleteArgs {
    /// Positive numeric ModelFile ID.
    pub model_file_id: i64,
    /// Skip the interactive confirmation.
    #[arg(long)]
    pub yes: bool,
}

pub(super) async fn run<T: Transport>(
    output_format: OutputFormat,
    timeout: Duration,
    client: &ServerClient<T>,
    token: &SecretToken,
    command: ModelFileSubcommand,
    transition_sink: Option<&mut dyn FnMut(ModelProgress<'_>)>,
) -> Result<Execution, ManagedError> {
    let submitting = matches!(command, ModelFileSubcommand::Download(_));
    let (file, wait) = match command {
        ModelFileSubcommand::Download(args) => {
            if args.source != "model_scope" || args.worker.trim().is_empty() {
                return Err(ManagedError::InvalidArgument(
                    "a target Worker and model_scope source are required".into(),
                ));
            }
            let worker = resolve_worker(client, token, &args.worker).await?;
            let file = download(client, token, &worker, &args.model_id).await?;
            (file, args.wait)
        }
        ModelFileSubcommand::Status(args) => {
            validate_model_file_id(args.model_file_id)?;
            let file = client.get_model_file(token, args.model_file_id).await?;
            if !args.wait && file.source.0 != "model_scope" {
                return render_model_file(output_format, &file);
            }
            (file, args.wait)
        }
        ModelFileSubcommand::Retry(args) => {
            validate_model_file_id(args.model_file_id)?;
            let previous = client.get_model_file(token, args.model_file_id).await?;
            validate_download(&previous)?;
            if previous.state.0 != "error" {
                return Err(ManagedError::InvalidArgument(
                    "retry requires a failed ModelScope download".into(),
                ));
            }
            let reset = client.reset_model_file(token, previous.id).await?;
            check_identity(&previous, &reset)?;
            // A reset must invalidate the previous writer on attempt-aware Servers.
            if previous
                .download_attempt
                .is_some_and(|old| reset.download_attempt.is_none_or(|new| new <= old))
                || reset.state.0 != "downloading"
                || reset.download_progress != Some(0.0)
                || reset.state_message.is_some()
            {
                return Err(contract("Server did not reset the failed download"));
            }
            (reset, args.wait)
        }
        ModelFileSubcommand::List(arguments) => {
            let worker = resolve_worker(client, token, &arguments.worker).await?;
            let mut model_files = client.list_model_files(token, worker.id).await?.items;
            model_files.retain(|file| {
                file.worker_id == Some(worker.id)
                    && (file.source.0 != "model_scope" || same_scope(file, &worker))
            });
            for file in &mut model_files {
                prepare_output(file, token);
            }
            model_files.sort_by_key(|model_file| model_file.id);
            return render_model_files(output_format, &model_files);
        }
        ModelFileSubcommand::Get(arguments) => {
            validate_model_file_id(arguments.model_file_id)?;
            let mut model_file = client
                .get_model_file(token, arguments.model_file_id)
                .await?;
            prepare_output(&mut model_file, token);
            return render_model_file(output_format, &model_file);
        }
        ModelFileSubcommand::Delete(arguments) => {
            validate_model_file_id(arguments.model_file_id)?;
            if !arguments.yes {
                return Err(ManagedError::ConfirmationRequired(
                    "model file delete requires confirmation or --yes",
                ));
            }
            let model_file = client
                .get_model_file(token, arguments.model_file_id)
                .await?;
            validate_deletable_model_file(&model_file)?;
            client
                .delete_model_file_metadata(token, model_file.id)
                .await?;
            return render_deleted_model_file(output_format, &model_file);
        }
    };
    validate_download(&file)?;
    // A duplicate may resolve to an existing failed file. Status is still
    // readable, but submitting the download must not report success.
    if submitting && !wait && file.state.0 == "error" {
        return Err(ManagedError::DownloadFailed(file.id));
    }
    let mut file = if wait {
        let id = file.id;
        tokio::time::timeout(timeout, wait_for_file(client, token, file, transition_sink))
            .await
            .map_err(|_| ManagedError::DownloadTimeout(id))??
    } else {
        file
    };
    prepare_output(&mut file, token);
    render_model_file(output_format, &file)
}

// Retain only numeric scope and legacy generation metadata from untyped extensions.
fn prepare_output(file: &mut ModelFilePublic, token: &SecretToken) {
    if file.source.0 == "model_scope" {
        file.extensions.retain(|key, value| {
            matches!(key.as_str(), "cluster_id" | "generation") && value.is_number()
        });
        if let Some(message) = &mut file.state_message {
            *message = safe_diagnostic(message, token);
        }
    }
}

pub(super) fn safe_diagnostic(message: &str, token: &SecretToken) -> String {
    let lower = message.to_ascii_lowercase();
    if [
        "://",
        "bearer ",
        "gpustack_",
        "token=",
        "signature=",
        "password=",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        return "ModelFile operation failed (details redacted)".into();
    }
    token.redact(message).chars().take(512).collect()
}

// A gateway can return an HTML error page or relay a signed storage URL.
// Classify duplicate responses before sanitizing diagnostics for the terminal.
pub(super) fn public_error(mut error: ManagedError, token: &SecretToken) -> ManagedError {
    match &mut error {
        ManagedError::Client(ClientError::Api {
            reason, message, ..
        }) => {
            *reason = table_value(&safe_diagnostic(reason, token));
            *message = table_value(&safe_diagnostic(message, token));
        }
        ManagedError::Client(ClientError::UnknownResponse { body_preview, .. }) => {
            *body_preview = "response body omitted".into();
        }
        _ => (),
    }
    error
}

fn contract(reason: &str) -> ManagedError {
    ClientError::Contract(reason.into()).into()
}

fn validate_download(file: &ModelFilePublic) -> Result<(), ManagedError> {
    let worker_id = file
        .worker_id
        .filter(|id| *id > 0)
        .ok_or_else(|| contract("expected a positive ModelFile Worker ID"))?;
    if file.id <= 0
        || file.created_at.trim().is_empty()
        || file.owner_principal_id.is_none_or(|id| id <= 0)
        || file.source.0 != "model_scope"
        || file
            .extensions
            .get("revision")
            .is_some_and(|v| !v.is_null())
        || file
            .extensions
            .get("cluster_id")
            .is_some_and(|v| v.as_i64().is_none_or(|id| id <= 0))
    {
        return Err(contract(
            "expected an assigned ModelScope repository with a valid identity",
        ));
    }
    ModelFileUpdate::from(file).validate_for_worker(worker_id)?;
    Ok(())
}

fn check_identity(
    initial: &ModelFilePublic,
    current: &ModelFilePublic,
) -> Result<(), ManagedError> {
    validate_download(current)?;
    if initial.id != current.id
        || initial.created_at != current.created_at
        || initial.worker_id != current.worker_id
        || initial.owner_principal_id != current.owner_principal_id
        || initial.extensions.get("cluster_id") != current.extensions.get("cluster_id")
        || initial.model_scope_model_id != current.model_scope_model_id
    {
        return Err(contract("ModelFile was replaced or reassigned"));
    }
    Ok(())
}

// Only an explicit reset is allowed to change the generation or lower progress.
fn check_attempt(previous: &ModelFilePublic, next: &ModelFilePublic) -> Result<(), ManagedError> {
    check_identity(previous, next)?;
    if next.download_attempt != previous.download_attempt
        || next.extensions.get("generation") != previous.extensions.get("generation")
        || next.download_progress < previous.download_progress
        || (previous.state.0 != "downloading" && previous.state != next.state)
    {
        return Err(contract(
            "download attempt changed. Check model file status",
        ));
    }
    Ok(())
}

fn matches_target(file: &ModelFilePublic, worker: &WorkerPublic, repo: &str) -> bool {
    file.worker_id == Some(worker.id)
        && same_scope(file, worker)
        && file.model_scope_model_id.as_deref() == Some(repo)
        && file.extensions.get("revision").is_none_or(Value::is_null)
        && ModelFileUpdate::from(file).model_scope_repository().is_ok()
}

fn same_scope(file: &ModelFilePublic, worker: &WorkerPublic) -> bool {
    file.extensions
        .get("cluster_id")
        .is_none_or(|id| id.as_i64() == worker.cluster_id)
        && worker
            .extensions
            .get("owner_principal_id")
            .is_none_or(|id| id.is_null() || id.as_i64() == file.owner_principal_id)
}

async fn download<T: Transport>(
    client: &ServerClient<T>,
    token: &SecretToken,
    worker: &WorkerPublic,
    repo: &str,
) -> Result<ModelFilePublic, ManagedError> {
    let request = ModelFileCreate::model_scope(worker.id, repo.to_owned())?;
    match client.create_model_file(token, &request).await {
        Ok(file) if matches_target(&file, worker, repo) => Ok(file),
        Ok(_) => Err(contract(
            "created ModelFile does not match the selected Worker and repository",
        )),
        // An arbitrary conflict can also indicate an authorization or lifecycle
        // problem. Only a typed duplicate permits a scoped read, never a second POST.
        Err(ClientError::Api {
            status: 409,
            code: 409,
            reason,
            ..
        }) if reason == "AlreadyExists" => {
            let page = client.list_model_files(token, worker.id).await?;
            if page.pagination.total != page.items.len() as u64 {
                return Err(contract(
                    "incomplete ModelFile list after duplicate creation",
                ));
            }
            let mut matches = page
                .items
                .into_iter()
                .filter(|f| matches_target(f, worker, repo));
            let Some(existing) = matches.next() else {
                return Err(contract(
                    "no visible matching ModelFile after duplicate creation",
                ));
            };
            if matches.next().is_some() {
                return Err(contract("ambiguous ModelFile after duplicate creation"));
            }
            validate_download(&existing)?;
            let current = client.get_model_file(token, existing.id).await?;
            check_attempt(&existing, &current)?;
            Ok(current)
        }
        Err(
            ClientError::Api { status: 405, .. } | ClientError::UnknownResponse { status: 405, .. },
        ) => Err(contract(
            "Server does not support POST /v2/model-files (HTTP 405). Independent pre-download requires this endpoint",
        )),
        Err(error) => Err(error.into()),
    }
}

async fn wait_for_file<T: Transport>(
    client: &ServerClient<T>,
    token: &SecretToken,
    mut current: ModelFilePublic,
    mut sink: Option<&mut dyn FnMut(ModelProgress<'_>)>,
) -> Result<ModelFilePublic, ManagedError> {
    // A per-ID GET needs no Worker-wide Watch privilege. Bound the entire loop,
    // including in-flight reads, without ever issuing a cleanup on timeout.
    let mut changed = true;
    loop {
        if changed && let Some(report) = sink.as_mut() {
            report(ModelProgress::File(&current));
        }
        match current.state.0.as_str() {
            "ready" => return Ok(current),
            "error" => return Err(ManagedError::DownloadFailed(current.id)),
            "downloading" => (),
            _ => return Err(contract("unsupported download state")),
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        let next = client.get_model_file(token, current.id).await?;
        check_attempt(&current, &next)?;
        changed =
            current.download_progress != next.download_progress || current.state != next.state;
        current = next;
    }
}

fn validate_model_file_id(model_file_id: i64) -> Result<(), ManagedError> {
    if model_file_id <= 0 {
        return Err(ManagedError::InvalidArgument(
            "ModelFile ID must be a positive integer".to_owned(),
        ));
    }
    Ok(())
}

fn validate_deletable_model_file(model_file: &ModelFilePublic) -> Result<(), ManagedError> {
    if model_file.source.0 != "local_path" {
        return Err(ManagedError::UnsafeModelFile(
            "only local_path metadata is supported by the R1 cleanup command".to_owned(),
        ));
    }
    if model_file.worker_id.is_none() {
        return Err(ManagedError::UnsafeModelFile(
            "the record has no Worker assignment".to_owned(),
        ));
    }
    if model_file.local_path.as_deref().is_none_or(str::is_empty) {
        return Err(ManagedError::UnsafeModelFile(
            "the record has no local model path".to_owned(),
        ));
    }
    Ok(())
}

fn render_model_file(
    output_format: OutputFormat,
    model_file: &ModelFilePublic,
) -> Result<Execution, ManagedError> {
    let output = match output_format {
        OutputFormat::Json => to_json(model_file)?,
        OutputFormat::Table => {
            let resolved_paths = model_file
                .resolved_paths
                .iter()
                .map(|path| table_value(path))
                .collect::<Vec<_>>()
                .join(",");
            let mut output = format!(
                "id: {}\nworker_id: {}\nsource: {}\nstate: {}\nlocal_path: {}\nsize: {}\ncleanup_on_delete: {}\nresolved_paths: {}\n",
                model_file.id,
                model_file
                    .worker_id
                    .map_or_else(|| "-".to_owned(), |id| id.to_string()),
                table_value(&model_file.source.0),
                table_value(&model_file.state.0),
                table_value(model_file.local_path.as_deref().unwrap_or("-")),
                model_file
                    .size
                    .map_or_else(|| "-".to_owned(), |size| size.to_string()),
                model_file
                    .cleanup_on_delete
                    .map_or_else(|| "-".to_owned(), |cleanup| cleanup.to_string()),
                resolved_paths
            );
            if model_file.source.0 == "model_scope" {
                writeln!(
                    output,
                    "model_scope_model_id: {}",
                    table_value(model_file.model_scope_model_id.as_deref().unwrap_or("-"))
                )
                .unwrap();
                writeln!(
                    output,
                    "download_progress: {}\nstate_message: {}\nupdated_at: {}",
                    model_file
                        .download_progress
                        .map_or_else(|| "-".into(), |v| format!("{v}%")),
                    table_value(model_file.state_message.as_deref().unwrap_or("-")),
                    table_value(&model_file.updated_at)
                )
                .unwrap();
            }
            output
        }
    };
    success(output)
}

fn render_model_files(
    output_format: OutputFormat,
    model_files: &[ModelFilePublic],
) -> Result<Execution, ManagedError> {
    let output = match output_format {
        OutputFormat::Json => to_json(&model_files)?,
        OutputFormat::Table => {
            let with_repo = model_files
                .iter()
                .any(|file| file.source.0 == "model_scope");
            let mut output = String::from(
                "ID\tWORKER_ID\tSOURCE\tSTATE\tLOCAL_PATH\tSIZE\tPROGRESS\tUPDATED_AT",
            );
            if with_repo {
                output.push_str("\tMODEL_SCOPE_MODEL_ID");
            }
            output.push('\n');
            for model_file in model_files {
                writeln!(
                    output,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}{}",
                    model_file.id,
                    model_file
                        .worker_id
                        .map_or_else(|| "-".to_owned(), |id| id.to_string()),
                    table_value(&model_file.source.0),
                    table_value(&model_file.state.0),
                    table_value(model_file.local_path.as_deref().unwrap_or("-")),
                    model_file
                        .size
                        .map_or_else(|| "-".to_owned(), |size| size.to_string()),
                    model_file
                        .download_progress
                        .map_or_else(|| "-".to_owned(), |progress| progress.to_string()),
                    table_value(&model_file.updated_at),
                    if with_repo {
                        format!(
                            "\t{}",
                            table_value(model_file.model_scope_model_id.as_deref().unwrap_or("-"))
                        )
                    } else {
                        String::new()
                    }
                )
                .expect("write to String");
            }
            output
        }
    };
    success(output)
}

#[derive(Serialize)]
struct DeletedModelFileView<'a> {
    deleted: bool,
    id: i64,
    worker_id: i64,
    source: &'a str,
    local_path: &'a str,
    local_files_preserved: bool,
}

fn render_deleted_model_file(
    output_format: OutputFormat,
    model_file: &ModelFilePublic,
) -> Result<Execution, ManagedError> {
    let view = DeletedModelFileView {
        deleted: true,
        id: model_file.id,
        worker_id: model_file
            .worker_id
            .expect("deletable ModelFile has a Worker assignment"),
        source: &model_file.source.0,
        local_path: model_file
            .local_path
            .as_deref()
            .expect("deletable ModelFile has a local path"),
        local_files_preserved: true,
    };
    let output = match output_format {
        OutputFormat::Json => to_json(&view)?,
        OutputFormat::Table => format!(
            "deleted: true\nid: {}\nworker_id: {}\nsource: {}\nlocal_path: {}\nlocal_files_preserved: true\n",
            view.id,
            view.worker_id,
            table_value(view.source),
            table_value(view.local_path)
        ),
    };
    success(output)
}
