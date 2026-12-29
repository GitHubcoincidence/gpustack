# Rust GPUStack CLI-first 设计

## 契约

一个版本支持的每项面向用户或运维人员的能力，都必须有稳定的非交互式 CLI 命令。对于 Managed 操作，CLI 调用类型化 Server API 或推理 API，不在客户端重复实现 Server 业务逻辑。

开发阶段二进制为 `gpustack-rs`，最终公开二进制为 `gpustack`。临时名称用于避免与验证主机上的 Python 命令冲突。

## R1 命令树

```text
gpustack-rs
  context add|use|list|remove
  worker run
  worker doctor
  worker validate-config
  worker gpu list
  worker runtime info
  worker config get
  worker get <worker-id-or-exact-name>
  worker maintenance enable|disable <worker>
  worker lab deploy|list|status|logs|infer|stop|remove|cleanup
  model deploy|list|get|status|logs|delete
  model file download|list|get|status|retry|delete
  inference models|chat|completion|embeddings
  version
```

最终命令树在 `gpustack` 下保留这些子命令，并随着后续 Server 模块的重写继续扩展。

## M3-D control-plane-only 启动

M3-D.1 为 `worker run` 增加显式安全模式：

```text
gpustack-rs worker run --config <path> --control-plane-only
```

该命令只启动最小 `/healthz`、Worker 注册或身份恢复、heartbeat/status，以及 Model、ModelInstance、ModelFile 的 list/watch/full-sync。它注册为 maintenance、上报空 GPU，并且不初始化 NVML、Docker、vLLM、文件准备或模型 reconciler。`control-plane-only` 必须显示在结构化状态和启动日志中，不能静默退化成普通 Managed Worker。

注册凭据仍只能来自权限受限的 token 文件，不能作为命令行值传入。进程收到 `SIGINT` 或 `SIGTERM` 后停止后台循环和 health listener，保留 Server identity 与本地状态供下一次启动核验。M3-D 不提供自助删除 Server Worker 的 CLI；精确身份删除属于单独的破坏性操作门禁。

## M4 resource-api-only 启动与资源 CLI

M4 为 `worker run` 增加第二个显式受限配置：

```text
gpustack-rs worker run --config <path> --resource-api-only
```

该命令复用持久化 per-Worker 身份，启用真实系统/NVML 资源盘点、`20150` 上的 M4 Worker API 和 `20151` 上的 metrics；仍为 maintenance，且不初始化 Docker、ModelFile manager、ModelInstance reconciler 或 vLLM。`--control-plane-only` 与 `--resource-api-only` 互斥，二者都不能静默退化成普通 Managed Worker。

M4 同时实现以下只读 CLI：

```text
gpustack-rs worker gpu list --output table|json
gpustack-rs worker config get --output table|json
```

`worker gpu list` 直接调用与 status 上报相同的 resource collector，稳定 JSON 至少包含 index、UUID、名称、vendor/type、driver/CUDA/compute capability、core utilization、显存和温度；采集失败返回非零退出码，不伪造空列表。`worker config get` 使用与 `GET /v2/config` 相同的非敏感白名单和脱敏规则。

M4-C 只运行 `worker gpu list --output json` 与 `nvidia-smi` 做宿主机只读对比，不读取 Worker token、不连接 Server、不绑定正式 API 端口。启动 `--resource-api-only` 会更新真实 Server status，只能在 M4-D 的独立维护窗口授权后执行。

## M8 R1 统一 Worker 启动

M3～M7 的 `--control-plane-only`、`--resource-api-only`、`--managed-file-only` 和
`--managed-runtime` 只属于对应历史验证阶段。R1 正式 CLI 只支持：

```text
gpustack-rs worker run [--config <path>]
```

该命令固定启动 R1 完整 Worker，不接受运行能力模式参数，也不能在 NVML、Docker、身份或首次
权威协调失败时静默降级。旧模式参数从公开 grammar 删除；阶段证据继续由其冻结提交和 runbook
解释，不要求新二进制兼容旧实验命令。

模式移除不减少诊断能力。无需启动长期 Worker 的检查继续使用 `worker doctor`、
`worker validate-config`、`worker gpu list`、`worker runtime info` 和 `worker config get`。
Lab 命令仍是隔离的本地诊断/演示工作流，不是第二种 Worker daemon，也不因本次统一而删除。

