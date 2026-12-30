# Rust Worker：实现与验证计划

## 里程碑

| 里程碑 | 范围 | 先决条件 | 产出 | 验收证据 |
|---|---|---|---|---|
| M0 冻结设计 | Charter、架构、CLI、协议、计划、决策与交接记录 | 用户接受设计 | `codex/rust-worker` 上的本套文档 | 审阅通过，并以只包含目标文档的 Git commit 保存 |
| M1 环境基线 | 只读盘点 90 服务器、现有 Server/Worker、GPU、Docker、网络、模型、Runner 镜像与 Git 连通性 | M0 已提交 | 已验证的基线报告和完整环境身份信息 | 命令、版本、镜像摘要、源码映射、网络探测，且无部署变更 |
| M2 Rust workspace 与 CLI 骨架 | 四 crate workspace、配置、context、输出、错误分类、signal 与本地测试 | 已有 M1 基线和工具链 | 支持 `version`、`validate-config` 与 `doctor` 的 `gpustack-rs` | format、lint、unit test、Linux build、secret redaction test |
| M3-A–C.1 Server 控制面基础 | 版本检查、类型化 client、注册身份持久化、heartbeat/status、Model/ModelInstance watch 与 full sync | 已冻结 Server fixture | 已接受的离线控制循环与 Server 权威 Worker 身份 | fixture、mock transport、恢复和重连测试 |
| M3-C.2 ModelFile 控制协议 | ModelFile schema/fixture、按 Worker list/watch、按 ID 刷新、完整 update、desired state 与 full-sync 恢复 | M3-C.1 与固定 v2.2.3 源码复核 | 不启动模型的完整 Managed 控制资源缓存 | 所有权过滤、字段保留、断线恢复、状态值和 ID-only delete 离线测试 |
| M3-D 隔离真实 Server 集成 | 隔离身份注册、身份落盘、heartbeat/status、Model/ModelInstance/ModelFile list/watch/full-sync | M3-C.2 接受且真实写路径另行批准 | Rust Worker 在 Server 可见且稳定，但不可调度、不启动模型 | 真实响应与 fixture 对比、运行时长、Server 可见性、清理与回滚证据 |
| M4-A 资源与 Worker API 契约 | 冻结 schema、endpoint、认证、错误、fixture、依赖与 MSRV/cache 证据 | M3-D | 可离线实现的固定 v2.2.3 契约 | Python 源码/响应 oracle、静态 fixture、依赖审计；无真实写入 |
| M4-B 离线实现 | NVML/系统抽象、Worker HTTP API、文件/日志/配置读取、metrics、CLI | M4-A | 可用 mock/fake 验证的 resource-api-only 实现 | format、Clippy、locked/offline test/build、契约与安全测试、详细实现报告 |
| M4-C 宿主机只读 GPU 冒烟 | CLI 读取真实 NVML 并与 `nvidia-smi` 交叉验证 | M4-B | 不注册 Server 的两张 A100 本地盘点证据 | index、UUID、名称、显存逐项一致；Python Worker 保持运行 |
| M4-D 维护窗口正式集成 | 停止 Python Worker 后，以保留身份运行 resource-api-only，验证 Server 资源状态和完整 Worker API | M4-C 与单独维护窗口授权 | Server 可见两张 A100、metrics 及 API，且仍不可调度、不启动模型 | Server 行、认证/API/路径/日志/metrics、无 Docker/vLLM/GPU 任务、Python Worker 回滚证据 |
| M5-A～E Docker runtime 与 Lab | Docker 原语、所有权标签、WorkloadSpec、vLLM builder、本地 Lab 状态、Lab 命令、日志、健康与清理 | M4；真实运行另需对应授权 | 完全通过 CLI 完成单 GPU Lab 推理，不创建 Server ModelInstance/ModelFile | unit plan、Docker smoke、vLLM response、log stream、清理与非所有权测试 |
| M6-A Managed 文件准备 | Worker 端口分配、`SCHEDULED -> INITIALIZING`、ModelFile 本地路径校验/分片解析、完整结果上报、Context/最小 Model/maintenance CLI，并等待 Server `STARTING` | M5 与 M3-C.2 | Managed 实例按原状态所有权完成本地模型准备，不提前启动容器，真实验证不依赖 Web UI | 状态所有权、端口、ModelFile ready/error、路径安全、CLI 对等和“STARTING 时无容器”证据 |
| M6-B Managed 单 GPU runtime | `STARTING` 后 reconciler 启动/接管 vLLM，健康后上报 `RUNNING`，并补齐 `model logs`、Managed 推理和删除后的 runtime 清理 | M6-A | 完全通过 CLI 完成 Server 托管单 GPU 推理 | 完整命令记录、全状态链、响应、日志、健康门禁和删除后无孤儿资源 |
| M7 恢复与双 GPU 路径 | 接管、事件/full-sync 恢复、重启策略、Server/Docker 故障、双 A100 tensor parallelism | M6-B | 宿主机进程形式的 Worker 行为可靠 | 重启、断连、故障、未知容器与双 GPU 证据 |
| M8 Worker 容器与 R1 candidate | Worker 镜像、socket/NVML/network/path 契约、持久化状态、容器重启恢复与回滚 | M7 | 容器化 Rust Worker release candidate | 重跑单/双 GPU 套件、镜像摘要、回滚到 Python Worker、最终审计 |
| M8-API Worker接口契约 | OpenAPI 3.1生成、Swagger UI、静态规范、人工使用指南和漂移门 | M8-A已接受、M8-B尚未开始 | 可在线交互且可离线消费的Worker API文档 | 规范解析、路由覆盖、认证/错误/流式契约、artifact一致性、完整离线质量门 |
| M8-RS Rust Server联调 | 以原GPUStack v2.2.3为标准，核对Rust Worker与Rust Server的身份、控制资源、watch、状态机和推理契约 | M8-API实现完成、M8-B尚未开始 | 可归因、可重复、可清理的双Rust联调证据与差异闭环 | 原始源码/90 Python oracle对照、离线矩阵、隔离注册、空载Worker、GPU0端到端、清理与凭据退役 |
| M8-EMB embedding横切能力 | 在唯一`worker run`中补齐Model category、vLLM pooling参数、Worker代理和CLI | M8-A/M8-API已接受，D320安全参数透传已实现，M8-B尚未开始 | 通过Server托管流程部署并调用文本embedding模型 | 离线契约/代理/CLI回归、90 Python Server兼容门、106 Rust Server端到端门、清理与文档一致性 |
| M8-ACC 多加速卡扩展 | 在保留NVIDIA基线的同时增加海光DTK与昇腾CANN Provider、调度语义、Runner自动解析和单设备vLLM路径 | M8-EMB Worker诊断已接受、M8-B尚未开始、三台主机已通过Tailscale互通 | CUDA/DTK/CANN统一抽象及海光、昇腾可发现/可调度/可运行证据 | Python v2.2.3 Runner选择oracle、Provider对照、Server干跑、无模型容器注入、两种国产卡单设备端到端和三后端回归 |
| [M8-DL 远程模型下载与部署](#m8-dl) | 公开 ModelScope 完整仓库，独立预下载和部署时自动下载 | D444–D449，统一 worker run 与既有本地模型链路 | 共享文件管理器、下载引擎、缓存与 CLI | DL.1–3 离线证据，DL.4–6 分路径联调、故障恢复及本地回归 |

## M1 门禁

M1 从只读检查开始，必须确认：

- 现有 Server 与 Python Worker 的部署机制、镜像、端口、network、volume、数据目录、名称与当前工作负载；
- 已部署 Server 的版本、镜像摘要与源码 commit 映射；
- OS、架构、driver、Docker、NVIDIA Container Toolkit、CUDA 可见性与两张 A100 的 UUID；
- 模型目录以及适合现有 vLLM 的验证模型；
- Server 容器到候选 direct inference port 的连通性；
- 可用 Runner 镜像 reference 与 digest；
- GitHub HTTPS/SSH 连通性和账号级 Git SSH 认证；
- 安全的维护、drain、测试与回滚流程。

只读盘点期间，不修改任何现有容器、服务、配置、端口分配或模型。如果不确定项会改变部署拓扑，项目返回设计讨论，不直接进入实现。

## M3-D 隔离真实控制面门禁

M3-D 使用固定隔离身份 `rust-m3d-r760xa`，在 `10.213.80.90:20150` 提供最小 `GET /healthz`。数据目录固定为 `/home/wujiaxing2/.local/state/gpustack-rust-worker/m3d`，注册令牌只允许从 `/home/wujiaxing2/.config/gpustack-rust/m3d-registration-token` 读取。Server 返回的 Worker ID、名称和 UUID 仍按 D035 作为权威身份持久化。

固定 v2.2.3 的 registration token 是现有默认 Cluster 的共享 bootstrap secret，不是预签发的 per-Worker token。M3-D 为它使用独立的 `0600` 文件，但只保留到首次运行确认 `worker-identity.json` 和 `worker-token` 完整落盘。之后删除该本地副本，第二次运行必须只用 per-Worker token 恢复；首次注册或 metadata-only 恢复缺少 Cluster token 时必须 fail closed。

`gpustack-rs worker run --control-plane-only` 必须以类型化 maintenance 配置注册 Worker，且满足以下硬约束：

- `maintenance.enabled=true`，维护信息说明这是 Rust M3-D control-plane validation；
- `gpu_devices=[]`，不提供 metrics 端口；
- 不初始化 GPU/NVML、Docker client、vLLM、ModelFile manager 或 ModelInstance reconciler；
- 不发送 ModelFile 或 ModelInstance 状态更新；
- 只运行版本检查、注册/身份恢复、heartbeat/status、Model/ModelInstance/ModelFile list/watch/full-sync 和 liveness；
- 日志、CLI 输出、测试证据和 Git diff 均不得出现注册 token、Worker token 或 Authorization header。

M3-D 分成三个独立门禁：

1. **M3-D.1 离线实现**：实现 CLI run 路径、最小 health listener、类型化 maintenance、安全关闭和可观测摘要；使用 fixture、mock transport 和临时目录验证，不读取真实 token，不向真实 Server 写入。完成后直接在聊天中交付详细实现报告并等待审阅。
2. **M3-D.1.1 凭据生命周期加固**：registration token 对 supervisor 可选；完整持久身份无需 Cluster token，首次注册和 metadata-only 恢复仍严格要求。只进行离线实现、测试和报告，不读取真实 token 或运行真实 Worker。
3. **M3-D.2 真实集成**：只有另获用户明确批准后才准备凭据并注册。首次运行至少 6 分钟，覆盖多轮 heartbeat/status、watch 保活和一次周期 full sync；确认身份完整后删除 Cluster token 本地副本，再用相同数据目录运行约 2 分钟，验证只靠 Worker token 恢复同一身份且不产生重复 Worker。

真实集成通过条件包括：Server 只有一个隔离身份、状态始终为 maintenance、GPU 列表为空、Server 能访问 Rust `/healthz`、心跳持续推进、三资源同步稳定、重启复用同一 ID/UUID、没有 ModelInstance/ModelFile 写入、没有新增 Docker/vLLM/GPU 进程，且 Python Server/Worker 全程健康。停止后 Rust 进程和端口必须消失。正常验收保留 maintenance identity 与本地状态供 M4 复用；精确删除 Server Worker 记录属于另一个破坏性门禁。

M3-D.2 按 D049–D052 分段执行。用户是唯一命令执行者，助手只提供当前已解锁的一段命令、解释并审阅非敏感输出；token 值不得进入聊天。正式证据目录固定为 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m3d2-formal`，权限为 `0700`，位于 Git 工作树外，文件不得包含 token 或 Authorization header。Server 容器到 `10.213.80.90:20150/healthz` 使用一次只读 `docker exec gpustack` HTTP probe 验证。

执行顺序固定为：只读预检；从干净冻结 HEAD 重新构建并记录 binary identity；隐藏输入 Cluster token；首次 370 秒运行并在约 60 秒和 330 秒观测；确认两份身份文件；无论首次注册尝试成功或失败都删除本地 Cluster token 副本；查询并保存脱敏 Server 证据；缺少 token file 的第二次 130 秒恢复运行；最终核验和保留状态。任一门禁失败都停止，不自动删除身份文件或 Server row；重试首次注册需要重新隐藏输入。

## M4 资源盘点与 Worker API 门禁

M4 新增显式 `gpustack-rs worker run --resource-api-only`。该模式复用 M3-D 保留的 Worker ID 2 和 per-Worker token，继续提交 `maintenance.enabled=true`，但启用真实 NVML/系统资源盘点、完整 M4 Worker HTTP API 和 metrics。它不初始化 Docker client、ModelFile manager、ModelInstance reconciler 或 vLLM，也不执行模型状态写入。M3-D 的 `--control-plane-only` 语义保持不变，不能因 M4 实现而隐式获得 GPU、metrics 或其他 API。

固定运行参数为：Worker API `10.213.80.90:20150`、metrics `10.213.80.90:20151`、允许模型根目录 `/home/wujiaxing2/flowscale-system-validation/models`。现有 Python Worker 继续使用 `10150/10151`。端口在每次启动前仍须检查空闲；模型根目录必须 canonicalize，任何请求解析后的路径都不得越界。

M4 分成四个独立门禁：

1. **M4-A 契约与 fixture 冻结**：从固定 v2.2.3 Python 源码和只读响应冻结 endpoint、schema、认证、错误和静态 fixture；完成依赖、离线缓存与 Rust 1.99.1 兼容性审计。不得读取真实 Worker token、向 Server 写入或启动真实 Worker。
2. **M4-B 离线实现**：实现 HTTP/auth/files/logs/config/metrics、类型化资源结构、collector 抽象以及 fake/mock NVML 和系统数据；提供 `worker gpu list` 与 `worker config get`。只允许 fixture、临时目录和 mock transport，完成全部 Rust 门禁并直接交付 D033 规定的详细实现报告。
3. **M4-C 宿主机只读冒烟**：只运行 `worker gpu list --output json`，把真实 NVML 结果与 `nvidia-smi` 的两张 A100 index、UUID、名称和显存交叉验证。不注册 Worker、不更新 Server、不绑定正式 Worker API 端口；Python Worker 保持运行。该结果只属于 diagnostic/smoke，不能满足 M4 正式验收。
4. **M4-D 维护窗口正式集成**：必须另获用户对精确窗口和 stop/start 命令的明确授权。先确认无 ModelInstance、GPU 空闲和无工作负载，再停止 Python Worker；以保留的 Worker ID 2 启动 `--resource-api-only`，验证 Server 可见两张 A100、maintenance 保持开启、`metrics_port=20151`，并验证 Server 到 Worker 的认证、文件、日志、配置、probe 和 metrics。结束时停止 Rust Worker、确认 `20150/20151` 关闭，随后恢复 Python Worker 并复核 `10150/10151` 与 Server 状态。

资源上报至少使用类型化结构覆盖：

- CPU 数量和利用率，内存与 swap，文件系统；
- OS、kernel、boot time、uptime 与 machine ID；
- GPU index、device index、chip index、UUID、名称、NVIDIA vendor 与 CUDA 类型；
- driver、CUDA runtime、compute capability、GPU core utilization；
- GPU memory total/used/utilization、`unified=false` 与 temperature；
- `metrics_port=20151`，且 Worker 继续处于 maintenance。

NVML 初始化失败时 resource-api-only 必须 fail closed，不得伪造空 GPU 或健康状态。单个瞬时可选指标可以显式表示缺失或降级，但 M4 正式验收要求两张 GPU 的身份和关键容量字段完整且与 `nvidia-smi` 一致。

M4 Worker API 范围固定为：

- 公开 `GET /healthz`、`GET /readyz`、`GET /version`；
- 只接受持久化 per-Worker token 的 `GET /token-auth`、`GET /files/file-exists`、`GET /files/model-config`、`GET /files/model-weight-size`、`GET /serveLogOptions/{id}`、`GET /serveLogs/{id}` 和 `GET /v2/config`；
- 独立 `20151` 端口上无需认证的 Prometheus `GET /metrics`；
- 明确不实现 `PUT /v2/config`、`/files/parse-gguf`、benchmark/cache 日志、debug API、inference proxy、cluster proxy 和动态配置写入。

resource-api-only 因没有 Docker 和 reconciler，`/readyz` 固定返回 503；未来完整 Managed 只有在 runtime 先决条件和首次权威收敛完成后才返回 200。该行为有意强于固定 Python v2.2.3 始终返回 200 的实现，但不影响 Server 的 `/healthz` reachability 检查。

认证只接受注册后持久化的 per-Worker token，不接受已经删除的 Cluster registration token；凭据比较必须 constant-time，401 信息保持通用，日志和证据不得包含 secret。文件接口必须拒绝相对路径、symlink 越界和允许根目录外路径；model config 使用文件名白名单和大小上限；权重统计遵循固定版本的 `.safetensors`、`.bin`、`.pt`、`.pth` 本地目录语义；日志 ID 和名称必须约束在 Worker 日志目录内；配置接口只返回非敏感白名单字段。

M4-A 只冻结依赖类别，不提前锁定未经审计的版本：HTTP router/middleware 使用 `axum`，NVML 使用动态初始化的 `nvml-wrapper`，系统信息使用 `sysinfo`，metrics 使用 `prometheus-client`，constant-time 比较使用 `subtle`。准确版本必须先证明 Cargo cache 可用、支持固定 Rust 1.99.1，并写入 `Cargo.lock`；离线构建通过前不得接受 M4-B。

M4 正式接受必须同时具备：精确 Rust/Server/Cargo.lock identity；Python/Rust fixture 对比；认证与通用 401；路径 traversal、symlink 和越界测试；配置脱敏；日志查询/流语义；Prometheus 格式；全部 Rust 自动化；M4-C 的 NVML 对比；以及 M4-D 的 Server 双 A100、maintenance、metrics、API、无 Docker/vLLM/GPU 任务和 Python Worker 恢复证据。接受本设计不授权停止 Python Worker 或执行 M4-D。

## M5 Docker runtime 与 Lab 门禁

M5 以 `WorkloadSpecV2` 为 Lab 和后续 Managed 的共享运行时契约。M5 只完成单 GPU
Lab 路径，不创建或更新 Server Model、ModelInstance、ModelFile 或 gateway route，
也不能把 Lab 结果解释为 Managed 兼容证据。

M5 分成五个独立门禁：

1. **M5-A 契约与依赖类别冻结**：冻结 WorkloadSpec、spec hash、所有权标签、Docker
   原语、Runner/vLLM 参数、GPU/端口/路径、本地状态、CLI、健康、日志和清理语义；
   对固定 Python Worker、第三方 runtime 和 Runner image 做只读 oracle 审计。只允许
   文档和只读检查，不连接 Docker socket 或执行模型。
2. **M5-B Docker runtime 离线实现**：实现版本化 spec、规范化 hash、Docker client
   抽象、image/container/log 类型、所有权验证和 vLLM plan builder。先审计准确 Rust
   Docker client 版本，再更新 lock；测试只使用 fake transport、fixture 和临时目录，
   不访问真实 Docker、网络或 GPU。
3. **M5-C Lab adapter 与 CLI 离线实现**：实现 owner/deployment 原子存储、排他锁、
   Lab 状态机、幂等 deploy、list/status/logs/infer/stop/remove/cleanup、端口分配、健康
   检查与故障诊断。所有 Docker、HTTP、clock、GPU 和 filesystem 边界可注入 fake；
   完成全部 Rust 门禁和 D033 详细实现报告。
4. **M5-D 无 GPU Docker 集成**：M5-D.0 先离线补齐 `worker runtime info`、共享 label
   校验和受显式执行门禁保护的 Rust example probe；它必须通过 fake/mock 测试和全部
   Rust 门禁，不连接 Docker。M5-D.1 另获授权后，在不停止 Python Worker 的前提下
   只读验证 daemon/version、固定 image inspect、服务/GPU 基线和无历史残留。
   M5-D.2 再获授权后使用固定缓存 Runner 创建 network-none、无 mount、无 GPU、无端口
   的有界诊断容器，验证 owned label create/inspect/log/stop/remove、错误 owner 和现有
   Python 容器拒绝、服务前中后不变以及最终零残留。任何预检失败均停止，不 pull 镜像，
   不运行 vLLM 或模型，不使用名称或 force 作为正常清理依据。
5. **M5-E 单 GPU Lab smoke**：M5-E.0 先在 Python Worker 保持运行时只读验证固定
   source/binary、固定 Qwen2.5-0.5B-Instruct identity、缓存 Runner、Server 资源、服务、GPU0、GPU1 外部
   principal、`127.0.0.1:42000` 和历史残留，并建立 Git 外受保护的运行配置与证据目录。
   M5-E.1 另获维护窗口授权后，只停止 `gpustack-worker`；使用固定 Runner digest、本地
   Qwen2.5-0.5B-Instruct、GPU0 完整 UUID、tensor parallel 1、2048 context、0.5 GPU memory、dtype
   auto 和 eager execution，并使用模型内置 chat template
   完成 deploy/list/status/logs、readiness、同 spec 幂等、异 spec 冲突、completion/chat、
   stop/remove 与 cleanup。不传旧 Qwen-7B ChatML、`--trust-remote-code` 或其他
   `--vllm-extra-arg`，也不使用 `eval`、可写模型目录或额外 mount。无论成功失败都只清理完整
   owned tuple，恢复原 Python Worker 并独立验证 Server 资源、服务、端口、
   容器、cache 和 GPU 无残留；所有权或 GPU0 残留不可归因时失败关闭并请求人工处置。

M5-B 和 M5-C 的每个实现阶段都必须分别交付详细实现报告并由用户接受，不能因为最终
计划做真实 smoke 就降低离线测试。准确 Docker client 依赖只有在固定 Rust 1.99.1、
90 Cargo cache 和 workspace locked/offline 构建全部通过后才可接受；M5-A 不预先猜测
crate 版本。

M5-D 的通过只证明 Docker 原语和所有权防护；M5-E 的通过才证明 Lab 单 GPU vLLM
smoke。M5 正式接受还要求：`/v1/models` 含期望模型后才报告 RUNNING；OpenAI-
compatible 推理返回有效内容；日志流可读；同 spec 幂等、异 spec 冲突；失败现场
保留；stop/remove/cleanup 行为符合所有权 tuple；Server 没有新增 Lab ModelInstance
或 ModelFile；Python Worker 恢复；Rust container、端口、GPU process 和 cache 清理
结果均有证据。

## M6-A Managed 文件准备门禁

M6-A 只证明 Server 托管状态链、Worker 服务端口分配和本地 ModelFile 准备，不连接
Docker、不创建 vLLM 容器、不运行推理。固定状态边界是
`SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING`；`STARTING -> RUNNING` 属于 M6-B。

M6-A 分成九个独立门禁：

1. **M6-A.0 契约冻结**：从部署 commit `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`
   复核 Python Worker、Server Controller、Model/ModelInstance/ModelFile 路由和 scheduler。
   冻结 Worker 端口责任、状态所有权、完整 PUT、路径/分片规则、CLI 与真实回滚边界。
2. **M6-A.1 离线 Worker 实现**：实现 `40000-40063` Managed 端口分配、ModelInstance
   初始化、ModelFile resolver 和按 ID 去重的协调器。每次写入前重新 GET 并复核归属；
   fake/mock 覆盖 ready/error、重复事件、assignment 漂移、越界 symlink、不完整分片、
   端口冲突和 `STARTING` 不调用 runtime。不得读取真实 token 或连接 Server/Docker/NVML。
3. **M6-A.2 离线 CLI 实现**：实现 Context、最小 Model CRUD/status 与精确 Worker
   maintenance 命令；凭据只引用权限受限 token 文件，稳定 table/JSON、退出码、确认与
   脱敏规则全部用 mock transport 验证。`model logs` 和 inference 命令仍不在本阶段实现。
4. **M6-A.2.1 离线生产入口接线**：实现 `worker run --managed-file-only`，与其他模式
   互斥，并复用持久 Worker identity、system/NVML、Worker API、metrics 和 control plane；
   接入 M6-A.1 协调器，启动时要求 Worker 已处于 maintenance，但不自动改变 maintenance。
   结构化事件记录实例/文件 ID、观察状态、端口、文件结果和 `STARTING` no-op；该模式
   不得构造 Docker client、WorkloadSpec、容器或 vLLM runtime。全部验证使用 fake/mock。
5. **M6-A.2.2 离线 ModelFile 清理 CLI**：实现 `model file get/delete`。删除前读取最新
   对象并限制为精确 Worker 上具有非空本地路径的 `local_path` ModelFile；危险操作要求
   确认并固定 `cleanup=false`，只删除 Server 元数据，不删除宿主机模型数据。mock transport
   覆盖非法 ID、非本地来源、Server 引用冲突和 secret 脱敏。
6. **M6-A.2.3 只读预检 CLI 补全**：实现 `worker get <worker-id-or-exact-name>` 和
   `model file list --worker <worker-id-or-exact-name>`。Worker 输出使用安全白名单，不透传
   extensions/provider config/principal；ModelFile 查询强制 Worker scope 并按 ID 稳定排序。
   数字 ID、精确名称、无结果、重名、URL 编码、空列表、稳定 table/JSON、错误映射和脱敏
   全部通过 mock/fixture 验证，不连接真实 Server。
7. **M6-A.3.P operator Context 准备**：正式预检需要独立 operator API Key。通过本地
   管理员的隐藏式登录创建唯一、7 天有效、仅 `management` scope 的阶段凭据，保存到
   mode 0600 token 文件并建立 active `lab90` Context；登录 cookie 和完整创建响应立即
   清除。该准备只允许创建这一条 API Key 和本地 Context，不授权任何 Worker/模型变化。
8. **M6-A.3.0 独立只读预检**：另获授权后核对固定源码/二进制/Server/Worker/Context、
   唯一测试 name、无同路径 ModelFile、Qwen2.5 manifest、GPU0、受管端口、Docker 与原
   Python Worker 的精确恢复材料。允许从干净冻结提交构建二进制并在 Git 外建立受保护
   证据目录；不启动 Rust Worker、不修改 Server 或 maintenance、不停止 Python Worker。
9. **M6-A.3.1 真实无 Docker smoke**：M6-A.3.0 通过并共同审阅后另获维护授权，停止
   精确 Python Worker，启动 `--managed-file-only`，由 CLI 临时解除 Rust Worker
   maintenance，并把唯一固定 Qwen2.5 模型精确调度到 Rust GPU0。部署不得使用 `--wait`。
   在 300 秒内捕获完整状态序列和 ModelFile ready 后，实例只能停在 `STARTING` 并保持
   观察 60 秒；期间 Docker client/container、inference listener、GPU compute process 和
   可归因显存增长必须为 0。随后先恢复 maintenance，再用 CLI 删除精确
   Model/ModelInstance 和 ModelFile 元数据、核对本地模型不变，停止 Rust Worker 并恢复
   原 Python Worker，复核 Server 资源集合与全部零残留门禁。完整协议见
   `m6a3-managed-file-runbook.md`。

静态 CLI 核对发现的只读 Worker/ModelFile 查询缺口已经通过 D103–D106 冻结为
M6-A.2.3。该阶段完成离线实现、D033 报告和用户接受前，M6-A.3.0 仍为 `not_ready`；D090
继续禁止用 Web UI 或未文档化 curl 绕过该门禁。

本地路径只允许固定模型根目录内的绝对路径，canonical symlink 不得越界；目录和普通
文件返回 canonical path，分片必须编号连续、声明总数一致且稳定排序，并递归计算字节数。
成功完整写回 `resolved_paths`、`size`、`download_progress=100`、`ready`；失败写
`error` 和脱敏有界消息。M6-A 不支持网络下载、LoRA、draft model、跨 Worker 或多 GPU
runtime。

M6-A.1、M6-A.2、M6-A.2.1 和 M6-A.2.2 均已在 D033 详细实现报告后获用户接受。
M6-A.2.3 的接口、源码、离线质量门禁和 D033 详细报告已经用户接受。M6-A.3.0 的前五次
尝试分别保留缺少 Context、Worker identity 漂移、无效 Context 调用、GPU0 被既有 Lab
占用和无效 Cargo working directory 的停止或失效证据。D107–D125 完成 operator Context、
当前 ID 5 identity、证据滚动与执行器修正；attempt 6 已从头通过全部只读门禁，状态为
`passed_preflight`。该结果不自动开始 M6-A.3.1。真实 Server 写入、maintenance 变化、
停止 Python Worker 和启动 `--managed-file-only` 必须在预检结果共同审阅后另行明确授权；
M6-A.3.1 也不授权 Docker workload、GPU workload 或推理。

## M6-B Managed 单 GPU runtime 门禁

M6-B 把 M6-A 已证明的 `STARTING` 终点闭合到真实 `RUNNING`、Server 路由推理、日志和
权威删除后的精确 runtime 清理。只支持固定本地 Qwen2.5-0.5B、固定 digest Runner、单
Worker/单 GPU/TP=1、host network 和 `40000-40063`。跨 Worker、多 GPU、LoRA、draft
model、Kubernetes、完整 crash recovery、restart-on-error 和日志轮转均不是本阶段结论。

M6-B 分成六个独立门禁：

1. **M6-B.0 设计冻结**：冻结 `--managed-runtime`、状态所有权、写前刷新、共享 runtime
   核心、精确容器标签、健康门、Worker 推理代理、日志/CLI、删除和恢复边界。该门禁只改
   治理文档，不执行真实 Server、Docker 或 GPU 操作。
2. **M6-B.1 共享 runtime 与 planner 离线实现**：从 Lab 提取 Docker lifecycle、ownership、
   vLLM health、诊断和日志读取原语；实现 Managed `STARTING` planner、resolved path/GPU
   UUID/固定镜像/端口和参数 allowlist。fake runtime 覆盖创建、单容器接管、重复事件、
   多容器/标签/spec 冲突、越界路径、未知参数和 assignment 漂移。不得连接真实 Docker。
3. **M6-B.2 Managed reconciler 离线实现**：把 runtime 协调接到 `--managed-runtime`，实现
   最新权威对象写回、`/v1/models` readiness 后 `RUNNING`、有界 `ERROR`、mode 0600 当前
   session 日志、辅助 manifest 和权威删除后的精确 cleanup。测试只用 fake Server/runtime/
   filesystem；前三种受限模式的行为必须保持不变。
4. **M6-B.3 推理代理与 CLI 离线实现**：在 Worker API 增加严格实例 header parser、健康
   route table、受限 OpenAI 路径、系统认证 header/hop-by-hop 清理、buffered 与 SSE 转发；
   实现动态 readiness、`model logs` 和 `inference models/chat/completion`。`model deploy`
   启用 Server model route。全部使用 mock transport，不连接真实 endpoint。
5. **M6-B.4 90 只读预检与故障注入**：从冻结干净提交构建；核对 Server/Python Worker、
   Docker daemon/固定镜像、Qwen manifest、GPU0、端口、模型/容器冲突、回滚材料和凭据
   准备边界。用 fake 或窗口前硬失败证明未进入时不会改变服务、Server、Docker 或 GPU。
   该阶段不得停止 Python Worker或创建真实 workload。
6. **M6-B.5 单 GPU 正式 smoke**：在单独明确授权的维护窗口中停止并最终恢复精确 Python
   Worker，以 `--managed-runtime` 启动 Rust Worker、显式解除 maintenance，并通过 CLI
   部署唯一模型。必须证明完整状态链、健康先于 `RUNNING`、Server `/v1/models`、chat、
   completion、Server model logs、重复事件幂等以及模型删除后 owned container、route、
   port、cache、manifest、ModelFile/Instance 元数据和 GPU0 workload 零残留。GPU1、未知
   容器和其他 Server 资源不得改变；阶段凭据验收后退役。

M6-B.1～B.3 每个实现阶段都执行完整 Rust workspace fmt、Clippy、test 和 build 门禁，并在
聊天中交付 D033 详细实现报告。M6-B.4 的只读通过不自动授权 B.5；停止 Python Worker、
切换 maintenance、创建 Server 模型、创建 Docker/GPU workload 和真实推理必须由 B.5 的
精确维护窗口授权覆盖。

## M7 恢复与双 GPU 门禁

M7 把 M6-B 已接受的宿主机进程 Managed 单 GPU 路径扩展为可恢复、可退避并支持本机双 GPU
tensor parallelism 的 Worker。它不改变 R1 的后端和运行时边界：仍然只支持本地 Docker、
vLLM、`local_path`、单 Worker 和固定 Runner，不加入 Kubernetes、其他推理后端或跨 Worker
分布式推理。Rust Worker 在 M7 继续作为宿主机进程运行；Worker 镜像、容器重启接管和最终
R1 candidate 属于 M8。

M7 的宿主机恢复和双 GPU 结果是阶段验收证据。架构要求的最终 R1 恢复与双 GPU 证据必须在
M8 使用容器化 Rust Worker 重跑，不能把 M7 的宿主机结果直接提升为发布证据。

M7 分为七个独立门禁：

1. **M7-0 设计冻结**：冻结接管判定、重启退避、日志代际、故障模型、宿主机证据角色、
   单/双 GPU 窗口、授权边界和 M8 重跑要求。该门禁只修改治理文档，不执行 Server、Docker、
   服务切换或 GPU 操作。
2. **M7-A 启动接管离线实现**：启动 full sync 后联合 Server 权威快照、Docker 实际状态和
   本地恢复记录进行协调。唯一完整 ownership tuple 且 spec hash 匹配的健康容器必须原位接管，
   恢复端口预留、route、manifest 和日志跟踪，不改变 container ID、端口或 workload；零匹配
   只在权威期望仍要求运行时创建；多匹配、标签缺失和 spec 冲突都 fail closed。Worker异常
   退出不得删除健康 Managed 容器。
3. **M7-B restart-on-error 与日志代际离线实现**：与固定 Python Worker 对齐，首次重试延迟
   0 秒，连续失败随后为 10、20、40、80 秒并以 300 秒封顶；进程内连续失败计数在 workload
   再次健康并进入 `RUNNING` 后清零。每次重启把 Server 持久 `restart_count` 加一并写
   `last_restart_time`，重新经过 `SCHEDULED -> STARTING -> RUNNING` 的权威链；
   `restart_on_error=false` 时保持 `ERROR`。日志保留当前和上一 restart generation，
   `model logs --previous` 读取上一代，永久删除时清除全部代际。
4. **M7-C 离线故障矩阵**：使用 fake Server/runtime/filesystem 验证 Worker crash 后接管、
   watch 断线与 full sync、Server 暂时不可达、Docker API 暂时不可达、vLLM 异常退出、启动
   失败、健康超时、端口冲突、退避期间权威删除、未知容器和 ownership/spec 冲突。Server 或
   watch 失败不能授权删除；Docker 短暂失败不能立刻把全部实例写为失败；未知、Python、Lab
   或不同 scope 的容器始终不修改。
5. **M7-D 90 只读预检**：从干净冻结提交构建，固定 Server、Rust binary、`Cargo.lock`、
   Runner digest、Qwen2.5-0.5B revision/path、Worker身份、端口和两张 A100 identity；验证
   Python Worker恢复材料、代理故障注入边界和阶段凭据准备条件。该门禁不得停止服务、切换
   maintenance、创建 workload 或使用 GPU。
6. **M7-E 单 GPU 恢复阶段验证**：使用 GPU0 和固定 TP=1 workload，分三个独立维护窗口证明：
   Rust Worker被精确强制终止并重启后原 vLLM 容器、端口和 spec 不变且无重复容器；精确终止
   owned vLLM 后出现 `ERROR`、持久 restart count、冻结退避、新容器、当前/上一代日志和推理
   恢复；仅中断 Rust Worker 自己的 Server/Docker 代理连接后健康 workload 被保留，并在恢复
   连接后通过 full sync/重新枚举收敛。真实 Server 和宿主机 Docker daemon 不作为故障注入
   对象，不得停止。
7. **M7-F 双 GPU TP=2 阶段验证**：继续使用固定 Qwen2.5-0.5B 和 Runner，把有序 GPU
   assignment 固定为 GPU0/GPU1、`tensor_parallel_size=2`。必须证明 Server assignment、
   WorkloadSpec、Docker DeviceRequest、两张 GPU 的可归因显存/计算活动、完整状态链、
   Server-only models/chat/completion/logs、重复协调幂等和删除后零残留。

M7-E 的三个窗口和 M7-F 必须分别获得精确授权；任一窗口都要 drain 并停止精确 Python
Worker、使用独立 watchdog、只修改完整 Rust ownership tuple，并在结束或失败后恢复同一
Python Worker。短期 operator credential 只在对应真实阶段需要时创建，用户审阅通过后删除
Key、Context 和 token file，并验证旧 token 失效。M7 的任一真实通过都不能自动授权下一
窗口，也不能自动进入 M8。

M7-A～C 每个实现阶段继续执行完整 workspace fmt、Clippy、test 和 locked/offline build，
并在请求用户验收前按 D033 在聊天中直接交付详细实现报告。M7-E/F 的接受必须同时具备业务
结果、watchdog、独立事后审计、凭据退役和用户审阅；部分状态链、仅恢复成功或仅 cleanup
成功不能替代阶段通过。

## M8 Worker 容器与 R1 candidate 门禁

M8 最初把 M7 已接受的宿主机 Rust Worker 封装为正式 NVIDIA Worker 容器，并用该容器重新取得
NVIDIA R1证据。2026-12-01用户在M8-B前接受插入M8-ACC多加速卡扩展：固定GPUStack Server
v2.2.3、本地Docker、vLLM、本地模型和单Worker边界保持不变，但设备范围增加海光DTK与昇腾
CANN。M8-B～G原有内容继续描述NVIDIA candidate，不自动充当国产卡容器化证据；M8-ACC.8
另行处理厂商与多架构Worker容器化。Kubernetes、Podman、其他推理后端和跨Worker分布式推理
继续排除。

容器化实现使用独立的 Rust Worker 多阶段 Dockerfile 和受保护部署脚本，不修改现有大型
Python/Server `pack/Dockerfile`。首个候选先冻结并证明 Dockerfile 与动态 UID/GID/socket GID
脚本契约；Compose 模板只能在运行契约通过后补充，不能成为未经验证的第二套权威定义。

M8 分为八个独立门禁：

1. **M8-0 方案冻结**：冻结镜像边界、运行身份、Docker socket/NVML/host network、持久化与
   相同绝对路径、资源语义、容器重启恢复、证据身份、分段授权和回滚规则。只修改治理文档，
   不构建镜像、不停止 Python Worker、不部署候选容器、不创建 workload 或使用 GPU。
2. **M8-A 生产启动收敛与离线容器化**：先把阶段性 Worker模式收敛为普通 `worker run`，
   拆分 bootstrap/supervisor/readiness 并完成身份、maintenance、CLI 和生命周期回归；通过后
   再实现专用多阶段 Dockerfile、直接 entrypoint 和受保护部署定义。本阶段只使用 mock/fake
   与离线构建，不在90构建镜像或启动容器。
3. **M8-B 镜像与只读能力验证**：在 Python Worker 保持运行时于 90 构建固定 candidate，记录
   source commit、`Cargo.lock`、release binary、Dockerfile、基础镜像和最终 image ID/digest。
   只运行 version/config、非 root 文件权限、Docker socket 可达性、相同路径和 NVML inventory
   检查；不注册第二个正式 Worker、不创建 Runner、不写 Server 或使用 GPU 计算。
4. **M8-C 容器控制面与资源集成**：另获维护窗口授权后精确停止 Python Worker，以 maintenance
   启动候选并验证稳定 Worker identity、heartbeat/API/metrics、NVML、Docker inventory、持久
   状态、优雅重启和 Web/API 资源语义。CPU、内存、根文件系统和 GPU 的容器视角必须与固定
   Python Worker oracle 或明确的宿主机语义对齐；不部署模型。
5. **M8-D 容器化单 GPU Managed 基线**：只使用 GPU0 重跑固定 Qwen2.5-0.5B 的完整状态链、
   Server-only models/chat/completion/logs、三轮幂等和 CLI delete/零残留。不得使用 GPU1。
6. **M8-E 容器化恢复套件**：在三个独立维护窗口中分别证明 Worker 容器精确崩溃后由
   `unless-stopped` 重启并接管同一健康 Runner、owned Runner 崩溃后的 restart/backoff/日志
   代际，以及只中断 Rust Worker 自身 Server/Docker 连接后的保留与重新收敛。真实 Server 和
   Docker daemon 不作为故障注入对象。
7. **M8-F 容器化双 GPU TP=2**：在 GPU0/GPU1 同时空闲后重跑 M7-F 的固定 workload、完整
   状态链、两卡可归因活动、Server-only 推理/日志、幂等和删除零残留。外部 GPU 任务不得被
   停止或重新调度。
8. **M8-G R1 candidate 审计**：复核镜像和代码身份，记录 idle memory、startup time、
   reconciliation latency 与 control-plane overhead，完成全量秘密/所有权/残留审计，恢复精确
   Python Worker并退役阶段凭据。性能数据是特征描述，不设置 Rust 必须快于 Python 的阈值。

M8-A 按下列六个子门禁顺序推进，不能合并成一次大范围重构：

1. **M8-A.1 现有行为特征测试**：先冻结 Server wire、七状态链、ModelFile、WorkloadSpec/spec
   hash、GPU顺序/TP、ownership、接管/backoff、推理认证、日志代际和权威删除清理等 M7 已接受
   不变量。只增加 fixture/fake/characterization测试，不改变生产行为。
2. **M8-A.2 统一 bootstrap/supervisor/readiness**：新增唯一内部 `run_worker`，固定组装资源、
   API、metrics、控制面、Managed文件和 runtime；引入统一任务取消、优雅停止和 readiness。
   旧入口暂时保留作离线对照，不能同时启动两套协调器。
3. **M8-A.3 首次注册与 maintenance**：让新入口支持首次注册、完整持久身份恢复和缺失
   per-Worker token时的原身份恢复；删除生产路径对“已有身份且预先maintenance”的阶段假设。
   Worker尊重而不修改Server权威maintenance，以readiness/state message阻止过早调度。
4. **M8-A.4 CLI切换与适度拆分**：公开语法只保留普通 `worker run`，删除四个阶段模式参数；
   Worker本地命令可机械移入独立CLI模块。Context、Model、Inference、Lab、稳定JSON和退出码
   不作无关重构。
5. **M8-A.5 删除旧编排与完整离线回归**：新入口通过后才删除四个旧run函数、模式枚举、阶段
   label/message和重复事件/摘要；执行workspace fmt、Clippy、test、locked/offline build、
   secret/关键注释审阅，并在聊天中交付详细实现报告。不得修改reconciler、WorkloadSpec、
   Docker ownership、GPU/TP planner、Server协议或Lab状态机来迁就重构。
6. **M8-A.6 离线容器打包**：只有A.1～A.5获接受后才实现独立多阶段Dockerfile、固定镜像身份、
   普通`worker run` CMD、动态UID/GID/socket GID、mount/label/restart校验和受保护启动/停止定义。
   Compose仍延后到运行契约通过后。

每个M8-A子门禁都使用独立提交和完整相关回归；旧路径只作为迁移期离线oracle，不能继续成为
最终公开接口。A.1～A.5不会访问真实Server、Docker或GPU；A.6只做离线Dockerfile/脚本检查，
在90真实build/run仍属于M8-B，必须另行授权。

截至2026-11-10，A.1～A.6已经用户验收；A.6产品提交
`420fb027592f9fef9e11c7561b8ebd9342d2df24`完成独立Dockerfile、受保护构建/启动/停止定义和
fake Docker边界回归。M8-A现为`accepted`；下一步只允许讨论并冻结M8-B执行方案，90真实镜像
构建、候选容器运行、真实服务、Docker生命周期或GPU操作仍须用户另行明确授权。

2026-11-11用户接受在M8-B前插入`M8-API`横切阶段。该阶段不重开M8-A，也不改变M8-B～G的
真实验证标准；它使候选镜像在第一次真实构建前包含稳定接口契约。阶段按以下门禁执行：

1. **M8-API.0设计冻结**：固定OpenAPI为机器契约，`utoipa + utoipa-axum`为生成路径，
   `/openapi.json`为原始规范，`/docs`为vendored Swagger UI；metrics保持独立端口并由人工指南
   说明。该门只修改治理文档。
2. **M8-API.1离线实现**：锁定兼容Rust 1.99.1/Axum 0.8的依赖；以类型和handler注解描述现有
   probe、资源、日志、配置和Managed推理接口；路由注册与规范收集使用同一构造路径。不得改变
   现有认证、状态码、代理、流式或业务行为。
3. **M8-API.2契约与发布物**：生成并提交版本化OpenAPI JSON和人工Worker API指南；测试规范
   可解析、所有实际操作均被描述、security scheme和错误响应正确、静态artifact与运行时结果
   一致，并重新执行M8-A.6静态package门及完整workspace质量门。
4. **M8-API.3审阅**：在聊天中交付逐接口实现和限制报告；只有用户接受后阶段才为`accepted`，
   随后才恢复到M8-B方案讨论。该阶段不授权90真实Docker build/run、Server写入、服务切换、
   Runner/模型创建或GPU计算。

截至2026-11-11，M8-API.1/2产品提交`019423f9f0c94c04ebc10c6d165e54bb645c1840`
已经完成同源OpenAPI路由、vendored Swagger UI、静态规范、人工指南和完整离线质量门；用户完成
M8-API.3审阅后已标记为`accepted`。该验收不直接授权M8-B真实镜像操作。

2026-11-11用户接受在M8-API与M8-B之间增加`M8-RS` Rust Server联调前置阶段。原GPUStack
v2.2.3源码commit`1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`、90上的同版本Python Server
真实行为及已接受fixture是兼容性标准；Rust Server OpenAPI只作发现线索，不能覆盖运行oracle。
哪一侧偏离标准就修复哪一侧，不能通过放宽Worker所有权、完整PUT、身份恢复或fail-closed规则
迁就对端。阶段按以下门禁推进：

1. **M8-RS.0方案冻结**：冻结证据优先级、差异归属、隔离身份、凭据、端口、GPU和回滚边界，
   记录106 Rust Server的无凭据只读基线；只修改治理文档。
2. **M8-RS.1离线契约审计**：实现不联网、不读取凭据的OpenAPI审计工具、规范化差异矩阵、
   synthetic正反fixture和测试；覆盖Worker注册/me、heartbeat/status、分页/filter、watch、
   Model/ModelInstance/ModelFile完整PUT及OpenAI入口。M8-API审阅可与本门并行，但两者都接受前
   不得进入真实联调。
3. **M8-RS.2无凭据与认证只读联调**：另获授权后验证health/version、认证、错误、分页和只读
   watch；使用106专用短期凭据，不复用90 Python Server凭据，不创建资源。
4. **M8-RS.3隔离注册与身份协议**：使用空测试Cluster和registration token验证注册响应、
   `me=true`、204 heartbeat/status、身份恢复和重复Worker防护；不启动完整Worker、Docker或GPU。
5. **M8-RS.4宿主机Worker空载联调**：以独立名称、端口和状态目录运行统一`worker run`，验证
   full sync、watch、资源/API/metrics/readiness和Server权威maintenance；空Cluster不得创建Runner。
6. **M8-RS.5资源与watch状态机**：在隔离Cluster中验证query过滤、初始回放、事件编号、keepalive、
   ID-only delete、断线full sync、完整ModelFile/ModelInstance PUT和跨Worker拒绝；不启动vLLM。
7. **M8-RS.6 GPU0端到端**：单独维护授权后精确停止并恢复90 Python Worker，只用GPU0运行固定
   Qwen2.5-0.5B/vLLM，验证完整状态链、Server-only推理/日志、幂等和删除零残留；GPU1不参与。
8. **M8-RS.7差异闭环与验收**：P0/P1差异清零，关键OpenAPI修正，测试资源和短期凭据退役，
   旧token返回401且现场恢复。用户接受后才能恢复M8-B真实镜像计划。

M8-RS.0现为`accepted`。M8-RS.1产品提交
`69e812076b13a9333377ce66d890d66d483ed499`已完成本地文件审计器、固定JSON矩阵、synthetic
正反fixture、5项回归测试和中文runbook，当前为`ready_for_review`。正向fixture的12项检查全部
通过并以退出码0结束；反向fixture仅有错误/分页外形通过，其余10项以退出码2报告，所有
`runtime_status`仍为`unverified`。这些结果只验证审计器，不能判定106运行实现错误。
用户审阅后，M8-API.1/2和M8-RS.1均已标记为`accepted`。M8-RS.2只能按单一接口或单一功能门
逐步授权、执行、解释和记录；每一门结束后必须停下，不得把后续探测合并执行。RS.3～RS.7及
M8-B仍未授权。

2026-11-24用户接受在恢复M8-B真实Worker镜像阶段前增加`M8-EMB`横切阶段。该阶段建立在唯一
`worker run`上，不重开M8-A，不恢复`--managed-runtime`或其他历史模式参数，也不改变七项全局
readiness。M8-EMB按以下门禁顺序推进：

1. **M8-EMB.0契约冻结**：固定文本embedding范围、Model category、OpenAI请求/响应fixture、
   Worker代理边界、CLI语法和排除项。只修改治理与CLI目标设计文档，不改产品代码或外部状态。
2. **M8-EMB.1 Model与部署契约**：为Rust client的Model public/create类型增加默认空数组且保留
   未知值的`categories`；`model deploy --category embedding`生成`["embedding"]`，未指定时保持
   当前LLM兼容语义。不得重新引入模型根目录或任意Worker直连部署路径。
3. **M8-EMB.2 workload pooling参数**：部署CLI增加独立`--runner auto|pooling`，默认`auto`且不
   下发runner参数；显式`pooling`用D320的安全`extra_argv`层保序传递`--runner=pooling`，验证其
   进入WorkloadSpec、spec hash、manifest和最终vLLM命令。category不能隐式决定runner。补充专用
   正反回归；除非固定Runner的真实证据证明必要，不新增重复结构化字段或embedding专用runtime。
4. **M8-EMB.3 Worker接口**：在生产`inference_routes`中注册`POST /v1/embeddings`，复用现有
   Worker认证、实例header解析、健康route table、请求体上限、敏感/header清理和上游错误透传。
   同源生成OpenAPI并更新静态artifact和人工指南；不增加readiness门或请求向量变换。
5. **M8-EMB.4 Server client与CLI**：增加非流式`embeddings` client方法和
   `inference embeddings --model --input [--input ...] [--encoding-format float|base64]`。JSON输出
   保留完整兼容响应，table/text只显示模型、index、维度、usage和有限预览；CLI只调用Server。
6. **M8-EMB.5离线质量门**：覆盖category兼容、部署请求、pooling argv/spec hash、认证、路由、
   float/base64响应、错误和header边界、OpenAPI漂移及chat/completion无回归；执行workspace fmt、
   locked/offline test/build、all-targets Clippy `-D warnings`和`git diff --check`。
7. **M8-EMB.6 Python Server兼容门**：另获真实运行授权后，在90冻结源码/Runner/模型身份，只用
   GPU0运行统一`worker run`，验证完整Model/Instance状态链、Worker和Server embeddings、CLI、
   重复请求及删除零残留；GPU1只观察。模型revision、大小、哈希和维度在预检时固定。
8. **M8-EMB.7 Rust Server端到端门**：在106先只读审计Rust Server是否实现与Python oracle一致的
   `/v1/embeddings`认证、Model解析、目标选择和Worker转发；缺失能力归属Rust Server修复，不能由
   Worker绕过。另获授权后重跑CLI端到端、清理和凭据退役。

首版明确排除rerank、私有pooling接口、多模态/稀疏embedding、token ID输入、跨Worker分布式、
embedding专用Lab命令、其他推理后端和自动语义质量评测。单个embedding模型是否RUNNING不决定
整个Worker readiness。M8-EMB接受后，M8-B必须从包含该能力和更新OpenAPI的新HEAD构建候选镜像。

### M8-ACC 多加速卡扩展门禁

M8-ACC是对D003、D006、D007和原R1非目标的有意修订，不回写或提升既有NVIDIA实验结论。首批
产品目标固定为NVIDIA CUDA、海光DCU/DTK和昇腾910B3/CANN；每种后端分别报告
`discoverable`、`schedulable`与`runnable`，不能把设备可见性直接称为推理支持。国产卡首期只要求
单Worker、单一后端、单设备vLLM；多卡、混合后端实例、Kubernetes、跨Worker分布式和重写Runner
镜像均不在本阶段。

1. **M8-ACC.0设计冻结**：冻结Provider/Injector/RunnerResolver边界、Server与Worker职责、
   GPUStack v2.2.3 Python Worker镜像选择oracle、三台环境、证据等级和安全门。只修改治理文档，
   不改代码、不启动容器、不使用设备计算。
2. **M8-ACC.1通用抽象与NVIDIA回归**：引入`AcceleratorProvider`、设备通用模型、Provider
   registry、容器注入计划和Runner解析接口；把NVML/NVIDIA直接依赖移到Provider内部。现有CUDA
   WorkloadSpec、所有权、恢复、CLI/API和推理测试必须无回归，不能同时实现两种国产运行时。
3. **M8-ACC.2海光与昇腾只读Provider**：分别在海光x86_64和昇腾arm64主机核对SDK、驱动、
   runtime、容器工具及空闲状态；实现设备身份、运行时、显存、利用率、健康和可选指标采集，并与
   厂商工具逐项对照。此门不创建容器、不写Server调度资源。
4. **M8-ACC.3 Server状态与调度干跑**：让Rust Server正确保存和筛选`cuda`、`dtk`、`cann`，
   国产卡不要求CUDA compute capability；验证同一实例只含单一后端，Runner候选可判定，但不启动
   Docker或模型。
5. **M8-ACC.4容器设备注入诊断**：在重新确认设备空闲并取得明确授权后，分别创建唯一、无模型的
   厂商诊断容器，证明只注入指定设备、容器内运行时可见、停止删除和零残留；不得触碰其他用户
   进程或未授权设备。
6. **M8-ACC.5首个国产后端单设备vLLM**：在只读调查后选择镜像、Docker注入和空闲设备证据最
   完整的一方，完成Managed部署、完整Worker拥有状态、推理、日志、停止和清理。
7. **M8-ACC.6第二个国产后端单设备vLLM**：使用独立授权和证据对另一后端执行相同门禁，不复用
   前一厂商的运行时假设。
8. **M8-ACC.7三后端恢复与回归**：验证CUDA、DTK、CANN的选择、所有权、恢复、故障和清理互不
   回归；任何后端缺少证据时只降低该后端能力等级。
9. **M8-ACC.8厂商与多架构Worker容器化**：在宿主机进程路径通过后，再冻结`linux/amd64`与
   `linux/arm64`构建、厂商SDK挂载和运行身份；原M8-A.6 NVIDIA镜像不能直接提升为国产卡证据。

Runner行为以固定v2.2.3和`gpustack-runner==0.1.27.post4`为oracle。优先级为显式Model镜像、
推理后端版本镜像、Worker按设备后端/变体/运行时/服务版本/平台查询版本化catalog、无候选硬失败。
Rust使用原生catalog数据和算法，不执行Python；Worker负责最终选择、`if-missing`拉取、inspect及
digest固定，Server负责模型规格、显式覆盖和调度约束。`model deploy --image`改为可选；Lab在
Managed路径通过前仍要求显式镜像。

M8-ACC.0现为`accepted`。M8-ACC.1按D347拆分：1A已在提交`8655c45b`和lint修复`86b942e6`
实现统一Provider/Registry、NVIDIA回归和占用失败关闭语义。1B已在提交`70bc0a2f`及编译修复
`2f6a2def`实现白名单`ContainerInjector`、NVIDIA注入器、通用Docker device/runtime字段、
`RunnerResolver`及显式digest候选，并让Managed与Lab共用这些边界。`WorkloadSpecV2`仍是CUDA
兼容格式，序列化、spec hash、ownership和NVIDIA DeviceRequest保持不变。90服务器使用Rust
1.99.1完成格式、工作区编译、271项测试及全target Clippy验证；M8-ACC.1现为
`implemented_and_verified`。

M8-ACC.2按D349拆分厂商子门。海光子门已在提交`607e3e3e`、格式提交`7b522168`和进程快照修复
`b5a8496a`实现并验证：新增隔离的最小ROCm SMI动态FFI、`HygonProvider`与系统registry自动发现，
Worker资源采集、统一`worker run`和Lab共享同一Provider。90服务器使用Rust 1.99.1通过格式、
工作区编译、274项测试和全target Clippy；最终二进制在海光Z100L双卡主机与`hy-smi`逐字段对照
通过，海光能力等级为`discoverable`。昇腾子门因主机暂时不可连接保持
`waiting_for_connectivity`，所以M8-ACC.2总状态仍为`partially_implemented`。海光下一步最多进入
M8-ACC.3H Server状态与调度干跑讨论；未完成独立门和授权前不得创建容器、修改Server、占用设备
或进入推理，也不得把海光结果外推为昇腾证据。

M8-ACC.3H拆成不写Server的客户端子门与隔离真实干跑。提交`30da2e16`已完成3H-A/B：CLI先完成
部署参数校验，再解析唯一Worker并从其Server状态中的设备清单读取所选index的backend，生成
`resolved-worker-name:type:index`；缺失、重复、非法或混合backend都在Model POST前失败。CUDA
既有形状与DTK请求均有回归覆盖，90服务器使用Rust 1.99.1通过格式、工作区编译、277项测试和
全target Clippy。3H-C随后在Rust Server `3438a8e`创建并清理唯一synthetic Cluster 5/Worker 422：
Server原样保存不含compute capability的`dtk`设备，GPU设备API返回同一backend；内置vLLM catalog
为`0.8.5`列出唯一`dtk`框架，显式`worker:dtk:0`的Model evaluation返回compatible及Cluster 5
资源声明。没有创建Model/Instance、Worker进程或容器，删除和独立post-audit恢复3个Cluster、4个
Worker基线。M8-ACC.3H现为`implemented_and_verified`，海光提升为`schedulable`但仍非`runnable`；
昇腾子门仍等待真实Provider验证，所以M8-ACC.3总状态保持`partially_implemented`。

M8-ACC.4H先完成不接触真实设备的代码子门。提交`f3355749`增加海光容器注入器：Provider记录每张
DCU对应的card/render节点，注入器用实时inventory对唯一DTK选择进行backend、index和稳定ID三重
解析，只生成公共KFD/MKFD、所选card/render的直接设备映射以及厂商所需环境和安全选项；多卡、
陈旧身份、不完整或无效节点均失败关闭。生产Worker与Lab共用系统injector registry，NVIDIA注入
保持原DeviceRequest，`WorkloadSpecV2`的CUDA序列化、spec hash和ownership不变。90服务器使用
Rust 1.99.1通过格式检查、离线workspace build、全工作区284项测试及全target严格Clippy。
本子门未在海光主机创建容器或访问DCU，因此状态为`code_verified / real_diagnostic_pending`；海光
能力仍为`schedulable`而非`runnable`。下一步只有在重新确认设备空闲并取得独立明确授权后，才可
执行唯一无模型诊断容器的注入、可见性和零残留门。

用户随后授权真实诊断，提交`0eb1759a`增加默认拒绝执行的`m8acc4h_hygon_probe` example，使正式门
直接经过`HygonProvider -> HygonContainerInjector -> DockerRuntime`，并以完整所有权标签保护失败
清理。attempt 1在容器创建前因Tailscale DERP中断，网络恢复后安全续传；attempt 2证明四个设备
节点隔离正确，但镜像因缺少`librocm_smi64.so.2`退出。Python CDI源码只负责设备节点，而历史工作
容器还具有`/usr/local/hyhal:/opt/hyhal:ro`，因此D354以最小只读驱动包挂载修订D352。提交
`ccf45be9`实现宿主目录失败关闭、只读注入和spec身份覆盖；提交`c634f186`把诊断readiness限制为
HIP加载与单设备枚举，并用60秒有界等待消除10秒冷启动假失败。90服务器最终HEAD通过格式、全工作区
287项测试和全target严格Clippy。

正式attempt 6在海光DCU0通过：独立Docker inspect只包含`/dev/kfd`、`/dev/mkfd`、
`card1/renderD128`和只读HYHAL挂载，不包含DCU1的`card2/renderD129`；容器使用默认`runc`、
network none、非privileged，输出HIP `6.3.26113`、`torch_device_count=1`及readiness。Rust探针
完成创建、启动、30秒观察、停止、删除，post-audit确认目标/ownership容器、探针/watchdog和KFD进程
均为0，两张DCU仍为0%利用率。M8-ACC.4H更新为`implemented_and_verified`，但海光正式能力仍只到
`schedulable + container injection verified`，必须通过M8-ACC.5单设备vLLM后才能标记`runnable`。
昇腾M8-ACC.4A仍未实施，所以M8-ACC.4总状态保持`partially_implemented`。

M8-ACC.5H先完成不接触真实容器和DCU的代码及兼容性子门。提交`a9fb1dd6`让Workload、Managed和
Lab贯通统一accelerator backend：CUDA继续使用schema v2且不改变序列化或spec hash，DTK/CANN等
非CUDA使用显式backend的schema v3；首期非CUDA仍限制单设备和TP=1。后续提交`fbd21b8e`、
`cd131594`和`0d31fdc8`完成格式、客户端字段兼容及backend规范化失败关闭。90服务器在最终HEAD
`0d31fdc833c3caad0a0806f1ade8cd2642a5aada`使用Rust 1.99.1通过格式、locked/offline workspace
check/build、全工作区296项all-targets测试和严格Clippy；原CUDA单/双卡characterization hash保持
不变。海光只读盘点固定DTK 26.04、官方vLLM 0.18.1 Runner manifest和已有约0.93 GiB Qwen2.5
0.5B模型。该子门状态为`code_verified / formal_runtime_pending`，没有拉取镜像、启动Docker或占用
DCU；真实运行前仍须冻结隔离Docker data-root、精确资源身份、watchdog、cleanup与post-audit并
取得独立明确授权。D345的Runner catalog自动选择尚未实现，正式门暂用显式不可变digest，不能据此
宣称自动镜像选择已经完成。

每个真实阶段都使用独立 preflight、窗口外 watchdog、正常 cleanup 和独立 post-audit。M8-C～F
分别需要精确授权；前一阶段通过不能自动授权下一阶段。非特权 NVML 失败时必须停在诊断边界，
不得静默加入 `--privileged`。Docker socket 能力按宿主机高权限边界审计，Worker 容器不得带有
Managed Runner ownership label，也不得清理未知、Python、Lab 或不同 scope 的容器。

M8-G 只有在容器化单/双 GPU、三类恢复、镜像身份、性能描述、Python Worker 回滚、凭据退役和
用户审阅全部通过后才能标记 `accepted` 并形成 R1 candidate。M7 的宿主机证据只作为对照，
不能替代上述容器化证据。

## 验证策略

### 本地自动化检查

仓库内测试使用 mock 与 fixture，不访问真实网络、Docker、数据库或 GPU。测试覆盖配置优先级、脱敏、CLI 输出与退出码、Server 协议序列化、Model/ModelInstance/ModelFile watch 重连与 full sync、状态所有权、镜像解析、GPU 映射、端口分配、WorkloadSpec 生成、所有权检查、幂等协调和故障策略。

Rust 代码只在对维护者有实际价值的位置添加英文注释。状态机、安全与所有权检查、协议兼容偏差、错误恢复、关键数据流和非直观实现必须解释目的和原因；简单 getter、字段、枚举值、CLI 参数以及代码已能清楚表达的行为不要求注释。每次阶段门禁至少执行：

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`
- `cargo test --workspace --all-targets --locked --offline`
- `cargo build --workspace --locked --offline`

注释门禁由人工审阅负责，因为编译器无法判断某段逻辑是否关键。审阅同时拒绝两类问题：关键逻辑缺少“为什么”，以及过期、逐行复述、修改历史叙述或数量过多而遮挡代码的注释。测试通过不能覆盖注释门禁失败。保留的 Rustdoc 可按需运行 `cargo doc --workspace --no-deps --locked --offline` 验证，但不要求每个公开字段都写文档。

### 阶段实现报告与验收顺序

每个实现阶段必须按“实现与验证 → 在聊天中直接交付详细实现报告 → 用户共同审阅与验收”的顺序推进。详细报告至少包含：阶段目标与范围、逐项功能、每项功能的实现方式、关键数据流与不变量、文件/模块映射、新依赖与取舍、自动化和环境证据、明确未执行的风险操作、已知限制与未实现项、当前停止位置及下一项允许工作。

长期治理文档只需保存能够恢复工作的检查点摘要和证据 identity；不得把用户需要阅读的详细实现说明仅写入文档或用文件链接代替。未直接交付详细报告时，阶段不得请求或记录为 `accepted`。

### 契约检查

从已冻结 Python Server 捕获的 fixture 覆盖 request、response、enum、null、错误响应体、认证、分页和逐行 watch event。不编辑 generated Python client。Python Worker 与 runtime 只作为兼容性 oracle，不成为 Rust runtime 依赖。

### 90 服务器集成检查

真实 Docker、NVML、Runner、vLLM 和 GPU 测试只在获批维护窗口内于 90 服务器执行。任何 Rust Lab 或 Managed 工作负载使用 GPU 前，先 drain 并停止 Python Worker；Server 保持运行。

### 正式证据身份

每个获接受的集成结果都要记录：

- Rust 与 Server commit；
- `Cargo.lock` identity；
- Worker 与 Runner 镜像名称和 digest；
- 模型路径以及稳定模型 identity 或 hash 信息；
- OS、driver、Docker、toolkit 与相关 runtime 版本；
- 准确的命令与配置 identity；
- 开始/结束时间、结果、日志和清理验证。

Lab 证据必须标记为 diagnostic 或 smoke。只有完整 Managed 流程可以满足 Managed 验收。

## R1 验收矩阵

- CLI help、稳定 JSON 输出、脱敏、确认机制与退出码。
- 注册、认证、heartbeat、状态上报与版本兼容性。
- 准确的双 A100 资源盘点和稳定 UUID/index 映射。
- Worker probe、文件系统、日志、配置、metrics 与认证 API。
- 在一张 GPU 上完成 Lab deploy、status、logs、inference、stop 与 remove。
- 在一张 GPU 上完成 Managed deploy、status、logs、inference 与 delete。
- Managed 流程完整经过 `SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING -> RUNNING`，且每次推进由约定责任方完成。
- `local_path` 通过 ModelFile ready/error 控制链完成解析，`STARTING` 前无 vLLM 容器，健康探针成功前不报告 `RUNNING`。
- Managed 双 GPU tensor parallel inference。
- Worker 进程和 Worker 容器重启后接管已有工作负载。
- Server 与 watch stream 重连后通过权威状态收敛。
- vLLM 异常退出时记录重启和 backoff 行为。
- Docker daemon 短暂故障时行为正确。
- 处理端口冲突、无效模型路径、不兼容镜像与健康检查超时。
- 删除后不遗留归属本 Worker 的孤儿工作负载。
- 不修改未知、Python 所有或不同 scope 的容器。
- Git、日志、CLI 输出与证据中不出现凭据。
- 成功回滚到保留的 Python Worker。

性能测量包括 idle memory、startup time、reconciliation latency 和 control-plane overhead。这些数据是特征描述证据，而不是 R1 中宣称性能优于 Python 的通过/失败标准。

## 风险控制

- GPU 重复计算：绝不让 Python 与 Rust Worker 同时成为相同 GPU 的可调度 owner；使用维护窗口并显式指定目标 Worker。
- 破坏现有部署：使用独立 identity、目录、端口、Compose project 与 label；保留 Python 配置和数据。
- 错误清理：要求完整所有权 label tuple 和权威期望状态；Lab cleanup 默认 dry-run。
- 协议漂移：固定已部署 Server，并基于它构建 fixture。
- 状态所有权漂移：以固定 v2.2.3 的 ModelInstance Controller、ModelFile Controller 和 Python Worker 行为为兼容 oracle；Lab 本地状态不得冒充 Managed 状态证据。
- 路径 namespace 不匹配：宿主机、Worker 与 vLLM 使用相同模型根目录，模型启动前验证 canonical mapping。
- 敏感信息泄露：使用 token file、脱敏测试、精确路径 Git staging，以及日志/证据复查。
- Git 数据丢失：把关键检查点推送至可写 fork；90 工作树不是唯一副本。
- 网络或 GitHub 故障：在实现前停止，先建立安全、可审计的同步路径，避免远程工作没有可推送副本。

## 回滚与切换

R1 全程保留 Python Worker。测试使用全新的 Rust Worker name、UUID、token、目录、端口、label 与部署定义。GPU 测试时先 drain 并停止 Python Worker，验证 GPU 与工作负载状态，运行 Rust 测试，只删除 Rust 所有的测试工作负载；若门禁失败则恢复 Python Worker。

在容器化 candidate、恢复套件与回滚通过验收前，不进行永久身份迁移；该迁移不属于 R1。

## 当前停止位置

2026-12-22 更新：本轮进入 [M8-DL](#m8-dl)。下文按时间保留各阶段的历史停止点。
当前进度、提交和下一步以 [执行记录末尾](execution-log.md) 为准。

M1 环境基线、M2 Rust workspace/CLI 骨架、M3-B client、M3-C 控制循环和 M3-C.1 Server 权威身份修正均已接受。固定 v2.2.3 源码复核发现的 M3-A 注册 fixture UUID 等值语义与 M3-C 对应身份断言保持 `invalidated`，不得重新作为兼容性证据。

2026-10-20 的状态机复核确认原设计错误地让本地模型跳过 `DOWNLOADING`，并遗漏 ModelFile 控制资源。该设计偏差尚未进入 Docker/runtime 实现；已接受修订要求 Managed 完整遵循 ModelInstance/ModelFile 状态所有权，同时保留 Lab 独立本地状态。

M3-D.1 与 D047–D048 的 M3-D.1.1 离线实现均已接受，M3-D.1.1 代码检查点为 `99e9fdb9`。M3-D.2 已使用来自干净 `e30e7bd4` 的固定二进制在真实 v2.2.3 Server 上接受：370 秒首次注册和 130 秒无 Cluster token 恢复均保持 maintenance、空 GPU、持续 heartbeat/status/full-sync/watch，并复用同一 Worker ID/UUID。正式证据位于 Git 外 `m3d2-formal/`，其中参数层级错误且未触发网络写入的首次 CLI 调用保留为 `invalidated`。

M4 设计和 M4-A～M4-D 门禁已经冻结。M4-A 契约/fixture/依赖审计与 M4-B resource-api-only 离线实现均已在详细报告后获用户接受；M4-B 代码检查点为 `994b820cba795b0bbfa25d23a8d55e2e2f470915`，workspace `Cargo.lock` SHA-256 为 `ad5fabd70e55fcbee197c3a644b8acf530ba943ca385c9344e7e6cfb06cb19c3`。

M4-C 已使用来自干净 `c76fa3903b3b` 的 CLI 真实读取 NVML，并与 `nvidia-smi` 对两张 A100 的 index、UUID、名称、显存和驱动逐项一致，经用户审阅后标记为 `accepted`。该 smoke 没有启动 Worker、连接 Server 或绑定端口，不能替代 M4-D。

M4-D.0 只读预检已在 `fb6412611c5e` 上通过：Server 与 Python Worker 健康，保留的 Worker ID 2 唯一且处于 maintenance，目标 Worker 没有 ModelInstance 或 ModelFile，两张 A100 空闲，Rust 进程和 `20150/20151` 监听均不存在，模型根目录与网络身份符合冻结配置。预检只使用 per-Worker token 发起认证 GET，未输出 token、写入 Server 或改变服务。

M4-D 尝试 1 在 `a80922abd0ed` 上真实发现 Worker HTTP `/version` 未获得 build identity，状态保持 `failed`；退出 trap 已恢复 Python Worker。修复 commit `a3283b665a63` 为 Worker crate 增加独立 build script 和回归测试。尝试 2 使用来自该干净 commit 的二进制完成 231 秒正式运行：Server 持续看到同一 maintenance Worker ID 2、两张 A100 和 `metrics_port=20151`，完整 Worker API/认证/文件/日志/配置/metrics 门禁通过，三次 heartbeat 前进，ModelInstance 与 ModelFile 保持为 0，容器身份无变化，GPU 无计算负载；Rust 优雅停止后 Python Worker 恢复并通过独立复核。

M4-D 审阅中发现的根文件系统字段语义已在 commit `ad4ebfa39234de22690f8a28ee79b273eb3acc7d` 修正：Unix 使用 `statvfs` 区分 `free` 与 `available`，并按 `used = total - free` 上报。M4-D.2 从干净 `f6faa63e9c03` 构建并在线复核，Server、Rust metrics 与宿主机同点采样一致；Python Worker 全程运行，测试后无 Rust 进程、端口、容器或 GPU 负载残留。用户已审阅详细报告并接受 M4-D.1、M4-D.2、M4-D 和整个 M4。

当前停止位置为 M5-C `accepted`：M4、M5-A 与 M5-B 结论保持有效，Python
Server/Worker 正常运行，Rust Worker 停止。代码检查点
`4cfd7d86af0eff7b36ac615266a7d3a7c98ac7f6` 的 Lab 本地原子状态、排他锁、
可注入协调服务、完整 CLI、状态机、幂等恢复、loopback 健康/推理、日志和所有权失败
关闭已经完成离线验证、详细报告与用户验收。

当前 M5-D 设计和 D073–D075 已获用户接受。M5-D.0 已在代码检查点
`0fbc8d14b1792210e52aab782f92b15bc1fd9a32` 完成 `worker runtime info`、共享完整
label 校验和受显式执行门禁保护的 Rust example probe，经详细报告和用户审阅后状态为
`accepted`。该阶段仅完成离线构建、测试和静态执行门禁验证，没有连接真实 Docker
socket、读取 daemon/image、创建或删除 container。M5-D.1 只读预检方案已经冻结并获
明确执行授权：保持 Python Worker 运行，使用现有 CLI 和受限格式查询读取 daemon、
固定 Runner、受保护容器、历史残留、GPU、进程和端口，前后基线必须一致。M5-D.1
禁止 probe、pull、exec、日志、完整 inspect 和任何容器变更；结果在详细报告和用户验收
前只能是 `ready_for_review`。首次预检在外部用户的 GPU 1 `VLLM::EngineCore` 计算进程
门禁处以 `stopped_precondition` 停止，尚未运行 `worker runtime info` 或 inspect Runner。
随后用户接受共享主机隔离修订：M5-D.1/D.2 不申请任何 GPU，只要求未来目标 GPU0 按
稳定 UUID 保持空闲；允许已识别的 GPU1 外部任务运行，但其前后 identity 和资源快照
必须可归因且本项目不得修改。修订后的 M5-D.1 已从干净源码
`34ac580699013d0cd06719cff21296e2969c96d3` 完成：Rust CLI daemon 查询、固定 Runner
identity、受保护容器和服务不变、GPU0 空闲、GPU1 外部 principal 可归因以及最终零残留
门禁均通过；用户审阅详细报告后已接受 M5-D.1。随后用户明确授权 M5-D.2，只允许创建、
启动、停止并删除一个无 GPU 诊断容器，且不得停止 Python Worker。M5-D.2 已从干净源码
`25df8bbbd2a95ba7b1b9144ced30ebe24167104d` 完成：固定 Runner 的 Rust runtime
create/inspect/start/log/stop/remove、完整 ownership tuple、错误 owner 和受保护容器拒绝、
真实安全字段、服务前中后不变以及最终零残留门禁均通过。用户审阅详细报告后已接受
M5-D.2 和整个 M5-D；接受记录检查点为
`f4d2c6b488e9fddfab75838395a411f17be9b919`。该结果没有 pull、mount、网络、端口或 GPU
request，也不证明 vLLM、模型、GPU 推理或 Managed 兼容。下一步只允许讨论并冻结
M5-E；实际 smoke 仍须另获维护窗口授权，只允许精确分配 GPU0，且仍须停止 Python
Worker。

M5-E 的 D078–D081 已获用户接受。M5-E.0 的只读 Server/Docker/NVML/文件/端口检查与
Git 外证据准备已完成；用户在审阅 M5-E.0.1 后另行明确授权了 M5-E.1 首次维护窗口，
授权范围只包括停止和恢复 `gpustack-worker`，以及在 GPU0 上创建、启动、停止并删除唯一
固定 Qwen-7B Lab 容器。

M5-E.0 已执行：基础设施、模型文件 identity、Runner、Server 资源、服务、GPU0、端口、
零残留与回滚材料门禁均通过；唯一阻断项是固定 Qwen-7B 没有 `chat_template`。用户随后
接受 D082 修订方向，仓库已冻结模型原生 ChatML 语义的单行 fixture，并新增 CLI 解析和
workload argv 逐字传递回归测试。固定 Rust 1.99.1 下 106 项测试、fmt、locked/offline
check、Clippy、release build 和 Rustdoc 均通过，现有服务与 GPU 保持不变。M5-E.0.1
状态为 `accepted`。

M5-E.1 尝试 1 从干净 `1602f3e38b41` 完成最终预检、独立 watchdog 和 Python Worker
drain，但固定 deploy 在任何 deployment/container/cache/GPU request 创建前因
`127.0.0.1:42000` 瞬时 bind 冲突停止。事后直接 bind 可用，根因不能归于仍可观察的
ESTABLISHED 连接，因此该尝试分类为 `invalidated_non_scoring`，不改变 D079 固定端口，
也不产生模型加载或推理结论。rollback 已恢复同一 Python Worker；服务、Server 资源、
GPU0 和 Rust 残留门禁通过。下一步只允许讨论并冻结真实 bind 前置门禁；同 spec 重试仍
需新的明确维护窗口授权。

用户已接受 D083 并明确授权同 spec 重试。重试保持 D079–D082 全部输入和验收规则不变；
在停止 Python Worker 前执行真实短生命周期 bind，drain 后完成服务/GPU 检查并再次真实
bind，第二次成功后不插入其他网络命令而立即 deploy。任一 bind 失败均不得继续；drain
后的失败直接运行已验证 rollback。尝试 1 继续保留为 `invalidated_non_scoring`，不得因
重试结果覆盖或升级。

同 spec 正式重试已执行。D083 两次真实 bind、容器创建和 GPU0 精确 DeviceRequest 均
通过，但固定 Runner 内 vLLM 0.25.1 在启动阶段明确拒绝固定 Qwen-7B 的
`QWenLMHeadModel`，因此本次分类为 `formal_failure`，没有进入 readiness 或推理验收。
回滚同时暴露两个必须先修复的问题：root 容器写入的 Lab cache 不能由宿主机非 root CLI
删除，以及回滚脚本不能在容器已删而 deployment 尚存时幂等重入。受控恢复后 Python
Worker、Server 资源、GPU0、端口和全部 Lab 残留门禁均通过。

M5-E 下一步拆为两个前置工作：先在无 GPU 条件下修复 cache ownership/清理和回滚重入，
完成离线与无 GPU Docker 回归；再共同冻结 D079 的兼容性修订，可选方向为保留 Qwen-7B
并选用兼容 Runner，或保留当前 Runner 并选择受支持模型。未完成这两项并重新获得维护
授权前，不得自动发起第三次 GPU smoke。

用户已通过 D084 选择保留当前 Runner，并把新 smoke 模型固定为
`Qwen/Qwen2.5-0.5B-Instruct` revision
`7ae557604adf67be50417f59c2c2f167def9a775`。新 spec 不再传旧 Qwen-7B ChatML 或
`--trust-remote-code`，其余 GPU、端口和资源边界保持不变。实现顺序固定为：先修复 cache
ownership 与回滚重入并完成无 GPU 回归，再经本机 VPN 下载约 1 GB 的精确 revision、通过
局域网 SSH 传到 90、核对全文件 manifest，最后才讨论新的 GPU0 维护授权。

Qwen2.5 M5-E.1 正式 smoke 已完成全部冻结门禁。有效运行
证明固定模型/Runner 在 GPU0 上达到 readiness，Lab CLI 的 list/status/logs、同 spec
幂等、异 spec 冲突、completion/chat、stop/remove/cleanup 全部通过；原 Python Worker
已恢复，Server 资源 ID 集保持不变，最终容器、端口、cache、watchdog 和 GPU0 均无残留。
用户审阅详细报告后已接受 M5-E.1、M5-E 和整个 M5。接受范围是宿主机进程形态的单 GPU
Lab 与固定 Runner/Qwen2.5 路径，不扩展到 Managed、跨 Worker/双 GPU、Rust Worker
容器化或生产发布门禁。M6-A 的状态边界、Worker 端口责任、本地 ModelFile resolver、
写前刷新和 CLI 前移已经共同冻结。M6-A.1 离线 Worker 代码、fake/mock
测试和详细实现报告已经用户接受。M6-A.2 离线 Context、最小 Model CRUD/status 和
Worker maintenance CLI 已完成实现、mock 测试和 Git 推送。用户审阅 D033 详细实现报告
后已接受 M6-A.2；接受范围仍仅是离线 CLI、mock 契约和构建门禁。源码复核发现文档中的
`--managed-file-only` 尚未接到 M6-A.1 协调器，因此增设并已授权 M6-A.2.1 离线生产入口
接线门禁。该门禁的源码、fake/mock 测试、离线质量门禁和 Git 推送已经完成，目前为
`accepted`。讨论 M6-A.3 回滚时确认 Server 删除 Model 不会自动删除独立 ModelFile，用户
因此接受 D095–D097，并在真实 smoke 前增设 M6-A.2.2。该门禁只实现
`model file get/delete` 的类型化运维 CLI、安全删除语义和离线测试；完成详细报告并获接受
后，才能进入 M6-A.3 的独立只读预检。真实 Server 写入、maintenance 变化、停止 Python
Worker、Docker 或 GPU 操作仍须另行明确授权。

M6-A.2.2 的源码、mock 契约、完整 Rust workspace 质量门禁、干净构建、Git 提交和推送
已经完成。用户审阅详细实现报告后已接受该门禁，目前为 `accepted`。D098–D102 和
`m6a3-managed-file-runbook.md` 已冻结 M6-A.3.0 只读预检以及 M6-A.3.1 真实 smoke 的
输入、检查项、停止条件、证据和回滚。M6-A.2.3 的只读 Worker/ModelFile CLI 已完成
离线实现、质量门禁、D033 详细报告和用户验收，目前为 `accepted`。第一次 M6-A.3.0 因
operator Context 缺失停止，第二次在固定 `m3d` identity ID 2 与 Server ID 5 不一致时停止；
两次证据均已封存。D107–D116 已完成 Context 准备、当前 ID 5 token 只读验证、`/1` 数据
目录选择和权限收紧，并把第三次证据滚动到尚未创建的 `m6a3-formal-attempt-3`。
第三次执行的冻结构建通过，但 `context list` 因错误携带全局 `--context` 在 CLI 参数检查
阶段失败，未读取 token 或发送该 CLI 请求；attempt 3 已按非评分 `INVALIDATED` 封存。
M6-A.3.0 因此一度为 `waiting_for_retry_amendment`，当时新的证据路径和执行授权尚未冻结。
后续真实 Server 写入、maintenance 切换和 Python Worker 维护窗口仍须 M6-A.3.1 的独立
明确授权。

D117–D119 已把第四次只读预检证据冻结为尚未创建的 `m6a3-formal-attempt-4`，并把 Context
枚举修正为不带 `--context` 的本地命令；真实 Worker/Model/ModelFile 查询仍使用
`--context lab90`。用户已授权执行第四次 M6-A.3.0，当前为
`authorized_pending_execution`。该授权仍不包含 M6-A.3.1 或任何 Server/Docker/GPU 写操作。

第四次预检已执行并在 GPU0 空闲硬门禁停止。此前源码/构建、Context、当前 ID 5 identity、
目标 Model/ModelInstance/ModelFile 零冲突及固定 Qwen2.5 manifest 均通过；GPU0 的唯一
compute process 属于既有 Rust Lab `qwen2.5-0.5b-m5e`，不是本次尝试创建的资源。
M6-A.3.0 attempt 4 保持 `stopped_preflight`。用户随后自行停止并删除该测试 Lab；只读
复核确认精确容器和部署状态文件消失、GPU0 空闲、固定模型文件保留且现有服务健康。
当前状态为 `ready_for_retry_amendment`：下一步只能讨论并冻结第五次独立证据路径和新的
M6-A.3.0 只读执行授权。M6-A.3.1 仍未授权。

D120–D122 随后把第五次证据固定为尚未创建的 `m6a3-formal-attempt-5`，要求从头执行所有
预检门禁，并获得冻结构建、真实只读查询和 Git 外证据写入授权。M6-A.3.0 当前为
`authorized_pending_execution`；M6-A.3.1 和全部写路径仍未授权。

attempt 5 在源码 identity 门禁后因脚本从仓库根目录而非 `rust/` workspace 执行 Cargo
命令，以退出码 101 停止；未进入构建或真实查询。该尝试按非评分
`INVALIDATED/invalid_cargo_working_directory` 封存，M6-A.3.0 回到
`waiting_for_retry_amendment`。新的证据路径、修正脚本和执行授权尚未冻结；M6-A.3.1 仍
未授权。

D123–D125 随后把第六次证据固定为尚未创建的 `m6a3-formal-attempt-6`，要求 Cargo 显式
使用 `rust/Cargo.toml`，并在正式目录创建前通过脚本语法、workspace metadata 和窄范围
差异审计。用户已授权审计、冻结构建、真实只读查询和 Git 外证据写入，M6-A.3.0 当前为
`authorized_pending_execution`；M6-A.3.1 与全部写路径仍未授权。

第六次静态审计和完整预检随后全部通过。冻结源码、二进制、Server、Context、Worker ID 5、
目标资源零冲突、固定 Qwen2.5 manifest、GPU0 空闲、受管端口、Python Worker 精确恢复材料、
回滚 CLI 和全局资源 ID 基线均形成完整证据，且没有产生运行状态副作用。M6-A.3.0 当前为
`passed_preflight`，M6-A.3.1 为 `ready_for_authorization`；下一步只能共同审阅并取得独立
维护窗口授权，不能把只读预检通过解释为 Managed 状态链已经验收。

用户随后接受 D126–D128，授权 M6-A.3.1 attempt 1，并把唯一证据路径固定为
`m6a3-managed-file-smoke-attempt-1`。当前状态为 `authorized_pending_execution`。正式执行
仍须先通过外部漂移门禁；授权只覆盖无 Docker 文件准备状态链和完整回滚，不覆盖 M6-B
runtime、GPU workload 或推理。

attempt 1 的静态审计和外部漂移门禁通过，但正式执行在维护窗口前停止。执行器对持久
identity 使用 `.id`，而冻结文件契约字段为 `worker_id`，因此得到
`STOP/persisted_worker_id_mismatch`；源码构建已完成，后续资源基线尚未开始。Python Worker
未停止、Worker ID 5 maintenance 未改变、没有创建 Model/ModelInstance/ModelFile、没有
启动 Rust Worker，也没有 Docker、GPU 或推理副作用。证据以 0700/0600 权限封存，秘密
扫描为 0，独立恢复审计通过。M6-A.3.1 当前为 `stopped_before_window`，不能把 attempt 1
修正为通过或在原目录续跑。下一步只允许修订 pre-window identity/cleanup 门禁、冻结新的
attempt 2 证据路径并重新取得维护窗口授权；M6-B 仍未开始。

用户随后接受 D129–D131：attempt 2 的唯一正式路径固定为
`m6a3-managed-file-smoke-attempt-2`；持久 identity 改用权威 `worker_id` 字段；执行器引入
`baseline_ready`，在基线完成前的 STOP 只做无写安全复核，不再调用依赖缺失 baseline 的
资源 cleanup 或集合比较，基线完成后仍执行原完整回滚。当前阶段只授权执行器准备、静态
审计和只读漂移检查，不授权停止 Python Worker、切换 maintenance、创建测试资源或启动
Rust Worker。静态门禁通过后状态才能成为 `ready_for_authorization`，随后仍需单独维护窗口
授权；固定输入、状态链和 M6-B 边界不变。

attempt 2 的执行器、pre-window failure injection 和只读漂移门禁随后通过，用户再按 D132
明确授权一次真实维护窗口。正式执行完成冻结构建后，在 identity 门禁把权威
`worker_name` 错读为 `.name`，因此以 `STOP/persisted_worker_name_mismatch` 在运行基线和
维护窗口之前停止。`baseline_ready=0`、`window_entered=0`、`cleanup_ok=1`；Python Worker
未停止，maintenance 未改变，没有创建测试资源、Rust Worker、Docker/GPU workload 或推理。
正式与 watchdog 证据清单均校验通过，事后零残留和服务恢复审计通过。M6-A.3.1 当前仍为
`stopped_before_window`；下一步只能共同审阅并冻结 attempt 3 的新路径和 `.worker_name`
窄修正，再完成静态/只读门禁并重新取得维护窗口授权。不得自动重试或进入 M6-B。

用户随后接受 D133–D135，将 attempt 3 正式目录固定为
`m6a3-managed-file-smoke-attempt-3`，仅允许把持久名称读取修正为 `.worker_name`，并授权在
静态、pre-window failure injection 和完整只读漂移门禁全部通过后执行一次真实维护窗口。
当前状态为 `authorized_pending_execution`；任何准备门禁失败都不得创建正式证据目录，正式
运行失败则必须恢复并封存，且不能自动进入后续 attempt 或 M6-B。

attempt 3 随后进入真实维护窗口并通过 Python Worker stop 门禁，但 readiness 循环中的两个
`curl` 命令替换在首次连接拒绝时以退出码 7 触发顶层 `set -e`，没有执行原定的 120 次重试。
Rust Worker 实际稍后完成 ID 5 持久身份、双 GPU 和 maintenance-required 启动，但 cleanup
已经开始；执行器按精确 PID 停止 Rust Worker、恢复原 Python Worker并通过全部前后基线与
零残留检查。没有 maintenance disable、模型资源、Docker/GPU workload 或推理。M6-A.3.1
当前为 `failed_during_window`；下一步只能讨论并冻结 attempt 4 的新路径及两个 readiness
probe 的 `errexit` 窄修正，再重新完成准备门禁和维护窗口授权，不得自动重试或进入 M6-B。

用户随后接受 D136–D138：attempt 4 固定使用 `m6a3-managed-file-smoke-attempt-4`，只把两个
readiness curl 改为不触发 `errexit` 的可重试采样，并授权在增强静态、三步 synthetic
readiness fixture、pre-window failure injection 和完整只读漂移门禁通过后执行一次真实
维护窗口。对不改变产品代码、固定输入、资源范围、超时、成功标准或回滚协议的后续同类
执行器缺陷，可在封存和恢复审计通过后按新目录/最小差异/全门禁自主处理；超出该边界仍须
询问。当前 attempt 4 为 `authorized_pending_execution`。

attempt 4 随后通过全部准备门和 Python Worker stop 门，Rust Worker 也在冻结 Worker IP
`10.213.80.90:20150/20151` 正常启动；但执行器的两个 readiness probe 仍访问 loopback，
该地址返回 000，最终触发 `rust_worker_startup_gate_timeout`。统一 cleanup 已停止 Rust Worker、
恢复 Python Worker并通过全部零残留检查，且没有模型资源、Docker/GPU workload 或推理。
按 D138–D139，attempt 5 只把这两个 probe 改为 Worker IP，使用新证据目录并重新完成全部
准备门；当前状态为 `authorized_pending_execution`，M6-B 仍未开始。

attempt 5 证明 Worker IP 探针正常，但 readiness 错把 maintenance 开启时的 Server 状态断言为
`ready`；权威响应和既有协议均要求 `maintenance`。cleanup 再次完整恢复且没有创建模型资源。
D140 将 attempt 6 的唯一行为变化限定为断言 `state=maintenance`，并同时检查
`maintenance.enabled=true`、`unreachable=false` 和双 GPU。为避免再次逐点暴露执行器假设，
后续 CLI、协调器、事件与正式 jq/cleanup 表达式已整体排练通过；attempt 6 仍须重跑全部
准备门，当前状态为 `authorized_pending_execution`。

attempt 6 首次通过启动门并解除 maintenance，但 `model deploy` 被真实 Server 以 HTTP 400
拒绝：手工 GPU 选择没有 cluster context。目标 Worker 的真实 `cluster_id=1`，而 Rust
`ModelCreate` 和 deploy 请求尚未携带该字段。这属于产品代码与固定 v2.2.3 Server 的契约缺口，
不在 D138 的自主执行器修正范围内；cleanup 已完整恢复且 Model 未创建。当前状态为
`product_fix_decision_pending`：需共同决定是否让 CLI 唯一解析目标 Worker、要求其 cluster ID
非空并写入 ModelCreate，同时增加回归测试；接受前不得开始 attempt 7。

D141 已按上述方案完成并在代码检查点
`208ac76dfd78beca4c697afd05235e0c974bdd8d` 通过整个 Rust workspace 150 个离线测试及相关
Clippy 门禁。当前状态更新为 `attempt_7_preparation_ready`：可建立新的不可复用证据目录并完成
静态、failure-injection 和只读漂移门禁；真实维护窗口仍需单独授权，且本阶段仍只验证
Managed ModelFile 准备链，不进入 M6-B Docker/vLLM runtime。

D142 已冻结 attempt 7 路径和相对 attempt 6 的最小差异；只读预检、预窗口故障注入和完整
外部漂移门均通过，正式目录保持不存在。绑定最终治理 HEAD并复跑外部门后，状态转为
`ready_for_maintenance_authorization`；维护窗口不因准备门通过而自动获准。

attempt 7 在授权后成功验证 D141：Server 接受 `cluster_id=1` 的 Model 10 并创建 Instance 25。
但实例在 300 秒内保持 `pending`，调度器明确只在 READY 门排除了目标 Worker。maintenance
解除后 Rust Worker仍为 `not_ready`，因为 `managed-file-only` 的健康状态报告持续发送非空
受限模式 `state_message`，触发固定 Server 的显式 NOT_READY 保留规则。cleanup 已删除测试
资源、恢复 maintenance/Python Worker并通过全部零残留比较；没有 ModelFile、端口、Docker、
GPU compute、推理或 `RUNNING`。M6-A.3.1 仍未通过。

D143 将下一实现范围冻结为：仅在 `managed-file-only` 健康状态报告中发送空
`state_message`，保留启动 maintenance 门和 operator 显式切换；`resource-api-only` 继续保持
不可调度。完成两种模式回归、workspace 测试、格式和 Clippy 后，才能讨论 attempt 8 的新
证据路径和维护窗口；不得直接复用 attempt 7 或进入 M6-B。

D143 已在 `85d6b8f478de2b096e35d0c22ddaa8ab1768fa39` 完成并通过 150 个 workspace
测试、全 workspace/all-targets Clippy 和格式门。D144 已把 attempt 8 固定为新的预检、正式和
watchdog 路径；下一步允许执行脚本审计、冻结构建和完整只读漂移门。即使准备通过，也不得
自动进入真实维护窗口或 M6-B。

attempt 8 的只读预检和预窗口故障注入已经通过，现有服务、maintenance、资源、端口与 GPU
保持未变。提交准备检查点并把 executor 绑定到最终治理 HEAD后，只须重跑最终无写漂移门即可
进入 `ready_for_maintenance_authorization`；这仍不构成真实维护窗口授权。

attempt 8 随后在明确授权下进入维护窗口。D143 修复生效，目标 Worker 通过 READY 门；但固定
Server 在计算候选资源时因 Rust 上报 `system_reserved=null` 无法读取 `.vram`，Model 11/
Instance 26 始终停在 `pending`。正式结果为 `FAIL/state_chain_did_not_reach_starting`、
`cleanup_ok=1`：没有 ModelFile、端口、容器、GPU workload 或推理，测试资源、maintenance、
Python Worker、服务、端口、Docker、GPU、模型 manifest 和仓库状态均恢复到基线。

D145 已在 `8b06832440f222600721171f8d1ede7e9bab4004` 让注册和周期状态明确发送
`SystemReserved { ram: 0, vram: 0 }`，与 Python Worker 的未配置语义对齐。153 个
all-target 测试、all-features/all-targets Clippy、格式和 workspace build 均通过。当前停止位置
为 `attempt_9_preparation_ready`：下一步只允许冻结新证据路径、修正正式脚本使容器环境在落盘
前脱敏，并完成静态、故障注入和只读漂移门。新的真实维护窗口仍需单独明确授权，M6-B 未开始。

D146 已将 attempt 9 的预检、故障注入、正式和 watchdog 路径冻结，并规定所有容器 inspect
证据在写盘前删除 `Config.Env`。当前状态为 `attempt_9_preparation_authorized`：可执行脚本
最小差异审计、冻结构建、故障注入和完整只读漂移门；不得进入维护窗口。准备结果必须另行记录，
只有全部通过后才能请求真实 attempt 9 授权。

attempt 9 只读预检和预窗口故障注入已通过，且证明 `Config.Env` 不进入新证据。当前停止位置
为 `attempt_9_post_checkpoint_binding_pending`：提交准备记录后，只允许把最终 executor 和
supervisor 绑定到新的治理 HEAD并执行最后一次无写漂移门。门禁通过后状态才能变为
`ready_for_maintenance_authorization`；真实窗口和 M6-B 仍未授权。

attempt 9 在授权后通过 READY 和调度门：Model 12/Instance 27 被分配到 Worker ID 5，证明
D145 的资源保留字段修复有效。固定 Server 同时为单 Worker实例写入
`distributed_servers.mode=initialize_later` 和 `subordinate_workers=null`；Rust 将对象非空误判为
跨 Worker范围并 no-op，实例停在 `scheduled`。正式结果为
`FAIL/state_chain_did_not_reach_starting`、`cleanup_ok=1`，没有 ModelFile、端口、容器、GPU
workload 或推理，完整恢复审计通过。

D147 已在 `50bc840b5b00cdedbde4cd3e32676054f1cc91e6` 改为只在
`subordinate_workers` 非空时判定跨 Worker推理，并对畸形结构 fail closed。156 个 all-target
测试、all-features/all-targets Clippy、格式和 workspace build 全部通过。D148 将当前状态设为
`attempt_10_preparation_authorized`：允许建立新证据路径并完成静态、failure-injection、冻结构建
和只读漂移门；真实维护窗口仍需单独授权，M6-B 未开始。

attempt 10 的只读预检和预窗口故障注入已通过，且再次证明完整容器环境不会写入证据。当前
状态为 `attempt_10_post_checkpoint_binding_pending`：提交准备记录后，只允许把最终 executor 和
supervisor 绑定到新的治理 HEAD并执行最后一次无写漂移门。门禁通过后才能请求真实 attempt 10
授权；M6-B 未开始。

attempt 10 随后在明确授权下把真实状态链推进到 `starting`，并通过 60 秒无 runtime/Docker/GPU
隔离门；但固定 Server 为本地 ModelFile 返回合法 `cleanup_on_delete=null`，正式执行器错误要求
false，导致状态链循环多等 300 秒并拒绝清理该元数据。正式结果因此保持 FAIL，独立窄范围审计
已删除唯一残留 ModelFile并证明全部运行状态恢复。该结果不能提升为 M6-A.3.1 通过。

D149-D150 已冻结 attempt 11：ready 和 cleanup 都接受 null/false 两种不删除本地文件语义；
状态链使用独立完整条件标志，300 秒后若未同时满足 Instance starting 与 ModelFile 的全部字段则
硬失败。下一步可完成 attempt 11 的全新路径、静态/最小差异审计、故障注入、冻结构建和只读
漂移门。准备通过后状态最多为 `ready_for_maintenance_authorization`；不得自动进入维护窗口或
M6-B。

attempt 11 的静态/语义审计、冻结构建、完整只读预检和预窗口故障注入均已通过，服务、资源、
maintenance、Python Worker、端口与 GPU 未改变。当前状态为
`attempt_11_post_checkpoint_binding_pending`：提交准备记录后，只允许把最终 executor/supervisor
绑定到新的治理 HEAD并重跑无写漂移门。通过后才能请求新的维护窗口授权；M6-B 仍未开始。

attempt 11 随后在明确维护授权下通过最终只读漂移门和全部正式门禁：Model 14/Instance 29
被调度到 Worker ID 5 的 GPU0/端口 40000，ModelFile 8 的 ready、100% 进度、精确大小、规范
路径和 null/false 保留语义与同一快照的 Instance `starting` 共同满足 D150；60 秒内没有
inference listener、Docker/GPU workload、推理、`RUNNING` 或 `ERROR`。统一 cleanup 和独立
事后审计均通过，全部服务与资源恢复基线。M6-A.3.1 状态更新为 `accepted`；下一步只允许讨论
并冻结 M6-B runtime 启动方案，尚未授权创建 Docker/vLLM/GPU workload 或执行推理。

接受后已按 D108 删除 M6-A.3.1 专用 Server API Key、`lab90` Context 和本地 token 文件，
并封存独立 PASS 证据。M6-B 不能依赖或复用该凭据；若正式验证需要管理权限，必须把新的最小
权限凭据及其销毁时点纳入 M6-B 设计和授权门禁。

M6-B.0 设计已接受，M6-B.1 已在产品代码检查点
`db6550311075c9eac5f0472fccc8029f4348bf09` 完成共享 runtime 原语和 Managed
workload planner 的离线实现。它已通过固定 Rust 1.99.1 下的 workspace
格式、all-features/all-targets Clippy、162 项测试、locked/offline build 和
`git diff --check`；本阶段未增加 Cargo 依赖，也未修改 `Cargo.lock`。当前状态为
`accepted`：未连接真实 Docker socket，未写入 Server，未变更 maintenance，
未停止 Python Worker，未创建 GPU workload 或执行真实推理。用户已审阅并接受详细
实现报告；下一项允许执行 M6-B.2 Managed reconciler 离线实现。

M6-B.2 已在源码检查点 `6550ac6a419b0253f2219b0b3f0456a3c5e42bf0` 完成
`--managed-runtime`、Server 权威写前刷新、单容器创建/接管、vLLM 健康后 `RUNNING`、
有界脱敏 `ERROR`、0600 当前 session 日志、辅助 manifest、Lab/Managed 排他锁和权威
404 后精确 cleanup 的离线实现。90 服务器在该干净提交上通过格式、all-targets/
all-features Clippy、176 项 locked/offline workspace 测试、build 和差异门；未新增依赖，
也未连接真实 Docker、写 Server、切 maintenance、停止 Python Worker、占用 GPU 或推理。
用户已接受 D033 详细实现报告，M6-B.2 状态更新为 `accepted`。下一项允许执行 M6-B.3
推理代理与 CLI 离线实现；只允许 mock transport、fake runtime 和 locked/offline 质量门，
不授权任何真实 Docker、Server、maintenance、Python Worker、GPU workload 或推理操作。

M6-B.3 已在产品代码检查点 `c78cfc5652808ee5c16b40b11df411dadc7d6b6d`
完成内部健康路由表、动态 readiness、安全 Worker 推理代理、Server-only 日志/推理 CLI 和
`enable_model_route=true`。精确 HEAD 通过 181 项 locked/offline workspace 测试、格式、
all-targets/all-features Clippy、doc-tests 与 build；真实 Docker、Server、maintenance、
Python Worker、GPU 和推理均未触碰。用户已接受 D033 详细实现报告，当前状态为
`accepted`；下一项允许执行 M6-B.4 只读预检与离线故障注入。该授权不包括停止 Python
Worker、写入 Server、改变真实 Docker 资源、申请 GPU、启动 vLLM 或执行推理，也不得据此
自动进入 M6-B.5。

M6-B.4 已在治理 HEAD `a4e2aa2620efab7bb09667fa3640c8b358a374ad` 完成。attempt 1
因证据清单生成后继续追加 console 输出而被独立复核判为 `invalidated`；修正封存顺序后的
attempt 2 通过固定环境只读门、locked/offline build、六项 fake/mock 故障注入、全部正式
before/after 不变性、秘密扫描和独立证据清单复核。Server、Python Worker、Docker、GPU、
端口和 Server 资源没有改变；用户已接受详细验证报告，当前状态为 `accepted`。M6-B.5 的
新短期最小权限 operator Context、正式资源 identity、watchdog、回滚方案和维护窗口仍未
冻结或授权；下一项只允许讨论并冻结这些边界。

M6-B.5.0 方案和 D160–D165 已获用户接受。正式阶段拆为 B.5.1 短期 operator 凭据与最终
只读准备，以及另行明确授权的 B.5.2 维护窗口；唯一 workload 固定为本地
`Qwen2.5-0.5B-Instruct`、GPU0、固定 Runner digest、TP=1 和既有参数。B.5.2 必须证明完整
状态链、Server-only buffered/streaming 推理、日志、至少三轮同进程幂等、权威删除后零残留、
Python Worker恢复和凭据退役。当前只允许准备新 API Key并执行 B.5.1，不授权停止服务、
改变 maintenance、创建模型/容器、申请 GPU 或推理。

D166 已修订 operator 凭据：首次 Web Key ID 20 的单一 `management` scope 和 7 天有效期不
满足正式推理与生命周期门，已在用户明确授权下替换为 ID 21、名称
`rust-worker-m6b5-operator-20261028-v2`、scope `management,inference`、有效期 86400 秒；
新 Key 的双 scope GET 均为 200，旧 Key 已删除且返回 401。当前状态为
`operator_credential_ready`，下一项只允许在新治理 HEAD 上执行 B.5.1 Context 和只读准备门。

M6-B.5.1 的 Git 管理正式执行器、预检器和独立 watchdog 已实现。预检 attempt 1 因 deployed
Server API Key 路径版本写错而在凭据门安全停止；attempt 2 的全部技术门通过且外部状态不变，
但结果文件的 attempt 字段仍硬编码为 1，因此不采纳为最终授权证据。该字段已改为强制显式
输入；下一步只允许在最终干净治理 HEAD 上运行 attempt 3。attempt 3 通过后状态最多为
`ready_for_maintenance_authorization`，B.5.2 仍需用户新的明确授权。

M6-B.5.1 attempt 3 随后在治理 HEAD `145437bc852cd30fae318aceeb9dea1e07f84adc`
通过。M6-B.5.2 attempt 1 在明确授权下进入窗口，但因解除 maintenance 后未等待 Worker
稳定 READY，时间线出现 `ANALYZING -> PENDING` 且 CLI 漏掉初始 `PENDING`，正式状态链门
失败。实例随后仍完成真实 ModelFile、Docker/vLLM 和 `RUNNING`；失败 finalizer 删除模型时，
固定 Server 未及时送达删除 watch，而 5 分钟 full sync 超过 180 秒 cleanup 门，随后 Rust
进程又未在 SIGINT/SIGTERM 后有界退出。精确 fallback 清理和独立事后审计证明 Server 资源、
Python Worker、maintenance、容器、端口、GPU0、本地状态和模型文件全部恢复。

D167-D170 已把 attempt 1 保持为正式 FAIL，并实现创建前 watch、稳定 READY 门、30 秒权威
full sync、可中断协调、15 秒顶层退出上界、精确 watchdog 信号升级和强制 attempt 参数。
代码 HEAD `e66634c523ca37c2e08d50a7656710cb6b16480b` 已通过 188 项 locked/offline
workspace 测试、格式、all-features/all-targets Clippy、build 和 doc-tests。preflight attempt 4
随后在第一组 `source_and_scripts` 门安全停止：脚本仍固定旧产品提交，尚未承认上述已验证的
crate 变化；它未执行凭据、服务、Docker 或 GPU 检查。D171 将 retry 产品检查点显式滚动到
`e66634c523ca37c2e08d50a7656710cb6b16480b`，并要求使用全新的 attempt 5 准备和无写注入
目录。当前状态为 `retry_checkpoint_rollover_pending_preflight`；即使 attempt 5 通过，正式
attempt 2 仍须新的明确维护窗口授权。

preflight attempt 5 又在同一第一组门安全停止；产品 ancestry/diff、工具链和锁文件均已通过，
唯一不一致是由本机完成 GitHub 推送后，90 的本地 `origin/codex/rust-worker` 缓存仍停在旧
提交。90 已通过精确 fetch 把该引用同步到治理 HEAD，attempt 5 未进入任何运行态检查。
D172 要求全新的 attempt 6 准备和无写注入目录；通过后仍只能进入
`ready_for_maintenance_authorization`。

preflight attempt 6 已在治理 HEAD `cdb2a5eeaf7f8f7ffe11fb4eff34ec6259867562` 通过全部九组
门禁。预检和无写注入清单文件 SHA-256 分别为
`bb394acc499cf03169ea74547554a76f44d77e7cd414b7001e7b762abe26dab2` 和
`6a071b9d646687d7a6a0c8c1da9af4982126223193bd12eee579b1b23f78e0cc`；独立复核证明
权限、清单、秘密扫描、服务、资源、Docker、GPU、端口、进程和源码前后不变。当前状态为
`ready_for_maintenance_authorization`，下一步只能请求正式 B.5.2 attempt 2 的新维护窗口授权。

用户随后明确授权 attempt 2。该次运行真实完成稳定 READY 和完整七状态链，但在推理前因
`server_running_preceded_runtime_health` 失败：健康探针通过后 Rust 先写 Server RUNNING，
再输出 `outcome=running`，Server watch 因而比日志时间早约 20 ms。统一 cleanup 自动删除
Model 16、Instance 31、ModelFile 10 和唯一 owned 容器，Rust 优雅退出并恢复精确 Python
Worker。正式、watchdog 和有效独立事后审计清单 SHA-256 分别为
`f32b8f86380c438236af1f97fa884b601bef1f7c0aaddbd7aa9b1a5537e01de6`、
`fa137abae7d87ef75a3633cbc5aa3f9eab7981ae622c733a4c89df9664a72843` 和
`313313059d5174d675461212b86435a8373ba2dbd41c890fc2bba3adaaab8c24`。attempt 2 保持 FAIL。

D175 在产品提交 `799351f1068adabfded57ab2a6cd2a56749352e6` 增加写回前健康纳秒时间并让
executor 比较统一时间轴；两个针对性测试、真实 shell 时间 fixture、189 项 locked/offline
workspace 测试、格式、Clippy、build 和 doc-tests 全部通过。下一步只允许在新的治理 HEAD
上运行 preflight attempt 7 和无写注入；正式 attempt 3 仍须新的明确维护窗口授权。

preflight attempt 7 随后在治理 HEAD `aa691887fb9caedff0fb7e7dec9bcdd53a5fe735` 通过。
预检和无写注入清单文件 SHA-256 分别为
`8f3eb6a3e5443013daeb11f49f0a03f0b51c42e2fef08bcf98b796665b0b4a58` 和
`b7522c7465e5add88f2b069d17e2bb3919158fac441018c1bdac8db6d3f9b8ce`；独立复核证明
55/9 个条目、0700/0600 权限、秘密扫描和外部不变式全部通过。当前状态为
`ready_for_maintenance_authorization`，下一步只能请求 formal attempt 3 的新维护窗口授权。

formal attempt 3 完成七状态链和 `inference models`，但 Server ai-proxy 使用 Cluster
registration token，Rust 推理路由只接受 per-Worker token，buffered chat 返回 401。D178 将
双 token 兼容严格限定到 Managed chat/completion；attempt 4 随后因 executor 未传新的必需
`--token-file` 在 Rust Worker启动前失败。执行器和 preflight 修正后，attempt 5 完成 Rust
Worker、七状态链、健康时序、真实 vLLM 和模型路由，但 buffered chat 返回 400。

attempt 5 根因是 Server传入 `model-<model_id>-<instance_id>.static` 复合 destination，而 Rust
只接受纯数字 Instance ID。产品提交 `c725436bb2e117228866441f59715c332bfa042a` 已按原
GPUStack/Python Worker协议解析该头，并通过 workspace 190 个测试和全部离线质量门。attempt 5
统一 cleanup、watchdog 和独立事后审计均证明完整恢复，但该次仍为正式 FAIL。当前状态为
`retry_6_preflight_pending`：下一步只能把 preflight/injection attempt 10 绑定到新提交并运行
离线/只读门；formal attempt 6 仍须新的明确维护授权。

preflight attempt 10 随后在治理 HEAD `255f87c916462b485e4ddb69bd4bf9d65de262a9` 通过。
预检和无写注入清单文件 SHA-256 分别为
`1c08a998d040a2a264d29194c1ecb3aeccb0c798299a62e39eeeccd88f9b06d2` 和
`6c9f520e16bad891aaffa24a83e61f3d037d604592fb318bcc8b9c29e0bfae2f`；独立复核证明
57/9 个条目、凭据和秘密扫描、服务、Server 资源、Docker、GPU、端口、进程与源码前后不变。
当前状态为 `ready_for_maintenance_authorization`，下一步只能请求 formal attempt 6 的新授权。

formal attempt 6 随后通过复合 destination 解析、完整七状态链、健康时序和 Server模型列表，
但 buffered chat 在 Rust Worker到 vLLM 的连接层失败：vLLM 按 workload 监听
`10.213.80.90:40000`，代理却固定请求 `127.0.0.1:40000`。该次统一 cleanup、watchdog 和
22 项独立事后审计均证明完整恢复，但正式结果仍为 FAIL。产品提交
`d4920e71b89d6507f8e82fb2aff7dfbb24490103` 已把 upstream 改为已验证的
`worker_ip + assigned_port`，缺少 Worker IP 时 fail closed，并通过 workspace 190 个测试和
全部离线质量门。当前状态为 `retry_7_preflight_pending`：下一步只能运行全新的
preflight/injection attempt 11；formal attempt 7 仍须新的明确维护授权。

preflight attempt 11 随后在治理 HEAD `76c0f5d855de3878fefb0a826da64053d070bd76` 通过。
预检和无写注入清单文件 SHA-256 分别为
`1c76b57e12b6540fc835ca81eec340de22e003a3b3805497d5cafc43b1ea10c9` 和
`1a9fe515f3f6c3ff39961802b6c70020b2c709d68e0b3b283a6e75b13df5e6eb`；独立复核证明
57/9 个条目、凭据与秘密扫描、服务、Server 资源、Docker、GPU、端口、进程和源码前后不变。
当前状态为 `ready_for_maintenance_authorization`，下一步只能请求 formal attempt 7 的新授权。

formal attempt 7 随后在独立授权和 watchdog 保护下通过。Model 20、Instance 35、ModelFile 14、
端口 40000 和唯一 GPU0 vLLM 容器完成完整七状态链；Server-only models、buffered/streaming
chat、completion、错误模型拒绝、tail/follow logs、三轮同进程幂等和幂等后 chat 全部通过。
精确 cleanup、watchdog、22 项独立事后审计及最终现场复核证明 Python Worker、maintenance、
Server 资源、Docker、端口、两张 GPU、固定模型和源码恢复基线。正式/watchdog/post-audit 清单
文件 SHA-256 分别为 `c81af217bf80a4ca568de8c45e5a602c624fe87507967c6ce1f6f4dbe9fc9eb3`、
`cabb29165c85b5a8b68cbe1023b8863ab2d12bc1d4385eed1eb271899c947fa7` 和
`8d60613d2086ec708261368a126079f896bd49f96bba067ffac931ee3a6482da`。当前状态为
`ready_for_review`；用户接受详细报告后只先执行阶段凭据退役，完成 401 失效证明后才能标记
M6-B.5 `accepted`，不得自动进入 M7。

用户随后接受详细报告。API Key ID 21 删除返回 200，旧 token 返回 401，`m6b5-operator`
Context 和 operator token 文件已删除，Cluster registration token 未改变；15 个退役清单条目
和独立服务/隔离复核全部通过，清单文件 SHA-256 为
`87e34cef088ee9506a8ced0157d2bd1eadb5f55f99292d5469089c473a04e6a0`。M6-B.5 状态更新为
`accepted`。下一项只允许讨论和冻结 M7 的范围、故障模型、验收与授权边界，不自动进入真实
执行。

用户随后接受 M7 设计。M7-0 冻结宿主机进程接管、Python 对齐的 restart-on-error、当前/上一
日志代际、只影响 Rust Worker 的 Server/Docker 故障注入、分离的单 GPU 恢复窗口、固定
Qwen2.5-0.5B 双 A100 TP=2 阶段验证，以及 M8 容器化重跑边界。M7-0 状态为 `accepted`；
下一项只允许进入 M7-A 启动接管的离线实现。该设计接受不授权连接真实 Docker socket、写真实
Server、停止 Python Worker、切换 maintenance、创建 workload、使用 GPU 或创建阶段凭据。

M7-A 离线实现现已固定在产品提交
`852e16c87be2f6dfb6b0d0b9bc1c925399bb04a5`，并经用户审阅更新为 `accepted`。实现只在收到
首次权威 full sync 后协调 `STARTING`/`RUNNING`；对唯一完整 tuple/spec 匹配且健康的
`RUNNING` 容器重建 route、manifest、cache 和当前日志跟踪，重复调和保持 `Noop`。缺失、
不健康、多匹配或冲突的 `RUNNING` runtime 均 fail closed，不创建、启动、停止、删除容器或
写回 Server；缺失 runtime 的自动重启、非零 restart generation 和连续健康监测仍属于 M7-B/C。
90 上 workspace fmt、Clippy `-D warnings`、197 项 all-target 测试、doc-tests 和
locked/offline build 全部通过。下一项只允许进入 M7-B restart-on-error 与日志代际的离线
源码复核、实现、fake/mock 测试和详细报告；不得连接真实 Docker/Server、停止服务或使用 GPU。

M7-B 离线实现现已固定在产品提交
`421e5d3232a1890064729fedc8163b2dd9db3d0c`，并经用户审阅更新为 `accepted`。
实现对齐固定 Python Worker：受管理 runtime 从权威 `RUNNING` 进入终止或缺失事实时先写
`ERROR`；启用 `restart_on_error` 后按进程内连续失败计数执行 0、10、20、40、80 秒并以
300 秒封顶的退避，重新确认 Server、spec 和完整 ownership 后只清理精确失败容器，再把持久
`restart_count` 加一、写 `last_restart_time` 并返回 `SCHEDULED`。健康 `RUNNING` 会清零暂态
退避，关闭策略则保持 `ERROR`。manifest、日志捕获和启动接管均支持非零 restart generation；
只保留当前和上一代日志，权威永久删除清除全部代际。90 上 workspace fmt、Clippy
`-D warnings`、203 项 all-target 测试、doc-tests 和 locked/offline build 全部通过，本地目标
文件 pre-commit 与 `git diff --check` 通过。下一项只允许进入 M7-C 离线故障矩阵的源码复核、
实现、fake/mock 测试和详细报告；任何真实 Docker、Server、服务或 GPU 操作仍未获得授权。

M7-C 离线故障矩阵现已固定在产品提交
`0d861a4c9d5502341cbc78eefc60e30bb32c24fd`，并经用户审阅更新为 `accepted`。
矩阵联合既有与新增 fake/mock 测试覆盖 Worker crash 后接管、watch 断线/full sync、周期 full
sync 失败、Server 和 Docker 暂时不可达、vLLM 异常退出、Docker start 不确定失败、健康超时、
端口冲突、退避期间权威删除、删除期间 Server/Docker 故障、未知容器和 ownership/spec 冲突。
产品修正把 Server、Docker、NVML、本地 store/registry 等基础设施不确定错误保持为本地失败，
不再从 `STARTING` 擅自写 `ERROR`；确定性的 invalid spec、planner、ownership 或 workload
失败仍按既有权威状态链报告。90 上 workspace fmt、Clippy `-D warnings`、212 项 all-target
测试、doc-tests 和 locked/offline build 全部通过，本地目标文件 pre-commit 与
`git diff --check` 通过。下一项只允许执行 M7-D 90 只读预检；它不得停止服务、切换
maintenance、创建 workload、使用 GPU、创建凭据或执行 M7-E。任何真实维护窗口仍须后续
逐项获得明确授权。

M7-D attempt 3 已在治理 HEAD `d6bba026d818370cae3ed0b46e6958ec3af693b0` 通过。固定
Rust binary、`Cargo.lock`、Server v2.2.3、Worker ID 5/UUID、Python Worker恢复对象、Runner
digest、Qwen2.5-0.5B revision/manifest、两张 A100 identity、Managed 端口和 M7 短期凭据准备
条件；`127.0.0.1:18080` Server TCP 代理与独立 Docker Unix socket 只记录边界，没有启动。
49 个 `0600` 证据文件、秘密扫描、manifest 复算以及服务、容器、GPU、端口、进程和 Server
查询的 13 组前后不变式全部通过。证据清单文件 SHA-256 为
`6a2fcd779b51f20c0e31fc62c8c00c22d227912cadcfd57e521c7a8e323957c2`。当前状态为
`ready_for_maintenance_authorization`；下一步只能在新授权下准备 M7-E.1，不能自动执行或把
该授权扩展到 M7-E.2、M7-E.3 或 M7-F。

M7-E.1 维护协议已经用户接受。它把唯一目标限定为：在 GPU0 上运行固定 TP=1 workload，
精确 `SIGKILL` 宿主机 Rust Worker，并证明缺席期间和重启接管后仍是同一健康 vLLM container
ID、`StartedAt`、端口、spec hash、ownership、Model/Instance/File identity、restart count 和
generation 0 日志。正式 PASS 还要求 Docker event 窗口没有 create/start/die/stop/kill/restart/
destroy，缺席期间直连 vLLM 推理成功，恢复后 Server-only CLI 推理/日志和三轮幂等通过。

协议同时冻结 1200 秒独立 watchdog、精确 PID guard、唯一资源 identity、失败回滚顺序、
attempt 专用证据路径、秘密排除、正常 cleanup、独立 post-audit 和用户审阅后的凭据退役门。
五份 attempt 1 脚本已实现并在提交 `d549825c1a0069ee75ea56895eda9d58f0e87551`
通过本机/90 `bash -n`、90 ShellCheck 0.9.0、必需/禁止模式和只读现场隔离门：shared lib、
preflight、executor、独立 session watchdog 和 post-audit 当前固定。状态为 `credential_pending`；
脚本通过不授权准备凭据、停止 Python Worker、切换 maintenance、创建 workload、使用 GPU 或
注入故障。仍须单独授权凭据与只读 preflight/无写注入，再单独请求 M7-E.1 attempt 1 维护授权。

preflight attempt 3 后续通过，formal attempt 1 在明确授权下完成模型运行、Server/直连推理、
精确 SIGKILL 和 Worker缺席连续性，但重启 Worker因 maintenance=false 被启动安全不变量拒绝，
因此固定为 `failed_during_window`，尚未验证同容器接管。Docker stop 的“不返回 exit event”又使
容器稍后变为 stopped，原 fallback 只接受 running 容器，formal/watchdog recovery 均失败。
精确补救和独立审计已恢复同一 Python Worker并清空目标资源、容器、端口和两卡 workload。

retry 2 工具链在 crash 前重新 enable maintenance并再次验证 runtime/推理不变；fallback 按完整
identity同时支持 running 和 stopped 容器，watchdog 模型删除幂等，pre/post 允许宿主机 Rust
Worker停止后的 unreachable maintenance 对象。下一步先完成质量门和全新 preflight/injection
attempt 4；formal/watchdog/post-audit attempt 2 必须使用新路径并重新取得明确维护授权。

preflight/injection attempt 4 随后通过，formal attempt 2 在新授权下进入维护窗口，但在模型创建
前因初始 maintenance Worker就绪等待超时而失败。取证确认 Rust进程、API/ready/metrics 和两卡
上报均正常，Server心跳从旧快照推进到 `2026-10-30T07:24:39Z`；唯一失败谓词是 maintenance
对象仍保留 `unreachable=true`。Server v2.2.3 在 maintenance 固定 state 时不持久化单独变化的
reachability，因此 retry 3 改用“启动前后心跳严格推进 + 三端点 + 精确 PID/listener identity”
证明维护态 Worker重新加入控制环；非维护 READY 仍要求 `unreachable=false`。下一步完成质量门、
提交同步和全新 preflight/injection attempt 5；formal attempt 3 仍需新的明确授权。

preflight/injection attempt 5 与最终漂移门通过后，用户授权 formal attempt 3。该次运行完成
精确 SIGKILL/137、Worker缺席期间直连推理、同一容器接管、接管后 Server推理/日志、零 Docker
生命周期事件和三轮幂等；容器 ID、StartedAt、端口、spec/ownership、Server资源、restart count、
last restart和 generation 0 日志均未变化。正常 cleanup、watchdog与独立 post-audit恢复同一
Python Worker及双卡基线，三套证据均为 PASS。M7-E.1 当前为 `ready_for_review`；用户接受后先
退役阶段凭据，尚未授权 M7-E.2、M7-E.3 或 M7-F。

用户随后接受 M7-E.1 报告。API Key ID 23 删除返回 200，旧 token返回 401；
`m7e1-operator` Context和 operator token文件已删除，其他 Context与 Cluster registration token
保持不变。23 项退役证据及独立现场复核通过，清单文件 SHA-256 为
`1b92ded9aa88df05390345e3b8827259c266ffe879a28983a60391700dfa3614`。M7-E.1 状态更新为
`accepted`；下一项只允许讨论和冻结 M7-E.2，不自动进入真实维护窗口。

用户随后接受 M7-E.2 协议。该窗口固定只对完整 ownership/spec匹配的唯一 Rust-owned vLLM
容器执行一次精确 `docker kill --signal KILL <full-id>`，Rust Worker、Server和 Docker daemon
全程保持运行。正式门要求有序观察
`RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`，持久
`restart_count` 从 0 精确增至 1、`last_restart_time`正确写入，首次 0 秒退避成立；同一 ready
ModelFile、端口、Runner、GPU0 assignment、spec和 ownership不变，只把旧容器替换为一个新
容器并保留 generation 0/1 日志。恢复后必须通过 current/previous日志、Server-only和直连推理、
三轮幂等、精确 cleanup、watchdog与独立 post-audit。

真实窗口不复合注入 replacement启动失败，因此不宣称在 GPU环境验证完整 10～300 秒退避阶梯；
完整序列继续由已接受的 M7-B/C离线矩阵证明。`rust/scripts/m7e2/` 五份正式脚本已在提交
`b6ec4eac6c506e6d7a3ad96011c5b8b58d35f24d` 完成，并通过 ShellCheck、90 Bash语法、
locked/offline workspace build、9 项精确测试、状态链/双代 cleanup mock和静态隔离门。M7-E.2
当前为 `tooling_ready / credential_pending`；下一步仍须单独授权阶段凭据和只读 preflight/无写
注入，不自动授权停止 Python Worker、切换 maintenance、创建 workload、使用 GPU或执行容器
SIGKILL，也不授权 M7-E.3 或 M7-F。

用户随后授权 M7-E.2 阶段凭据和只读 preflight。API Key ID 24、名称
`rust-worker-m7e2-operator-20261030`、双 scope、604,800 秒生命周期、`m7e2-operator` Context和
0600 token文件准备完成；credential/preflight/injection三套证据 manifest复算、权限、秘密扫描
和外部不变式通过。错误 HEAD注入按预期在 `window_entered=0`停止，preflight attempt 1状态为
`ready_for_maintenance_authorization`。formal attempt 1仍须新的明确授权，不能从本次只读授权
自动继承。

用户随后授权 formal attempt 1。由于文档检查点使治理 HEAD前进，先在当前 HEAD完成全新的
preflight/injection attempt 2，再进入维护窗口。旧 vLLM经完整 identity复核后精确 SIGKILL并以
137退出；Rust Worker保持存活，Server正确观察到 `ERROR -> SCHEDULED`、restart count 1和有效
last restart。随后 Server返回的空 LoRA表示为 `mounted_loras: []`，而 R1预条件把任何非 null
LoRA值都拒绝，导致同一实例被反复判为超出 Managed scope且没有创建 replacement。formal attempt
1因此固定为 `FAIL/automatic_vllm_recovery_timeout`；正常 cleanup、watchdog恢复和独立 post-audit
全部通过，同一 Python Worker、三项健康端点、资源、容器、端口和双 GPU均恢复基线。

提交 `d2f7044dc89db74466be96fc2fda3c3a72eb9ec9` 将空 LoRA数组解释为“未挂载 LoRA”，同时继续
拒绝非空列表；新增空/非空正反回归。90 上格式、155项 Worker测试和 all-targets/all-features
Clippy通过。当前状态为 `retry_preflight_pending`：下一步只允许冻结 attempt 2的新 formal、watchdog、
post-audit、preflight和 injection路径，更新正式脚本的产品提交 identity并运行离线/只读门。真实
retry必须重新取得明确维护授权，M7-E.3和 M7-F仍未授权。

preflight/injection attempt 3通过后，formal attempt 2在新授权下完成旧容器精确 SIGKILL/137、
replacement创建和完整六状态恢复链，restart count为1且同一 ModelFile、端口、spec和 ownership
保持不变。原 executor随后把 Server省略后缀的 UTC `scheduled.updated_at`按宿主机 CST解析，和带
`Z`的 last restart形成8小时假偏差，因此 attempt 2固定为
`FAIL/last_restart_time_outside_recovery_window`；后置推理、日志和幂等门没有执行，不能接受完整
formal主张。cleanup、watchdog recovery和独立 post-audit均恢复基线。

工具修复把 Server时间统一交给严格解析器：无后缀 ISO-8601按 UTC，`Z`/offset保持显式含义，
畸形格式拒绝。五脚本90 Bash语法、三种等价时间正反自测和本地 ShellCheck 0.11.0零告警通过；
90 当前未安装 ShellCheck。下一步只允许提交同步并运行新的 preflight/injection attempt 4；formal
attempt 3仍须新的独立维护授权，不得自动进入 M7-E.3或 M7-F。

preflight/injection attempt 4通过后，formal attempt 3完成精确 SIGKILL/137、新容器、完整六状态
恢复链、restart时间窗口、Docker生命周期、恢复后直连和 Server-only推理。两份 CLI日志均非空、
内容不同，持久代际文件也正确；但 executor以 Cluster registration token请求只接受 Worker token的
`serveLogOptions`而得到401，正式结果固定为 `FAIL/two_log_generation_contract_failed`，后续三轮
幂等没有执行。cleanup、watchdog recovery和独立 post-audit恢复基线。

工具修复新增 persisted Worker token principal，只把 Worker API日志选项取证切到该 principal；
operator和 Cluster用途不变。preflight验证 Worker token权限、principal分派和失败 raw清理；四套
证据路径都对三种 token执行精确秘密扫描。下一步只允许质量门、提交同步和全新
preflight/injection attempt 5；formal attempt 4仍须新的独立维护授权，不得自动进入 M7-E.3或
M7-F。

preflight/injection attempt 5通过后，用户授权 formal attempt 4。旧 vLLM容器经完整 identity
复核后收到唯一 SIGKILL并以137退出，Rust Worker保持原进程；它自动创建唯一 replacement并使同一
实例经过 `RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`。restart
count精确为1，last restart落在故障与首次重新调度窗口内；同一 ModelFile、端口、Runner、GPU0、
spec和 ownership保持不变。current/previous日志、Server-only与直连推理、三轮幂等均通过，未
出现第二次重启、第三代日志或额外容器。

正常 cleanup、1200秒独立 watchdog和 post-audit全部通过，Python Worker、Server资源、端口、
容器、进程和双 GPU恢复基线，三套证据清单复算和秘密扫描通过。M7-E.2当前为
`ready_for_review`；只有用户接受详细报告后才允许退役阶段 API Key、Context和 token文件并验证
旧 token返回401。M7-E.3和 M7-F仍未授权。

用户接受 attempt 4报告后，阶段凭据完成退役。删除前 STOP 的 attempt 1确认没有外部变更；
attempt 2精确删除 API Key ID 24，旧 token返回401，`m7e2-operator` Context和 operator token
文件消失，其他 Context、Cluster registration token和 persisted Worker token保持不变。服务、
Python Worker、Git、容器、端口和双 GPU基线以及退役证据清单均通过独立复核。M7-E.2更新为
`accepted`；下一项只允许讨论和冻结 M7-E.3，尚未授权创建凭据或执行连接故障窗口，M7-F也未授权。

用户随后接受 M7-E.3协议。阶段固定为一个明确授权的维护窗口、两个严格串行且不重叠的故障
子阶段：先停止Rust Worker专用`127.0.0.1:18080` Server代理至少70秒，完整恢复full sync、三个
watch、heartbeat/status和同一runtime后，再停止专用Docker Unix socket代理至少20秒。Server
故障期必须证明控制面失败与推理连续；Docker故障期必须证明2秒协调真实产生本地failed/ready
降级但不写`ERROR`。两个阶段均要求同一`RUNNING`实例、容器ID/StartedAt/端口/spec/ownership、
restart count 0、generation 0日志和GPU0 assignment不变，Docker生命周期事件为零，恢复后三轮
幂等。真实Server、Docker daemon、Rust Worker和vLLM容器不得作为故障对象；Docker故障期日志
读取不要求连续，但恢复后必须重新可读。五份正式工具已在提交
`3a01873f050f9c7aefee8d4d6bc9c45cdda758f3`完成，并通过ShellCheck、90 Bash语法、八项定向回归、
workspace all-targets/all-features locked/offline build、代理identity自测和只读现场复核。当前为
`tooling_ready / credential_pending`；下一步只允许在新授权下准备最长7天双scope凭据并运行只读
preflight/错误HEAD无写注入，不授权正式维护窗口、代理启动、GPU或M7-F。

用户随后授权M7-E.3阶段凭据和只读preflight。API Key ID 25、名称
`rust-worker-m7e3-operator-20261102`、双scope、604,800秒生命周期、`m7e3-operator` Context和
0600 token文件已准备完成；credential/preflight/injection三套证据的权限、manifest复算、秘密
扫描和外部不变式通过。治理HEAD`6a86b6e9b98a431293c24093511061c6331e6e12`上的preflight
attempt 1八组门通过，错误HEAD注入在`window_entered=0`停止。记录该结果后必须在新的干净治理
HEAD运行attempt 2；即使再次通过，也只进入`ready_for_maintenance_authorization`，正式维护窗口
仍须新的明确授权。

用户随后授权formal attempt 1。最终门通过并精确停止Python Worker后，Server代理后台PID在
`setsid`尚未exec为`socat1`时被立即采集，严格identity门以`server_proxy_start_failed`拒绝继续；
因此没有启动Rust Worker、创建workload、使用GPU或进入两个连接故障子阶段。该PID随后成为真实
代理但因current identity尚未发布而未被cleanup/watchdog归因，首次post-audit在18080残留监听处
失败。按同一PID/starttime和完整代理identity精确补救后，supplemental recovery audit attempt 2
证明服务、资源、进程、端口、socket和双GPU已恢复基线；formal及一次proxy recovery证据因残留
进程/`tee`的封存后日志写入标记为INVALIDATED，不作通过性证据。

工具修复现在等待后台PID完成exec并成为完整匹配的`socat1`后才发布identity，watchdog拒绝没有
匹配identity的可达代理和无identity的残留listener/socket。修复通过本地ShellCheck、90 Bash
语法以及Server/Docker代理各20次真实identity启动/终止循环。当前为`retry_preflight_pending`；
下一步只运行新HEAD的只读preflight/injection，正式retry必须取得新的维护授权。

修复提交`777506c53c66aa75ee41fe9c5c8a0054dc3240b6`上的preflight/injection attempt 3随后通过：
65/11个0600文件、零symlink、清单复算、八项恢复测试、双scope、固定identity、新增代理等待/
watchdog静态门、错误HEAD无写和外部不变式全部成立。记录该结果后还需在最终文档HEAD运行
attempt 4；通过后状态为`ready_for_maintenance_authorization`，但formal retry授权不会自动继承。

最终治理HEAD`260da89e727674474131ca08c42c29bc4c48b060`上的preflight/injection
attempt 4通过后，用户重新授权formal attempt 2。executor停止精确Python Worker并启动双代理，
但在Rust Worker的`setsid`尚未exec为最终`gpustack-rs`时立即采集身份，因而以
`FAIL/initial_rust_worker_start_failed`停止。没有创建任何阶段Server资源或vLLM容器，也没有执行
两个连接故障子阶段。Rust Worker已exec完成却没有正式identity，cleanup随后在后台PID的`wait`处
阻塞；按父executor、PID/starttime、PGID/SID、二进制和cmdline精确补证并有界终止后，原cleanup
完成代理清理和Python Worker恢复。formal/watchdog保持FAIL，post-audit在证据链门停止。

工具修复提交`e994ed68e0bb134083a42094b3000f78ea5c0409`把Worker启动改为等待最终exec并
原子发布专用identity；Worker健康门、executor cleanup和watchdog终止均使用role/二进制/cmdline/
PID=PGID=SID专用验证。缺少身份时cleanup立即fail closed，不再无限等待未知进程。preflight增加
静态门和延迟身份转换回归；`git diff --check`、四脚本ShellCheck、90四脚本`bash -n`及身份转换
测试通过。

当前为`retry_preflight_pending`。恢复期间观察到的GPU0外部benchmark属于用户`sco`，没有被本项目
操作且已自行结束；最终复核两张GPU为空。下一步只在包含本记录的新治理HEAD运行全新只读
preflight/injection；formal attempt 3必须重新取得维护窗口授权，M7-F仍未授权。

最终治理HEAD`055cabdc31a36ecd3046c23bd32c79d4697f44d6`的preflight/injection attempt 5
通过后，用户授权formal attempt 3。双代理、Rust Worker和GPU0 TP=1 workload均成功建立；Server
代理中断后即时推理通过，但约40秒时控制面GET失败把Managed registry readiness降为false，Worker
推理代理因此对仍健康且路由未变的vLLM返回503。直连chat、同一`RUNNING`实例、容器、端口、
spec、ownership和restart count 0均保持。formal以
`FAIL/server-outage-40s_server_inference_failed`停止，Server故障不足70秒，Docker子阶段未执行。

产品修复把控制面/运行时健康的`/readyz`与最后确认的数据面路由分开：readiness可以在连接或Docker
不确定时降级，但已发布且未被权威删除的路由继续代理推理。新增单测同时验证readyz 503和路由转发
200；Worker API认证、目标实例header、敏感header剥离、404和502边界不变。watchdog另修复正常
cleanup后残留identity文件的幂等判断：记录PID已不存在为成功，仍存活时继续完整身份校验。

formal cleanup为`cleanup_ok=1`；watchdog因修复前的已退出PID误判保持FAIL，post-audit在证据链门
停止。补充只读审计证明Server、同一Python Worker、资源、容器、代理、端口和双GPU恢复基线，
但不改判formal。当前为`retry_preflight_pending`；下一步提交修复和检查点，在新HEAD运行全新
preflight/injection。formal attempt 4仍须新的明确授权，M7-F未授权。

修复提交`2f72d2bd46bdb6e71ea3f4df7d32fb98e375925c`后的preflight attempt 6在第1组
按旧产品提交漂移门STOP，未进入构建、注入或外部变更。M7-E.3固定产品提交显式更新为该修复提交；
下一步以全新attempt 7运行完整只读preflight/injection，不能复用attempt 6目录或结果。

治理HEAD`eb10dd63f8f9c636e255686b1a35d5b990076fce`上的preflight/injection attempt 7通过，
新增数据面连续性和watchdog已退出identity正反门、九项恢复测试、双scope、固定identity、错误HEAD
无写与外部不变式全部成立。记录结果后只运行最终文档HEAD的attempt 8；即使通过也只进入
`ready_for_maintenance_authorization`，formal attempt 4仍须新的明确维护授权。

最终治理HEAD`027e42aa9bbfea6be21e1711b09578873e6bb1e3`上的preflight/injection attempt 8
通过后，用户授权formal attempt 4。Server代理70秒故障与恢复完整通过，三个时点的Server-only和
直连推理连续；Docker代理故障期readyz按预期降级，推理仍连续。Docker代理恢复后同一实例实际持续
返回`noop/already adopted`，但观察器只接受`outcome=running`，故formal固定为
`FAIL/docker_runtime_reenumeration_timeout`，未执行后续完整证据和幂等门。

工具提交`8427f657940fa80b5326b3e28eda9939445db7dd`接受同一实例的两种合法Docker恢复形状，并在
门后继续比较完整runtime identity；Python Worker回滚改为只等待本实验Rust进程、容器和监听清空，
不再被无关宿主机GPU任务阻塞。精确恢复先证明服务和本实验资源回到基线；外部DiffKV自然结束后，
补充审计以manifest文件SHA-256
`fb6ff649fe9fa64428ddd13b6cdc2fcdbadc60f9981994a6782e1359e0ea4e67`证明完整双GPU基线恢复。
下一步在包含最终记录的新治理HEAD运行全新preflight/injection attempt 9；通过后formal attempt 5
仍须新的明确维护授权，M7-F未授权。

preflight attempt 9在治理HEAD`f3bbc1c98f6925a232cac471f5776677a1bd3682`通过前四组后，因
外部DiffKV重新占用GPU1而在`fixed_runtime_inputs`安全STOP，未创建injection目录或进入维护窗口。
提交`8fb4d3e761a045958d72c41ade37ded1bbc8c3c2`把共享主机边界收敛为GPU0排他、GPU1只观测：
GPU0必须预先空闲，容器DeviceRequests和managed manifest必须精确绑定GPU0 UUID；GPU1活动仅记录，
不再阻塞预检、cleanup或post-audit。下一步在最终治理HEAD运行全新preflight/injection attempt 10；
通过后formal attempt 5仍须新的明确维护授权，M7-F未授权。

attempt 10在GPU1外部任务活跃时通过前五组，随后因静态审计扫描preflight自身并匹配检查语句中的
GPU1字面量，以`STOP/script_static_audit`结束。提交
`af8bbf13f84f46606ff85c06399c5dec865c1cac`把该静态扫描限定到executor/post-audit；preflight
自身继续由GPU0现场门和前后快照动态验证。下一步在最终治理HEAD运行全新attempt 11；formal
attempt 5仍须独立维护授权。

最终治理HEAD`954b1a393607284c3a1648c0bf2a572fdfc20ad3`上的preflight/injection attempt 11
通过后，用户授权formal attempt 5。GPU0空闲，GPU1外部DiffKV按只观测策略不阻塞。正式运行完成
Python Worker停止、双代理和Rust Worker启动，但唯一GPU0容器成功start后，Docker仍短暂报告
`Created`；下一轮协调重复执行首次GPU空闲授权，把同容器自己的计算进程误判为外部冲突，实例
两次进入`ERROR`。Server/Docker故障子阶段均未开始，formal保持FAIL；cleanup、watchdog recovery
和独立post-audit完整恢复基线。

产品提交`e842c01ffbe011cda45c6b0e4447e5bea95288ac`在成功start后持久化manifest
`last_observed_state=starting`。同一owned容器的Docker状态若暂时滞留`Created`，后续协调只继续
观察而不重复GPU门或start；真正start失败仍保留`created`并按原路径重试。新回归、30项reconciler
测试、workspace 216项测试、格式和Clippy通过；M7-E.3 `PRODUCT_COMMIT`及preflight定向测试已推进。
下一步在包含本记录的新治理HEAD运行全新preflight/injection attempt 12；通过后formal attempt 6
仍须新的明确维护授权，M7-F未授权。

治理HEAD`cd24ac93e218c09de9bb2fe70d2cfff4e21647fa`上的preflight/injection attempt 12
通过后，用户明确授权formal attempt 6。唯一GPU0 workload达到健康`RUNNING`；Server代理70秒
故障及恢复屏障、Docker代理20秒故障及恢复屏障、完整连接证据和三轮幂等全部通过。全程保持同一
实例46、容器`a9eab8be38788148a8f8e7dec4cfc1b2049249262da4a993a10cd97fda01b332`、端口
40000、spec、ownership和restart count 0，ModelInstance watch只见`RUNNING`，Docker生命周期
事件为零，直连与Server-only推理连续。GPU0为唯一容器请求设备，GPU1外部任务只观测且前后不变。

formal、watchdog和独立post-audit分别为PASS/cleanup_ok=1、PASS/recovery_ok=1和
PASS/recovery_baseline=restored；同一Python Worker和三个健康端点恢复，本实验Server资源、Rust
容器/进程、代理、socket、端口和GPU0计算进程归零。当前为`ready_for_review`：只有用户接受报告
后才能退役API Key ID 25、`m7e3-operator` Context和operator token并把M7-E.3标记为`accepted`。
M7-F仍未授权。

用户随后接受attempt 6报告。API Key ID 25删除返回200，原token随后返回401；
`m7e3-operator` Context和operator token文件已删除，Cluster registration token、persisted Worker
token和其他Context保持不变。32个0600文件、0 symlink的退役证据及独立服务/残留审计通过，
manifest文件SHA-256为`22e1d453bc4d1a0dd1b43c129ef7b4af450cd92b2f4b8b11d6bd43ff0a2e5161`。
M7-E.3现为`accepted`；下一项只允许讨论和冻结M7-F双GPU TP=2阶段，真实窗口仍须独立授权。

用户随后接受M7-F方案。产品契约固定为Managed同一Worker 1～2张严格有序GPU、TP等于GPU数量，
并让WorkloadSpec/spec hash/manifest/Docker DeviceRequests/vLLM命令共享同一GPU顺序；Lab继续
限制为单GPU。正式输入固定Qwen2.5-0.5B、Runner、GPU0/GPU1、TP=2、max length 2048、GPU memory
0.5、dtype auto和eager。M7-F依次执行F.1离线实现、F.2离线质量门、F.3独立授权的凭据/只读
preflight、F.4再次独立授权的双GPU窗口和F.5审阅/退役。当前只授权F.1，不授权真实服务或GPU操作。

M7-F.1产品实现和M7-F.2离线质量门已经由用户验收并标记为`accepted`。Managed的1～2张严格递增
GPU assignment已贯通CLI、WorkloadSpec/spec hash、planner、调度前置条件、Docker DeviceRequests
和vLLM TP命令；Lab仍为单GPU。90上格式、223项workspace测试、Clippy `-D warnings`及locked/
offline build全部通过，测试只使用fake边界。下一步只讨论并冻结M7-F.3凭据与只读preflight；
实际创建凭据和运行preflight仍需单独授权，M7-F.4真实双GPU窗口也仍未授权。

治理HEAD`c5ae5e3c52d1cae0c2da37cb8ca88841d4891e62`上的M7-F preflight/injection attempt 5
通过后，获授权的formal attempt 1完成双GPU TP=2唯一workload、完整状态链、Server-only推理/日志、
三轮幂等和精确cleanup，formal与watchdog均为PASS。独立post-audit attempt 3在语义不变的awk
局部变量兼容修复后通过，固定Python Worker、三端点、Server资源、Rust容器/进程/端口和双GPU均
恢复基线。M7-F当前为`ready_for_review`；下一步只允许用户审阅，接受后退役API Key ID 26、
`m7f-operator` Context和阶段token并证明旧token返回401，随后才能标记`accepted`。不得自动进入M8。

用户已接受M7-F报告。API Key ID 26删除后旧token返回401，`m7f-operator` Context和阶段token
文件已精确删除；管理、Cluster registration和persisted Worker三类保留凭据及其他Context保持不变。
27个0600文件、0 symlink的退役证据完成清单复算、秘密扫描和独立状态审计，manifest文件SHA-256
为`75602c50d11aa578c6d7888654ec869f73996bafeac6b73295b406a0c96b7653`。M7-F现为
`accepted`，M7宿主机Worker阶段完成；下一步只讨论和冻结M8容器化Worker，不自动授权真实部署。

## 2026-11-24 模型路径兼容修订

在继续容器化之前，先把Rust Worker的本地模型路径语义对齐原Python Worker。产品配置、CLI和
环境变量统一删除模型根目录：不再接受`--model-root`、YAML `model_roots`或
`GPUSTACK_RS_MODEL_ROOTS`。旧CLI参数由Clap明确拒绝，旧YAML字段由`deny_unknown_fields`明确
拒绝，避免表面接受但不生效。

Managed ModelFile、Managed workload planner、Worker文件API和Lab统一接受Worker进程可见的现存
绝对路径，解析symlink后使用canonical path。继续保留绝对路径/规范化、存在性、目标类型、完整
分片、递归大小与溢出、配置basename和16 MiB上限、GPU门以及vLLM只读bind mount。`file-exists`
继续允许查询尚不存在的绝对目标并返回false。容器化Worker不会自动暴露宿主机文件系统；部署者
必须把要使用的模型路径以相同绝对路径映射进Worker容器。

执行顺序固定为：离线实现与回归测试、OpenAPI再生成、90上无`model_root`配置验证、90上真实
`/opt/models/Qwen--Qwen3.8-27B-FP8`只读路径门、提交推送。真实vLLM部署仍是独立运行门，不与本次
配置兼容修订混在同一写窗口。

离线实现、OpenAPI再生成、90上无根目录配置验证和真实`/opt/models`只读可见性门均已通过，产品
提交为`0b5e7a6a`。本检查点不启动容器或占用GPU；下一步是在独立运行门中使用该路径重新部署模型，
验证Server到Worker、ModelFile和vLLM的完整链路。

独立运行门已经完成。旧Worker进程首先真实复现Instance 91的`local model path escapes the
configured model roots`；切换到`0b5e7a6a`后路径错误消失，并暴露Server实际下发的三个尚未支持的
常用vLLM参数。产品提交`b323bbfa`以严格值域支持`--kv-cache-dtype`、`--max-num-seqs`和
`--enable-prefix-caching`，未知或Worker控制的参数仍fail closed。

90上的Worker 22最终运行`b323bbfa`，Model 20、ModelFile 18和Instance 91使用固定Runner、
`/opt/models/Qwen--Qwen3.8-27B-FP8`和GPU0完成`error -> starting -> running`。Worker代理推理返回
HTTP 200及`OK`，GPU1未使用。临时maintenance已关闭，Worker恢复ready，目标模型继续运行供用户
审阅。本门为`ready_for_review`；接受后才把结果标记为accepted并继续后续容器化阶段。

## 2026-11-24 vLLM参数分层解析与安全透传

在D319证明三个真实参数可运行后，把Managed参数兼容从逐项allowlist收敛为两层契约：Worker拥有的
资源与安全参数继续由Rust结构化解析、校验并生成规范命令；其他合法vLLM参数按原Python Worker的
argv语义透明传递。透明层必须保留参数顺序、重复项和多值，兼容`--key=value`、`--key value`、
粘贴命令、引号、行继续符及内联JSON。保护列表同时覆盖横线与下划线别名，防止通过别名覆盖模型、
监听、GPU/并行、下载目录、凭据、TLS或配置文件边界。

实现门包含：引入已在lockfile中的`shlex`直接依赖；在`VllmOptions`增加空值不序列化的
`extra_argv`；对通用argv执行语法和保护列表验证；增加Python兼容形状、顺序/重复/多值、JSON、
行继续符、孤立值、保护参数及旧manifest形状回归。接受门为Rustfmt、全workspace离线测试和
all-targets Clippy `-D warnings`全部通过，且本地与90源码哈希一致。

运行回归只验证升级安全，不通过改动用户Model来制造新的通用参数：在maintenance和旧二进制回滚
保护下，用相同argv热替换Worker；要求新进程恢复相同Worker身份，并在稳定窗口内保持同一Instance、
容器ID、启动时间、restart count和spec hash，推理仍成功。该门证明空`extra_argv`不会重建已有
vLLM；通用参数实际传递由离线命令构造测试证明，未来遇到真实新参数时再补端到端样本。

产品提交`c0ee0c1a`已完成实现和90运行验证，用户于2026-11-25审阅后接受，本阶段状态为
`accepted`。它不把宿主机进程验证提升为Worker容器化证据；M8真实容器部署按用户要求继续暂停，
下一步先讨论新的独立问题。

## 2026-11-24 M8-EMB方案冻结

用户接受在M8-B前实现文本embedding。漂移审计以最新分支HEAD
`981594fa9ae6d9f4bdd64eb3104c151010a87ed3`为准：公开启动入口仍只有普通`worker run`，Worker API
目前只代理chat/completion，CLI也尚无embeddings；与此同时D320已经提供安全通用vLLM argv透传。
因此原讨论中“为`--runner=pooling`扩展专用解析器”的实现细节被最新事实取代，正式方案固定为复用
`extra_argv`并增加embedding专用回归，其余范围、接口与验收标准不变。

M8-EMB.0现为`accepted`。当前停止位置为`M8-EMB.1 ready_to_implement`：下一步只允许实现Model
categories和部署CLI契约及其离线测试；不得在本授权下连接真实Server、启动Worker/vLLM、创建或
删除Server资源、操作Docker或占用GPU。M8-EMB.1完成后必须先交付详细实现与验证报告，用户接受后
才进入M8-EMB.2。

M8-EMB.1产品提交`6f90926baa251063829b732883cf2b9ed46ce4c7`为`ModelPublic`增加默认空数组且
保留未知字符串的`categories`，为`ModelCreate`增加空值不发送的同名字段，并在CLI加入唯一首版值
`model deploy --category embedding`。显式embedding部署发送`["embedding"]`；未指定category的
旧LLM部署继续省略该JSON字段，因此保持既有请求形状。Worker reconciler只补齐测试构造字段，未改
运行时、readiness、状态机或Docker行为。

90固定Rust 1.99.1环境中的Rustfmt、client契约8项、CLI deploy定向4项、workspace 248项测试、
all-targets Clippy `-D warnings`和locked/offline build全部通过；真实CLI help只显示可选category且
唯一值为embedding，`worker run`继续拒绝四个历史模式参数。本门没有网络业务请求、Server写入、
Worker/vLLM进程、Docker或GPU操作。当前为`M8-EMB.1 ready_for_review`；用户接受详细报告后才能
进入M8-EMB.2 pooling argv专用回归。

用户已接受M8-EMB.1实现报告并修订EMB.2的公开语义：`--category embedding`只声明GPUStack控制面
用途，不再暗中强制vLLM runner；新增独立`--runner auto|pooling`，默认auto并保持当前无runner参数
请求形状，只有显式pooling才下发`--runner=pooling`。M8-EMB.1现为`accepted`，M8-EMB.2为
`ready_to_implement`；本授权仍仅限离线代码、fixture和测试。

M8-EMB.2产品提交`a20abc39919b21cfa052db37135e987bc81dce67`为`model deploy`增加独立的
`--runner auto|pooling`。默认auto不生成任何runner后端参数，保持既有LLM及自动检测模型的请求
形状；只有显式pooling才按原顺序追加`--runner=pooling`。该参数继续经过D320的安全通用argv层，
没有增加第二套Worker解析器、运行模式、readiness或Docker生命周期。

专用回归证明显式pooling进入Model创建请求、`WorkloadSpec.vllm.extra_argv`、spec hash、容器label、
持久manifest及最终vLLM命令；不支持的runner由Clap在发请求前拒绝。90上的Rustfmt、定向CLI 5项、
Worker贯穿1项、workspace 250项测试、all-targets Clippy `-D warnings`和locked/offline build全部
通过，CLI help与历史Worker模式参数检查也通过。本门没有业务Server请求、Worker/vLLM进程、Docker
或GPU操作。当前为`M8-EMB.2 ready_for_review`；用户接受详细报告后才进入M8-EMB.3 Worker
`POST /v1/embeddings`接口实现。

用户已接受M8-EMB.2的显式runner契约、贯穿证据与250项workspace回归，产品提交`a20abc39`及
治理提交`78c4c592`标记为`accepted`。M8-EMB.3现为`ready_to_implement`：只在既有生产
`inference_routes`、同源OpenAPI和Worker API指南中增加`POST /v1/embeddings`，并补认证、目标
路由、请求/响应、header和错误边界的离线回归。不得增加embedding专用runtime/readiness，也不得
在本授权下连接业务Server、启动Worker/vLLM、操作Docker或使用GPU。

M8-EMB.3产品提交`0214c8717bd25b887cf9ca48cb05a27de42d9880`已把
`POST /v1/embeddings`注册到既有生产`inference_routes`。新入口只选择固定上游路径，认证、
ModelInstance destination解析、健康route table、16 MiB请求上限、敏感与hop-by-hop header清理、
上游状态/body透传均继续由同一个`proxy_managed_inference`拥有；没有解析或变换向量，也没有新增
runtime、readiness或Worker启动模式。

同源OpenAPI和静态3.1 artifact已加入embedding操作，声明JSON请求/响应、双凭据认证及
`200/400/401/404/413/500/502`边界；Worker API、架构和协议指南同步更新。路由级回归证明未认证、
缺失目标、未知实例及超限请求不会到达上游，合法字符串数组请求和float响应逐字节透传，内部凭据
与destination header被删除。90上的Rustfmt、OpenAPI漂移门、workspace 252项测试、all-targets
Clippy `-D warnings`和locked/offline build全部通过。本门无业务Server、Worker/vLLM、Docker或GPU
操作，当前为`M8-EMB.3 ready_for_review`；用户接受后才进入M8-EMB.4 Server client与CLI实现。

用户已接受M8-EMB.3的Worker路由、认证/代理边界、OpenAPI和252项workspace回归，产品提交
`0214c871`及治理提交`5a4c750a`标记为`accepted`。M8-EMB.4现为`ready_to_implement`：只增加
非流式Server `POST /v1/embeddings` client和
`inference embeddings --model --input [--input ...] [--encoding-format float|base64]`。JSON输出保留
完整响应，table输出只显示model、index、维度、编码、usage和有限预览；命令只调用active Context
的Server，不连接Worker或实例端口。本授权仍不包含真实Server、Worker/vLLM、Docker或GPU操作。

M8-EMB.4产品提交`92184388070f961e8bbc1fbed4a3ec3c84691829`已在既有Server client增加
非流式`POST /v1/embeddings`，并把`inference embeddings`接入active Context。单个`--input`
序列化为字符串，重复输入序列化为数组；未指定`--encoding-format`时不发送该字段。JSON模式保留
完整响应，table模式只输出model、usage、index、维度、编码和有界预览；base64维度按标准编码的
float32字节数计算，没有引入新依赖或Worker直连路径。

90上的Rustfmt、client与CLI定向回归、workspace 256项测试、all-targets Clippy `-D warnings`和
locked/offline build全部通过；认证URL、请求JSON、float/base64响应、错误脱敏和参数前置拒绝均有
离线回归。本门没有连接业务Server、启动Worker/vLLM、操作Docker或使用GPU。当前为
`M8-EMB.4 ready_for_review`；用户接受详细报告后才进入M8-EMB.5聚合离线质量门，M8-B和真实环境
验证继续暂停。

用户已接受M8-EMB.4的Server client、CLI请求/输出契约、错误脱敏与256项workspace回归，产品提交
`92184388`及治理提交`6d7841cd`标记为`accepted`。M8-EMB.5现为`ready_to_run`：不修改产品代码，
只在同一固定HEAD执行workspace Rustfmt、locked/offline test与build、all-targets Clippy
`-D warnings`、OpenAPI漂移和`git diff --check`，并审计category、runner、Worker路由、Server
client/CLI及chat/completion回归仍同时存在。该门仍禁止连接业务Server、启动Worker/vLLM、操作
Docker或使用GPU；通过后先交付汇总报告，用户接受后才讨论M8-EMB.6真实兼容验证。

M8-EMB.5已在固定治理HEAD`6cbb082e818debbbfa818ea98b924c28ee8fc4d9`完成。90上的
Rustfmt、`git diff --check`、locked/offline workspace 256项测试、all-targets Clippy
`-D warnings`及locked/offline build全部通过；同一测试集明确覆盖category默认兼容、显式pooling
贯穿、Worker embeddings认证/路由/OpenAPI、Server client/CLI float与base64，以及既有
chat/completion路径。构建后源码HEAD和工作树未变化，四个历史Worker模式参数继续不存在。

本门没有产品代码变更，也没有连接业务Server、启动Worker/vLLM、操作Docker或使用GPU。当前为
`M8-EMB.5 ready_for_review`；用户接受汇总报告后才能把EMB.5标记为`accepted`，下一步仅允许讨论
和冻结M8-EMB.6 Python Server/GPU0兼容验证，真实运行仍须独立授权。

用户已接受M8-EMB.5的256项聚合回归、OpenAPI漂移、Clippy和离线构建结果，固定质量门标记为
`accepted`。M8-EMB.6现为`discussion_pending`：只允许冻结模型、Runner、独立Python Server Worker
身份、GPU0维护与恢复、凭据、watchdog、cleanup和post-audit方案，不授权下载模型、停止现有
106 Worker或容器、创建Server资源、启动实验Worker/vLLM或使用GPU。

进入讨论时的只读现场与原假设存在重要差异：GPU0由连接106 Rust Server的统一Worker及其Instance
95占用，GPU1为外部任务占用，90上没有可复用的小型embedding模型缓存。任何临时释放GPU0并恢复
106 workload的方案都属于显式维护边界修订，必须由用户选择并单独授权；不得以EMB.5验收替代。

用户已接受D325分段兼容方案并只授权M8-EMB.6A。固定模型为
`BAAI/bge-small-zh-v1.5@7999e1d3359715c523056ef9478215996d62a620`，只选择11个运行必需文件，
以逐文件SHA-256、96,378,336总字节、512维和CLS pooling元数据固定；目标目录为
`/home/wujiaxing2/.local/share/gpustack-rust-worker/models/bge-small-zh-v1.5-7999e1d`。
`rust/scripts/m8emb6/`提供模型原子安装、preflight、一次性授权执行器、watchdog、精确cleanup、独立
post-audit和离线self-test；完整协议见`rust/docs/m8emb6-python-server-compatibility.md`。

M8-EMB.6A只允许提交上述工具和fixture、安装只读模型并运行静态/离线检查。它不授权创建Context、
API Key、Worker或Model，不授权停止现有进程/容器、执行Docker写操作或使用GPU。准备完成后状态只能
进入`ready_for_review`；M8-EMB.6B凭据与只读preflight、M8-EMB.6C正式维护窗口和M8-EMB.6D凭据
退役均须分别授权。

M8-EMB.6A工具提交`b01a7829099fe771e0729a758600be0b39796680`及精确清理修复提交
`01162a57a10def01f14d467aa7533ee83bf20980`和只读模型已完成复验，状态为`ready_for_review`。但
复验后的只读漂移审计发现D325现场前提已经失效：GPU0现由宿主机外部Python
任务占用，GPU1运行106管理的Rust Instance 101，原Instance 95容器已不存在。该变化不否定无GPU
副作用的EMB.6A结果，但使现有preflight中“GPU0上唯一106 Rust容器”和后续停止/恢复95的协议不可
执行。最终EMB.6A证据固定在`01162a57`；M8-EMB.6B暂时保持`intentional_change_pending`。必须先
与用户修订隔离和维护方案，不得直接
使用现有正式executor，也不得操作GPU0外部进程或GPU1 Instance 101。

D326将EMB.6真实执行主机迁移到106：兼容目标仍是90 Python Server，106负责最新Rust Worker、
固定BGE模型和唯一GPU0。106直接在既有target构建最新二进制，不再备份或恢复旧Worker程序；窗口
结束复用原data/token/identity运行最新Worker，并恢复原Model 21、Instance 87和同一容器身份。
旧`rust/scripts/m8emb6/`只保留历史证据，正式门改用106专用手册和工具。下一步完成模型/凭据准备、
只读preflight和证据封存，状态最多进入`ready_for_maintenance_authorization`；未取得独立维护授权前
不得停止106 Worker或容器、改变maintenance或启动BGE vLLM。

106专用工具现已实现：Shell只负责固定环境与参数，Python标准库runtime负责带token文件的API、
精确进程/容器身份、一次性授权、正式部署/推理、幂等cleanup和独立post-audit，不依赖sudo或jq。
固定BGE模型已原子安装为0555/0444；Python operator、Cluster registration、106 operator引用和
隔离Context均为0600单硬链接。候选HEAD`7c0769df`的7组自测、只读preflight和缺失授权拒绝均
通过；记录提交后必须在最终HEAD重跑preflight并只使用新manifest申请维护窗口。

M8-EMB.6C-106最终在工具HEAD`668bf92b`通过：Model 39、Instance 59和唯一GPU0容器完成embedding
部署，Server/Worker两条路径、float/base64、table及三次幂等请求全部通过；formal、cleanup和独立
post-audit均为PASS。实验资源归零，原Worker 17、Model 21、Instance 87、同一容器/镜像/spec
hash/GPU UUID和maintenance=false均恢复，恢复进程运行`668bf92b`二进制。

用户接受详细报告后，106上的实验专用operator token副本、registration token副本、隔离Context
和一次性授权输入已删除；本阶段未新建90 Server API Key，90共享原始凭据保持不变。退役后两端
Server、106 Worker及原Qwen模型健康，固定BGE模型与证据链保留。M8-EMB.6现为`accepted`；下一步
只允许讨论EMB.7，不自动授权真实运行或M8-B。

M8-EMB.7当前为`waiting_on_rust_server_embedding_interface`。2026-11-25只读基线看到106 Rust
Server仍处于接口开发期间；用户确认Server开发方正在实现新的`POST /v1/embeddings`，要求等待其
完成后再测试。开发期间的路由和进程状态不作为最终兼容结论。恢复本阶段前必须先取得已部署的
Rust Server commit/版本并重新冻结OpenAPI、认证和路由基线；在此之前不得准备阶段凭据、创建模型、
改变maintenance、操作Docker或使用GPU。

开发方部署新接口后，用户明确允许不以OpenAPI缺失和无凭据不存在模型先返回404阻断本次功能
验证。现成Model 17经Rust CLI调用Rust Server完成float/base64、双输入和三次重复embedding请求，
均返回2048维；该模型运行在Worker 24，只证明Server新接口的解析、选择和转发能力。

随后以独立0600 Context、30分钟精确删除watchdog和固定BGE模型尝试最终Rust Worker链。Model 23
正确保存`categories=["embedding"]`、Worker 17/GPU0 selector、pooling和低显存参数，但管理API Key
的list和watch均未显示目标ModelInstance。当时缺少数据库快照和Server日志，因此原
`server_did_not_create_model_instance`归因已撤销；`page=-1`只取消分页，不取消租户过滤。

开发者在隔离环境、现场数据对账和106线上Model 24/Instance 111三条路径验证副本控制器可创建
普通及embedding实例。项目随后创建Model 25独立复核：数据库约0.96秒后出现Instance 112，而
同一Key的list仍为0且watch无事件，确认Model/Instance归属owner 1与Key principal 4的查询上下文
不一致会造成假阴性。Instance 112继续推进至Worker并因原Qwen仍占用GPU0而按预期进入error，说明
低显存比例不绕过GPU计算进程排他门。Model 25/Instance 112、Context和watchdog已精确清理，原现场
全部健康。

开发者已构建并重启新Server进程PID 1186032。无GPU可见性复验在Model创建阶段返回HTTP 403：
所选Cluster不属于当前organization。数据库确认Default Cluster属于ORG principal 1，Key 32属于
admin USER principal 4，且membership和cluster_access均为空。新实现阻止了跨组织错误创建，但尚未
提供平台管理员管理Default Cluster的授权路径；Cluster registration和Worker SYSTEM token也不能
替代，它们访问ModelInstance返回401。

M8-EMB.7现为`waiting_on_rust_server_admin_cluster_authorization`。Server须明确采用平台admin覆盖、
Default ORG membership或显式cluster_access之一，并让同一管理Key通过Model创建、Instance list、
watch和CLI status无GPU门，之后才进入`ready_for_isolated_maintenance_authorization`。最终链继续
复用M8-EMB.6的精确封存、maintenance、实验Worker、watchdog和幂等恢复机制；授权语义未闭环或未
取得新的明确维护授权时都不得停止原Worker或容器。

用户接受D333临时绕过，允许使用短期管理员Web session继续非计分运行时诊断。先由
`rust/scripts/m8emb7_106/prepare-admin-session.sh`在106终端隐藏读取用户名和密码，通过
`POST /auth/login`生成0600 cookie jar，并分别验证cookie与Bearer JWT访问Model和ModelInstance。
若Bearer兼容则Rust CLI使用隔离session token Context；否则控制面只使用受保护cookie HTTP工具。
该绕过不改变D332状态、不直接修改数据库、不使用SYSTEM token冒充管理员；正式GPU窗口仍须另行
授权，结束后必须删除cookie、token、Context和一次性授权材料。

管理员session探测已完成：cookie读取Model和ModelInstance均返回200，而同session JWT作为Bearer
访问两接口均返回401。因此D334固定为cookie HTTP控制面，不创建session JWT CLI Context。两次无
GPU唯一Model诊断已证明cookie能创建Model并通过list/watch看到同一Instance；Instance按当前GPU0
占用保护在`scheduled/error`边界停止，资源均已精确清理，结果只用于鉴权和可见性，不作为运行时
评分。

提交`89abc73620cf391977f28cccf2c523cd74eff401`新增M8-EMB.7-106专用preflight、executor、
watchdog、cleanup、post-audit和self-test，并把旧M8-EMB.6-106阶段字符串抽成默认不变的模块常量，
供新模块实例安全覆盖。106提交工作树上旧7组回归和新5组自测均通过。下一步只允许在最终治理
HEAD运行无服务写入的preflight并封存恢复计划；preflight通过后状态最多进入
`ready_for_cookie_runtime_maintenance_authorization`。未取得绑定该HEAD和manifest的新授权前，
不得切换maintenance、停止原Worker/容器、创建运行时Model或使用GPU0。

修复Evidence runner仓库绑定后的只读preflight attempt 2已在`d706c32c`通过全部七组门，独立
manifest复核和运行后外部不变量也通过。因为记录该结果会产生新的仅文档治理HEAD，attempt 2仅作
有效准备证据，不直接用于一次性授权。下一步在最终HEAD以全新目录重跑同一preflight；若源码、
cookie、进程、容器、Server资源或GPU任一漂移则失败关闭，只有最终manifest才可进入维护授权门。

最终preflight attempt 3通过后执行的cookie runtime attempt 1在BGE容器到达running时，因Rust
Server只产生`pending→scheduled→initializing→starting→running`、缺少Server拥有的`analyzing`
和`downloading`而按完整状态契约FAIL，未进入embedding推理评分。随后又确认Rust Server忽略
ModelFile `worker_id`过滤、缺少DELETE，并在删除实验Worker后遗留孤儿ModelFile。原现场已通过
精确容器/Worker恢复、单行数据库补救和第二次独立post-audit完整恢复。

用户已接受D335的Worker运行时诊断旁路，同时保持Server七状态兼容门不变。下一次诊断必须同时输出
两条结论：Worker核心链`pending→scheduled→initializing→starting→running`完整才可继续推理；若
仅缺少Server拥有的`analyzing/downloading`，Server契约记FAIL但不阻断Worker embedding评分，任何
其他状态差异仍阻断。cleanup先走公开ModelFile DELETE，只有精确405时才允许对冻结的PostgreSQL
容器执行无引用、全identity匹配、单行事务兜底，并由独立post-audit复核API和数据库零残留。

工具提交`dbfd1d15`已在106临时快照和正式工作树通过旧七组与新六组self-test，历史attempt 1及
两份Server缺陷报告保持不变。治理HEAD`8f4415dc`的八组只读preflight attempt 1及独立复核已
PASS；记录该结果会产生新的仅文档HEAD，因此下一步同步新HEAD并在全新目录重跑同一preflight。
最终manifest通过后仅进入`ready_for_worker_embedding_diagnostic_authorization`。真实maintenance、
原Worker/容器停止、实验Model/Instance/ModelFile、数据库写入和GPU0仍须绑定最终HEAD与manifest
的全新明确授权。

治理HEAD`7d34ecc8`的最终preflight attempt 2通过并获用户授权，但formal attempt 2在实验Worker
注册后因创建Model返回409停止，未创建Model/Instance/ModelFile/vLLM或进入推理；正常cleanup、
watchdog和独立post-audit完整恢复原现场。数据库确认历史Model 28软删除后仍占用原实验名称，属于
harness资源身份冲突而非Worker失败。D336把下一次名称固定为
`m8emb7-bge-small-zh-106-attempt3`，并在preflight增加活动及软删除同名行总数必须为0的只读门。
修复提交`db8ee543`已通过两套离线self-test。下一步同步最终治理HEAD并重新运行只读preflight；
formal attempt 3仍须新的明确授权。

治理HEAD`a1ff36ad`的formal attempt 3随后创建Worker 420、Model 29、Instance 117、ModelFile 24和
唯一GPU0 pooling容器，Worker五状态核心链PASS，Server仍缺`analyzing/downloading`；工具在推理前
把真实`--max-model-len 512`拆分argv误判为缺少等号形式。D335精确数据库兜底在ModelFile DELETE
405后成功删除恰好一行，cleanup、watchdog和独立post-audit完整恢复现场。D337固定按语义接受唯一
`--option=value`或`--option value`，目标值仍严格为pooling和512，并在断言前封存inspect。修复提交
`8750a91a`已通过两套self-test。下一步同步治理HEAD、运行全新只读preflight并为formal attempt 4
取得新的明确授权。

由于attempt 3正常cleanup保留软删除Model 29，D338要求attempt 4使用全新冻结名称
`m8emb7-bge-small-zh-106-attempt4`，并继续由数据库preflight证明活动及软删除同名行总计数为0；
不删除历史Model。名称轮换提交`8aa518b6`通过两套self-test，下一步仍是最终只读preflight。

治理HEAD`297e8fe8`的formal attempt 4最终通过Worker embedding诊断：Worker 421、Model 30、
Instance 118、ModelFile 25和唯一GPU0 pooling容器完成核心五状态链、Server float/base64、Worker
直连和三次幂等；cleanup、D335单行数据库兜底和独立post-audit全部PASS，原现场完整恢复。Rust
Server完整七状态契约仍因缺少`analyzing/downloading`保持FAIL。当前为
`worker_diagnostic ready_for_review / server_state_contract FAIL`；用户接受报告后先退役管理员
session材料，再把诊断结论标记为accepted。该结果不授权M8-B或新的真实环境操作。

用户已接受attempt 4报告，管理员session通过logout写回cookie jar后从200变401，cookie文件完成
删除；可选Bearer token不存在，一次性授权已删除。退役证据manifest SHA-256为
`4ece04c7de27133d6df9e5eeb6cea3e04375acdc01b48cea04792f213affde2f`，独立健康与零残留复核PASS。
M8-EMB.7现为`worker_diagnostic accepted / server_state_contract FAIL`。下一步只允许讨论并冻结
Server缺陷复测或后续M8阶段，不自动授权真实操作。

## M8-ACC.5H 海光单DCU Managed vLLM正式门

本门按D355-D356使用106作为编排机、Tailscale连接海光宿主，并把主Docker与实验Docker完全
分离。工具分为`self-test.sh`、`preflight.py`、`watchdog.sh`/`executor.sh`、`cleanup.sh`和
`post-audit.sh`；共享配置固定Runner digest、Qwen2.5-0.5B清单、资源名称、端口、DCU0稳定身份、
远端目录和凭据路径。preflight除源码与凭据门外，还必须离线构建最终Worker、记录二进制SHA和
动态依赖，并封存主daemon容器/镜像清单。任何代码或文档提交都会使旧manifest失效。

正式执行只在新的显式授权后进行：创建唯一Docker Cluster并把registration token直接安装到海光
0600文件；复制冻结二进制，启动无bridge/iptables的隔离dockerd，在`/data`独立data-root按digest
拉取Runner；启动宿主机Rust Worker，通过真实DTK库存注册两张卡但Model selector只允许DCU0。模型
必须经过完整Worker拥有状态序列，容器manifest必须为schema v3/backend DTK/单一稳定ID；inspect
只允许公共KFD/MKFD和一对card/render，HYHAL只读且DCU1不可见。随后执行Server路由、Worker直连、
日志和三次幂等推理。

由于海光网络为硬NAT且只能稳定使用DERP，正式写入前按D358建立唯一SSH control master并完成120秒
只读稳定窗口；连接建立可以有限重试，任何业务写命令不得自动重试。cleanup、watchdog和post-audit
复用或重建同类受保护会话，并在各自证据封存前关闭控制socket。该措施是实验加固，不替代静态UDP
端口映射或Peer Relay等长期网络修复。

formal attempt 2在治理HEAD`3f63569d`完成5次稳定采样并创建Cluster 6，随后于复制
190,817,488字节debug Worker时收到`lost connection`，未注册Worker、未创建Model、未启动Docker
或使用DCU。主cleanup通过并删除Cluster及远端目录；独立post-audit为PASS，主Docker和两张DCU
均保持基线，一次性授权已退役。watchdog的第二次兜底cleanup在主cleanup完成后遇到一次Server
短暂拒绝连接，因此该份兜底证据保持FAIL，不改变独立审计的零残留结论，也不能把formal提升为PASS。

D359把preflight工件改为约18.6 MiB的release二进制，并让formal通过SSH压缩写入隐藏临时文件、
在海光端核对冻结SHA-256后原子发布；复制预算为600秒且业务写入仍不重试。下一步先完成Linux
self-test、workspace门、提交与106同步，再在全新HEAD和证据目录运行只读preflight。formal attempt 3
仍须绑定新HEAD及manifest的独立明确授权。

治理HEAD`a82f2138e3f72d1fed609fece89903c2f7b4f734`的preflight attempt 6随后PASS，release
Worker SHA-256为`71cd8962b3acd1c8e9a541f0573f60cce1e01449f8f42419b5209a52fd8d7f05`。获授权的
formal attempt 3在第一个SSH稳定样本发现海光反向Server health为000，并在全部业务写入前停止；
106本机18091随后同样拒绝连接且Server进程不存在。主cleanup通过，但watchdog cleanup与独立
post-audit因Server离线无法验证API零残留而保持FAIL，一次性授权已退役。当前状态按D360为
`blocked_on_rust_server_recovery`；先恢复原Rust Server部署并完成全新只读门，不能自动重跑formal。

Rust Server随后以原部署恢复18091监听，本机与Tailnet health均为200。治理HEAD`7f968849`的
preflight attempt 7 PASS，manifest SHA-256为
`48c61b52b63894f00132a24d0c4e43c9e093c4d666bcc56f10b79ecd29a2e545`；以该新基线补做的attempt 3
独立恢复审计PASS，manifest SHA-256为
`be2bd5aaedbea8510246c1c035dd917ce80c6ef2652ae5ea051788e44aac80e7`。控制面目标、远端目录、
端口、进程和主Docker均无残留，两张DCU为空闲。当前回到`retry_preflight_pending`：记录提交后在
最终治理HEAD运行最后一次只读preflight，formal attempt 4仍需绑定新manifest的独立授权。

最终HEAD上的preflight attempt 8/9随后均在业务写入前因海光到106的Tailnet Server health超时
STOP；期间106本机Server始终200。重启海光`tailscaled`只能短暂恢复，不能满足formal稳定窗。用户
关闭Tailscale后确认106可达海光物理网络，按D361改用106主动建立的物理SSH反向Server隧道。真实
诊断已证明两方向：DCU loopback 28091经隧道连续3次访问Server为200，106直连DCU 22150/22151
均为200；关闭后所有临时监听、进程、socket和目录归零。下一步完成工具与协议修订的Linux门、
提交同步和新preflight，旧attempt 8/9清单不得用于授权。

物理隧道工具提交`f871fed1`后的preflight attempt 10在`remote_host`安全STOP：Server health已经
200，但海光`sshd`的`GatewayPorts=yes`把请求的loopback TCP远端转发扩成IPv4/IPv6 wildcard两个
监听。该结果不能通过把期望数量从1改为2来接受。D362改用root/0600单链接Unix Socket反向转发；
preflight和正式稳定窗直接访问Socket且要求28091无TCP监听，只有正式Worker启动前才运行哈希固定、
硬编码IPv4 loopback绑定的字节流代理。代理、Worker、隔离Docker和Socket都纳入精确生命周期与
零残留审计。完成两端self-test、workspace门、提交同步和全新attempt 11前，不得请求formal授权。

D362提交`444870ad`的preflight attempt 11证明Unix Socket、Server health和零TCP暴露均正常，
但远端事实门因GNU `stat %F`在海光中文locale输出“套接字”而与英文常量`socket`不匹配并STOP。
Socket和control master已完整清理，未产生业务写入。修复改用Python `lstat`输出语言无关的类型、
数值UID、八进制mode和链接数；新HEAD必须通过两端self-test后使用全新attempt 12，attempt 11不得
用于授权。

修复提交`083e3a2a`的preflight attempt 12通过并绑定formal attempt 4授权。正式120秒稳定窗和
即时DCU/端口/目录门均通过，但第一次Cluster POST返回409：attempt 2已软删除的
`m8acc5h-dtk-cluster-a1`仍占用唯一名称。运行未取得Cluster ID，也未复制二进制、启动Docker、拉取
Runner、注册Worker、创建Model或使用DCU；主cleanup、watchdog cleanup和独立post-audit全部PASS，
一次性授权已退役。D363把下一次Cluster身份固定为`m8acc5h-dtk-cluster-a2`，其他输入和成功标准
不变。下一步完成两端门、提交同步并运行全新preflight attempt 13；formal attempt 5须重新授权。

治理HEAD`0bf2ca42b05a1f08e1048db77cb42127614cbb95`的preflight attempt 13通过，manifest
SHA-256为`dcc27a0004cbd53e063932efc4025c60aef904e097e3a6adc048cbd50855def0`。获授权的
formal attempt 5完成稳定窗、创建Cluster 7、在隔离Docker中拉取固定digest的33.5 GB Runner，并
注册ready Worker 423；Server记录两张DTK设备为空闲。随后启动门错误地从`127.0.0.1`探测只绑定
`192.168.10.15`的Worker端点，导致已运行Worker被判为`FAIL/start_worker`。Model、vLLM容器和
DCU0工作负载均未创建。代理的活动连接又让同一Unix路径在`/proc/net/unix`出现监听和连接两类条目，
旧cleanup按路径总数等于1的断言使主cleanup及watchdog cleanup均停止。

授权范围内的恢复流程按冻结PID停止Worker、隔离Docker和代理，并按Worker 423、Cluster 7及名称
双重核对删除Server资源和全部隔离目录；恢复cleanup manifest SHA-256为
`03462d928dbcc09fa50d435e3c20cf3bc1a87f7648b265056ee22570c0f6b25e`。独立post-audit为PASS，
manifest SHA-256为`b49ea5e19aaae0909a485256bae18c57e017ae6a22e66aadd2a105b9d65f339a`，证明Server、
端口、进程、Socket、目录、主Docker和两张DCU恢复基线；一次性授权已退役。D364把修复限定为真实
Worker IP探针、只统计`SO_ACCEPTCON` Unix监听，以及注册成功但状态未落盘时按完整冻结身份恢复Worker
ID。当前状态为`retry_checkpoint_pending_verification`；新工具HEAD必须重新通过两端self-test和全新
只读preflight，任何下一次formal仍需新的明确授权。

修复提交`bb4b91c7`已在90与106分别通过M8-ACC.5H self-test；仓库级`make lint`在90因未安装
`uv`而未能启动pre-commit，未产生文件变化。preflight attempt 14随后在源码门因非交互SSH未加载
`~/.cargo/env`、找不到`cargo`而安全STOP，只生成source证据。显式加载仓库固定Rust环境后的
attempt 15从头PASS，release Worker SHA-256为
`382679adc1a3845afb992eede386191122cc63c67e155b16222246a89231f9c9`，manifest SHA-256为
`80df6d3a1455d8f756aa22605b7ea395751923bf47fb496d2ab4c03ca05fb701`；Server health、物理SSH
Unix转发、模型10文件/999,602,609字节、Runner linux/amd64 digest、目标端口/进程/目录零残留和
双DCU空闲全部通过。记录提交会再次改变治理HEAD，因此当前状态为`final_preflight_pending`：下一步
只运行新HEAD上的全新只读preflight；即使通过，也不自动授权formal attempt 6。

记录HEAD`06fe830d`上的最终preflight attempt 16在`remote_host`门安全STOP：Server health为200、
Socket元数据正确且SSH master建立/关闭完整通过，但`preflight.py`遗漏D364的新监听算法，仍把同一路径
的一个监听条目和健康请求产生的一个已连接条目合计为2，从而误报反向Socket不可用。该次未进入Docker、
模型或DCU写入，也没有残留。修复只让preflight复用已通过self-test的`SO_ACCEPTCON`监听计数器并增加
静态回归断言，不改变D364协议、身份或成功标准；新HEAD仍须全新只读preflight，formal attempt 6仍未
授权。

修复HEAD`ccc3f6c2`的preflight attempt 17随后PASS，manifest SHA-256为
`bcd364e845241a97bc89a06c20c842c694f791c41502f1ce3a40e334a6c95e74`，证明D364监听修复、
Server health、release工件、模型/Runner、零运行时残留和双DCU空闲均满足门禁。但授权前复核发现
attempt 5已经创建并删除Cluster a2和Worker a1；API零匹配不能排除软删除名称仍占用唯一约束。
D365因此把attempt 6身份轮换为Cluster a3与Worker a2，未创建过的Model a1保持不变。attempt 17因
身份输入已变化而失效，不得用于formal授权；新HEAD必须重新运行全新只读preflight。

治理HEAD`9b090641e0077ace09464f00b4ac3ca42e75bec0`的preflight attempt 18为PASS，manifest
SHA-256为`80bf9645dc60d6297db0c01d24ddbde810147fed4ec64bf52a72f8d0af42b73f`。获授权的formal
attempt 6创建Cluster 8、Worker 424、Model 33与Instance 123；Worker上报两张DTK设备，Instance
完成pending、scheduled、initializing并进入starting，唯一容器使用固定Runner和DCU0，但在vLLM
EngineCore初始化阶段以exit code 1退出。Server state_message只保留截断traceback，尚不足以确定
最终Python根因；该attempt固定为`FAIL/wait_instance`，不能提升海光为`runnable`。

原cleanup先删除Model，使Worker按权威删除清除serve日志和失败容器；随后又在停止loopback代理前
要求28091零监听，因此主cleanup与watchdog均在`ssh_master`停止。授权内恢复先封存剩余诊断，再按
精确PID停止Worker、隔离dockerd和代理，删除Worker 424、Cluster 8及临时目录；独立post-audit
manifest SHA-256为`57c3097378689c7d5aeb954c69978d8f88ae9cbe26787b7c44c8bdbf808ec832`，证明
Server、主Docker、端口、进程、Socket、临时目录和两张DCU恢复基线，一次性授权已退役。

D366把后续工具修订限定为三点：诊断和运行时停止必须先于Server资源删除；隔离Docker改用只含固定
Runner、零容器的持久专用data-root，缓存命中不再重复pull；下一次软删除安全身份轮换为Cluster a4、
Worker a3和Model a2。该改动不改变模型、Runner digest、DCU0、vLLM参数或成功标准。完成两端
self-test、workspace质量门、提交同步和新只读preflight后，只能进入formal attempt 7授权门，不能
复用attempt 6授权或自动重跑。

D366工具提交`9bf0ebd6`已通过90/106 self-test以及90上的Rust格式和locked/offline workspace检查。
preflight attempt 19因106远端跟踪引用滞后在source门STOP；修复引用后的attempt 20发现隔离dockerd
遗留的`nsfs`挂载和两个固定空目录，在remote_host门STOP。两次均未启动Docker、Worker或DCU。
迟到清理a1/a2均由挂载保护在删除前拒绝；a3确认无目标进程和监听后仅用普通`umount`解除精确
`docker-exec/netns/default`引用，删除两个旧空目录并保留固定Runner持久缓存，manifest SHA-256为
`99aa1a008827a1c4f3be41f5de13766341622c5754b35d757d440c1f5bbf2743`。

同一HEAD上的preflight attempt 21随后PASS，manifest SHA-256为
`868119d3a5eb60ce5ee73e6d31177193dbcaaf4cfd6180fa7bdeeb8650c61333`。由于本记录提交会改变HEAD，
当前状态为`final_preflight_pending`：下一步在同步后的最终治理HEAD运行全新只读preflight；通过后
最多进入`ready_for_maintenance_authorization`，formal attempt 7仍须用户按最终HEAD和manifest重新
明确授权。

最终治理HEAD`84c1447a7547db3311101acc6e1aa75477ce6ed7`的preflight attempt 22通过，manifest
SHA-256为`230b957e4ebaf03646bc40082cc0ff787ed66253a9a33a91ae885de96239b93c`。用户明确授权后的
formal attempt 7创建Cluster 9、Worker 425、Model 34和Instance 124；持久缓存命中固定Runner，
没有重复pull，唯一容器仅注入DCU0。vLLM 0.18.1在0.90秒内完成Qwen2权重加载，随后在KV-cache
内存分析的dummy forward中调用`hcu_rmsnorm_forward_autograd`并返回`HIP error: invalid device
function`，正式结果保持`FAIL/wait_instance`，manifest SHA-256为
`347251d285fcc118b149e09e248f87ce31fec18201b0d386a459352e67d2e3a6`。这证明Rust Worker已经完成
控制面调度、DTK身份传递、容器创建和模型文件交付；失败范围收敛到固定Runner的HCU自定义算子与
Z100L执行环境兼容性，不能把海光提升为`runnable`。

主cleanup和watchdog均先保存了完整容器/Worker/daemon诊断并删除Server资源，但在递归删除
`/run/gpustack-rust-m8acc5h/docker-exec/netns/default`时因唯一`nsfs`挂载收到`EBUSY`；对应manifest
SHA-256分别为`e0c124556b69f00b1263b5e15254cfe3cd2c6b0e9939e07f8230c33431e9539e`和
`4c28f0c56627f55e65d15b79759253d48999b674d1d235383f01ec97025126b2`。授权内恢复先核验该精确挂载
的`net:[...]`/`nsfs`身份，仅用普通`umount`解除后删除固定临时目录；恢复、独立post-audit和授权退役
manifest SHA-256依次为`734824b5e62833a62592db6edc35bc935dc6d17b013a705f88cea0cb3a2ad4a3`、
`fb1626483ea9eb33c0f770f50b77d194e67090c2eb49d0b613de2976334b36d4`和
`762d2af3a6f3a433fbc1f1b4428e3563fb16524b005142129e2a150232dc2fc2`，均PASS。Server资源、主
Docker、端口、进程、临时目录和两张DCU全部恢复基线，持久Runner缓存保留且零容器。

D367把cleanup补齐为精确、普通的Docker namespace unmount，并把阶段停止位置改为
`runner_compatibility_decision_pending`。下一步不是直接运行attempt 8，而是选择厂商支持Z100L的
Runner或构建可审计镜像，先在隔离诊断中验证RMSNorm/模型健康，再修订digest和协议并重新走完整
preflight与授权。实现提交`ea2b2d23dd1135c65004a550a8cca0bd16710f97`已在90与106通过Python
语法和M8-ACC.5H self-test，90上的Rust格式和locked/offline workspace检查也通过；两端同步且
工作树干净，验证过程未启动任何运行时资源。

D368固定首个Z100L候选，不直接重跑Managed attempt 8。基础镜像使用海光机主Docker中已经存在的
DTK 26.04/vLLM 0.21.0精确image ID和RepoDigest；gfx906 Triton wheel与`sitecustomize.py`按
SHA-256冻结，并明确标为社区诊断输入。工具目录`rust/scripts/m8acc5h_z100l_106/`提供只读
preflight、授权执行器、watchdog、精确cleanup、post-audit和三类容器内probe。顺序固定为无卡
元数据、Torch/Triton、RMSNorm数值对照和Qwen2.5-0.5B端到端推理；前一层失败不得进入后一层。

真实诊断只允许DCU0的`/dev/kfd`、`/dev/mkfd`、`card1`和`renderD128`，容器必须看不到DCU1
的`card2`与`renderD129`。主Docker只读`inspect/save`，所有容器和候选镜像进入独立dockerd；
运行根清理、持久镜像缓存、唯一owner label、PID cmdline、普通netns unmount和主Docker ID集合
对照构成恢复门。当前只完成代码、协议和离线self-test，状态为`z100l_diagnostic_preflight_pending`；
同步并在106运行最终HEAD的只读preflight前不得创建容器，preflight通过后仍须用户单独明确授权。

四级诊断通过也不直接修改Runner catalog。下一阶段先把精确基础digest、wheel和补丁烘焙为派生
Runner，记录镜像digest、SBOM、包清单、源码提交和许可审查；再以新digest重新运行Rust Worker
Managed全链。只有Managed状态链、推理、日志、幂等和恢复全部通过，Z100L才从“可探测/可调度”
提升为`runnable`，随后才能实现Server/Worker的自动镜像选择。

治理HEAD`163bb8732edfb22096d28c7e336a727212dc7a7c`上的首轮只读preflight a1已PASS，manifest
文件SHA-256为`3903b937fecffdd3e39f8917a59ec621f13e975e6b44a4b8b29673845041f1a9`；证据目录
权限为0700，全部manifest条目复算通过，106仓库保持干净。由于D369记录会推进HEAD，当前状态改为
`z100l_final_preflight_pending`：同步本记录后的最终治理HEAD并运行全新a2，通过后最多进入真实诊断
授权门，不能复用a1或自动执行容器/DCU阶段。

同步D369时106访问GitHub发生GnuTLS `-110`，交互shell因未启用`errexit`继续在旧HEAD上生成a2；
a2 manifest为`9095abb180e95a04f8c2ede477728aab650b1593c54344034f0e2a84ca22726e`，但其
`expected_head`仍为`163bb8732edfb22096d28c7e336a727212dc7a7c`，固定为superseded且不得授权。
随后使用2728字节、SHA-256为`f848a8c5611f1a76f9207582b0f0f790a700f52853b4276d15e11b7ef6406728`
的最小Git bundle把106快进到D369 HEAD，并运行a3通过；但正式前审计发现执行器缺少授权等待后的
即时环境复核。因此D370先增加`remote_pre_mutation_gate`并验证它严格位于`window_entered`之前；
本轮真实授权不继承，下一步重新运行新HEAD的self-test和只读preflight。

D370加固提交`e3cf9e42f75c1b3f6a023b85747012849fc978e0`同步后，Linux self-test和最终只读
preflight a4通过，a4 manifest为`96aca1ec83fae689f9c64790fa04a49157903d56fb6ef7c26fe82285dcd4ffec`。
用户重新授权的formal a1在即时门读取的镜像、模型、设备、端口、目录、空间和两张DCU值全部正确，
但`hy-smi`分隔线触发`duplicate fact`，结果固定为`FAIL/pre_mutation_gate/window_entered=0`，不能评价
Runner。watchdog cleanup因生成Python转义错误为FAIL；独立post-audit PASS、授权退役且现场零变化。
D371把SMI与键值事实分流，并把生成Bash/内嵌Python语法纳入self-test。下一步仍须新HEAD的同步、
self-test、preflight和新授权，不复用formal a1。

D371提交`54d500daf5c8c27f232c71f21ecf1ab409662c24`同步106后，Linux self-test通过；最终只读
preflight a5为PASS，manifest为`f6e6f4255489d3496643f5516fde6be1b906efeb4b0ee9fb732b011a525c7f34`。
formal a2通过即时门但在`start_docker`因主daemon的`/var/lib/docker/tmp`空间不足停止，四级Runner门
均未开始。精确恢复与post-audit已经通过。D372改为独立daemon按冻结RepoDigest直拉，并修正cleanup
的argv顺序假设；该修订必须重新提交、同步、自测和preflight，formal a2授权不得复用。

D372提交`2169362ad2a592dffd2d394c4bf82239fe86a619`同步后，Linux self-test通过；preflight a6
PASS，manifest为`731c98aa0f5780fbc4fe54c4e4983b4079c243af130abc2ed97fd3b46d1a742b`。formal a3
成功按digest拉取并验证独立镜像，无卡元数据和Torch/Triton通过，但RMSNorm探针在算子执行前因缺少
vLLM当前配置上下文失败；vLLM模型门未开始。D373增加真实配置上下文、生成脚本NUL回归和locale
无关缓存/恢复检查；保留已验证31GB缓存。下一步重新提交、同步、自测和只读preflight，再请求新授权。

D373提交`7f94bdf2ecac48e0f14441f5331b6096ea55c503`同步后，Linux self-test和preflight a7通过，
a7 manifest为`72451f7b446914d006b4405c0e3e4d9c713bdab763dcf21c0064aacc17e6850f`。formal a4在
缓存镜像枚举的短ID/完整ID比较处停止，未启动容器或DCU负载；cleanup和post-audit均PASS。D374改为
`image ls -q --no-trunc`并增加回归断言；再次提交、同步、自测和preflight后才能请求新授权。

D374提交`391552a5112d8224c8eebc249185122b2d19acf0`同步106后，Linux self-test和preflight a8通过，
a8 manifest为`cb8900c0097041e2f75fd301d20f661bd8cf050fbee48d379352a46313193679`。formal a5成功复用
31GB缓存并通过无卡元数据、DCU0 Torch/Triton和独立RMSNorm数值门；Qwen2.5-0.5B权重加载完成后，
`vllm_hcu`的RMSNorm HIP内核在KV cache profile run返回`invalid device function`，vLLM readiness失败。
formal、watchdog cleanup和独立post-audit manifest分别为
`755235242907e20743717c7e5e19b2705120f66bd45122cdfc9bc1401b3f02a1`、
`bcabe6445d74ff7d5e4c4c0463f42ebafdc9e9dbd894663b9524d946e42ccfa5`和
`4fa262d0125078e410ac477c40618f13e808fe423629478e747435ce6aa35318`；恢复全部通过。
D375据此排除当前候选，状态改为`z100l_compatible_kernel_candidate_pending`。下一步不构建派生Runner，
而是选择明确包含Z100L目标架构内核的候选，或重新编译匹配的`vllm_hcu`后从D368四级门重新验证；
任何新镜像运行仍须新的只读preflight和独立授权。

D376选择SourceFind的DTK 25.04.1/vLLM 0.8.5 Z100候选作为第二条低成本验证路径。registry只读核验已经
冻结linux/amd64 manifest digest、config/image ID、28层和6,633,316,596字节压缩层总量；它不在主
Docker中，正式流程只允许独立dockerd按digest拉入全新的`dtk25.04.1-vllm0.8.5-z100l-v085`
缓存。GPUWorks只明确声明Z100，Z100L共享gfx906只能支持“值得验证”，不能提前记为兼容。

候选2禁止沿用候选1的Triton wheel、`sitecustomize.py`和`VLLM_HCU_*`强制配置，直接运行镜像自带
Torch、Triton和vLLM路径。工具继续执行无卡包元数据、单DCU Torch/Triton、公共vLLM RMSNorm数值
对照和Qwen2.5-0.5B健康/模型发现/三次推理；DCU1保持不可见且空闲。运行身份改为独立端口23250、
`z100l-v085`目录/标签/进程模式，旧31GB缓存和D375证据不得覆盖或删除。代码同步106并通过Linux
self-test后，先运行最终HEAD的只读preflight；它只检查registry、模型、设备、空间、主Docker基线和
空闲状态，不拉镜像、不启动容器。preflight通过仍停在授权门；只有用户明确批准，才能拉取6.63GB
压缩镜像并使用DCU0。若候选2失败，再启动已审计的`z100-vllm` gfx906源码构建，不并行扩大变量。

候选2 formal a1在Torch/Triton门返回`unsupported target: 'gfx906'`并按分级协议退出；RMSNorm和模型
门均未执行。D377把后续路线切换为源码构建，不再继续按镜像名称猜测兼容性。构建分为五个独立门：

1. 冻结`sibadaaa/z100-vllm` `gfx906/main`提交`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`、
   Apache-2.0/NOTICE、DTK 26.04基础镜像digest及所有外部wheel SHA-256；复核源码无预置二进制和
   构建脚本不修改宿主系统。
2. 在`/data`独立构建目录和独立Docker data-root中，按`PYTORCH_ROCM_ARCH=gfx906`构建匹配Torch、
   修订Triton 3.6和vLLM 0.11.2扩展。不得使用宿主Python、主Docker未知缓存或未经哈希的依赖。
3. 产出linux/amd64不可变镜像，记录image ID/RepoDigest或OCI digest、完整包清单、扩展ELF/架构审计、
   SBOM、源码提交和构建日志；构建期不映射DCU，因此不需要设备维护窗口。
4. 用新镜像重新执行D368四级门：无卡元数据、DCU0 Torch/Triton、vLLM RMSNorm数值对照和
   Qwen2.5-0.5B健康/模型发现/三次推理，同时证明DCU1不可见且空闲。
5. 四级门通过后才把镜像作为显式Runner输入重新进入Managed完整状态链；该门通过后海光才能从
   `discoverable + schedulable + injection verified`提升为`runnable`。随后才实现D345自动catalog选择。

源码构建预计需要约150GB临时空间和1.5至3小时，必须在构建前单独验证空间、网络、基础digest和
构建缓存边界。构建成功不等于推理通过，推理授权也不能反向扩大到主Docker或DCU1。

D378只读构建预检冻结了实际输入：DTK 26.04基础镜像manifest digest为
`sha256:d1c08bf30382f6d8f49e0ad7130ceb4e3a31484ce4bdd3b1aeb7787b5d2fb14e`，linux/amd64、35层、
压缩层19,074,775,146字节，config digest为
`sha256:7c705c792272632949e3073c5b4e49b7575a991c9fe6fef7efe1ae0ffae6c940`；Torch与vendor Triton
wheel分别为1,215,468,925和120,053,194字节。Triton v3.6.0固定为完整提交
`7c56a5e40f7fd928dfd5c72902d5def0097db73a`，补丁和源码requirements均已哈希。

用户已批准D379空间回收，三个已排除候选缓存的精确路径为：

- `/data/gpustack-rust-worker/image-cache/dtk26.04-vllm0.18.1-e0901159`；
- `/data/gpustack-rust-worker/image-cache/dtk26.04-vllm0.21.0-z100l-d368`；
- `/data/gpustack-rust-worker/image-cache/dtk25.04.1-vllm0.8.5-z100l-v085`。

逐项重新计算后的正确合计为92,400,234,496字节；D378中的合计多计4,096字节，但三个逐项值均未
变化。formal attempt 4在逐目录再次验证规范路径、root所有权、非symlink和零mount后完成删除，主
Docker快照哈希前后一致。`/data`可用空间从161,051,119,616字节增至253,434,241,024字节，实际可用
空间增加92,383,121,408字节，超过220,000,000,000字节门槛。独立post-audit确认三个路径不存在、
源码仍固定在干净提交`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`且没有构建进程。

当前构建门为`source_build_harness_pending`。下一步实现并运行零设备映射的独立源码构建器；不得直接
运行上游会映射`/dev/kfd`和整个`/dev/dri`的`build_triton_gfx906.sh`。构建工具仍须先通过只读
preflight，真实拉取约19.07GB压缩基础镜像和1.5至3小时构建作为单独执行步骤记录。

D380已新增`rust/scripts/m8acc5h_z100l_build_106/`只读工具组。固定输入包括Z100 fork提交、DTK基础
镜像digest/config、Triton提交、九个关键源码文件哈希以及两个厂商wheel的URL和字节数；生成的
Dockerfile显式使用`PYTORCH_ROCM_ARCH=gfx906`，独立dockerd使用专用data-root/exec-root/Socket，
构建计划的设备映射为空。构建期不读取`hy-smi`、不要求DCU空闲，也不映射`/dev/kfd`或`/dev/dri`。

最终只读preflight a2绑定代码HEAD`de1522e0`并PASS：`/data`可用253,434,241,024字节、可用内存
130,640,834,560字节；基础镜像35层/19,074,775,146字节和两个wheel的1,215,468,925/
120,053,194字节均与冻结值一致；三个预留路径、目标进程和目标主Docker容器均为零。其manifest文件
SHA-256为`f5736edb6413b69d451bd55757e5255fb2f006f306d5a1c67553ebc50b91e457`。

当前状态为`source_build_executor_and_dependency_lock_pending`。`requirements/common.txt`仍含范围依赖，
不得让长时间正式构建直接在线解析后就宣称可复现；下一步应先在独立dockerd拉取固定基础digest，
解析并下载wheelhouse、记录逐文件SHA-256和解析报告，再让正式Docker build离线使用该wheelhouse。
基础镜像拉取和依赖锁定会写入约88.5GB展开镜像及依赖缓存，必须作为新的独立执行步骤；a2在本次
治理记录改变HEAD后只保留为工具验证证据，不能直接作为写操作授权依据。

D381已实现依赖锁执行器。联网阶段只在独立dockerd的固定基础镜像中运行解析器，输出pip解析报告并
下载仅含二进制wheel的wheelhouse；工具随后按实际文件生成带SHA-256的
`resolved-requirements.txt`，再用`--network=none`和`--require-hashes`验证完整离线安装。后续长编译
只能消费这份依赖锁，不能重新在线解析。执行器和watchdog均不映射DCU，主Docker仅做前后只读快照；
cleanup只保留身份完整的独立基础镜像缓存，依赖锁未完成时删除不完整输出。

提交`43efea9c`实现执行器，`e47eded9`补强缓存复用、陈旧Socket和异常恢复，`11c5efc2`为registry与
wheel探测增加有界超时。Linux五段self-test与cleanup dry-run均PASS。最终只读preflight a6绑定
HEAD`11c5efc2`并PASS：`/data`可用253,434,241,024字节、可用内存130,496,499,712字节；源码、
固定基础镜像、两个厂商wheel、预留路径和零设备门均一致，manifest文件SHA-256为
`617a3fb701b0595e83c59c79e1b70c277fd33534d96c3eb9d68a4cb0809ba4f7`。

当前状态为`dependency_lock_final_head_preflight_pending`。本次治理提交改变HEAD后，必须同步106、重跑
self-test，并在新HEAD上执行全新的只读preflight；只有该门PASS且用户明确授权固定stage
`M8-ACC.5H-Z100L-gfx906-dependency-lock`，才能启动基础镜像拉取和依赖锁窗口。该授权不包含源码
长编译、DCU诊断或Managed部署；依赖锁成功后仍须单独实现并审核离线源码构建正式执行器。

D382修正主Docker快照的表示层假漂移。formal attempt 1在窗口前门比较原始Docker JSON时，因同一
容器的`Mounts`和`Labels`顺序变化而STOP；`window_entered=false`，授权未消费，远端构建根、缓存和
依赖锁均不存在。使用D357已接受的规范化规则重算后，a7、窗口前和窗口后三份快照完全相等。修复把
记录和字段按稳定身份排序，并规范化`Labels`、`Mounts`、`Networks`和`Ports`集合；容器/镜像增删和
字段值变化仍会失败关闭。旧授权已退役，当前仍为`dependency_lock_final_head_preflight_pending`；
必须以包含D382的最终HEAD重新自测、preflight和授权，不得直接重用attempt 1。

D383记录dependency-lock formal attempt 2。HEAD`45f9d55441242e01b05b0be97eb9ce4d624aa12e`的Linux
self-test和最终只读preflight a8均PASS，a8 manifest文件SHA-256为
`ef2508e9465e64eea1bf4dba63184f730ef5b8926dd46175e1b0cd0deabcb819`。窗口进入后，独立daemon按固定
digest完成基础镜像拉取并保留身份完整的缓存；依赖解析在Torch 2.11和厂商Triton元数据要求的
`torch==2.10.0`之间返回`ResolutionImpossible`，没有生成完整依赖锁，也没有启动源码编译或映射DCU。

上游归档构建结果使用`pip install --no-deps`安装同一厂商Triton wheel，因此修订后的依赖锁把它作为
显式覆盖层：普通依赖继续由pip解析、逐文件哈希并离线复核；厂商Triton单独以
`vendor-overrides.txt`记录原始wheel、METADATA版本、SHA-256和`install_mode=no-deps`，随后在无网络
容器中用`--no-deps --require-hashes`复核。普通解析器若选择任何Triton或wheelhouse与报告不一致仍会
失败关闭，不修改厂商wheel元数据。

attempt 2同时暴露cleanup生成脚本把`tr`参数转义成实际NUL，以及正常停止独立dockerd后遗留自身
`docker-exec/netns/default` mount。执行器现在生成正确的反斜杠序列，只允许卸载精确run root下的
`docker-exec/netns/*`，遇到任何其他mount立即停止；post-audit同时检查run root和构建root下零mount。
人工恢复已按精确PID、可执行文件、完整argv和唯一mount验证后完成，保留基础镜像缓存，`/data`剩余
183,965,609,984字节，主Docker和DCU未变。

当前状态仍为`dependency_lock_final_head_preflight_pending`。必须提交并同步D383修复，在106运行Linux
self-test和独立cleanup恢复验证，再以最终HEAD完成全新只读preflight。仅当该门PASS后，才可在既有
依赖锁授权边界内复用基础镜像缓存重跑formal；仍不得启动源码编译、映射DCU或写入主Docker。

D384来自formal attempt 3的解析事实。D383提交`df5cc6305cff2d89a3515d2bbe5cd5b1cd3a926e`在106的
Linux五段self-test和cleanup-only恢复证明均PASS；最终只读preflight a9也PASS，manifest文件
SHA-256为`82719954f5a152b901090609d059ff2531f7dc60dfc9d5b191b4895ca3e851e5`。attempt 3复用基础
镜像缓存，普通解析器去掉显式厂商Triton后不再发生2.10/2.11冲突，但固定Torch 2.11自身解析出公共
`triton==3.8.0`，并且`timm/torchvision`等传递依赖会再次引用Torch。继续下载不能通过D383的拒绝门，
因此在校验精确隔离daemon、容器名和owner label后主动停止唯一锁容器；formal cleanup、post-audit和
独立watchdog全部PASS，依赖锁仍不存在。

最终锁策略必须保留完整解析报告：解析器继续看到固定Torch，下载其完整闭包；生成器要求报告中Torch
哈希与固定wheel一致，记录并删除解析出的公共Triton归档，然后把固定Torch和厂商Triton同时写入
`vendor-overrides.txt`。其余依赖形成完全展开的`resolved-requirements.txt`。两份锁均通过
`--no-deps --require-hashes`离线安装，因为所有传递依赖已在报告中展开，不能让pip沿Torch、
torchvision或其他包重新求解。lock summary必须保留被丢弃公共Triton的归档、版本和SHA-256审计记录。

当前状态再次回到`dependency_lock_final_head_preflight_pending`。D384实现和回归测试提交后仍需重跑
Linux self-test与最终HEAD只读preflight；通过后可在相同零设备授权边界内执行下一次formal，源码
编译继续排除在外。

D385记录formal attempt 4的artifact复核。D384提交`997b943983b52c7c4f05a8634bbd07a04a9a1187`在106
完成Linux五段self-test，最终只读preflight a10 PASS，manifest文件SHA-256为
`eaed38f2711dec55a388a2187271606963bdc28f82efce57915baf126ea5be76`。formal成功下载152个最终
wheel，生成150个普通包与固定Torch/Triton双覆盖锁；公共Triton 3.8归档已删除，无网络安装复核PASS，
主Docker规范快照前后一致，一次性授权已消费，cleanup、post-audit和watchdog均返回0/PASS。

但最终artifact复核发现`lock-files.sha256`含移动前`.dependency-lock.tmp`绝对路径；最终目录内执行
`sha256sum -c lock-files.sha256`会找不到六个文件。attempt 4因此只接受为依赖解析与离线安装成功证据，
不得作为后续构建输入。修订后在临时目录内生成相对清单，并把最终目录的两级清单复核加入post-audit。
当前不可自校验锁为root所有mode 0700、1,570,069,261字节，完成标记存在，`/data`可用
182,395,170,816字节；退役时必须精确验证这些身份、零进程、零mount和错误清单形态，只删除构建root，
不得删除基础镜像缓存。

当前状态为`dependency_lock_invalid_artifact_retirement_pending`。退役完成后提交并同步D385，重跑Linux
self-test和最终HEAD preflight，再在相同零设备授权边界内生成可在最终目录自校验的依赖锁。源码编译
仍未开始，也不由本步骤授权。

D386完成依赖锁。不可自校验的attempt 4产物已在证据目录
`z100l-invalid-lock-retirement-20261208-a1`中按精确身份退役，manifest文件SHA-256为
`4887ad595f5f13ef275e25f9ef2bcd811e86cb75853f2d6522f6083757fbc004`；主Docker规范快照前后一致，
基础镜像缓存保留。最终工具HEAD`f384a6fdfa4b9ddbbe73bbeab104e05a669b4df0`的Linux五段self-test PASS，
preflight a11 PASS，manifest文件SHA-256为
`1cdf975342b854789b57a57446ecc8658d278543da7b8a2a3976581de4235214`。

formal attempt 5生成最终依赖锁：152个wheel、150个普通包、固定Torch
`2.11.0+das.opt1.dtk2604.2608241728.gfb4aa7`与厂商Triton
`3.6.0+das185.dtk2604.torch2100.2608131719.gb796b1`双覆盖；公共Triton 3.8归档不在最终wheelhouse，
但版本、归档和SHA-256保留在summary。无网络普通锁和覆盖锁安装均PASS。最终目录内相对
`lock-files.sha256` 6项和`wheelhouse.sha256` 152项再次校验PASS，绝对路径为0。artifact为root所有、
mode 0700、1,570,068,859字节，`/data`可用182,395,170,816字节；临时run root、相关进程和授权文件
均不存在，主Docker规范快照前后一致。

当前状态为`source_build_executor_pending`。下一步先实现只消费该wheelhouse的离线源码构建执行器：
构建前重验两级清单、固定源码/Triton提交与基础镜像ID；构建网络必须关闭，设备映射必须为空，输出
不可变镜像、包清单、扩展ELF/gfx906审计、SBOM、许可和完整日志。执行器与只读preflight通过后，
长时间CPU构建仍需独立授权；依赖锁授权不包含构建，更不包含后续DCU诊断。

D387完成离线源码构建执行器。提交`c23aa65d`新增正式编排器、构建专用只读preflight、远端执行程序、
精确cleanup与独立watchdog；后续提交补齐Triton源码镜像标签、稳定构建顺序断言、ELF审计的
`pipefail`语义和目录身份门。Dockerfile先在镜像内重验依赖锁两级清单，再从本地wheelhouse以
`PIP_NO_INDEX=1`、`--no-deps --require-hashes`安装150个普通包及Torch/Triton双覆盖；Triton与vLLM
均使用`--no-build-isolation --no-deps`从受保护context编译。Docker build固定`--network=none`，所有
容器命令不含`--device`、`/dev/kfd`或`/dev/dri`。

构建前准备阶段按固定提交克隆Triton及递归子模块，要求干净工作树，并为Z100 fork与Triton context
分别生成包含安全相对symlink语义的逐文件SHA-256清单。成功artifact还必须包含压缩`docker save`
镜像、image inspect/history、Python包清单、SPDX 2.3 SBOM、LICENSE/NOTICE、ELF文件清单与SHA-256、
ELF头以及gfx906命中集合；所有输出再次汇总为`artifact-files.sha256`并在原子移动后复核。

HEAD`eeafab9f`的Linux六段self-test PASS。未封存的只读现场探测也PASS：`/data`可用
182,395,170,816字节、内存可用130,291,843,072字节；最终依赖锁仍为152个归档/150个普通包，
两级清单可复核，目录mode/owner为`0700/root:root`；独立缓存为`0710/root:root`；构建进程、主Docker
目标容器和三个预留路径均为0，固定Triton提交返回HTTP 200，所有宿主工具存在。探测曾发现目录
`st_nlink`会随正常子目录数量变化，因此最终门只冻结规范路径、非symlink、mode和owner/group，
不把目录硬链接计数误当安全身份。

当前状态为`source_build_final_head_preflight_pending`。D387文档提交改变HEAD后，先推送并同步106，
重跑Linux self-test与全新正式只读preflight；其PASS后仍停在授权门。只有用户明确批准固定stage
`M8-ACC.5H-Z100L-gfx906-offline-source-build`，才能开始Triton源码获取、1.5至3小时CPU编译和压缩
镜像归档；本阶段不使用DCU、不修改主Docker，也不授权后续四级推理诊断。

首次正式preflight a1在`plan`门STOP：构建命令已经由`build_plan.build_command()`生成并通过self-test，
但preflight的证据对象只读取`plan_value()`，未把`build_argv`加入JSON就直接校验该键，触发`KeyError`。
a1未进入credential或remote_host门，没有连接海光机或写入任何远程状态。修复在证据封存前显式加入
dockerd/build argv及可读命令，并增加回归断言；a1证据只保留失败关闭记录，不得复用为授权入口。
状态仍为`source_build_final_head_preflight_pending`，包含本修复的最终HEAD必须重新同步、自测并使用新
证据目录运行a2。

最终HEAD`3807081c`的六段self-test和正式只读preflight a2均PASS；a2证据目录为
`z100l-offline-source-build-preflight-20261208-a2`，manifest文件SHA-256为
`0c97eefb313d2eda01208132462a2bf38dba01124a7944b1c030f783ad25fc9f`。用户批准一次性长编译窗口后，
formal attempt 1重验依赖锁两级清单并进入窗口，但海光直连GitHub的完整Triton Git clone在136秒后
连接超时。独立dockerd尚未启动，源码编译、镜像输出和DCU映射均未发生；formal cleanup和额外
watchdog都PASS，临时context/run/build目录、相关进程和空间全部恢复。

D388将Triton获取改为固定codeload归档。归档URL直接绑定提交，冻结长度6,613,750字节、SHA-256
`8ba190385454224199d1561f0330f88bcf4df5097973fffb9980b82082e1822f`；本机VPN下载与海光无落盘
流式复核结果一致。归档有1,692个条目且没有`.gitmodules`，无需递归submodule。执行器使用有界curl
重试，先验证长度和哈希，再`--strip-components=1`解包并生成context清单；Docker build仍无网络。

当前状态回到`source_build_final_head_preflight_pending`。获取方式变更后，先完成回归测试、文档提交、
推送和106同步，再在新HEAD运行新的正式只读preflight。旧a2和已消费授权只作为attempt 1证据，不得
用于attempt 2；重试仍需新的同stage一次性授权，不使用DCU且不修改主Docker。

D388提交`1f1f8dc3`同步106后，六段self-test与正式preflight a3 PASS，a3 manifest文件SHA-256为
`c17ca86a99fe3514344bc7b41f8372a645058facb4aea5b9d59cc4f671efda0c`。attempt 2在窗口前门比较
主Docker时STOP，`window_entered=false`且授权未消费；规范快照唯一差异是同一容器ID
`1655655c...`的`RunningFor`和`Status`从`3 weeks ago`滚动为`4 weeks ago`，命令、镜像、State、
退出码、挂载及其他字段全部相同。formal cleanup、post-audit、事后主Docker快照和独立watchdog均
返回0/PASS；未连接海光执行构建脚本，归档下载、dockerd和编译均未开始。未消费授权验证0600、
单链接、调用者所有及精确HEAD/stage/preflight后退役。

D389更新主Docker规范化：删除纯展示的`RunningFor`，将`Status`收敛为`Up`加健康状态、
`Exited (exit-code)`或`Restarting (exit-code)`等稳定语义。测试固定相同退出码跨周必须相等，同时
不同退出码必须不等；容器增删及其他字段比较不变。当前仍为
`source_build_final_head_preflight_pending`，必须在包含D389的最终HEAD重跑self-test和正式只读
preflight，再申请attempt 3一次性授权。

D389提交`8a7eb329`同步106后，六段self-test与正式preflight a4 PASS，a4 manifest文件SHA-256为
`3e2fce9b5dcd3e68f34cfd8f7c53a463ce54208288bb0af6cd64a483c5e7ae66`。formal attempt 3进入窗口，
固定Triton归档下载完成且通过6,613,750字节和SHA-256双门，context准备完成，独立dockerd启动并验证
固定基础image ID；Docker CLI随后报告旧路径`/data/gpustack-rust-worker/z100l-source-build/context`
不存在。实际context由执行器创建在`.source-build.tmp/context`，因此未执行任何Dockerfile层或源码
编译。

D390把`build_plan.build_command()`的最后一个参数改为唯一配置值`remote_build_context`，并新增精确
argv断言。attempt 3的cleanup、post-audit、post-main-docker和独立watchdog均PASS；主Docker规范快照
相等，海光临时context、run root和最终build目录均不存在，相关进程为0，`/data`可用
182,395,174,912字节。当前状态回到`source_build_final_head_preflight_pending`；修复提交后必须重跑
self-test、正式只读preflight并取得attempt 4新授权。

D390修复提交`6975a9b4`同步106后，六段self-test和新正式preflight通过，formal attempt 4首次真正进入
Dockerfile中的Triton源码构建。固定补丁成功应用，随后Triton `setup.py`尝试从NVIDIA站点下载
`cuda_nvcc-linux-x86_64-12.8.93-archive.tar.xz`；由于Docker build保持`--network=none`，请求以名称解析
失败停止。该结果证明离线门有效，但也证明D387只冻结Python wheel和Triton源码仍不足以覆盖Triton
自身的编译工具链输入。

D391把Triton提交固定的LLVM工具链纳入受保护context。官方归档冻结为1,234,838,471字节、SHA-256
`7c1a2eb0a80c216f7e44e436e2293cd94bdaded31c1710013b8a4753995227f3`；宿主侧按8 MiB范围并发下载，
逐片验证长度并在合并后验证完整长度和哈希，随后生成LLVM context逐文件清单和许可证据。Dockerfile
通过`TRITON_OFFLINE_BUILD=1`要求所有工具链由context提供，以`LLVM_SYSPATH=/opt/triton-llvm`绑定匹配
LLVM，关闭Proton并把codegen后端限制为AMD。Docker build网络、零设备映射、两级wheel锁和独立
dockerd边界均不改变。

当前状态为`source_build_fix_validation_pending`。先完成生成脚本、格式和self-test验证，再提交、推送并
同步106；最终治理HEAD必须运行新的正式只读preflight。attempt 4授权已消费，不得自动重试；只有新
preflight通过并取得`M8-ACC.5H-Z100L-gfx906-offline-source-build`新的一次性明确授权后，才可运行
attempt 5。该阶段仍不使用DCU，也不授权后续四级推理诊断。

D391提交`11abe759`已推送，106通过增量bundle快进并完成六段self-test。首次preflight a6因bundle
快进没有同时更新`origin/codex/rust-worker`远端跟踪引用，在`source`门以
`STOP/origin reference drifted`失败，未进入凭据或海光现场。用同一SHA-256已校验bundle把远端跟踪
引用快进到相同HEAD后，a7通过；其manifest文件SHA-256为
`b7fefa3f6859172fe3615b48661015fbc4644ac5d8896aa78b7e123c6c247384`。a7只读验证固定LLVM归档HTTP
200和1,234,838,471字节长度、依赖锁、缓存身份、磁盘/内存、零进程/容器、三个预留路径和全部宿主
工具，没有下载归档正文、启动daemon或使用DCU。

当前状态为`source_build_governance_head_preflight_pending`。记录a6/a7会产生新的治理HEAD；提交、推送
并同步106后重跑self-test及最终只读a8。只有a8绑定最终HEAD且PASS，状态才可变为
`ready_for_source_build_authorization`；attempt 5仍需用户新的明确授权。

executor无论成功失败都调用精确cleanup；外层watchdog在进程超时或异常退出时使用独立证据目录
再次收敛。cleanup只按运行状态中的ID和名称删除Model、ModelFile、Worker和Cluster，只停止命令行
包含冻结标记的Worker/dockerd PID，并在规范父目录校验、root所有权和非symlink通过后递归删除三个
固定实验目录。独立post-audit复核所有记录ID为404、Instance/File零残留、端口/PID/目录归零、两张
DCU空闲及主Docker全量清单语义一致；Docker CLI的无序集合先按D357规范化，任何记录或字段变化仍
失败关闭。该门通过后海光才可从`schedulable + injection verified`
提升为`runnable`；Runner自动catalog选择、昇腾、多卡和Worker容器化仍不在结论内。

D391治理提交`dbbe150f`同步106并通过最终只读preflight a8后，用户批准formal attempt 5。执行器完成
固定Triton及LLVM归档校验、离线依赖安装、gfx906补丁和隔离dockerd启动；Ninja已成功编译165个目标，
随后在`TritonInstrumentToLLVM/InstrumentationToLLVM.cpp.o`因缺少
`nvidia/include/Dialect/NVGPU/IR/Dialect.h.inc`停止。CMake实际后端为`amd,proton`，说明
`TRITON_APPEND_CMAKE_ARGS=-DTRITON_CODEGEN_BACKENDS=amd`覆盖了上游默认的`nvidia;amd`，但固定提交的
核心转换代码仍无条件依赖NVIDIA生成头。该失败不是LLVM、网络、内存或DCU问题。

D392删除AMD-only覆盖，恢复固定提交默认的`nvidia;amd`构建图，同时继续使用固定LLVM、离线模式、
关闭完整Proton profiler、Docker无网络、零设备映射和gfx906运行目标。attempt 5结果保持
`FAIL/offline_source_build`；cleanup、post-audit、主Docker比较和独立watchdog均PASS。当前状态为
`source_build_final_head_preflight_pending`：先完成自测、提交、推送和106同步，再对新HEAD运行全新
只读preflight。只有该门PASS并取得新的一次性明确授权后，才允许执行formal attempt 6。

D392提交`fd776aa5`同步106后，六段self-test和最终只读preflight a9均PASS。formal attempt 6恢复
`nvidia;amd`构建图后完整越过attempt 5失败点：613条Ninja日志收敛，`libtriton.so`成功链接，生成
275,802,582字节Triton 3.6.0 wheel，SHA-256为
`d5a837d0360223e6bf4742e5ef7b0f2686c6811033cce440f36c926980b5ee4d`。后续vLLM
`setup.py build_ext`首次导入Torch时以`librocm_smi64.so.2`不可见失败，因此双后端修复已经验证，
当前阻塞转为DTK运行库搜索路径。

D393在Triton层之后把`/opt/dtk/.hyhal/rocm_smi/lib`持久加入`LD_LIBRARY_PATH`，并将后续vLLM构建
和导入验证固定到Bash shell。只读镜像缓存已经证明基础镜像包含SONAME正确的`.so.2.8`及`.so.2`
软链接，但原镜像配置遗漏该目录；把修复放在Triton层之后允许复用本次已完成的离线编译缓存。attempt 6
结果保持`FAIL/offline_source_build`，cleanup、post-audit、主Docker比较和watchdog均PASS。当前状态
回到`source_build_final_head_preflight_pending`；必须完成修复自测、提交、106同步和新只读preflight，
formal attempt 7仍需新的明确授权。

D393提交`4060be59`同步106并通过最终只读preflight a10后，formal attempt 7成功导入Torch并进入vLLM
ROCm/gfx906的CMake配置，证明DTK运行库路径和Bash修复有效。新阻塞是vLLM按自身冻结配置尝试从
GitHub克隆`ROCm/triton@669b31acc1dd1b3fd93286afd5db67f65d9f7557`以安装`triton_kernels`；
`--network=none`按设计失败关闭。cleanup、post-audit、主Docker比较和watchdog均PASS，未使用DCU。

D394把该提交的官方codeload归档纳入冻结输入：长度7,713,147字节、SHA-256
`81849d1a06ae9c6ed272cbf5fbc7857f6be943b229f72440150217d50ed49d7f`。执行器在宿主网络阶段完成下载、
长度/哈希验证、解包、逐文件context清单和许可证据；Dockerfile在已验证Triton层之后COPY源码，并通过
上游原生`TRITON_KERNELS_SRC_DIR`接口指向`python/triton_kernels/triton_kernels`。因此不修改冻结vLLM
源码、不放开Docker网络、不增加设备映射，并保留重型Triton缓存。

当前状态为`source_build_fix_validation_pending`。完成格式与六段self-test、提交推送、106同步后，必须
在最终HEAD执行全新的正式只读preflight。只有该门PASS且用户再次明确授权固定stage
`M8-ACC.5H-Z100L-gfx906-offline-source-build`，才能启动formal attempt 8；attempt 7授权已消费且不得
复用，本步骤仍不授权DCU运行或后续四级推理诊断。

D394提交`955d8c80`同步106并通过最终只读preflight a11后，formal attempt 8成功使用本地
`triton_kernels`源码，完成269个Triton目标并生成`libtriton.so`，证明离线源码修复有效。vLLM随后在
ROCm/gfx906 CMake生成阶段因DTK导入目标`hip-lang::device`引用`HSA_HEADER-NOTFOUND`停止。只读盘点
确认镜像公开的`/opt/dtk/include/hsa`链路落到空的`/opt/hyhal`，而真实头文件位于
`/opt/dtk/.hyhal/include/hsa`。

D395在vLLM构建层显式验证真实`hsa.h`，并通过setup.py原生支持的
`CMAKE_ARGS=-DHSA_HEADER=/opt/dtk/.hyhal/include`绑定CMake cache，不修改厂商配置或冻结源码。已验证
隔离Docker缓存约119.7 GB且`/data`可用130,559,819,776字节，因此构建前门从140 GB调整为120 GB，
构建后40 GB门保持不变，以复用重型Triton层并限制最多80 GB新增占用。

当前状态为`source_build_fix_validation_pending`。先完成格式、生成计划和六段self-test，再提交、推送并
同步106；最终治理HEAD必须运行新的正式只读preflight。只有该门PASS并取得同一固定stage的新一次性
明确授权后，才能执行formal attempt 9。attempt 8授权已经消费且不得复用，本步骤仍不授权DCU运行或
后续四级推理诊断。

D395提交`a1b6de92`同步106并通过最终只读preflight a12后，formal attempt 9把真实HSA头目录传入
vLLM CMake，成功编译并链接全部55个gfx906扩展目标，证明DTK HSA发现问题已经解决。随后额外的
`pip install .`因冻结源码`pyproject.toml`要求Python 3.11以上而拒绝基础镜像的Python 3.10；同一源码
分支的README、BUILD和DTK cp310轮子却明确把Python 3.10与源码树运行定义为生产路径。

D396保留已成功的`setup.py build_ext --inplace`，用`setup.py egg_info`提供本地版本元数据，并通过
`PYTHONPATH`和`/usr/local/bin/vllm`标准包装入口运行冻结源码；构建和最终审计都必须证明CLI可用、
模块路径与元数据根没有逃逸。不得使用`--ignore-requires-python`或修改第三方源码。attempt 9首次正式
post-audit还暴露了cleanup之后的短暂进程收敛竞态；cleanup增加最多30秒的精确等待，但不扩大停止或
删除范围，最终零残留审计保持不变。

当前状态为`source_build_fix_validation_pending`。先完成格式、生成计划和六段self-test，再提交、推送并
同步106；最终治理HEAD必须运行全新的正式只读preflight。只有该门PASS并取得固定stage
`M8-ACC.5H-Z100L-gfx906-offline-source-build`的新一次性明确授权后，才能执行formal attempt 10。
attempt 9授权已消费且不得复用，本步骤仍不授权DCU运行或后续四级推理诊断。

D396提交`9280ac53`同步106并通过最终只读preflight a13后，formal attempt 10再次完成55个gfx906
扩展目标，且源码树`egg-info`与标准CLI包装入口都生成成功，证明Python版本元数据安装问题已消除。
首个`vllm --help`随后在Python 3.10标准库缺少`typing.Never`处失败。全源码扫描确认同一路径还依赖
`Self`、`Required`、`NotRequired`和`assert_never`，因此不能只修复第一个报错。

D397在独立`PYTHONPATH`首项增加最小`sitecustomize`：只对Python标准库缺失的五个符号，从冻结锁中的
`typing_extensions 4.16.0`补齐，并在构建和最终镜像审计中逐一校验对象身份。该方案不修改冻结第三方
源码，不覆盖Python 3.11以上原生实现，也不改变NumPy、Torch、Triton、网络或设备边界。NumPy 2.2.6
警告保留为后续真实DCU运行门的显式风险，不在本次构建阶段擅自调整。

当前状态为`source_build_fix_validation_pending`。完成格式、生成计划和六段self-test、提交推送及106
同步后，必须在最终HEAD运行全新正式只读preflight。只有该门PASS并取得固定stage
`M8-ACC.5H-Z100L-gfx906-offline-source-build`的新一次性明确授权后，才能执行formal attempt 11。
attempt 10授权已消费且不得复用，本步骤仍不授权DCU运行或后续四级推理诊断。

D397提交`2981746e`同步106并通过最终只读preflight a14后，formal attempt 11再次完成55个gfx906
扩展目标、源码树元数据和标准CLI包装，五个Python 3.10 typing兼容对象也全部通过身份门。随后
`vllm --help`在transformers导入公共`torchvision 0.26.0`时，因DTK厂商Torch不存在
`torchvision::nms`算子而停止。冻结源码已经明确DTK没有匹配的`torchvision/torchaudio`，并自带
text-only shim覆盖相同导入链，因此不需要猜测另一个公共wheel版本。

D398在扩展编译完成后卸载公共`torchvision/torchaudio`，从同一冻结源码且已校验哈希的
`tools/dcu/install_torchvision_shim.sh`提取安装主体，并安装到Python 3.10的实际`purelib`。构建与最终
审计同时固定shim版本、标记、插值枚举、无真实distribution元数据和`ops`调用失败关闭语义；本阶段
仍只支持文本模型，不将shim解释为多模态能力。

当前状态为`source_build_fix_validation_pending`。完成格式、生成计划和六段self-test、提交推送及106
同步后，必须在最终HEAD运行全新正式只读preflight。只有该门PASS并取得固定stage
`M8-ACC.5H-Z100L-gfx906-offline-source-build`的新一次性明确授权后，才能执行formal attempt 12。
attempt 11授权已消费且不得复用，本步骤仍不授权DCU运行或后续四级推理诊断。

D398提交`2fd817be`同步106并通过最终只读preflight a15后，formal attempt 12完整通过。冻结LLVM、
Triton和vLLM在`--network=none`、零设备映射与独立dockerd边界内构建成功；text-only shim、标准
`vllm --help`、295包SPDX SBOM和7个gfx906 ELF审计全部通过。镜像身份为
`sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892`，压缩归档大小
28,883,153,937字节，SHA-256为
`b327f839556cbc2e86d3ae353754a7676901a14695bed020de5a348182a2cdde`。cleanup、post-audit、主Docker
比较和watchdog均PASS，最终没有目标进程或临时运行目录残留。

当前状态为`z100l_runner_image_accepted_dcu_diagnostic_preflight_pending`。下一阶段不再修改源码构建链，
而是为已接受制品准备真实Z100L四级诊断：第一级验证归档、镜像元数据与无卡导入；第二级只映射一张
空闲DCU验证Torch、DTK和Triton；第三级验证RMSNorm及固定自定义算子；第四级用已冻结的小型Qwen文本
模型验证vLLM readiness、模型列表和最小推理。每一级必须失败即停，固定唯一DCU、容器名、镜像身份、
watchdog、清理和主Docker比较。NumPy 2.2.6警告是该阶段需要观察的显式风险。新的只读preflight可以
准备和执行，但镜像导入、DCU映射或推理运行必须绑定新固定stage并取得新的一次性明确授权；不得把
attempt 12授权复用于设备诊断，也不得在此阶段接入Server或部署正式模型实例。

D400已把既有四级诊断工具重绑定到Attempt 12源码制品，不再使用或在线拉取公共vLLM 0.8.5候选。
固定输入包括镜像ID
`sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892`、归档大小
28,883,153,937字节及SHA-256
`b327f839556cbc2e86d3ae353754a7676901a14695bed020de5a348182a2cdde`、制品清单SHA-256
`22bdea5ef0936bf2d93f92ab68a0aad29e996705217219a281b95555c8a8dfee`和展开大小
87,257,615,965字节。preflight还冻结Qwen2.5-0.5B模型清单、两张DCU空闲、主Docker完整基线、端口
23260、80 GB可用空间以及源码构建缓存中精确镜像配置的内容哈希。

为避免在当前约100.03 GB可用空间内重复展开87.26 GB镜像，正式窗口复用构建阶段保留的隔离Docker
data-root。复用前必须证明没有任何dockerd或mount占用它；daemon启动后先验证精确镜像ID，再完整读取
归档执行`docker image load`，从而同时验证交付归档和缓存一致性。若精确缓存不存在则立即STOP，不在
低空间状态重新展开。四级执行顺序仍为无卡元数据、DCU0 Torch/Triton、RMSNorm数值对照、Qwen vLLM
健康/模型发现/三次确定性推理；DCU1全程不可见且空闲，任一级失败立即清理并禁止进入下一级。

当前状态为`z100l_source_diagnostic_final_head_preflight_pending`。下一步先完成代码提交、推送和106同步，
随后只运行最终HEAD只读preflight；它会重新哈希约28.88 GB归档但不会启动daemon、导入镜像或使用
DCU。只有preflight PASS并取得固定stage
`M8-ACC.5H-Z100L-gfx906-runner-diagnostic-window`的新一次性明确授权后，才可运行四级正式诊断。

D400提交`0b008a49`同步106并通过只读preflight a1后，formal attempt 1完整导入源码Runner归档。
无卡元数据门和仅DCU0的Torch/Triton门通过；后者识别单张`Z100L`、HIP `6.3.26113`并得到固定
向量和`33152.0`。RMSNorm阶段在构造CustomOp时因当前`VllmConfig`未设置而退出，尚未执行kernel，
所以该结果只证明诊断探针不符合冻结fork的直接算子测试契约，不证明RMSNorm或镜像不兼容。Qwen阶段
按失败即停规则未执行。cleanup、独立post-audit、DCU空闲和主Docker前后比较均PASS，一次性授权已退休。

D401把RMSNorm构造与调用放入默认`VllmConfig`的`set_current_vllm_config`上下文，保持输入、参考实现、
误差门、设备与模型均不变；self-test从禁止上下文改为强制验证该公开契约。当前状态为
`z100l_source_diagnostic_probe_fix_validation_pending`。必须先完成格式、自测、提交推送、106同步和新
只读preflight；formal attempt 2仍须用户对新HEAD和新preflight给出新的明确一次性授权，attempt 1授权
不得复用。

D401提交`97e50ffe`同步106并通过只读preflight a2后，formal attempt 2完整越过归档、无卡元数据、
单DCU Torch/Triton和RMSNorm数值门。RMSNorm最大绝对/相对误差分别为`0.015625`/`0.0078125`，证明
配置上下文修复有效。Qwen vLLM随后在`UvaBuffer`的Torch tensor转NumPy步骤失败：厂商Torch按NumPy
1.x ABI构建，而锁中运行时为NumPy 2.2.6。当前OpenCV 5.1.0.95又声明Python 3.10需要NumPy 2，故不能
只降级NumPy。formal、watchdog cleanup、独立post-audit和主Docker比较均完成，DCU及临时状态已恢复。

用户已接受D402，当前状态为`z100l_numpy_compat_tooling_validation_pending`。不重编已经验证的gfx906
扩展，而是从已验收镜像构建零设备薄兼容层：离线固定NumPy 1.26.4与OpenCV 4.11.0.86，精确更新
冻结源树的运行依赖声明并重生成`egg-info`，随后用`pip check`、Torch/NumPy互转、OpenCV导入、CLI、
包清单、SBOM和镜像身份门验收。构建工具必须先完成格式、静态自测、提交推送、106同步和最终HEAD
只读preflight；该preflight不得启动隔离Docker或创建镜像。只有用户对固定HEAD、manifest和stage
`M8-ACC.5H-Z100L-numpy-compat-offline-build`再次给出明确一次性授权，才可下载两个固定wheel并写入
受保护的源码构建缓存。候选通过零设备构建后仍需从四级DCU诊断重新开始，不能把attempt 2前三门直接
继承为新镜像结论。

零设备formal attempt 1在两个固定wheel完成下载、哈希验证、安装和`egg_info`重生成后，于绝对
`pip check`门停止。基础镜像本身已有厂商版本错配、可选包缺失和text-only shim造成的检查项，候选
又因基础镜像遗留`cupy-cuda12x 14.0.1`新增NumPy大于等于2的冲突。D403把验收改为修改前后各运行
一次完整且规范化的`pip check`，要求候选结果与基础结果逐字节相同；同时精确移除DCU requirements、
依赖锁和vLLM源码均未引用的CUDA CuPy包。当前状态为`z100l_numpy_compat_baseline_diff_fix_pending`；
完成工具修复、记录、提交、106 self-test和新最终HEAD只读preflight后，formal attempt 2仍须新的明确
一次性授权。

formal attempt 2在发送68.22 MB构建上下文后被Dockerfile解析器拒绝：记录移除包的shell `printf`
格式串在Python模板中只转义一层，渲染后把`%s\n`拆成两行。Docker未执行任何RUN层，依赖基线方案
未被验证或否定。修复必须把反斜线按Dockerfile字面量输出，并在self-test直接检查完整渲染行及禁止
断行版本；完成新HEAD和新preflight后，formal attempt 3仍须新的明确一次性授权。

formal attempt 3在消费授权前的主Docker恒等门停止。唯一差异是同一镜像ID的Docker展示字段
`CreatedSince`随自然时间从`4 weeks ago`变为`5 weeks ago`；容器和镜像集合、绝对创建时间、状态、
标签与配置均未改变。规范化器已移除容器相对字段`RunningFor`，但遗漏镜像相对字段`CreatedSince`。
修复必须只忽略该展示字段，继续比较绝对`CreatedAt`及全部身份字段，并增加跨周回归测试；同时把兼容
工具直接依赖的`support.py`和基础`config.py`纳入preflight工具哈希。旧授权绑定旧HEAD，已精确退役；
新HEAD和新preflight完成后，formal attempt 4仍须新的明确一次性授权。

formal attempt 4已越过Dockerfile解析、基线快照、CuPy移除、NumPy/OpenCV替换和`egg_info`重生成，
在基线/候选`pip check`比较处停止。原比较器只用`cmp`，日志仅显示第1字节不同，清理后候选层按设计
不可恢复，现有证据不足以判定具体差异。修复必须保持“有差异即失败”，但改用Python unified diff把
完整基线与候选差异写入正式日志；不得预设允许项或放宽门。完成新HEAD和新preflight后，formal
attempt 5仍须新的明确一次性授权。

formal attempt 5的完整unified diff证明候选没有新增或改写依赖问题，只删除了两条由基础NumPy 2.2.6
造成的旧冲突：`amd-quark 0.11.1`要求NumPy不高于2.1.3，`cupy 12.3.0`要求NumPy小于1.29。
NumPy 1.26.4按兼容层设计满足两项约束，因此D403的字节相等门误把预期修复判为失败。D405把门修正为
候选必须严格等于基础删除这两条精确文本；任何新增、其他删除、文本或顺序变化仍失败并输出完整diff。
完成新HEAD和新preflight后，formal attempt 6仍须新的明确一次性授权。

formal attempt 6已通过D405精确差分门、Torch/NumPy互转、OpenCV导入、标准`vllm --help`和完整Docker
build，候选镜像成功生成；随后零设备制品提取仍执行D403遗留的逐字节`cmp`并误判失败，SBOM与包清单
尚未复制成最终制品。D406要求把冻结比较器保存在镜像审计目录、复制进artifact，并让制品提取与成功
post-audit复用同一脚本；两处不得再使用`cmp`。完成新HEAD和新preflight后，formal attempt 7仍须新的
明确一次性授权。

formal attempt 7已完整通过零设备兼容层构建。候选镜像ID为
`sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`；artifact清单、运行时版本、
294包SPDX SBOM、三处冻结差分、Torch/NumPy往返、OpenCV与标准CLI均通过。正常cleanup保留候选镜像
和`/data/gpustack-rust-worker/z100l-numpy-compat/build`，同时停止隔离daemon并移除run root；主Docker、
进程和mount无漂移。当前为`z100l_numpy_compat_ready_for_review`。用户验收后下一阶段只能冻结该镜像的
新四级真实DCU诊断，不直接进入Managed部署，也不继承旧镜像的设备门结论。

用户已接受D407，D408将下一门冻结为NumPy1候选的全新四级真实DCU诊断。诊断工具继续复用既有
无卡元数据、DCU0 Torch/Triton、RMSNorm和Qwen三次推理探针，但所有镜像、artifact、容器标签、端口、
运行目录和stage身份均切换到NumPy1候选。候选已存在于受保护的源码构建隔离Docker缓存，因此不再读取
或导入旧基础镜像归档；独立daemon启动后必须先验证精确镜像ID、标签、架构和展开大小。DCU1继续拒绝
映射并要求全程空闲，任一级失败不得进入下一级。

当前状态为`z100l_numpy1_diagnostic_tooling_validation_pending`。工具须先通过本机格式、静态检查和五段
self-test，再提交并同步106，在最终HEAD上运行新的只读preflight。只有preflight PASS且用户对该HEAD、
manifest和`M8-ACC.5H-Z100L-numpy1-runner-diagnostic-window`给出新的一次性明确授权后，才能启动隔离
Docker、映射DCU0或运行模型；该授权不包含Managed部署。

formal attempt 1已通过无卡元数据、单DCU0 Torch/Triton和RMSNorm数值门。Qwen权重完整加载后，首次
dummy forward在通用ROCm skinny GEMM条件求值时因未绑定`on_gfx950()`失败；源码同时证明gfx906并不
属于该优化支持范围。D409不改镜像和源码，只在Z100 vLLM启动环境显式设置
`VLLM_ROCM_USE_SKINNY_GEMM=0`，让运行继续使用已验证的gfx906路径。当前状态为
`z100l_numpy1_skinny_gemm_runtime_fix_validation_pending`；完成工具验证、提交、106同步和新只读preflight
后，formal attempt 2仍须绑定新HEAD和manifest的新一次性明确授权。

D409提交`6166d7ec`同步106并通过Linux五段self-test；新只读preflight a2和formal attempt 2依次PASS。
四级诊断覆盖精确NumPy1镜像、单DCU0 Torch/Triton、RMSNorm数值对照、Qwen vLLM health、模型列表和
三次确定性completion，独立post-audit确认完整恢复。当前状态为
`z100l_numpy1_diagnostic_ready_for_review`。用户审阅后可把显式Runner候选的Z100单设备文本vLLM能力
标记为accepted；Rust Worker Managed生命周期、自动Runner选择和多设备仍属于后续门，不由本结果覆盖。

用户已验收D410，当前状态为`z100l_numpy1_diagnostic_accepted`。规范镜像名为
`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1`，只存在于海光实验的隔离Docker data-root；主Docker和默认
`docker image ls`不可见，审计artifact也不包含镜像归档。下一阶段在讨论并冻结范围前不得直接把该结果
提升为Managed、自动Runner选择或可分发镜像；若进入Managed门，应优先复用同一隔离cache并继续固定
D409启动环境，镜像导出/迁移则作为独立存储与哈希门。

用户已接受D412-D413的Z100L Managed接入方案。产品提交`5a77cc76`实现两条边界：显式Runner解析器
允许完整本地`sha256:<image-id>`并继续拒绝普通tag/短ID；Hygon容器注入器只对实时`DTK + gfx906`
设备加入`VLLM_ROCM_USE_SKINNY_GEMM=0`。Managed工具复用既有生命周期编排，但资源名、隔离run root、
证据目录、候选身份和stage全部改为Z100L专用；正式模型固定`dtype=bfloat16`。preflight和正式入口只接受
既有受保护缓存中的精确候选，禁止Registry探测、镜像拉取、主Docker导入和空缓存初始化。

提交`5a77cc76`已在106通过`cargo fmt --all --check`、Runner 3项单测、Hygon 6项单测、
`gpustack-worker`完整213项单元测试、3项characterization、6项package contract、离线workspace check及
五段Managed工具self-test。第一次离线测试因106尚未缓存`convert_case 0.10.0`而在编译前停止；只进行
正常Cargo开发依赖获取后，全部正式质量门均在`--locked --offline`下通过。106没有Black、flake8或uv，
self-test已执行全部Python编译和shell语法检查，但不得把它表述为完整`make lint`。

当前状态为`z100l_managed_final_head_preflight_pending`。下一步只允许提交本治理检查点、推送并同步106，
然后在最终HEAD重跑Rust/工具质量门和全新只读preflight。preflight PASS只证明源码、凭据元数据、模型、
镜像缓存、设备、端口和隔离边界满足；启动隔离Docker、创建Server资源、运行Worker、映射DCU0或启动
vLLM仍须用户对最终HEAD、preflight manifest和`M8-ACC.5H-Z100L-numpy1-managed-vllm-window`给出新的
一次性明确授权。

最终HEAD`f908d397`已同步106并再次通过完整Worker测试、离线workspace check和五段工具self-test；首次
只读preflight a1随后在`credentials_and_server`门STOP。失败证据证明旧18091接口返回401，且尚未打开
海光SSH master。用户确认Rust Server已迁移到9000；9000 health为200，但现存Key对Cluster和Model接口
同样返回401，因此D414同时要求更新活动Server端口和重新签发9000平台管理Key。端口修订完成后必须产生
新HEAD、重新运行全部工具门，并使用全新a2证据目录；a1不得覆盖或计为环境/产品通过。

当前状态为`z100l_managed_server_9000_key_refresh_pending`。下一许可动作是提交端口修订、同步106并取得
9000签发的平台管理Key；之后才可运行新的只读preflight。正式Managed授权边界保持不变。

用户随即纠正Rust Server实际端口为18092，D415取代D414的活动目标。现有Key对18092的
`GET /v2/clusters?page=-1`已经返回200，证明无需重新签发；此前对`/v1/models`的401属于推理权限面，
不用于Managed preflight。18092现场同时出现health与管理API间歇性超时：三次15秒health探测仅一次
返回200，另一次管理请求也超时。工具不放宽冻结的10秒健康门；先把单一端口常量纠正为18092、提交并
同步，再只读检查监听进程和服务稳定性。只有Server恢复稳定后，才使用全新a2目录运行preflight。

当前状态为`z100l_managed_server_18092_stability_check_pending`。正式Managed授权边界仍不变。

用户最终确认正常Rust Server始终为18091，18092只是无关测试Server，D416因此取代D414-D415的活动
目标。工具和当前协议恢复单一18091端口；18092的连接与稳定性观察只作为不计分诊断保留，后续不再访问。
首次a1仍是`STOP/credentials_and_server`，其401应解释为旧Key过期或Key发行方错误，而不是端口迁移。

当前状态为`z100l_managed_server_18091_key_refresh_pending`。下一许可动作是提交并同步最终端口恢复、重跑
工具质量门，并在18091正式Server新建平台管理Key。Key验证通过后使用全新a2目录运行只读preflight；
正式Managed授权边界不变。

新Key实际保存在`m8acc5h-management-api-key`，对18091的Cluster管理接口返回200并可见3项；工具配置却
仍误拼为`m8acc3h-management-api-key`，读取的是2026-12-01旧Key并返回401。D417修正配置并增加文件名
self-test，不复制秘密到错误名称，也不删除旧文件。修订提交、同步和全套质量门通过后，当前状态转为
`z100l_managed_read_only_preflight_a2_pending`，可直接使用新Key运行全新a2只读preflight。

最终HEAD`2051a29b`的只读preflight a2完整PASS，随后经一次性授权执行Managed formal attempt 1。流程已
创建唯一Cluster并启动隔离Docker、回环代理与Rust Worker；Worker的health、ready和metrics均为200，
Rust Server也返回唯一DCU0稳定身份，但`compute_capability`为`gfx916`而非冻结的`gfx906`，因此在创建
Model、Runner容器或DCU负载前按门禁停止。cleanup、watchdog幂等清理和独立post-audit均PASS，Server
资源、进程、端口、临时目录、mount和两张DCU恢复零残留；attempt 1固定为
`FAIL/start_worker`，不得提升为Managed通过。

D418把根因限定为Rust海光探测与原Python Worker的优先级差异：ROCm SMI在该节点返回`916`，而同一设备
的HSA agent和KFD分别证明架构为`gfx906`与`90106`。Rust新增最小HSA安全封装，按BDF/UUID匹配并优先采用
HSA名称，失败时保留SMI回退；联调工具同时保存比较前Worker响应并输出实际/期望值。106的216项Worker
单测、3项characterization、6项package contract、Clippy、离线workspace check和五段self-test均已通过；
未提交release二进制在海光执行只读`worker gpu list`，两张卡均返回`dtk + gfx906`，随后临时文件已精确
删除。

当前状态为`z100l_managed_hsa_identity_fix_commit_pending`。下一步只允许提交并推送精确代码、工具和治理
记录，同步106后在最终HEAD重跑全套质量门，并使用全新a3目录执行只读preflight。HEAD变化使a2及其授权
不能复用；formal attempt 2仍须绑定最终HEAD、a3 manifest和固定stage取得新的单次明确授权，不能由本次
修复或只读探测自动启动。

HSA修复提交和治理记录同步后，最终HEAD`dfdeaf36`通过全部质量门，只读preflight a3也完整PASS。用户
授权的formal attempt 2完成120秒SSH稳定窗和远端写入前门，但首个Cluster创建请求被Rust Server以409
拒绝：软删除的旧`m8acc5h-z100l-cluster-a1`仍保留唯一名称。执行器在Worker、Model、容器和DCU负载产生
之前停止；正常cleanup、watchdog幂等cleanup和独立post-audit均PASS，授权退休且零残留。

当前状态为`z100l_managed_soft_deleted_name_amendment_pending`。建议只把Cluster、Worker和Model冻结名称
统一改为新的唯一attempt后缀，不删除Server软删除数据，也不改变Runner、模型、DCU0、状态链或成功标准。
该协议输入变化须先由用户确认；确认后完成配置/self-test修订、提交同步、最终质量门和全新只读preflight，
formal attempt 3仍需绑定新HEAD和新manifest的独立授权。

用户接受D419，正式资源身份现冻结为a3后缀。实现只更新`Config`中的三项名称和self-test精确断言；运行时
创建、查询、选择器、GPU ID、推理和清理由既有配置传播，不增加第二套分支。当前状态为
`z100l_managed_a3_name_change_commit_pending`；完成提交、同步和最终质量门后，必须使用全新a4目录运行只读
preflight。旧a3 preflight及attempt 2授权均失效，formal attempt 3仍需新授权。

最终HEAD`8e42bb6d`的质量门和只读preflight a4通过后，formal attempt 3首次越过HSA身份、调度和vLLM
启动：Worker 428的两张Z100L均为`gfx906`，Model 35 / Instance 127完成五状态链并进入running。容器身份、
单DCU0映射、HYHAL只读挂载、skinny GEMM变量和安全选项通过后，工具把顶层Managed recovery envelope误当
成Workload spec，因实际顶层schema 1而在`validate_container`停止。正常cleanup、watchdog幂等cleanup和
post-audit均PASS。

D420只修正formal工具的JSON层级：顶层schema 1及Instance/Worker身份、嵌套spec schema 3及managed模式、
deployment、DTK、DCU0和Runner全部继续严格校验。当前状态为
`z100l_managed_manifest_gate_fix_commit_pending`；完成提交、同步、质量门和全新a5只读preflight后，formal
attempt 4仍须绑定新HEAD和manifest的独立授权。

D420提交同步并通过质量门与只读preflight a5后，formal attempt 4在首个Cluster写入再次得到409。a3名称
虽然不在活动列表，但已被attempt 3创建并软删除，Rust Server仍保留其唯一约束；因此manifest修复没有进入
真实复验。cleanup、watchdog幂等cleanup和post-audit均PASS，未创建本次Worker、Model、容器或DCU负载。

D421将Server资源名定义为formal-attempt单次身份：下一次固定a5，任何已经成功创建过Cluster的后缀都不再
复用。当前状态为`z100l_managed_a5_name_change_commit_pending`；完成配置/self-test、提交同步、质量门和
全新a6只读preflight后，formal attempt 5仍须新授权。该变更不修改manifest、Runner、模型、DCU0或成功门。

D421提交同步后，最终HEAD`51c9daa3`通过完整质量门，只读preflight a6也为PASS。获授权的formal
attempt 5创建Cluster 12、Worker 429、Model 36和Instance 128，完整观察到
`pending -> scheduled -> initializing -> starting -> running`，并通过双层manifest、固定Runner、仅DCU0
设备映射、只读HYHAL、非privileged、Server/Worker两条路由、日志和三次容器幂等门。正常cleanup、watchdog
幂等cleanup和post-audit均PASS，全部资源与两张DCU恢复基线。

该次固定请求要求精确返回`HYGON_OK`，但五个响应均为结构有效的稳定乱码；旧`validate_chat`只要求正文
非空，因此工具结果虽为PASS，不能提升为语义推理接受。D422把精确标记恢复为正式成功门并增加正反回归。
封存日志同时记录gfx906把bfloat16转为float16、Triton目标API导入失败和缺少gfx906 rocBLASLt code object；
这些是后续诊断输入，不预设单一根因。当前状态为`z100l_managed_semantic_chat_gate_fix_commit_pending`。
下一步提交并同步验证器/治理记录，运行完整质量门和全新只读preflight；formal attempt 6仍需绑定新HEAD与
新manifest的独立授权，不能复用attempt 5授权。

D422实现与attempt 5记录提交`c260ebdf9f9a45b219cd16ebfe08fe4744f56fc3`已推送并同步106；完整Rust质量
门和五段self-test均PASS。只读preflight a7为PASS，manifest为
`77183d570c38738f6df5eade912c5e8509c2a3f57f0db34891292540ac2e3398`，release二进制SHA-256为
`a1462834969daf41ada80d8a76b8647f82d6a6d5b91f3db713faebcf6e0f4a51`，固定Runner身份未变，两张DCU均为
Normal/0%/0%。本检查点记录会改变治理HEAD；下一步提交同步本记录，在新最终HEAD重跑质量门和只读
preflight a8。只有a8 PASS后才能申请formal attempt 6新授权。

最终HEAD`5f6a330098e3284afdac22532006c23e9c4e89aa`上的只读preflight a8完整PASS，证据目录为
`/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a8`，
manifest文件SHA-256为`ba3f461f7856646df7cdc646ac6994971cb8f96ac67c01c8784e17ce35f8ae49`，release
二进制SHA-256为`287bfc69e42265cec1ace9ac38f20ccda011a29c070353501e8c32695d2ee902`。清单逐文件复核
通过，固定Runner和两张Normal/0%/0% DCU均未漂移。

授权前漂移审计发现a8仍冻结a5资源名，而attempt 5已经成功创建并软删除a5对象。D423把下一次身份轮换为
a6，并使a8只保留为不计授权的准备证据。进一步复核D410封存结果发现旧四级Runner诊断的确定性completion
本身就是乱码；它与Managed attempt 5出现相同BF16转FP16、Triton API和rocBLASLt告警，因此乱码不来自
Server或Worker代理。D424收窄旧“可运行”结论，并冻结只增加`VLLM_DCU_BF16=1`的独立语义诊断：同一
镜像、模型和DCU0用三次精确`HYGON_OK` chat裁决，不创建Server资源。

当前状态为`z100l_bf16_semantic_diagnostic_tool_verification_pending`。下一步提交a6名称和BF16诊断工具，
同步106后运行完整离线质量门和全新只读preflight；preflight通过后仍须用户对独立BF16诊断stage明确
授权。正式Managed attempt 6在语义根因修复前不得运行。

实现HEAD`247f4627f6d2785bc76b7dea7789cf6ae3119e3d`通过完整Rust质量门和两套工具self-test；BF16语义
preflight a1随后PASS，manifest文件SHA-256为
`e50ba51034e1950b8099dcd8f85f846fac8ed6f1e563decd45a2fd2426ecff56`。用户确认独立窗口范围后，
formal a1只启动隔离Docker和DCU0诊断容器，不创建任何Server资源。元数据、Torch/Triton、BF16 RMSNorm和
vLLM readiness均通过；RMSNorm最大绝对/相对误差分别为0.015625/0.0078125，容器命令明确导出
`VLLM_DCU_BF16=1`，引擎dtype保持`torch.bfloat16`。

首个固定chat仍返回乱码`Polygon oceptar肥亭十条 QDialog出*tzieเก�ackle2iosing`，精确语义门正确拒绝，
formal固定为`FAIL/vllm`，manifest文件SHA-256为
`8f2307690db7fadb97fb389018c86e5d94569e2a80dc574e87e4ef2c3e35a2f0`。watchdog cleanup与独立
post-audit均PASS，manifest文件SHA-256分别为
`448612696020ff0232406827d034688c2e872275d87dccfb0d3889477d5e9514`和
`a7125aa97baabbdd593aa1cc48944f9fef8245bd42c74157f40c68c7bba49dd5`；授权退休，进程、端口、容器、
mount和临时目录归零，主Docker与两张DCU恢复基线。

该结果排除“默认BF16转FP16是乱码充分根因”，但尚不能在Triton导入错误、rocBLASLt gfx906 code object、
模型文件或chat模板之间归因。下一步提议使用同一镜像/模型做零设备CPU/FP32参考；工具只允许network none、
零设备映射和只读模型挂载，精确`HYGON_OK`仍为门禁。当前状态为
`z100l_cpu_reference_proposal_pending_review`；工具可先完成离线验证，但在用户确认、新最终HEAD preflight和
一次性授权前不得启动CPU容器，也不得修改Runner计算栈或运行Managed attempt 6。

用户确认后，最终HEAD`0b06c9426311a6e02e94651cab9ae5c41d0e2b7c`的CPU参考preflight a1通过，manifest
文件SHA-256为`f92425fe0a74ebe456909a3fbe0f08fca391d3ec0d5562032b6a4251053eecaf`。formal a1在
`network none`、零设备映射、只读模型和FP32 Transformers下成功加载全部权重，但固定提示生成
`Polygon_OK`而不是`HYGON_OK`，因此按冻结门禁记录为`FAIL/cpu_reference`；formal manifest文件SHA-256为
`067bd71511121e7a73c53d2815b572b921e95c39d431efd1ee7d71a035a57c88`。watchdog cleanup和独立
post-audit均PASS，manifest文件SHA-256分别为
`0bc871dbe566bb2bf2c9f88b7fe75329300905cc1820de078f528a31b429096b`和
`6b6a7412ebc0b15c646e5323756f1b5939ba32033cf992f9d12a326a3795a568`；授权退休且无进程、容器、端口或
目录残留。

该结果证明任意未登录标记不适合作为0.5B模型的唯一语义oracle，但CPU输出本身具有可读结构，并与BF16 vLLM乱码
共享首词`Polygon`。D426把下一门改为自然问题三段差分：CPU/FP32先冻结文本和token基线，直接
Transformers BF16/DCU0随后比较，最后才进入vLLM BF16/DCU0。当前状态为
`z100l_natural_prompt_differential_tooling_pending`；新工具完成、质量门和只读preflight通过前不得访问DCU，
正式运行仍需绑定新最终HEAD、manifest和stage的一次性授权，Managed attempt 6继续禁止运行。

三段差分工具已在产品提交`d38c6a0f`实现：两项自然问题先由零设备CPU/FP32 Transformers生成，再由只映射
DCU0的Transformers BF16生成并比较文本与token ID，只有两者完全一致才启动vLLM BF16/DCU0并比较文本。
探针在判定前先输出实际JSON，失败也保留文本和token；三段共享冻结chat模板、greedy解码和16 token上限。
106上的五段离线self-test已PASS，未连接海光主机或启动容器。当前状态为
`z100l_natural_prompt_differential_final_checkpoint_pending`；提交本记录后须在新最终HEAD运行完整质量门和只读
preflight，真实CPU或DCU容器仍未授权。

最终HEAD`4539443826ac7c03cc19c3d3b4f6a6cc36c3eb9e`通过完整质量门；自然差分preflight a1为PASS，
manifest文件SHA-256为`49e3279da86fb02410c8c815658b00293da2acf9faa0b43c954541d95d9450c1`。用户确认
只用DCU0、无Server资源及watchdog回滚后运行formal a1：CPU/FP32和直接Transformers BF16/DCU0都分别
精确返回`4`、`Paris`，输出token ID逐项一致；vLLM BF16/DCU0则在相同两题上保留正确首答案后继续生成混合
乱码，formal固定为`FAIL/vllm`，manifest文件SHA-256为
`8ee8a5bac964680fb62307d2be3ec6dcc43af214506ee8c9ff8de96c9a29ead9`。watchdog cleanup和独立
post-audit均PASS，manifest文件SHA-256分别为
`c10ee03b04df78ae894bead72d9a4939d2212e4d2b22d633772af41213886cb2`和
`61642541b76c5a7dc5ffd44d91a5c4ad3d143bfc5829e549411f7628a51061c6`；授权退休且现场零残留。

该结果排除模型、tokenizer、chat模板、基础Transformers BF16、DTK设备执行和DCU0硬件本身作为充分根因，
把差异收敛到vLLM执行路径。固定源码`ea1623ed`在gfx906上优先`TRITON_ATTN`，并提供仅以树内eager参考替换
unified-attention prefill/decode的`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`。下一候选冻结为同镜像、模型、
BF16、DCU0和自然问题，只增加该变量的vLLM-only诊断；暂不切换`ROCM_ATTN`，因为后者还会改变KV cache布局
和更多kernel。当前状态为`z100l_eager_attention_fallback_tooling_pending`；正式Managed attempt 6继续禁止。

产品提交`56906a71`已实现独立eager-attention配置、vLLM-only executor、watchdog、cleanup、post-audit和自测。
计划断言固定镜像/模型/DCU0，环境相对失败基线只增加`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`；106五段离线
self-test为PASS，未启动容器或访问DCU。当前状态为`z100l_eager_attention_final_checkpoint_pending`；治理
提交后须在新最终HEAD运行完整质量门和只读preflight，真实vLLM/DCU0窗口仍需新的明确一次性授权。

最终HEAD`e827b9873cbf33714f0bda6233ac8b0465267ff2`通过完整质量门，eager-attention只读preflight a1
PASS，manifest文件SHA-256为`554ba4c66b7c9fdd5a920f8d0d3d19eb27a1ad79116f0ef53762b0d087ca9ce6`。
获授权的formal a1只增加`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`，两项冻结自然问题分别精确返回`4`和
`Paris`，formal manifest文件SHA-256为`7c6be99af17760dc9304e1a647319d2f83943f1365b82a0e9dd4d7e9f983c5a9`。
独立post-audit PASS，manifest文件SHA-256为`8926588f380cefeaf103446985c8e5ee14a89d861365d1286161cdec05d63753`，
授权退休且现场恢复基线。

D428把下一状态更新为`z100l_unified_attention_fix_design_pending`。本次结果完成根因路径定位，但不把诊断
fallback直接当作生产修复。下一步须在“修复gfx906 Triton unified-attention”与“仅gfx906启用树内eager
fallback”之间形成验收方案；至少覆盖多轮连续解码、不同prompt/output长度、长上下文、并发、显存与吞吐，
并重新运行独立Runner语义门。只有候选方案通过且进入不可变Runner身份后，才重启Managed attempt 6。

源码与镜像层审计确认，当前候选已经应用历史gfx906 VEGA/CDNA分类和DPP reduction修订，不能把相同补丁再次
作为候选修复；同时现有专项测试没有覆盖Qwen2.5-0.5B的`14 Q heads / 2 KV heads / head_dim 64 / GQA 7`。
D429因此把下一门调整为model-free kernel差分，而不是先做fallback性能或Worker环境注入：

1. prefill固定真实输入长度43，直接比较2D unified kernel和树内eager参考；
2. decode固定KV长度44、128、512、2048，分别比较默认split-KV segment和单segment；
3. BF16与FP16各执行，每个case在相同Q/K/V上重复3次，记录有限性、误差、首错位置和bitwise输出哈希；
4. 工具完成全部18个case即可形成有效诊断，kernel错值、超时或子进程崩溃作为结果保存，矩阵缺失才判工具失败；
5. formal仍只允许DCU0、独立dockerd、network none、无模型挂载和无Server资源，并必须完成watchdog与post-audit。

产品提交`dd3e1e75`实现独立配置、kernel探针、executor、watchdog、cleanup、post-audit和回归自测。最终治理
HEAD在106通过216项Worker单测、3项characterization、6项package contract、格式、Clippy、离线workspace
check和两套M8 self-test后，才允许运行只读preflight。当前状态为
`z100l_attention_kernel_preflight_pending`；preflight不会启动容器或访问DCU，formal仍须绑定最终HEAD、清单和
stage的新授权，Worker eager fallback注入与Managed attempt 6继续禁止。

治理HEAD`195b08d15ec199a916ecf9d5b0ee9efd7888dc43`的完整质量门与只读preflight a1已经PASS，preflight
manifest文件SHA-256为`eaa99c6ba3294011c5a293dd97de2bac11c572d50d478a5a79a30cfb8c3ed7bd`。该次没有
启动Docker、容器或kernel。由于本检查点文档提交会改变HEAD，a1不得用于formal授权；当前状态为
`z100l_attention_kernel_final_preflight_pending`。下一步只允许同步新的最终HEAD、复核质量门并重跑只读a2；
a2通过后停止在`z100l_attention_kernel_formal_authorization_pending`等待用户明确授权。

最终HEAD`9b90822698bb299144e4bd3174cc7fc3e232d161`的完整质量门和只读preflight a2均PASS，preflight
manifest文件SHA-256为`a5dfce98a546733b1f21c0bb092bd57fd34f33bb3747920d49b70076cc365b28`。获授权的
formal a1完成18/18项且清理、post-audit通过；formal与post-audit manifest文件SHA-256分别为
`e80a10ab11b0df621c4790f23188e68ccf64cb9bfbf35f205cce061416f39a0e`和
`2f8d32bbea7b510438c5ecb211c5f9824b2463bce1cfcd8d5797483de5ac3f2d`。数值结果为11项通过、7项
不匹配：短KV默认多segment在两种dtype下都失败，同输入单segment全部通过，KV 2048两臂全部通过。

源码审计把根因固定为decode writer与reducer对segment工作区物理步长的理解不一致：短KV活动segment为16，
真实工作区容量为256；writer按16写，reducer按256读。D430冻结以下实现顺序：

1. 生成受哈希保护的最小vLLM源码overlay，只修改`kernel_unified_attention_3d`和
   `kernel_unified_attention_3d_mq2`的segment工作区写入寻址；
2. 显式传入真实物理`SEG_STRIDE`，让三类segment临时张量使用相同物理布局；活动segment数继续只控制网格和
   计算，不改变调度策略；
3. 在离线self-test中以模拟地址或纯Python索引覆盖`active < capacity`、`active == capacity`、多KV head和
   mq2分支，并拒绝把reducer改为活动步长或强制256活动segment；
4. 把overlay源码、目标文件基线SHA-256、补丁SHA-256和应用后SHA-256加入Runner构建计划与制品清单；
5. 离线门通过后，在新最终HEAD执行只读preflight并取得新授权，重跑同一18项model-free正式矩阵；
6. 18项矩阵通过后才重建新的不可变Runner身份，依次重跑自然问题语义门和Rust Worker Managed门。

当前状态为`z100l_attention_segment_stride_fix_implementation_pending`。本阶段不得把诊断用
`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`提升为Worker默认值，也不得直接执行Managed attempt 6。

D430的最小实现已经完成。标准3D writer和mq2 writer新增物理`SEG_STRIDE`，三类临时张量地址全部使用
容量步长，两个launch点传入各自缓冲区的真实第三维；reducer和活动segment计算保持不变。源码overlay以
原文件、patch、结果文件三项SHA-256失败关闭，并作为已有源码Runner之上的后置Docker层交付，不重复编译
Triton、vLLM扩展或NumPy兼容层。

离线回归与Hygon GNU patch 2.7.6真实工具验证均通过，原源码仓库保持clean。当前状态更新为
`z100l_attention_overlay_tooling_ready_final_preflight_pending`，后续门顺序为：

1. 提交本治理记录，形成新的最终Git HEAD；
2. 在106同步最终HEAD，复核7组源码构建自测、5组Z100L诊断自测和远端零残留；
3. 用全新证据目录运行只读source-build preflight，冻结最终HEAD、三重overlay哈希、旧缓存和主Docker基线；
4. preflight通过后停止，等待用户对零设备、离线、后置薄层构建窗口的独立一次性授权；
5. 构建成功后只接受新的不可变镜像身份和完整post-audit，不直接宣称DCU正确；
6. 以新镜像、同一18项矩阵取得新的DCU0授权并重跑正式差分；矩阵全部通过后才进入自然问题语义门和Managed。

本检查点不授权第3步以后的任何可变操作；Managed attempt 6继续禁止。

首次执行第3步时，旧source-build preflight因`/data`可用空间低于120 GB门而`STOP`。随后按漂移审计
复核父链，确认旧计划还存在方法错误：`gfx906-ea1623ed-segstride1`直接继承原始源码Runner，没有包含
已经通过真实单卡推理验收的NumPy1/OpenCV兼容层。该候选即使通过构建也会重新暴露已知NumPy ABI失败，
因此不能通过降低空间门继续；旧preflight和标签保留为失效方案证据。

D432把后续门修正为：

1. 原始源码构建工具恢复为已验收的`gfx906-ea1623ed`身份，不再承担Overlay交付；
2. 继续以固定源码镜像、两枚固定wheel和既有`pip check`差分契约重建NumPy1薄层；
3. 只有在NumPy/OpenCV安装、CuPy清理、vLLM元数据重生成和零设备ABI审计完成后，才以三哈希和
   GNU patch `--fuzz=0`生成并复制Overlay目标文件；
4. 输出使用新标签`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`和独立目录、标签、容器及
   授权stage，不覆盖已接受的`numpy1`镜像与artifact；
5. 最终HEAD先执行只读compat preflight，验证固定源码、旧镜像身份、wheel可达性、三哈希、共享隔离缓存、
   空间、主Docker基线和零设备边界；通过后停止等待新的零设备构建授权；
6. 新镜像构建和post-audit通过后，仍须以其精确ID重跑18项DCU0矩阵，再进入自然问题语义门和Managed。

提交`24f971c3`已实现并通过本机静态门及106的6组源码构建、6组NumPy1+Overlay和5组Z100L诊断自测。
当前状态为`z100l_numpy1_attention_overlay_tooling_ready_final_preflight_pending`；该状态不授权构建、DCU
或Server写入。

最终HEAD`23372e52a4f1c5533cd1b3be0ce5dea78e8cbedb`的只读compat preflight a1和用户授权的零设备
formal build a1均PASS；两者manifest文件SHA-256分别为
`0adfd790c50a35f946b7800cb5dcf9c870122790d53eaae32b1451279fdd5398`和
`168bbf5b0d58b6ce739d1d4709369d2de65faa029a9e703236b6d2f626ca06cf`。候选镜像固定为
`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`、
`sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`；零设备ABI、依赖差分、
Overlay三哈希、制品清单、cleanup、post-audit和主Docker恒等门全部通过。

当前状态为`z100l_numpy1_attention_overlay_build_ready_for_review`。用户接受前不得把该镜像作为已验证
DCU Runner；接受后下一实现边界仅为复制并重绑定既有18项kernel矩阵工具到新镜像身份、独立路径和新stage，
先完成无设备self-test与只读preflight。真正映射DCU0、运行18项矩阵、自然问题语义门和Managed均继续需要
各自后续门禁。

用户已经接受D433候选。提交`92a19366`采用D434的配置注入方案完成矩阵重绑定：历史配置和入口保持不变，
新配置固定`sha256:6753bb55...420df0`、新artifact manifest、独立路径和stage；探针与18项判定逻辑没有复制
或修改。下一门顺序为：

1. 提交治理记录，形成新的最终HEAD并同步106；
2. 重跑完整Z100L自测、compileall、计划身份和工作树门；
3. 使用全新证据目录运行只读Overlay候选kernel preflight，检查镜像缓存、artifact、模型manifest、设备节点、
   两张DCU空闲、主Docker基线、目标端口/进程/路径零残留；
4. preflight通过后停止，等待用户明确授权；
5. 正式窗口只映射DCU0并运行同一18项矩阵，全部case必须完成，随后cleanup和独立post-audit；
6. 只有18项数值全部满足冻结容差，才允许以该镜像进入自然问题语义门；否则保存矩阵并回到源码分析。

当前状态为`z100l_segstride1_attention_kernel_tooling_ready_final_preflight_pending`。本记录不授权第5步。

首次Overlay formal绑定HEAD`35d94d66ed57308b498b91488f242547bc5310b2`和通过的只读preflight，但在
`start_docker`阶段因隔离`exec-root`派生的containerd debug socket超过Linux 104字节限制而退出。任何容器、
DCU kernel case和Server资源都未启动，因此该attempt为非评分基础设施失败，不改变D430的修复假设或18项门禁。
watchdog cleanup暴露了失效socket幂等性缺口；精确人工收敛后独立post-audit为PASS。

D435只修改执行基础设施：Overlay阶段运行根缩短为`/run/gs-z1-ak-s1`，并让cleanup在daemon不可响应时跳过
容器枚举、继续执行原有的路径、所有权、进程和mount安全收敛。提交`16e4de62`和`edd5c269`已在106通过完整
Z100L 5/5 self-test、compileall和Shell语法门；18项矩阵、镜像、artifact、probe、seed、容差和设备映射均未
改变。

当前状态更新为`z100l_segstride1_attention_kernel_repaired_final_preflight_pending`。后续严格按以下顺序：

1. 提交本非评分失败与修复记录，形成新的最终HEAD并同步106；
2. 在106复跑无设备质量门，确认Git工作树干净；
3. 使用全新证据目录运行只读Overlay kernel preflight，重新绑定最终HEAD与新短运行根；
4. preflight通过后停止，等待新的18项DCU0 formal授权；
5. 新formal完成后独立验证矩阵清单、数值分类、DCU1空闲和post-audit，再由用户审阅是否进入自然语义门。

旧preflight、授权、formal与cleanup证据只用于解释失败，均不得提升为新attempt输入；Managed attempt 6继续禁止。

修复后最终HEAD`3e86aa14deccf7b06703ce79c9777e9cd68f03b9`的只读preflight a2为PASS，用户授权的
formal a2完成全部18项且自动cleanup成功。数值为17项通过、1项不匹配：D430目标范围内的16个decode case
在BF16/FP16、默认/单segment和四种KV长度下全部通过；仅历史上已经轻微越界的FP16 2D prefill仍有一个元素
超过`0.001`容差，最大绝对误差为`0.001953125`。所有case三次确定、无NaN/Inf、无执行错误。

独立post-audit确认本实验容器、daemon、进程、mount、运行根和DCU使用全部恢复，但因为formal期间其他操作在
主Docker创建了一个`gpustack-worker`容器并增加两个GPUStack镜像，主Docker集合恒等门为FAIL。外部对象保留，
不由本项目清理；该漂移不改变隔离容器内的矩阵JSON，但使本次整体formal不能直接标为accepted。

当前状态为`z100l_segstride1_attention_kernel_result_ready_for_review_with_external_drift`。下一步只允许评审：

1. 是否把16/16 decode通过接受为Segment stride修复的直接证据；
2. 是否把FP16 prefill单元素越界拆为独立精度诊断，继续保持原容差；
3. 是否需要在主Docker维护窗口重跑同一矩阵以取得完整PASS post-audit。

在上述决定冻结前，不进入自然问题语义门，不调整容差，也不执行Managed attempt 6。

用户已接受D436：Segment-stride阶段按目标decode范围验收通过，真实矩阵结果继续记为17/18，不改写为18/18。
主Docker外部漂移对象经用户确认后按精确ID、无force删除；cleanup证据和reconciled post-audit均PASS，主Docker、
两张DCU及实验运行时全部恢复preflight基线。

当前状态为`z100l_segstride1_attention_decode_fix_accepted`。下一门更新为：

1. 复用新镜像与D427的两项自然问题，确认修复后的Triton unified-attention无需eager fallback即可精确返回
   `4`和`Paris`；
2. 新入口使用独立stage、容器、路径和证据目录，保持BF16、DCU0、模型、vLLM参数与历史自然问题基线一致；
3. 先完成无设备工具自测与最终HEAD只读preflight，再等待新的真实DCU授权；
4. 自然语义门通过后，才讨论Rust Worker Managed attempt 6和Runner选择接线；
5. FP16 2D prefill单元素误差另列诊断，不得通过放宽既有容差处理。

D436只解锁自然问题工具设计与只读准备，不授权启动模型容器，也不自动授权Managed。

### 修复镜像自然语义门

D437把下一门收敛为单一vLLM语义复核。D426-D427已经建立并通过CPU/FP32与直接Transformers BF16/DCU0
基线，因此不重复这两层；新门只回答“Segment-stride修复镜像在关闭eager attention回退时，是否能通过同一
自然问题”。固定输入如下：

1. Runner标签`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`，镜像ID
   `sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`；
2. artifact manifest SHA-256 `8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9`；
3. 模型`/data/models/gpupilot-qwen25-05b`，BF16、greedy、`max-model-len=2048`、显存比例0.5；
4. 复用`natural_prompt_probe.py`的两题，答案必须精确为`4`和`Paris`；
5. 环境仅含`VLLM_DCU_BF16=1`及`VLLM_ROCM_USE_SKINNY_GEMM=0`，不得出现
   `VLLM_GFX906_ATTN_EAGER_FALLBACK`；
6. 只映射DCU0四个设备节点，DCU1不得映射或占用，不创建Server、Cluster、Worker、Model或Instance。

提交`187171ce6952778ed3f19c172cdb4d79c1cdfea5`新增独立配置、入口、preflight、executor、watchdog、cleanup
和post-audit。执行核心从既有eager诊断抽出显式配置入口，但旧eager入口的结果文件、状态名和失败步骤保持不变。
新运行根为`/run/gs-z1-nat-s1`，嵌套containerd debug socket长度由self-test约束小于104字节；watchdog上限为
14400秒。

本机compileall、Black、Flake8、计划检查、Python契约块和`git diff --check`通过。106同步后，Python
compileall、全部Shell语法、Z100L 5/5 self-test、计划JSON和干净工作树均PASS；没有连接Hygon、启动隔离
daemon、创建容器或占用DCU。

当前状态为`z100l_segstride1_natural_semantic_tooling_ready_final_preflight_pending`。后续严格按以下顺序：

1. 提交本治理检查点并同步106，形成新的最终HEAD；
2. 在106复跑无设备质量门和干净工作树检查；
3. 使用全新证据目录运行只读preflight，绑定最终HEAD、镜像、artifact、模型、设备空闲和主Docker基线；
4. preflight通过后停止，等待用户对真实DCU0模型容器的单次明确授权；
5. 获授权formal只运行vLLM自然语义门，随后自动cleanup和独立post-audit；
6. 只有两题均精确通过且恢复审计PASS，才评审是否进入Managed attempt 6和Runner选择接线。

本记录不授权第5步；FP16 2D prefill精度问题继续保持独立，不阻塞该BF16自然语义门，也不得在本门修改容差。

最终HEAD`21abc293dfaef3d48e3e1893ccb25b3bbc53d989`在106通过无设备质量门后，只读preflight a1为
PASS。用户确认正式范围后，formal a1完成两项自然问题并自动清理，独立post-audit也为PASS：

- arithmetic响应精确为`4`，capital响应精确为`Paris`；
- 实际容器使用固定镜像ID`sha256:6753bb55...0df0`，命令导出BF16和关闭skinny GEMM变量，且没有
  `VLLM_GFX906_ATTN_EAGER_FALLBACK`；
- 容器非privileged，只映射DCU0的四个设备节点，三个bind mount均为只读，DCU1保持0%；
- 授权文件已退役，watchdog补救清理未触发；自动cleanup后隔离运行时归零；
- post-audit确认两张DCU恢复0%、主Docker与preflight基线一致、目标进程/端口/目录/容器均不存在。

当前状态为`z100l_segstride1_natural_semantic_result_ready_for_review`。下一步只有用户结果审阅：接受后才把自然
语义门标记为`accepted`，并另行讨论Managed attempt 6及Runner自动选择接线；本次授权已经消费，不能用于
任何后续模型容器、Worker或Server资源操作。

用户已接受D439，自然语义门状态更新为`z100l_segstride1_natural_semantic_accepted`。已证明的能力严格限定为
固定修复镜像在单DCU0上的显式vLLM语义，不把以下事项视为已完成：

1. Rust Worker从Server接收Model Instance并驱动该镜像的完整Managed生命周期；
2. Worker根据DTK、`gfx906`及模型后端自动选择该Runner；
3. 候选镜像从隔离cache向其他节点或Docker daemon的分发；
4. 多DCU、张量并行或其他海光型号；
5. FP16 2D prefill独立精度问题。

下一步只允许讨论并冻结Managed attempt 6与Runner自动选择的先后顺序、输入、成功条件和回滚边界。D439本身
不授权启动Worker、模型容器、DCU任务或创建Server资源；任何真实联调仍需新的最终HEAD、只读preflight和
一次性授权。

### Managed attempt 6显式修复镜像门

用户接受先完成Managed attempt 6、再单独实现Runner自动选择。D440把本门唯一运行候选固定为
`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`及镜像ID
`sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`；Model继续显式携带该不可变ID，
因此本次结果只回答“Rust Worker Managed生命周期能否驱动已验真的Z100L Runner”，不回答catalog选择。

实现提交`d06ba034b61ac9f48d7f61bdc2582d2942de3220`完成以下修订：

1. Hygon注入器只对实时`gfx906`设备同时设置`VLLM_DCU_BF16=1`和
   `VLLM_ROCM_USE_SKINNY_GEMM=0`，其他DTK架构不继承；
2. formal容器门要求上述两个变量存在，并拒绝任何`VLLM_GFX906_ATTN_EAGER_FALLBACK`；
3. 推理门使用算术和法国首都两项自然问题，Server与Worker直连都要求精确答案，随后经Server重复三轮；
4. a6资源名保持未消费身份，独立远端根改为
   `/data/gpustack-rust-worker/m8acc5h-z100l-segstride1-managed-a6`，短运行根为`/run/gs-z1-mgd-a6`；
5. Runner的镜像ID、标签、展开大小、artifact路径及manifest SHA-256全部更新为D433-D439接受值，正式入口
   继续禁止联网pull、主Docker导入、空缓存初始化和Runner替代。

本机Python compileall、Black、Flake8和`git diff --check`通过。106在同一提交上通过`cargo fmt`、Hygon
定向9项测试、Worker 216项单元测试、3项characterization、6项package contract、locked/offline workspace
check、全目标Clippy `-D warnings`、Python/Shell语法和五段工具self-test；远端HEAD与origin跟踪引用一致，
无跟踪文件漂移。该阶段没有访问海光、创建Server资源、启动隔离daemon或占用DCU。

当前状态为`z100l_segstride1_managed_attempt6_tooling_ready_final_preflight_pending`。下一步严格是提交本治理
检查点、同步106并复跑离线门，然后以最终HEAD和全新证据目录执行只读preflight。preflight PASS后必须停止；
创建Cluster/Worker/Model、启动隔离Docker、映射DCU0和运行vLLM仍须用户对最终HEAD、preflight manifest及
`M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-window`给出新的单次明确授权。Runner自动选择继续延期，
不得用本门结果宣称已经实现。

治理HEAD`3a0ee6acba0cfc7bf61fc1c2f897bdc2d4e92eb2`在106再次通过完整离线质量门；随后只读preflight a1
为PASS，manifest SHA-256为`3ecc89858f67c3cff78a8331ed171006975962e92b238a336de82acd5a1c5639`，release
Worker SHA-256为`4cc8c6476290a0e238b3d88b18e42256a9ad1fc90786102933eb89e39d922459`。55个证据文件全部为
0600，54条manifest记录覆盖除manifest自身外的全部文件；独立清单复算与秘密文件名审计通过，结果绑定
正确HEAD、正式Server health 200及冻结Runner缓存。此前根据截断终端列表得到的46项人工计数已纠正，
不改变封存manifest或PASS状态。

记录a1会产生新的治理HEAD，因此a1只作为工具与环境检查点，不能用于formal授权。当前状态保持
`z100l_segstride1_managed_attempt6_final_authorization_preflight_pending`：提交并同步本记录后，在新的最终HEAD
复跑离线门并使用此前不存在的a2证据目录重新执行只读preflight；a2通过后停止并等待用户正式授权。

### Managed attempt 6正式结果

最终授权HEAD`bdfd913a1ce4f367251a837b1cf3cc3ecd7d5522`再次通过全部离线门。a2只读preflight PASS后，用户
明确授权唯一a6写入窗口；watchdog最终退出0，formal、cleanup和独立post-audit均PASS。

正式链路创建Cluster 13、Worker 430、Model 37和Instance 129。WebSocket证据包含完整五状态，轮询证据从
scheduled采样到running。Instance实际容器使用冻结Segment-stride镜像，非privileged、host网络、没有
DeviceRequests，只映射`/dev/kfd`、`/dev/mkfd`、`/dev/dri/card1`和`/dev/dri/renderD128`。环境同时包含
`VLLM_DCU_BF16=1`与`VLLM_ROCM_USE_SKINNY_GEMM=0`，且不含attention eager fallback。

Server和Worker直连对两项冻结问题均精确返回`4`与`Paris`；Server路径再执行三轮，两题全部一致，容器ID
保持不变且RestartCount为0。主cleanup PASS；独立post-audit证明Server对象不存在、两张DCU均idle、实验
进程/端口/目录/mount归零、固定镜像缓存保留、主Docker与preflight基线逐项相同。一次性授权已删除，
watchdog补救cleanup未触发。

当前状态为`z100l_segstride1_managed_attempt6_result_ready_for_review`。下一步只允许用户审阅本次Managed
结果；接受后才把海光单DCU显式Runner Managed能力标记为accepted，并另行冻结Runner自动catalog选择阶段。
本次结果不覆盖自动选择、镜像分发、多DCU、其他海光型号或FP16 2D prefill精度问题。

### 常驻海光联调节点

用户已接受Managed attempt 6，并要求在Runner自动选择设计前先把海光Rust Worker常驻注册到106。该节点是
开发联调设施，不是新的formal attempt：长期Cluster固定为`hygon-z100l-cluster`（ID 14），Worker固定为
`hygon-z100l-worker`（ID 431），Worker API与metrics分别为`192.168.10.15:22150/22151`。

常驻链路使用四个systemd单元：106的`gpustack-z100l-tunnel.service`负责反向Unix Socket；海光的
`gpustack-z100l-docker.service`使用受保护的独立data-root，`gpustack-z100l-server-proxy.service`只在
127.0.0.1:28091暴露Server代理，`gpustack-z100l-worker.service`运行统一`worker run`。注册token只保存在海光
`/etc/gpustack-rust-z100l/registration-token`的0600 root文件中。当前四个unit均enabled/active，106可直连
health、ready和metrics，Server状态为ready；隔离Docker没有容器，两张DCU保持idle。

当前状态为`hygon_z100l_persistent_worker_active`。下一阶段可以讨论并冻结Runner自动选择设计；在该能力实现前，
模型部署仍须显式指定镜像ID
`sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`。常驻节点不得被解释为自动选择、
镜像分发或多DCU能力已经通过。

<a id="m8-dl"></a>
## M8-DL 公开 ModelScope 下载与部署

2026-12-22 补录用户已确认的 D444–D449。设计与接口基线为 `28732e77fdc1cd6c603094bd77bced5554a8026b`。
[专项方案](m8dl-modelscope-contract.md) 定义 CLI、归属与缓存策略，
[Server 对接需求](m8dl-rust-server-requirements.md) 定义 P0-A、P0-B 与 A01–A12。
本计划不改变海光常驻节点、Runner 自动选择或容器化的验收状态。

| 阶段与前提 | 实施内容 | 通过条件与证据 |
|---|---|---|
| DL.1 本地文件职责拆分，以上述提交为基线 | 先补测试并在旧实现运行，再将文件准备迁入 ModelFileManager。复用 DesiredState、Supervisor、现有结果上报和退出信号。 | 同一组测试在拆分前后通过。覆盖分片、失败、重复事件、归属和输入变化、最新对象完整 PUT。文件结果只有一个写入者，实例初始化及本地模型行为保持一致。 |
| DL.2 下载库，依赖 DL.1 的职责边界 | 实现纯 Rust gpustack-model-hub，解析公开仓库和固定 commit，模拟 HTTP 与临时目录。 | 验证嵌套文件、并发上限、断点续传及 200/206 异常响应、大小和摘要、路径安全与原子发布。无未验证目录进入 ready。 |
| DL.3 异步任务，依赖 DL.1–2 | 接入文件管理器，模拟 Server 和磁盘，覆盖去重、进度、取消、恢复和资源不足。 | 重启仅恢复仍被授权的任务，同一快照不重复传输，旧结果不会覆盖新任务，下载不阻断实例协调和心跳。 |
| DL.4 独立预下载，依赖 DL.3 和 P0-A | CLI 预下载、查询、状态及受支持的重试和取消，优先用 BGE 小仓库。 | 核对文件 ID、完整清单、字节、路径、进度和错误，无新增模型、实例、容器或 GPU 分配。并发保护未验证时不得宣称安全取消。 |
| DL.5 自动部署，依赖 DL.3 和 P0-B | 单次创建 Model，验证冷启动、下载中关联、已 ready 复用，测试 Qwen 生成和 BGE embedding。 | 记录关联、Watch、挂载和推理证据。冷启动经过文件准备，命中 ready 可立即进入 starting，热命中不重传权重。缺 P0-A 可先验证独立于预下载入口的用例，单独保留未测项。 |
| DL.6 可靠性与回归，依赖两条联调路径 | 按 A01–A12 核对隔离、并发、恢复、清理和本地兼容。 | 故障可恢复或明确失败，跨租户不可见且不可写，引用未清时拒绝删除。对比前后资源清单，不影响既有工作负载。 |

### 验证与停止条件

- DL.1–3 以锁定工具链、Cargo.lock、离线测试、格式化和 Clippy 为证据。仅使用临时目录与替身，
  不连接业务 Server、不下载模型、不调用真实 Docker 或 GPU。DL.1 不开放远程来源。
- 后续真实验证须另行确定源码、Server 版本、授权目标、模型快照、设备、现场基线和恢复方案。
  元数据删除默认保留磁盘，禁止清理用户本地模型。遇到身份或输入漂移、越权、校验失败或资源冲突，
  停止受影响路径并保留脱敏证据，只回滚本阶段拥有且获准清理的资源。
- 各阶段记录实现提交、测试结果、未通过项、直接实现报告和下一步。设计确认、离线通过与真实联调验收分开记录。

### DL.1 实现状态（2026-12-22）

`m8dl1_ready_for_review`。先在原实现运行本地文件回归测试（`8aae37c5`），再拆出独立受管的
ModelFileManager（`8d62d2a1`）。文件准备与实例初始化共用控制面快照，分别响应退出信号。
90 上 Linux Rust 工作区离线测试 302 项通过，格式、Clippy 和构建通过。仓库级
`make lint` 因缺少 uv 未完成，详见[执行记录](execution-log.md#m8dl1-verification)。
本轮未开放远程来源或执行真实部署。用户验收后进入 DL.2，先用模拟 HTTP 和临时目录验证下载库。

### DL.2 下载库实现状态（2026-12-22）

用户已验收 DL.1，按 D444–D449 进入 DL.2。当前为 `m8dl2_ready_for_review`。
`9f136075` 在 Linux 工作区新增 [gpustack-model-hub](../crates/gpustack-model-hub/src/lib.rs)。
公开仓库的版本解析、嵌套文件清单、限并发传输、Range 续传、重试、内容校验与原子发布已通过离线验证。
90 上下载库 20 项测试通过，工作区常规 322 项、全目标 328 项通过，两种统计口径重叠。
仓库级 `make lint` 因缺少 uv 未完成。详见[执行记录](execution-log.md#m8dl2-verification)。

本阶段只交付独立库。真实 ModelScope 的提交查询、文件摘要完整性及 CDN 跳转仍待联调。
验收后进入 DL.3，在 ModelFileManager 中接入持久化任务、授权复查、去重、进度、取消和恢复。
不在 DL.3 调用真实模型或业务服务。独立预下载与直接部署 CLI 仍按 DL.4、DL.5 交付。

### DL.3 Worker 异步下载任务实现状态（2026-12-22）

用户已验收 DL.2。按 D444–D449 完成 DL.3 离线实现 `e465531f`，当前为 `m8dl3_ready_for_review`。
统一 `worker run` 接收本机已分配的公开 ModelScope 整仓文件任务，完成按归属隔离、固定快照、
共享传输、磁盘准入、进度写回、最后订阅取消与重启复核。详见[架构](architecture.md#m8dl-hub)
和[执行记录](execution-log.md#m8dl3-verification)。90 上工作区离线常规测试 341 项、全目标 347 项通过。
仓库级 lint 未通过，变更范围单独检查通过。

本轮没有创建真实资源或开放远程部署。Server 条件写入、零进度且本地记录丢失时的版本判定仍有边界。
验收后进入 DL.4，先核对 P0-A 的创建、回读、租户权限、重试与删除契约，再接入独立预下载 CLI。
若尚缺真实入口，可先完成模拟测试，保留真实验收项。远程实例初始化与挂载仍在 DL.5。

### DL.4 独立预下载 CLI 实现状态（2026-12-22）

用户已验收 DL.3。按 D448、D449 从 `175b8d50` 进入 DL.4。实现提交 `9ae8dff0`。
[CLI 用法](cli-design.md#m8dl-cli)覆盖创建、精确查重、查询、等待、失败重试与超时续看。
90 上 19 项 CLI 专项测试、工作区常规 361 项及全目标 367 项通过。见[执行记录](execution-log.md#m8dl4-verification)。

当前为 `m8dl4_cli_ready_for_review`，真实验收为 `blocked_on_p0a_create`。106 上集合 Allow 仍为
GET、HEAD，缺少 POST。尚未联调实际下载、权限隔离、进度事件与 reset。普通 DELETE 无法保证
取消时仍在下载且无引用，暂不开放远程取消和清盘。待 P0-A 可用后，按[联调清单](m8dl-rust-server-requirements.md)
使用已核准的 Worker 和小仓库核对创建、重复请求、完整清单、大小与路径，比较前后资源。
P0-B 单独核验，DL.5 的部署和实例初始化尚未实现。

### DL.5 自动部署实现状态（2026-12-23）

用户同意从 DL.4 离线检查点 `a9555b63` 进入自动部署的离线实现。按 D444–D449，
`5e0b655b` 接入[部署命令](cli-design.md#m8dl-deploy)、实例初始化和[文件校验](architecture.md#m8dl-hub)，
`2e20c9de` 补全帮助与回归。保持本地路径、统一 worker run 和显式镜像。无新增依赖。
状态为 `m8dl5_offline_ready_for_review`。90 上离线工作区 374 项通过，含所有目标 380 项通过。
见[执行证据](execution-log.md#m8dl5-verification)。

- P0-A 仍缺独立文件 POST，无法完成独立预下载的真实验收。条件取消继续等待 Server 原子保护。
- P0-B 注册了模型 POST，文件创建、复用、权限、实例状态同步和实际推理仍待真实验收。
  106 目前未声明实例的直接文件 ID，先采用唯一匹配与本机固定版本双重检查。联调时核实关联与可见性。
- 下一步先确认测试版本、Worker、镜像、授权设备、现有实例与恢复方案。可优先单测 P0-B 的冷启动，
  P0-A 可用后再验证预下载中加入和 ready 命中，记录文件 ID、字节数、挂载、推理与恢复。
  保留 DL.6 独立验收，不将模拟传输计数作为真实下载证据。

### DL.5 在 106 上的首次真实验证（2026-12-23）

用户同意优先验证 Qwen 冷启动。当前 `m8dl5_106_download_verified_deploy_blocked`。
[执行记录](execution-log.md#m8dl5-106-download)包含来源、版本、证据位置和恢复状态。

- 106 仓库与新构建的 CLI 为 `a16657ac`。原 Worker 17 仍运行旧二进制，未重启。
  直接调用新构建的 Rust 库，在独立目录真实下载并校验了 Qwen2.5-0.5B-Instruct 整仓，
  11 个文件共 999,604,128 字节。同 Pin 复用通过。正式 Worker 缓存未预填。
- Worker 17 当前无模型实例，但唯一的 RTX 5090 存在其他用户的计算进程。
  未提交 Model、未请求 GPU 或更改线上状态。90 双卡各有运行实例，不迁移本次实验。
- Server 存在[指定 worker_id 仍返回其他节点文件](rust-server-model-file-worker-filter-issue.md)的问题。
  已验证列表和 Watch 初始回放，未验证增量事件和自动关联。P0-A 仍缺集合 POST。
- 继续前复查服务器版本和过滤范围、GPU 计算进程、既有实例、镜像、身份及恢复条件。
  使用同一 Worker 身份切换新版，验证健康后开始 Watch 并只创建一个精确指定 Worker 的 Model。
  核对关联、下载、实际只读挂载和推理，按所有权恢复现场。隔离下载结果不能替代 A04 或 A12。

### DL.5 在 90 上的生成模型冷启动和缓存复用（2026-12-24）

用户同意改用 90 GPU0 和独立 Worker，Server 仍为 106。当前状态
`m8dl5_qwen_cold_warm_verified`，见[实测记录及边界](execution-log.md#m8dl5-90-qwen)。

- 先保留一次错误镜像标签导致的失败。指定不可变摘要后，Qwen 在空缓存下完成整仓下载、
  逐文件校验、只读挂载、启动和 Server 推理。删除部署后，新部署复用同一文件并成功推理。
  两个原 Worker 和测试前资源均已恢复。后续 CLI 修正 `305f3336` 只做离线回归，未部署。
- [文件过滤复查](rust-server-model-file-worker-filter-issue.md)已通过指定 Worker 的 GET 和初始回放。
  106 现已声明 POST /v2/model-files。下一步回到 DL.4 的真实预下载、重复创建、
  归属和进度验证，再测 DL.5 下载中加入、远程 embedding 和完整冷启动事件。
- 单独复核首次推理短暂 404，以及状态切换和删除时的协调日志。保留 DL.6 的故障、
  恢复与本地回归。尚未完成整套 A04/A12 验收，此次维护窗口已关闭。

### DL.4 在 106 上的独立预下载与重试复查（2026-12-24）

当前为 `m8dl4_predownload_verified_retry_blocked`，见[执行记录](execution-log.md#m8dl4-106-bge)。

- A01 顺序重复提交通过，文件 39 和修正后的文件 41 均完成 BGE 整仓校验。
  A02 已覆盖实际进度、单项、列表和双身份 Watch，仍缺大于 4 GiB 的实测及固定 37% 场景。
- 新增 `download_attempt` 支持。A08 的失败可见性和未引用元数据清理已验证。
  106 在重置失败文件时要求数据库迁移，参见[Server 复测说明](rust-server-model-file-reset-migration.md)。
  等 Server 侧处理后，用新文件验证同 ID 重试成功和旧次数写入保护。未清理其他任务。
- 迁移问题只在重试路径复现。DL.5 可独立推进 A05 下载中加入和 A06 预下载完成后
  部署，优先验证同一 BGE 文件的复用和向量推理。开始前重新核对可用设备、目标节点及恢复条件。
  本次没有预留 GPU，临时节点和缓存均已清理。DL.6 并发、恢复和本地回归保留。

### DL.5 在 243 上验证 BGE 下载中部署与复用（2026-12-25）

当前为 `m8dl5_bge_join_reuse_verified_route_fix_offline`。见[执行记录](execution-log.md#m8dl5-243-bge)。

- 106 Rust Server 和 243 临时 Worker 434 使用文件 42 完成两轮向量推理。
  下载中加入时 CLI 观察到 40%，实例关联时继承 99% 并取得最终路径。A05 的实际场景通过，
  固定 37% 和多个关联实例仍待验证。A06 通过，第二轮无新文件事件或 Worker 权重传输。
  A12 的向量分支通过，同批向量一致。原 Model 45 恢复到 1 副本，新实例 146 调度回 Worker 24。
- 真实联调用 0766426d。后续 7ee3f04c 修复旧 starting 快照撤回健康路由的问题，已通过离线回归。
  复测时在首次 running 后立即发请求，同时记录 Worker 路由、Server 可见性和 vLLM HTTP 状态。
  删除时的短暂 404 继续独立观察，保留多次确认删除和容器归属校验。
- 维护窗口已关闭。A04 直接部署的完整冷启动事件、受控进度、真实故障与本地回归尚未全部验收。
  DL.6 继续核对并发、授权隔离、故障恢复、取消和清理。DL.4 的同 ID 重试仍待确认 Server 迁移。

### DL.6 下载可靠性与本地回归，第一轮离线验证（2026-12-25）

当前为 `m8dl6_offline_reliability_verified`。代码 `ab12afe8` 在 90 上完成
[故障复现与回归](execution-log.md#m8dl6-offline-reliability)，未部署到常驻 Worker。
按 [A01–A12](m8dl-rust-server-requirements.md) 保留真实联调要求。

| 范围 | 已有证据 | 后续验收 |
|---|---|---|
| A01–A03 创建与更新 | 106 已验证顺序重复创建和实际进度。本轮模拟 37% 和超过 4 GiB 的计数，拒绝与提交内容不符的回包。 | 验证真实大文件、指定进度的持久化及无效写入被 Server 拒绝。 |
| A04–A06 部署 | 已实测 Qwen 冷启动、BGE 下载中加入及 ready 复用。 | 补齐 A04 全过程事件、A05 指定 37% 和多实例，复核首次 running 时即时推理。 |
| A07、A09 并发和授权 | 模拟满载共享、不同版本分离及漏收改派事件。 | 验证 Server 并发创建去重、跨 Worker 独立准备、租户访问控制和分页。 |
| A08、A10、A11 重试与清理 | 模拟中断续传、重置、过期写入被拒和删除后恢复。 | 优先复核 106 的重试迁移，再测同 ID 重试、真实重启、在用删除及并发写保护。条件取消保持关闭。 |
| A12 兼容 | 生成和向量已有实测。本轮模拟远程失败与本地运行实例共存，以及发布后损坏。 | 真实环境核验本地模型推理、路由和容器不受远程故障影响。 |

下一步先核查 [106 的 reset 前提](rust-server-model-file-reset-migration.md)。本轮没有占用 GPU，
没有新增或恢复任何线上资源。完整 DL.6 验收仍在进行。

### DL.6 在 106 验证同 ID 重试、并发预下载和中断恢复（2026-12-28）

当前为 `m8dl6_106_retry_and_worker_resume_verified`。详见[联调与恢复记录](execution-log.md#m8dl6-106-recovery)
和[重置问题复测结论](rust-server-model-file-reset-migration.md)。初测使用 `cbf4c3e7`，
错误回包兼容修复 `137e0c3d` 已通过离线与真实预下载回归，未替换常驻进程。

- A02、A08、A11 的部分场景通过。受控写入 37% 后进入 error，原 ID 可重置到次数 1 并完成下载。
  旧次数的进度与 ready 被拒，元数据删除保留文件。106 上早先的重试阻塞已解除。
- A07、A10 的部分场景通过。4 个同时发出的独立预下载请求产生 1 条记录。两个同租户 Worker
  在同一主机上分别准备同一仓库。进度为 0% 时异常退出、进度为 32% 时正常停止，重启后均仅补写缺口。
- 待验证项包括跨租户受限身份及分页、不同物理节点、预下载与部署并发、在用删除和条件取消、
  真实断网与受控 Server 重启、真实大文件。下一步优先在隔离租户和可丢弃的关联实例上验证权限与
  引用冲突，禁止使用已有业务记录做删除测试。GPU 窗口仍需补 A04、A05、A12 及首次推理复核。

### DL.6 在用删除与并发文件关联（2026-12-28）

状态 `m8dl6_reference_protection_verified`，见[106 控制面联调记录](execution-log.md#m8dl6-reference-protection)。
使用真实 Rust Server 和 CLI、隔离集群、模拟 Worker 上报及真实 BGE 文件校验。没有启动推理容器。

- A07、A08。预下载和初始化请求重叠时只有一条文件记录。实例仍引用 downloading、ready 或
  error 文件时删除均被拒。移除最后一个部署后可删除元数据，磁盘内容保持完整。
- A05。第二个实例加入已有的 37% 任务，后续两个实例都收到 62% 和相同的 100% 就绪目录。
  此处 37% 来自受控上报，与此前在 243 的实际传输和推理证据分开。
- A11。观察到新引用先建立和无引用删除先完成两种顺序，均收敛到唯一有效记录。
  仍未验证取消与完成的原子条件，CLI 暂不开放 cancel。
- 下一步在设备和维护窗口落实后验证真实冷启动、首次 running 事件后立即推理、热复用与回收。
  跨租户访问控制及分页、受控断网和 Server 重启、真实大文件及本地部署共存继续单列。

### DL.6 超过 100 条的分页及同一集群的节点隔离（2026-12-29）

状态 `m8dl6_file_pagination_and_worker_scope_verified`。详见[106 分页和 Watch 验证](execution-log.md#m8dl6-file-pages)。

- A09 部分通过。真实 Server 和 CLI 对两个模拟节点的 101 条与 1 条文件逐项核对。
  分页、全量列表、初始回放、进度增量和删除事件符合各节点范围。另一节点读取或写入测试文件被拒。
  此结果限于同一归属主体。不同租户的受限身份、重置和删除权限、改派与重连另验。
- 90 真实 GPU 回归的独立二进制和配置已准备，尚未开启维护窗口。复查现场、配置定时恢复后，
  在 GPU0 上验证 BGE 的 A04 冷启动、首次 running 后即时推理、热复用和资源回收。
  真实断网、Server 重启、大文件和本地部署共存仍单列。

### DL.6 全量文件列表的异常响应防护（2026-12-29）

状态 `m8dl6_file_snapshot_guard_verified`。[修复及回归记录](execution-log.md#m8dl6-file-snapshot)
对应 f31fd94b。共享客户端对全量 ModelFile 响应检查条数及 ID 唯一性。
两项失败用例已通过，106 的 3 个现有节点完成只读 CLI 对照。未替换常驻程序。

下一次真实 GPU 回归使用 90 和 106 各自的 f31fd94b 构建。维护窗口尚待确认。
跨租户和其余 A09 场景、真实故障恢复与本地模型共存的验收范围不变。

### DL.6 在 90 的 GPU1 完成 BGE 冷启动和复用，首次推理仍有 503（2026-12-29）

状态 `m8dl6_bge_gpu1_reuse_verified_first_request_503`。见[完整实验记录](execution-log.md#m8dl6-gpu1-bge)
和[给 Server 团队的时序说明](rust-server-inference-readiness-gap.md)。GPU0 已有独立任务，用户指定改用 GPU1。
本次维护窗口已关闭，原有 Worker 已恢复，临时资源已清理。

- A04 完整状态和真实下载通过。A06 的 ready 复用再次通过，14 个文件一致，未重新下载。
- A12 的两轮稳态向量推理成功。两轮 running 后立即请求 Server 均为 503，复用轮同时直连
  Worker 成功。推理可用性独立于当前 CLI 等待条件。本轮保留首次失败，不延长或修改 --wait。
- 下一步与 Server 开发者对照可用目标发布和副本事件时序，之后复测首次请求。
  单独补验实例删除到本地缓存、日志和 manifest 自动清理完成的全过程。跨租户、受控故障、
  大文件和本地部署共存仍待验证。

### DL.6 删除中断与共享模型复用的离线回归（2026-12-30）

状态 `m8dl6_cleanup_recovery_offline_verified`。见[测试与联调准备](execution-log.md#m8dl6-cleanup-recovery)。
88a68a02 和 e23e2500 仅补充测试。已复现旧 running 快照遇到 404，以及删除容器后对账被关闭
信号打断的行为。后续确认实例已删除可继续清理，保留共享模型供新实例使用。实例 156 的历史
404 仍缺请求级证据。首次推理 503 继续独立跟踪。

下一步是 A12 真实本地模型与失败预下载共存验证，待确认 90 GPU1 维护窗口。
需重新检查两端分配、设备及预备脚本，配置超时恢复，保持 GPU0 和两台 Server 运行。
删除后以 Worker 的 deleted 记录、容器消失、实例缓存及日志和 manifest 消失共同验收。
本次离线结果不能计入真实联调，跨租户、受控故障及大文件范围保持不变。

### DL.6 本地 Qwen 与失败预下载共存、自动清理（2026-12-30）

状态 `m8dl6_local_chat_and_cleanup_verified`。见[现场时间线和证据](execution-log.md#m8dl6-local-failure)。
90 GPU1 和 106 的窗口已关闭，原服务及资源已复核。

- A12 本地共存通过。文件 164 进入 error，已有本地实例 160 始终 running。
  11 次对话均成功，其中 3 次与下载事件区间重叠。容器没有重启或替换，源文件内容未变。
- 自动清理通过。观察到容器消失但实例文件尚存的短暂阶段，随后三类文件均自动消失，
  Worker 发出 deleted 结果。今后先核实上述结果再停临时 Worker。
- 后续先核查 A09 跨租户受限身份和隔离条件。远程部署失败全链路、受控断网和 Server 重启、
  大文件及并发取消保护仍单列。首次向量推理 503 需按[原复现条件](rust-server-inference-readiness-gap.md)
  复测。本次本地稳态对话未覆盖该问题。