CLI 重构只把 Worker 本地命令 grammar、执行和渲染适度移入独立模块；Context、Model、
Inference、Lab 的稳定参数、JSON、退出码和 Server调用语义不借机改变。容器最终使用普通
`worker run` 作为 CMD，不把任何历史阶段 flag 固化到部署定义。

## Managed 模型命令

M6-A 先实现 `context add/use/list/remove`、`model deploy/list/get/status/delete`、
`model file list/get/delete`、`worker get` 和 `worker maintenance enable/disable`，用于完成不依赖 Web UI
或原始请求的真实文件准备验证。`model logs` 与 `inference models/chat/completion` 在
M6-B runtime 和推理端点可用后实现；阶段前移不改变最终 R1 命令树。

`model deploy` 使用运维人员身份认证，并通过 Server API 创建模型。它不直接访问 Docker 或 Worker。R1 强制显式指定目标 Worker，避免测试任务被调度到 Python Worker。M6-B 将创建请求的 `enable_model_route` 设为 true；Server 只有在实例 `RUNNING` 后才建立 ready target，因此不能用关闭路由代替 Worker 健康门。

R1 部署输入包括：

- 模型名称；
- 目标 Worker 名称；
- 本地绝对目录或公开 ModelScope 完整仓库，参见[远程部署](#m8dl-deploy)
- 当前 CLI 必填的 Runner 镜像，自动选镜像是 M8-ACC 的设计目标
- 一张或两张本地 GPU 的 index；
- 使用两张 GPU 时的 tensor parallel size；
- 已支持的结构化 vLLM 选项；
- 使用 `--wait` 跟踪 ModelInstance，并显示 `SCHEDULED`、`INITIALIZING`、`DOWNLOADING`、`STARTING` 等中间状态，直至进入 `RUNNING` 或 `ERROR`。

CLI 先解析唯一目标 Worker，再从 Server 返回的该 Worker 设备清单读取所选 index 的真实
accelerator type，把友好的 GPU 参数转换为 `resolved-worker-name:type:index`，例如
`nvidia-worker:cuda:0`或`hygon-worker:dtk:0`。每个 index 必须恰好存在一次，且一次部署只能选择
同一种 type；CLI 不从本机硬件探测、用户输入或默认值猜测远端 Worker 的设备类型。
准确兼容行为以固定 v2.2.3 Worker 为准：服务端口由目标 Worker 从 `40000-40063` 分配，
并随 `INITIALIZING` 写回 Server；CLI 不指定或预留该端口。`worker maintenance` 由 Context
中的运维身份调用 Server，只修改精确目标 Worker，默认输出修改前后状态；Worker 进程
本身不得为获取调度任务而静默解除 maintenance。

M8-ACC 的目标是将 `model deploy --image` 从必填参数改为可选参数。显式提供时保持最高优先级并用于运维覆盖；省略时 CLI 不猜测镜像，也不访问 Docker，而是让 Server 保存空 `image_name`，由收到 ModelInstance 的目标 Worker 根据真实设备后端、变体、运行时、vLLM 版本和平台完成解析、拉取及 digest 固定。Lab 在正式 Managed 自动选择通过前继续要求显式镜像，后续可单独增加 `--image auto`，不能让 Lab 成为 Managed catalog 行为的替代证据。

`model file get <id>` 读取精确 ModelFile，供运维人员核对 Worker、来源、本地路径、状态、
大小和 resolved paths。`model file delete <id>` 只清理由 M6-A 支持的本地路径元数据：它
要求显式确认，删除前重新读取对象，并固定向 Server 传递 `cleanup=false`。若 ModelFile
仍被任何 ModelInstance 使用，Server 的冲突响应必须原样失败；命令不得删除宿主机模型
文件，也不得把删除失败伪装成成功。

`worker get <worker-id-or-exact-name>` 只读查询 Server 权威 Worker。数字 selector 作为 ID，
名称必须精确且唯一；无结果或重名都失败。输出使用安全白名单，包含身份、地址、端口、
state、maintenance、heartbeat、version、labels、GPU 数量和 status，但不透传
extensions、provider config、principal ID 或未知字段。固定 Server public schema 没有
`worker_uuid` 时 CLI 不伪造该值。

`model file list --worker <worker-id-or-exact-name>` 必须先解析唯一 Worker，再只列出该
Worker 的 ModelFile，并按 ID 稳定排序。JSON 返回与 `model file get` 相同的对象数组；
table 固定展示 ID、Worker ID、source、state、local path、size、progress 和更新时间。
空列表是成功，不提供无 scope 的全局列表模式。

M6-B 的精确日志命令为：

```text
gpustack-rs model logs <model> [--tail <lines>] [--follow] [--previous]
```

命令只调用 Server model-instance 日志 API；Server 在向 Worker请求日志之前继续执行现有
用户授权与 tenant 可见性检查。M6-B 只保证 restart count 0 的当前 session；`--previous`
接口先保留稳定，但在没有上一 session 时明确返回无可用日志，不伪造或回退到当前日志。

<a id="m8dl-cli"></a>
### M8-DL.4 独立预下载

`download` 通过当前运维 Context 请求 Server 在目标 Worker 准备公开 ModelScope 整仓。
使用前确认 Server 已提供 `POST /v2/model-files`，目标 Worker 已部署支持该来源的版本。
示例变量 `WORKER` 表示精确名称或正整数 ID，`FILE_ID` 来自本次提交响应。

先创建或查回文件任务。省略 `--wait` 可立即返回记录。

```bash
gpustack-rs model file download --worker "$WORKER" \
  --source model_scope --model-id BAAI/bge-small-zh-v1.5 --wait --timeout 600
```

单次查询使用 `status`。已有 `get` 和 `list` 仍然可用。列表出现远程文件时追加仓库名列。

```bash
gpustack-rs model file list --worker "$WORKER"
gpustack-rs model file get "$FILE_ID" --output json
gpustack-rs model file status "$FILE_ID"
```

已知 ID 后可以继续等待。此命令只读，超时或中断不删除记录。

```bash
gpustack-rs model file status "$FILE_ID" --wait --timeout 600
```

仅当确认远程文件已失败、故障已处理且 Server 支持受控 reset 时，才重试原文件。

```bash
gpustack-rs model file retry "$FILE_ID" --wait --timeout 600
```

- 只发送一次包含 worker_id、source、model_scope_model_id 的创建请求。仅对 409 AlreadyExists
  在当前授权集合按 Worker、归属、仓库与默认目录查回唯一记录，再用单项 GET 核验。
  非唯一、分页不完整、改派或其他冲突都停止。405 明确提示缺少创建接口。不会回退到创建模型。
- 等待按文件 ID 每秒查询一次，状态或进度变化写入 stderr，最终结果写入 stdout。
  全局 `--timeout` 默认 30 秒，分别限制单次请求和提交响应后的等待。超时可凭 ID 继续查询。
  已有失败记录不会自动重置。下载失败或等待超时返回 30。单独查询状态可成功读到 error 详情。
- `retry` 先读取并验证 error，再对原 ID 发一次无请求体的 reset。要求返回原归属与来源、
  downloading、零进度、空路径和已清除的错误。文件重试不负责重启实例。
  Server 提供 `download_attempt` 时，JSON 输出保留该计数。普通等待期间次数变化会停止等待，
  显式重试则要求次数递增。遇到 [409 迁移提示](rust-server-model-file-reset-migration.md)
  时保留原记录，先核实 Server 数据库迁移，再对同一 ID 重试。
- 当前 `delete` 仍只允许本地文件元数据。远程取消需要 Server 原子核验仍在下载且无引用，
  在双方确认该契约前不提供 `cancel`。不支持清理远程缓存或指定下载目录。

<a id="m8dl-deploy"></a>
### M8-DL.5 通过 Server 部署公开 ModelScope 仓库

生成模型和向量模型均已在 90 和 106 之间完成冷启动与缓存复用推理。
[GPU1 实测](execution-log.md#m8dl6-gpu1-bge)中两次部署在 running 后立即推理均短暂返回 503。
进行演示时，等 `gpustack-rs inference models` 列出目标模型后再发送请求，并单独检查推理结果。
列表可见性是辅助判断，最终以请求结果为准。见[时序记录](rust-server-inference-readiness-gap.md)。
真实部署前先核验 Server 的文件关联、设备空闲情况、镜像及恢复范围。
`WORKER` 为目标 Worker，GPU 序号仅作示例。当前本地和远程部署都要求显式传入不可变镜像。
`IMAGE` 使用目标节点上可用的 `仓库名@sha256:完整摘要` 或 `sha256:本地镜像ID`，其中十六进制部分为 64 位。
仅提供标签会在 CLI 请求 Server 前报错，Worker 启动时也会独立校验。

可以在目标 Worker 主机上查看标签对应的摘要，选择与目标 Runner 仓库匹配的一行作为 `IMAGE`。

```bash
docker image inspect quay.io/gpustack/runner:cuda13.0-vllm0.25.1 \
  --format '{{range .RepoDigests}}{{println .}}{{end}}'
```

两例分别执行，先释放或另选已获授权的设备。已预下载也用同一条部署命令。

生成模型示例

```bash
gpustack-rs model deploy qwen-demo --worker "$WORKER" \
  --source model_scope --model-id Qwen/Qwen2.5-0.5B-Instruct \
  --gpu 0 --image "$IMAGE" --wait --timeout 1800
```

向量模型示例。类别让 Server 识别模型用途，显式 pooling 参数交给 vLLM。

```bash
gpustack-rs model deploy bge-demo --worker "$WORKER" \
  --source model_scope --model-id BAAI/bge-small-zh-v1.5 \
  --category embedding --runner pooling \
  --gpu 0 --image "$IMAGE" --wait --timeout 1800
```

- 远程来源需要同时传入 `--source model_scope` 和 `--model-id`，与 `--local-path` 互斥。
  CLI 只提交一次 Model。远程请求省略 local_path 和 model_scope_file_path。
  文件由 Server 创建或复用，Worker 只在授权的文件任务上工作。没有新增 Worker 启动模式。
- 省略 `--wait` 时返回创建结果。等待时先订阅实例，再创建模型，成功后先向 stderr 报告模型 ID，
  随后显示 Watch 中的状态和下载进度变化。`--quiet` 抑制进度。成功要求当前列表和 Watch
  均观察到 running，并核对远程来源、归属与目标。超时或中断保留 Server 资源。
  用 `gpustack-rs model get "$MODEL_ID"` 和 `gpustack-rs model status "$MODEL_ID"` 复查。
- 列表包含远程模型时，表格最后一列改为 PATH_OR_REPOSITORY。远程 get 展示 model_scope_model_id。
  使用 JSON 时保留远程仓库和归属标识，过滤未识别的扩展字段。真实请求验证独立于 running。

## 推理命令

Managed 推理命令的 M6-B 形式为：

```text
gpustack-rs inference models
gpustack-rs inference chat --model <name> --prompt <text> [--max-tokens <n>] [--stream]
gpustack-rs inference completion --model <name> --prompt <text> [--max-tokens <n>] [--stream]
```

命令只调用 active Context 的 Server `/v1/models`、`/v1/chat/completions` 或
`/v1/completions`。Lab 推理继续调用隔离的本地 vLLM endpoint，并在输出中明确标记为 Lab。
两种形式绝不静默切换 endpoint，也不允许 Managed CLI 直接访问 Worker 或实例端口。

流式命令保留增量输出，并在处理中断时确保认证 header 不会泄露。

M8-EMB在同一Server托管工作流中增加：

```text
gpustack-rs inference embeddings --model <name> --input <text> [--input <text> ...]
  [--encoding-format float|base64]
```

该命令非流式并调用active Context的Server `/v1/embeddings`，不直接连接Worker或vLLM。JSON输出
保留完整OpenAI兼容响应；table/text只显示model、index、向量维度、usage和有限预览。它不复用
completion的`--prompt`、`--max-tokens`或`--stream`。`model deploy --category embedding`负责把
Model categories设置为`["embedding"]`；未指定category时保持当前LLM兼容语义。部署命令另提供
`--runner auto|pooling`：默认`auto`且不发送vLLM runner参数，只有显式`pooling`才发送
`--runner=pooling`。category描述GPUStack控制面用途，runner描述vLLM执行方式，二者不能互相隐式
推导。

## Lab 命令

Lab 模式用于在完成 Server 集成前演示真实 Worker runtime。它复用生产路径中的 workload planner、runtime、health check、logging 和 reconciler，但不进行 Server 注册，不使用 Worker credential，不创建 Server 数据库记录或 gateway route。

Lab 状态只保存在隔离的本地记录中：`CREATED -> PREPARING -> STARTING -> RUNNING`，并包含 `FAILED`、`STOPPED`。它们不是 `ModelInstanceStateEnum`，不得通过任何 Server API 上报。Lab status 的机器可读输出必须明确标记 `mode=lab`。

Lab 对 Worker 进程可见的绝对 `local_path` 执行 symlink canonicalization、目录类型校验和模型分片解析，不创建 ModelFile；这些解析原语必须与后续 Managed ModelFile manager 复用。Docker 容器 running 只表示进程存在，只有 vLLM 健康检查成功后 Lab 才能进入本地 `RUNNING`。

出现以下任一情况时，Lab deploy 拒绝执行：Rust Managed 数据目录锁处于活动状态、目标 GPU 已被占用、目标端口已占用或存在同名 Lab 工作负载。正式测试还要求先 drain 并停止 Python Worker；Rust 自身的锁无法证明它独占物理 GPU。

Lab cleanup 只处理标签匹配的资源，默认使用 `--dry-run`。R1 不提供强制抢占 GPU 或删除未知容器的参数。

### M5 Lab 命令精确语义

`worker lab deploy` 接收部署名称、本地模型目录、固定 digest 的 Runner image、一张
GPU、可选端口和受支持的结构化 vLLM 参数。省略端口时只从 `42000-42063` 分配；Lab
服务只绑定 `127.0.0.1`。命令必须依次完成路径、镜像、GPU、端口和所有权预检，原子
保存本地期望状态，创建并启动容器，并等待 `/v1/models` 返回期望模型后才报告
`RUNNING`。启动失败保留 owned container 和脱敏诊断，不自动删除现场。

同名且 normalized spec 相同的 deploy 是幂等操作；运行中的 workload 返回当前状态，
已停止的 workload 可以重新启动，丢失的 container 可以按同一 spec 重建。同名但
spec 不同返回冲突，要求用户先 stop/remove，不提供隐式替换。

`worker lab list` 枚举当前本地 owner 的记录，并与带完整所有权标签的 Docker 实际
状态合并；默认不采用未知容器。`worker lab status` 每次重新 inspect container 并
执行 vLLM 健康检查，稳定输出至少包含 mode、Lab ID、名称、Lab 状态、container
状态与 ID、spec hash、image digest、GPU UUID、endpoint 和最近错误。

`worker lab logs` 直接读取 owned container 的 stdout/stderr，并支持 `--tail`、
`--since` 和 `--follow`。`worker lab infer` 只调用该部署记录的 loopback OpenAI-
compatible endpoint，支持 chat 和 completion 请求；它不读取 context 的 Server
endpoint，也不自动回退到 Managed inference。

`worker lab stop` 在重新验证完整所有权 tuple 后执行 30 秒 graceful stop，保留
container、记录和日志。`worker lab remove` 只删除 STOPPED 或 FAILED 的 owned
container 及对应本地记录和 deployment cache；RUNNING 必须先 stop。交互式删除要求
确认，自动化使用 `--yes`。

`worker lab cleanup` 默认只输出 dry-run 清单。执行模式要求显式确认，并且只处理
当前 owner 的 Lab 资源；标签缺失、spec hash 冲突、Managed、Python 或未知 scope
全部拒绝修改。所有 Lab JSON 输出明确包含 `mode=lab`，诊断信息写 stderr。

## 认证

- `worker run` 使用注册凭据以及注册后获得的 Worker 系统凭据。
- `model` 和 Managed `inference` 命令使用运维人员或用户 API 凭据。
- Lab 命令不使用上述任何凭据。
- 凭据来自权限受限的 token 文件或获准的环境变量来源。普通命令行参数不得包含 token 值。
- Context 配置可以记录 Server URL 与 token 文件路径，但绝不记录 token 本身。

## 输出与自动化

所有适用命令都支持稳定的机器可读输出与可预测的进程行为：

```text
--output table|json
--quiet
--no-color
--timeout
--context
```

结果数据写入 stdout，诊断和进度写入 stderr。成功退出码为 0；配置、认证、兼容性、调度、运行时、健康与超时错误使用可区分的非零退出码。JSON 字段名作为带版本的兼容界面管理。

破坏性用户命令在交互式终端中要求确认，并为自动化提供显式 `--yes`。Dry-run 输出包含规范化请求或按所有权限定的清理计划，且不得包含敏感信息。

## CLI 对等门禁

如果某项已支持的用户或运维流程必须依赖 Web UI 或未文档化的原始请求，该功能就不能通过对应版本的验收。可以为诊断保留原始 API escape hatch，但它不能满足 CLI 对等要求。
