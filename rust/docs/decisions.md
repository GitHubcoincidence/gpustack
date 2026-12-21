# GPUStack Rust 重写：已接受决策

除明确标为 pending 的项目外，下列决策均已接受。架构变更必须先讨论，再新增带日期的修订记录；不得为了迁就实现困难而静默修改。

## 2026-10-17 设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D001 | 第一阶段重写边界 | 先重写 Worker，保留现有 Server | 提供可测试的兼容边界，避免同时重写控制面。 |
| D002 | R1 后端 | 只支持 vLLM | 先打通一条完整路径，再增加后端变量。 |
| D003 | R1 runtime | Linux/NVIDIA 上的本地 Docker | 匹配验证主机，并把 Kubernetes、Podman 与其他厂商排除在第一次验证之外。 |
| D004 | 分布式推理 | 只支持同一 Worker 的单/双 GPU | 在不引入 Ray 或跨 Worker 协调的情况下验证 tensor parallelism。 |
| D005 | Runner | 复用现有 `gpustack/runner` 镜像 | vLLM 仍是 Python/CUDA 软件；重建镜像载荷与 Worker 控制逻辑无关。 |
| D006 | Runner 选择 | 模型显式镜像，其次配置默认值，否则报错 | 避免隐藏 catalog 选择与静默版本不匹配。 |
| D007 | Runtime 包 | 原生 Rust 子集，不依赖 Python subprocess、PyO3 或 FFI | 在限制 R1 runtime 范围的同时，产出可独立部署的 Worker。 |
| D008 | 模型来源 | 只支持本地模型目录 | 将 Worker 执行与下载、缓存复杂度分开。 |
| D009 | 开发拓扑 | 先以宿主机进程 bring-up，R1 强制使用 Worker 容器 | 简化早期调试，但不降低生产部署门禁。 |
| D010 | 生产拓扑 | Worker 容器通过宿主机 Docker Engine 管理同级 vLLM 容器 | 符合预期 GPUStack 部署模型，并支持独立于进程的工作负载恢复。 |
| D011 | 网络路径 | R1 中 Server/gateway 直接访问 vLLM | 在核心生命周期打通前，不实现 Worker proxy 与 tunnel。 |
| D012 | 源码管理 | 可写 fork `GitHubcoincidence/gpustack`；上游 `gpustack/gpustack`；分支 `codex/rust-worker` | 保持历史可审计，并把项目工作与 upstream main 分离。 |
| D013 | 开发主机 | 90 是主要 Linux/GPU 工作树与验证主机，但不是唯一源码副本 | 硬件相关工作靠近目标环境，同时让 Git 保持权威。 |
| D014 | Git 认证 | 根据用户明确选择，在 90 上使用账号级 SSH key | 使用用户 GitHub 账号的权限；通过专用 key、文件权限、脱敏与后续撤销来控制较宽权限风险。 |
| D015 | 现有部署 | 保留 Server；只在批准的 GPU 测试窗口 drain 并停止 Python Worker | 防止 GPU 重复计算，并支持立即回滚。 |
| D016 | 兼容基线 | 固定 M1 发现的实际 Server 部署，R1 期间不升级 | 让协议证据可归因、可复现。 |
| D017 | CLI 产品原则 | CLI-first；每项已支持的用户/运维能力都具有稳定 CLI | 使重写结果可脚本化，并杜绝只能从 Web 操作的流程。 |
| D018 | 二进制命名 | 迁移阶段为 `gpustack-rs`，最终为 `gpustack` | 避免与已安装 Python 命令冲突，同时保留最终公开接口。 |
| D019 | 运行模式 | Managed 与 Lab adapter 复用同一 reconciler/runtime | 支持早期 CLI 演示，同时不创建第二套生产控制面。 |
| D020 | Managed 部署 | Model CLI 调用 Server；Server 仍是期望状态权威来源 | 保留调度、授权、数据库状态、gateway 行为与恢复语义。 |
| D021 | Lab 证据 | Lab 仅用于隔离诊断/冒烟，绝不能作为正式 Managed 证据 | 防止把本地容器成功运行误报为 Server 兼容。 |
| D022 | Worker API | 只实现 R1 probe、文件检查、模型日志、配置读取、token 验证与 metrics | 支持本地路径部署和 CLI 日志，而不引入 proxy、K8s、benchmark、cache 或 GGUF 范围。 |
| D023 | 协调 | 事件加启动/重连/周期性权威 full sync | 从事件丢失中恢复，并防止基于临时 cache 做破坏性决策。 |
| D024 | 所有权 | 每次变更前用完整 mode/Worker/instance/spec label 校验 | 保护未知、Python 所有、Lab 以及其他 Worker 的容器。 |
| D025 | 退出行为 | 不删除健康的 Managed 模型容器 | 允许 Worker 进程/容器重启，并在不中断模型的情况下重新接管。 |
| D026 | Workspace | 四个 crate：CLI、client、Worker 与 runtime | 这些边界由 CLI-first 范围所需的依赖和职责支持。 |
| D027 | 配置 | CLI > environment > YAML > defaults；secret 只记录文件引用 | 支持自动化，同时避免 secret 值进入配置历史。 |
| D028 | 性能 | R1 必须测量性能，但通过/失败门禁是兼容性和可靠性 | 在建立受控基线前，不作缺乏证据的性能优势声明。 |
| D029 | 治理文档语言 | `rust/docs/` 中文为权威版本；技术标识保留英文；对外 MkDocs 另行编写英文版 | 便于当前协作与长期实验记录阅读，同时遵守顶层 `docs/` 的 English-only 约束并避免双语副本漂移。 |
| D030 | 日常开发工作流 | 90 主机工作树优先直接修改、验证、提交并推送；本地仓库作为备用与必要审阅副本 | 避免每次在本地和 90 间手工同步，并让构建与部署验证靠近目标环境。 |

## 2026-10-18 M1 已确认身份信息

已部署兼容基线固定为 GPUStack `v2.2.3`、commit `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365` 和 image digest `sha256:55ecc762950a32641b6a4d96195c0662ef72998eaeeda31bba0e8e218d41afef`。R1 首选 Runner 固定为 `quay.io/gpustack/runner:cuda13.0-vllm0.25.1` 的 digest `sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`。首选验证模型目录为 `/home/wujiaxing2/flowscale-system-validation/models/Qwen-7B`。完整环境、端口、网络与模型 identity 见 `environment-baseline.md`。

这些 identity 的确认不等于 Runner/模型或 Rust Worker 已通过。实际加载、单/双 GPU、Managed 协议、容器化 Worker 与回滚仍按后续门禁验证。

## 2026-10-18 M2 工具链固定

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D031 | Rust toolchain | R1 开发固定 Rust `1.99.1-x86_64-unknown-linux-gnu`，使用 rustup minimal profile，并安装 `rustfmt` 与 `clippy` | 使用已验证的明确版本，避免开发主机、后续容器与 CI 因浮动 stable 产生不可归因差异；仓库级 pin 在 M2 workspace 检查点提交。 |

该决策只固定开发工具链，不改变 R1 scope、Server 兼容基线、Runner、模型或部署拓扑。

## 2026-10-19 实现可解释性与阶段汇报门禁

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D032 | 代码注释硬门禁 | 最初采用 `missing_docs = "deny"` 并要求全部公开项具有 Rustdoc；该方案因产生过量模板化注释被 D034 修订 | 保留决策演进记录；该方案不再作为当前门禁。 |
| D033 | 阶段详细实现报告 | 每个实现阶段在请求验收前，必须由执行者直接在聊天中说明功能、实现机制、数据流、模块、依赖取舍、证据、安全边界、限制、未实现项和下一步；长期文档只保存检查点摘要，不能代替直接报告 | 让用户能在不了解代码细节的情况下准确判断每一阶段实际完成了什么，并避免只看到“测试通过”却无法审阅实现内容。 |

这两项是所有后续阶段的通用质量门禁，也追溯应用于尚未接受的 M3-B。它们不改变 R1 产品范围、Server 协议或部署拓扑。

## 2026-10-19 注释密度修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D034 | 关键必要注释 | 取消 `missing_docs = "deny"` 和逐项公开 API 文档要求；只对安全边界、状态转移、协议偏差、恢复逻辑、所有权检查、关键数据流和非直观算法要求英文注释；缺少关键注释与注释过量均视为门禁失败 | 用户要求的是帮助理解和维护的关键注释，而不是覆盖每个字段的模板化说明；注释过多会遮挡代码并增加同步成本。 |

D034 只修订 D032 的注释密度和检查方式。D033 的阶段详细实现报告要求保持不变，R1 产品范围、协议、依赖与运行行为均未改变。

## 2026-10-20 Server 权威 Worker 身份纠偏

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D035 | Worker 注册身份权威与恢复 | 首次注册以后以 Server 返回的 Worker `id`、`name` 和 `worker_uuid` 为权威，并将三者写入 `<data_dir>/managed/worker-identity.json`；身份元数据必须先于 Worker token 持久化。重启时由 token 调用 `me` 核验 `id` 和 `name`，由受保护的本地元数据恢复 `worker_uuid`。若只有元数据而没有 token，则使用注册凭据和已持久化的 Server UUID 重注册同一 Worker；若只有 token 而没有元数据，则拒绝启动。 | 固定 v2.2.3 的注册路由会忽略客户端首次提交的 `worker_uuid` 并生成 Server UUID，注册响应包含该 UUID，但 `me` 响应不包含。先写元数据使注册后崩溃能够恢复同一 Worker；token 无元数据时无法安全确定 UUID，必须 fail closed。 |

M3-A 中“注册请求 UUID 与响应 UUID 相同”的 synthetic fixture 语义，以及 M3-C 中依赖该等值关系的身份断言，自本决策起标记为 `invalidated`，不得继续作为兼容性证据。M3-A 的其余协议形状、M3-B client 与 M3-C 控制循环结论保持有效。该修订不授权真实 Server 注册或其他写请求。

## 2026-10-20 Managed 状态机与 Lab 边界纠偏

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D036 | Managed ModelInstance 状态机 | R1 完整保留 `PENDING -> ANALYZING -> SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING -> RUNNING`，并按固定 v2.2.3 的 Scheduler、Server Controller 与 Worker 职责推进；`ERROR`、`UNREACHABLE` 保留原旁路语义 | 状态词汇相同但跳过控制步骤不等于协议兼容；状态所有权会直接影响容器启动、恢复与 Server 可见性。 |
| D037 | 本地模型与 ModelFile | `local_path` 仍通过 ModelFile 控制链；Worker 不进行网络下载，但负责安全校验、分片解析并上报完整 ModelFile `ready/error` 结果，Server 据此推进 ModelInstance 的 `downloading/starting` | ModelFile 是原 Server 协调 ModelInstance 的必要资源，而不只是远程模型下载器。 |
| D038 | Lab 状态 | Lab 不创建 ModelInstance/ModelFile，也不写 Server 状态；使用本地 `CREATED/PREPARING/STARTING/RUNNING/FAILED/STOPPED`，与 Managed 复用模型路径解析、planner、Docker runtime、日志和健康检查 | 允许 CLI 独立演示真实执行能力，同时不伪造 Managed 协议证据或引入第二套生产控制面。 |
| D039 | 里程碑顺序 | 在 M3-D 前加入 M3-C.2，离线补齐 ModelFile schema/fixture/client/list/watch/update 与控制缓存；M6 拆为文件准备状态协调和 `STARTING` 后 runtime 两部分 | 第一次真实控制面集成应覆盖 Worker 所需的三类资源，并在启动容器前固定状态所有权门禁。 |

D036–D039 修订了最初设计中“本地模型不经过下载阶段”和只同步 Model/ModelInstance 的假设。修订时 Rust Worker 尚未实现 Docker workload、ModelFile manager 或 Managed reconciler，因此没有需要作废的运行时或 GPU 证据；M3-C 已接受的身份、heartbeat/status、Model/ModelInstance watch/full-sync 结论继续有效。M3-D 的真实写路径仍需单独批准。

## 2026-10-20 M3-D 隔离真实控制面设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D040 | M3-D 运行模式 | 新增显式 `gpustack-rs worker run --control-plane-only`；只启动身份、探针、heartbeat/status 和三类控制资源同步，不初始化 GPU、Docker、vLLM、ModelFile 准备或 ModelInstance reconciler | 让第一次真实集成只验证控制面协议，不能因默认初始化路径意外执行工作负载。 |
| D041 | 不可调度双重门禁 | 注册时提交 `maintenance.enabled=true`，并上报空 `gpu_devices`；maintenance 是主要调度隔离，空 GPU 是独立防御 | 固定 v2.2.3 调度器只接受 `READY` Worker；只依赖空 GPU 不能覆盖未来 CPU/offload 等候选路径。 |
| D042 | 最小 Worker HTTP 能力 | 从 M4 提前实现独立端口上的 `GET /healthz`，只表示 Rust 进程存活；M3-D 不提供 readiness、metrics、文件、日志或推理 API | Server 必须能够探测真实 Rust Worker，不能借用 Python Worker 端口，也不能把存活误报为完整工作就绪。 |
| D043 | 隔离身份与目录 | 名称 `rust-m3d-r760xa`、IP `10.213.80.90`、网卡 `eno8403`、health 端口 `20150`、无 metrics 端口、数据目录 `/home/wujiaxing2/.local/state/gpustack-rust-worker/m3d`、注册令牌文件 `/home/wujiaxing2/.config/gpustack-rust/m3d-registration-token` | 与现有 Python Worker 的 `10150/10151`、身份和数据完全隔离，并给重启恢复提供固定位置。 |
| D044 | 凭据策略 | 优先使用专用 cluster registration token；若创建不便，可在另获明确批准后把现有 Python Worker 的 `GPUSTACK_TOKEN` 直接写入权限为 `0600` 的文件，整个过程不得在终端、日志、Git 或证据中回显 | 保持凭据来源可撤销、可审计，同时为当前部署保留安全的实际执行路径。 |
| D045 | 阶段与外部写入门禁 | M3-D.1 只做代码、fixture/mock 测试和实现报告；M3-D.2 才读取获批凭据并对真实 Server 注册、heartbeat/status。接受本设计不授权 M3-D.2 | 把实现审阅与真实系统变更分开，使用户能在任何外部写入前检查完整行为。 |
| D046 | 验收后身份处理 | 验收后停止 Rust 进程，但保留 maintenance Worker identity 和本地状态供 M4 复用；完整删除只在最终清理、身份失效或用户针对精确 Worker ID 另行批准时执行 | Worker identity 本应跨重启持久；保留不可调度身份既能验证恢复，也避免各阶段重复注册和危险级联清理。 |

M3-D.2 的第一次运行至少持续 6 分钟，以覆盖多轮 heartbeat/status、watch 保活和一次五分钟周期 full sync；正常停止后使用相同数据目录再次运行约 2 分钟，证明恢复同一 Server 身份且不产生重复 Worker。该阶段不要求 drain 或停止 Python Worker，因为 Rust Worker 处于 maintenance、上报空 GPU 且没有 runtime 路径；任何后续 GPU、Docker 或 vLLM 测试仍必须使用单独维护窗口。

## 2026-10-21 M3-D 凭据生命周期修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D047 | M3-D 注册凭据语义与生命周期 | 固定 v2.2.3 不预签发 per-Worker registration token；首次注册使用现有默认 Cluster 的共享 registration token，由用户通过隐藏输入写入 M3-D 专用 `0600` 文件。首次运行确认 Worker identity 和 per-Worker token 完整落盘后删除该 Cluster token 本地副本；不使用 admin API key、不读取 Python Worker 环境，也不额外创建 Cluster | “专用”只指隔离文件而不是新的注册凭据。共享 Cluster token 能创建 Worker，必须缩短落盘时间；Server 返回的 per-Worker token 才是后续恢复所需的最小权限身份。 |
| D048 | 完整身份恢复不依赖 Cluster token | M3-D.1.1 把 supervisor 的 registration token 读取改为可选：完整 identity 加 Worker token 可以独立恢复；首次注册或 metadata-only 恢复仍要求 Cluster token，缺失时 fail closed。完成离线门禁和详细报告前不得进入 M3-D.2 | 身份状态机本已区分注册凭据和 Worker 凭据，外层强制每次读取 Cluster token 会扩大共享 secret 驻留时间，也无法证明真正的持久身份恢复。 |

D047 修订 D044 中“专用 cluster registration token”和读取 Python Worker `GPUSTACK_TOKEN` 的备选表述：固定 v2.2.3 的 Cluster token 是共享 bootstrap secret，本阶段只为它创建专用文件；不再把读取现有 Python Worker 环境作为 M3-D.2 的正常或备选路径。

修订后的 M3-D.2 在首次正常停止并确认两份 Worker 身份文件后删除本地 Cluster token 副本，再使用相同数据目录运行约 2 分钟，证明只靠 per-Worker token 恢复同一 Server 身份且不产生重复 Worker。其余运行时长、隔离和维护窗口边界不变。

## 2026-10-21 M3-D.2 真实集成运行手册冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D049 | 操作责任与分段门禁 | M3-D.2 的全部命令由用户在 90 主机亲自执行；助手逐段提供命令与目的说明，只审阅用户返回的非敏感输出。每一段必须验收后才提供下一段，registration token 和 Worker token 永不发送到聊天 | 让真实外部写入保持在用户直接控制下，同时避免凭据进入对话记录或因一次性交付整套命令而绕过中间门禁。 |
| D050 | 证据目录与 Server 可达性 | 正式证据写入 Git 外固定 `0700` 目录 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m3d2-formal`；证据不得保存 token 或 Authorization header。Server 到 Rust health 的方向使用一次 `docker exec gpustack` 内的只读 HTTP probe 验证 | 将运行证据与源码提交分离，并直接验证 Server 容器实际使用的网络方向；临时 probe 不改变容器或工作负载状态。 |
| D051 | 首次注册凭据失败处置 | 首次注册尝试一旦开始，无论成功或失败，都删除精确路径上的本地 Cluster token 副本；需要重试时由用户重新隐藏输入。失败时不自动删除身份文件、Server Worker row 或其他状态 | 缩短共享 bootstrap secret 的驻留时间，并避免在结果不明时用级联清理破坏可审计现场或误删已签发身份。 |
| D052 | 正式运行时序 | 正式二进制必须从冻结后干净 HEAD 重新构建并记录 commit 与 SHA-256。首次运行用 SIGINT 超时边界持续 370 秒，在约 60 秒和 330 秒观测；第二次在确认身份完整且已删除 Cluster token 副本后持续 130 秒。正常结束保留 maintenance Worker 和本地身份 | 370 秒覆盖多轮 30 秒 heartbeat/status 和一次五分钟 full sync；第二次明确验证只靠 per-Worker token 恢复同一 ID/UUID。固定构建 identity 使证据可归因。 |

冻结参数继续使用 Worker `rust-m3d-r760xa`、Server `http://127.0.0.1`、`r760xa`、`10.213.80.90`、`eno8403`、端口 `20150`、D043 的 token/data 路径和无 metrics 配置。现有 Python Worker 在本阶段保持运行；control-plane-only、maintenance 和空 GPU 三项约束意味着无需为此次控制面验证安排 GPU 维护窗口。

## 2026-10-21 M3-D.2 执行授权与失败证据修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D053 | M3-D.2 操作者修订 | 用户在预检、构建、凭据准备门禁完成后明确授权助手代为执行剩余正式命令；该授权仅修订 D049 的操作者，不改变二进制、身份、时序、观测、秘密处理、失败停止和验收条件 | 保留用户对真实外部写入的显式授权，同时使助手可以完成长时间观测和证据归档；授权没有扩展到 Docker workload、GPU、vLLM 或 Python Worker 操作。 |
| D054 | CLI 参数层级错误的处置 | 第一次调用因把 Worker 配置参数放在顶层解析器而以退出码 2 结束；该目录保留为 `invalidated`，不覆盖、不计入正式结果。确认没有 Server 写入或本地身份后，通过官方登录端点重新获取 Cluster token，在 `validate-config` 验证 `gpustack-rs [global] worker [worker options] run --control-plane-only` 后使用新证据目录重试 | 区分运行手册命令错误与 Worker 实现失败，保留失败链，并遵守 D051 在首次尝试退出时删除 Cluster token 的要求。 |

D053 只覆盖本次 M3-D.2 剩余执行；后续真实部署、维护窗口和破坏性操作仍需按各自门禁单独授权。D054 没有改变 370/130 秒时序或验收口径，旧 `first-run/` 证据不得作为成功证据，正式首次结果位于 `first-run-retry-1/`。

## 2026-10-21 M4 资源盘点与 Worker API 设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D055 | M4 运行模式 | 新增显式 `worker run --resource-api-only`；启用真实系统/NVML、M4 Worker API 和 metrics，继续 maintenance，并禁止 Docker、ModelFile/ModelInstance reconciler 与 vLLM；M3-D control-plane-only 语义保持不变 | 把资源/API 兼容证据与模型 runtime 风险分开，并避免已有安全模式随实现扩展而漂移。 |
| D056 | 固定端口与模型根目录 | Worker API 使用 `10.213.80.90:20150`，metrics 使用 `10.213.80.90:20151`，允许模型根目录为 `/home/wujiaxing2/flowscale-system-validation/models`；Python Worker 继续使用 `10150/10151` | 已只读确认候选端口空闲，并与现有服务隔离；固定根目录使文件 API 可以执行严格 containment。 |
| D057 | Worker API 认证与安全增强 | 注册完成后的 API 只接受持久化 per-Worker token，使用 constant-time 比较和通用 401；不接受 Cluster registration token。文件路径必须为绝对路径并 canonicalize 到允许根目录内，配置和日志只暴露受控白名单 | Cluster token 是共享 bootstrap secret，已按生命周期删除；Python v2.2.3 缺少 base-path containment，Rust 有意收紧而不影响合法路径。 |
| D058 | Readiness 兼容偏差 | resource-api-only 的 `/readyz` 固定返回 503；未来完整 Managed 只有 runtime 先决条件和首次权威收敛后才返回 200。`/healthz` 继续用于 Server reachability | 固定 Python v2.2.3 的 readyz 常量 200 不能表达 M4 尚无 Docker/reconciler；有意义的 readiness 能防止把资源/API 测试误报为完整 Worker。 |
| D059 | M4 分段验收与维护窗口 | M4-A 冻结契约/fixture/依赖，M4-B 离线实现，M4-C 宿主机只读 NVML smoke，M4-D 停止 Python Worker 后做正式 Server 集成并恢复；只有 M4-D 通过才接受 M4 | 只读采集可与 Python Worker 共存，但两个 Worker 同时向 Server 声明相同物理 GPU 会造成资源重复；正式上报必须使用维护窗口。 |
| D060 | M4 依赖策略 | 依赖类别冻结为 `axum`、`nvml-wrapper`、`sysinfo`、`prometheus-client` 和 `subtle`；准确版本只有在 Cargo cache、Rust 1.99.1/MSRV 和 locked/offline build 审计通过后才能写入锁文件 | 先固定职责而不猜测版本，避免在 90 网络受限环境引入不可离线复现或不兼容工具链的依赖。 |

M4-D 的维护窗口必须另获用户对精确 stop/start 命令的明确授权。接受这些决策只允许进入 M4-A；不授权 M4-B 代码实现、M4-C 真实 NVML 读取、停止 Python Worker、启动 resource-api-only 或任何 Docker/vLLM/GPU 工作负载。

## 2026-10-21 M4-A 精确契约与依赖版本冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D061 | Worker API 精确兼容边界 | 固定 route、query、响应 schema、日志文件规则、配置白名单和 Python 资源 metric 名称；接受 Bearer 与 `X-API-Key` 两种传输但只校验 per-Worker token。相对路径为 400，根目录或 symlink 越界为 403，安全根目录内不存在为 404，`file-exists` 的安全未存在目标为 200/false；model config 上限固定 16 MiB。容器日志在 resource-api-only 返回 501，PUT config 返回 405，其他延后 route 返回 404 | 把兼容性、安全增强和不支持边界变成可测试契约，避免 M4-B 在实现时从模糊设计自行选择行为。 |
| D062 | M4 依赖准确版本 | M4-B 输入固定为 `axum 0.8.9`（`http1,json,query,tokio`）、`nvml-wrapper 0.13.0`、`sysinfo 0.39.6`（`disk,system`）、`prometheus-client 0.25.1` 和 `subtle 2.6.1`，不启用未列出的 default feature。版本已在独立 scratch crate 中用 Rust 1.99.1 完成 online locked check 和断网 locked/offline check；M4-B 仍须在实际 workspace 更新 lock 后重复全部门禁 | 证明准确版本在 90 的 cache、固定工具链和离线模式可用，同时不让一次 scratch 结果替代真实 workspace 依赖集成。 |
| D063 | 资源和 readiness 失败语义 | 资源 rate 固定为 `0..=100` 百分比；GPU 与文件系统改为固定 v2.2.3 类型，GPU memory 使用 bytes。NVML 初始化、双 A100 枚举或关键 identity 失败时 resource-api-only fail closed；`/healthz` 仍可表示存活，但 `/readyz` 和 `gpustack:rust_worker_ready` 固定不可用/0 | 空 GPU 上报会把资源采集失败伪装成成功，且与 M3-D 的 control-plane-only 隔离语义混淆；明确单位可避免 dashboard 和 Server 资源值出现百倍偏差。 |

D061–D063 已随 M4-A 获用户接受。该接受允许进入 M4-B 的 mock/fake 驱动离线实现，但不授权读取真实 Worker token、启动 resource-api-only、访问真实 NVML、更新 Server、停止 Python Worker 或执行 Docker/vLLM/GPU 工作负载。

## 2026-10-21 M5-A Docker runtime 与 Lab 契约冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D064 | 共享部署契约 | `gpustack-worker` 生成版本化 `WorkloadSpecV1`，Lab 与 Managed 共用 planner、reconciler、Docker runtime、健康、日志和清理；只有期望状态 adapter 与状态回写目标不同 | 让 Lab 验证的执行实现可以直接进入 M6，而不形成第二套 Worker 或生产控制面。 |
| D065 | Docker 实现边界 | Rust 通过 Unix socket 原生调用 Docker Engine API，不执行 `docker` CLI，也不依赖 Python `gpustack-runtime`；M5 只实现单 vLLM container 所需子集 | 保持独立 Rust Worker，同时避免复制第三方 runtime 的 Kubernetes、Podman、pause container 和多组件抽象。 |
| D066 | Workload identity | normalized spec 使用规范化 JSON 的 SHA-256；所有变更前必须重新匹配 implementation、schema、mode、local owner、deployment 与 spec hash。Lab owner 独立原子持久化，不依赖 Server identity 或 token | 使幂等接管和危险操作有不可混淆的身份边界，并保护 Python、Managed 和未知容器。 |
| D067 | M5 Runner 安全基线 | 正式 smoke 使用 M1 固定 Runner digest、`pull=never`、host network、10 GiB shared memory、NVIDIA DeviceRequest、只读模型 mount、独立可写 cache、restart policy `no`、`no-new-privileges` 且默认非 privileged | 对齐固定 Runner 的必要运行方式，同时坚持最小权限；若 smoke 证明需要放宽，必须先讨论并记录修订。 |
| D068 | Lab 网络与端口 | Lab vLLM 只绑定 `127.0.0.1`，自动端口范围为 `42000-42063`；Managed 后续绑定 Worker IP 并使用 Server 分配端口 | Lab 只由本机 CLI 验证，不应暴露到局域网；独立端口范围降低与 Python/Managed 分配冲突。 |
| D069 | Lab 生命周期与幂等性 | 状态保持 `CREATED/PREPARING/STARTING/RUNNING/FAILED/STOPPED`；只有 `/v1/models` 返回期望模型才进入 RUNNING。同名同 spec 可返回、重启或重建，同名异 spec 必须冲突；失败保留现场，stop 不删除，cleanup 默认 dry-run | Docker running 不是模型可用证据；保留现场和拒绝隐式替换使诊断、恢复和清理可审计。 |
| D070 | M5 单 GPU 约束 | M5 只允许一张 GPU 和 tensor parallel size 1；CLI index 必须解析为稳定 UUID，活跃或不能可靠确认空闲的 GPU 拒绝使用，不提供强制抢占 | 先验证最小完整 vLLM 路径，并防止与现有 Worker 或其他任务争用物理 GPU。 |
| D071 | M5 分段门禁 | M5-A 冻结契约；M5-B 离线 runtime；M5-C 离线 Lab CLI/reconciler；M5-D 获批后做无 GPU Docker 集成；M5-E 单独维护窗口完成 Qwen-7B 单 GPU Lab smoke 并恢复 Python Worker | 把代码正确性、Docker 变更和 GPU 风险分离，任何阶段失败都能停在明确边界。 |

M5-A 接受只允许进入 M5-B 的离线代码实现和 mock/fake 测试。准确 Docker Rust client
版本必须先通过 Cargo cache、Rust 1.99.1/MSRV、locked/offline 与依赖范围审计后才能
写入 workspace。M5-A 不授权连接真实 Docker socket、创建或删除 container、停止
Python Worker、加载 Runner、访问 GPU 或运行模型；M5-D 和 M5-E 分别需要新的明确
授权。

## 2026-10-22 M5-B 精确依赖与离线实现决策

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D072 | Docker client 与 hash 依赖 | 固定 `bollard 0.21.1`，关闭 default features，仅启用本地 Unix socket 所需的 `pipe`；固定 `sha2 0.10.9` 生成 normalized spec SHA-256。两个版本均写入 workspace `Cargo.lock` | `bollard` 直接提供类型化 Docker Engine API，避免执行 `docker` CLI；最小 feature 集不引入 TLS、SSH、BuildKit 或 websocket。`sha2` 只承担本地规范化身份计算，不改变网络或运行时权限。 |

D072 已在独立 scratch crate 和实际 workspace 中通过固定 Rust 1.99.1 的 locked/offline
检查，并在 M5-B 详细实现报告后获用户接受。该决策只覆盖 M5-B 源码和离线测试，不授权
连接真实 Docker socket、创建或删除 container、停止 Python Worker、访问 GPU 或运行
模型；接受结果只解锁 M5-C 离线实现。

## 2026-10-22 M5-D 无 GPU Docker 集成设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D073 | M5-D 分段与工具边界 | M5-D.0 只离线实现 `worker runtime info`、共享完整 label 校验函数和不随正式 CLI 发布的 Rust example probe；M5-D.1 另获授权后只读连接 Docker 并完成 daemon/image/service/GPU 预检；M5-D.2 再获授权后才创建诊断容器 | 把产品需要的只读 CLI、可审计验证工具、外部读取和 Docker 变更分开；不向公共 CLI 暴露任意 create/remove 原语。 |
| D074 | 无 GPU 诊断容器契约 | 使用 M1 固定且已缓存的 Runner digest，禁止 pull、GPU request、mount、端口和网络；容器非 privileged、启用 `no-new-privileges`、restart `no`、auto-remove false，只执行输出 readiness 标记并最多 sleep 120 秒的 `/bin/sh` 命令 | 在复用真实固定镜像和真实 Docker API 的同时排除模型、GPU、网络和宿主机文件变量；有界命令在验证进程异常时也会自行停止。 |
| D075 | 所有权、失败与证据 | 每个 run 使用唯一 name、owner、run-id 和 spec hash；create/start/inspect/log/stop/remove 全部走 Rust runtime。错误 owner 必须由共享 label 校验拒绝，现有 Python 容器只做只读拒绝验证。失败时仅在完整 tuple 匹配时清理，不使用名称或 `docker rm -f` 正常路径；正式证据写入 Git 外 0700/0600 目录并要求最终零残留和 Python 服务前中后不变 | 让真实变更仍受与生产 workload 相同的失败关闭原则约束，并使成功、失败和清理证据可归因且不泄露凭据。 |
| D076 | M5-D.1 只读预检门禁 | 使用现有 `worker runtime info` 验证 Rust 到 Docker 的 ping/version 路径，并使用精确格式化的 Docker 只读查询验证固定 Runner、受保护容器和历史残留；前后复核服务、GPU、进程与端口。禁止 probe、pull、exec、日志、完整 inspect 和任何容器变更，Python Worker 全程运行 | 在 M5-D.2 变更前验证真实环境，同时避免扩大公共 CLI 或把只读诊断提升为容器、vLLM、模型和 GPU 兼容证据。 |
| D077 | 共享 GPU 主机隔离修订 | M5-D.1/D.2 继续不申请任何 GPU；预检只要求未来目标 GPU0 `GPU-52e4ed55-...` 无计算进程并保持空闲，允许 GPU1 上已识别的外部任务继续运行。GPU1 的 UUID、进程 identity 和资源快照须前后保持可归因，本项目不得信号、停止或修改它。M5-E 只允许按 GPU0 精确 UUID 分配，仍需独立维护授权和 Python Worker drain | 把隔离边界收紧到稳定 GPU UUID，使共享主机上的无 GPU验证不被无关 GPU1 任务永久阻断，同时防止索引漂移、`all` GPU 分配或干扰其他用户。 |

用户接受 D073–D075 只授权 M5-D.0 的离线源码、fake/mock 测试和 Rust 门禁，不授权
连接真实 Docker socket、运行 `worker runtime info`、inspect 真实镜像、创建诊断容器或
读取 GPU。M5-D.1 和 M5-D.2 必须分别获得新的明确授权；M5-E 维护窗口边界不变。

M5-D.0 接受后，用户另行接受 D076 并明确授权执行 M5-D.1 的只读 Docker、容器元数据和
GPU 预检。该授权不包含 `m5d_docker_probe --execute`、镜像 pull、容器 create/start/
stop/restart/remove、`docker exec`、服务变更、模型加载或推理；M5-D.2 仍须单独授权。

首次 M5-D.1 因 GPU1 上已识别的外部 vLLM 任务在原“全卡空闲”门禁停止后，用户接受
D077，明确把未来目标固定为 GPU0，并允许 GPU1 外部任务保持运行时重试 M5-D.1。
该修订不授权当前无 GPU阶段使用 GPU，也不授权 M5-D.2 或 M5-E。

## 2026-10-22 M5-E 单 GPU Lab smoke 设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D078 | M5-E 分段门禁 | M5-E.0 在 Python Worker 运行时只读验证源码/二进制、模型 identity、固定 Runner、Server 资源、服务、GPU0、GPU1 外部 principal、端口和历史残留；M5-E.1 另获明确维护授权后才停止 Python Worker、创建 vLLM container、挂载模型和申请 GPU0 | 把会改变服务和 GPU 状态的正式 smoke 与可提前发现阻断条件的只读检查分离，避免在维护窗口内临时修订输入。 |
| D079 | 固定 smoke 输入 | 使用 `/home/wujiaxing2/flowscale-system-validation/models/Qwen-7B`、固定 Runner digest、GPU0 完整 UUID、`127.0.0.1:42000`、served name `qwen-7b-m5e`、tensor parallel 1、maximum model length 2048、GPU memory utilization 0.5、dtype auto、trust remote code 和 eager execution；模型只读、独立 cache 可写，禁止 pull、GPU1、privileged 和 force remove | 固定最小单卡配置和可复现实验 identity，降低显存、图编译与网络变量，同时仍验证真实 Qwen-7B/vLLM 路径。 |
| D080 | 正式 CLI 与验收序列 | M5-E.1 依次验证 deploy/list/status/logs、`/v1/models` readiness、同 spec 幂等、异 spec 冲突、completion 与 chat 非空响应、stop/remove、cleanup dry-run/execute；前后 Server Model/ModelInstance/ModelFile 不增加，最终恢复 Python Worker 且无 Rust container、端口、cache、进程或 GPU0 残留 | 让 smoke 覆盖用户可观察的完整 Lab CLI，而不把单次容器启动误当成 M5 完成。 |
| D081 | 失败关闭与回滚 | 正常和失败清理都只操作可重新证明完整 ownership tuple 的资源，不在同一正式 run 中换镜像、模型、GPU、放宽权限或使用强制删除。独立 watchdog 负责有界回滚；若所有权无法证明或 GPU0 残留不可归因，则停止自动处置且不让 Python Worker 与未知 GPU workload 并行，保留 Server 并请求人工决策 | 在优先恢复现有 Worker 的同时，避免为了自动回滚而删除未知资源或制造 GPU 争用。 |

用户接受 D078–D081 并授权执行 M5-E.0。该授权允许只读连接现有 Server、Docker 与
NVML，并允许在 Git 外建立受保护的配置和证据目录；不授权停止或重启 Python Worker、
创建/启动/停止/删除 container、挂载模型、申请 GPU、运行 vLLM 或推理。M5-E.1 必须在
M5-E.0 通过并交付审阅后获得新的明确维护窗口授权。

## 2026-10-22 M5-E Qwen ChatML 前置条件修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D082 | Qwen ChatML 内容、identity 与传递 | 以固定模型 `qwen_generation_utils.py::make_context` 为语义来源，冻结 `rust/fixtures/m5e/qwen-7b-chatml.jinja`：无显式 system 消息时仍生成空 system 块，随后逐条生成 system/user/assistant ChatML 块，`add_generation_prompt` 时追加 assistant 起始块。fixture 文件 SHA-256 为 `0d06c62751b46ff03bde0e08ae4d351f056e95885b3c258382492686965af15d`；删除唯一结尾 LF 后的有效模板为 381 bytes，SHA-256 为 `74c5628e34e1d05c43a639966d7f5861d01cfd89ebafa39b3976f4d6c12dfd14`。M5-E.1 只能以一个 `--vllm-extra-arg=--chat-template=<template>` CLI 参数传入，Rust 将其保存为结构化 flag/value 并作为两个独立 container argv 元素传给 vLLM；禁止 `eval`、临时修改模型目录或新增模板 mount | 固定模型的 tokenizer 没有 template，而 vLLM 0.25.1 在这种情况下要求显式提供。内联单行模板是 vLLM 的正式输入形式，既不改变只读模型目录和 mount 契约，也避免 shell 在容器内再次解析 Jinja 内容；hash、渲染样例和 argv 回归测试使正式 smoke 输入可复现。 |

D082 是对 D079 固定 smoke 输入和 D080 chat 验收的有意补充，不改变模型、Runner、GPU0、
端口、显存参数、CLI 序列或回滚边界。该 fixture 只声明 string content 与
system/user/assistant 消息，不声明 tool calling、多模态消息或其他 Qwen 版本兼容性。
用户审阅 fixture、CLI 解析、workload argv、Jinja 渲染、Rust 门禁和环境隔离报告后，
已接受 D082 与 M5-E.0.1。该接受只解除 chat template 的设计前置条件，不证明真实模型
加载或推理，也不授权 M5-E.1；维护窗口继续需要新的明确授权。

用户随后明确授权了 M5-E.1 首次维护窗口。尝试 1 在创建任何 deployment、container、
cache 或 GPU request 前因 `127.0.0.1:42000` 瞬时 bind 冲突停止并完成回滚；事后直接
bind 可用，故根因尚不能归于某个持续外部连接。该结果不修改 D079，也不授权自动换端口
或重试。把端口门禁从 LISTEN 检查加强为紧邻 deploy 的真实 bind 检查目前只是待讨论
修订，接受前不得写成新的冻结决策。

## 2026-10-22 M5-E.1 重试端口门禁修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D083 | 固定端口真实 bind 双门禁 | 保持 D079 的 `127.0.0.1:42000` 和全部 workload spec 不变；停止 Python Worker 前执行一次短生命周期真实 bind，drain 后完成服务/GPU 检查，再执行第二次真实 bind。第二次成功后不插入其他网络命令并立即执行同 spec deploy；任一次失败都不得 deploy，drain 后失败必须直接回滚。不得把诊断 socket 保持为监听、杀死未知连接、改端口或借重试调整模型参数 | 尝试 1 证明 LISTEN 快照不能替代应用实际 bind，且预检与 deploy 间存在竞态窗口。双门禁把可提前发现的冲突移到服务切换前，并缩短最终 bind 到 deploy 的窗口，同时保留 CLI 自身的最终失败关闭检查。 |

用户接受 D083，并明确授权用完全相同的固定 spec 和 GPU0 重试 M5-E.1；授权允许再次
停止并恢复 `gpustack-worker`，以及在门禁通过后创建、启动、停止和删除唯一 Lab 容器。
授权不允许更换端口、模型、Runner、GPU、ChatML、显存参数，不允许处置未知 socket，
也不把尝试 1 提升为正式结果。

同 spec 重试已验证 D083：两次真实 bind 均通过，唯一 Lab 容器也取得了精确 GPU0；但
固定 Runner 的 vLLM 0.25.1 明确拒绝 `QWenLMHeadModel`，因此 D079 当前冻结的模型与
Runner 组合不能通过 M5-E。该事实不自动修改 D079；后续须以新的决策在“保留 Qwen-7B、
改用兼容 Runner”和“保留当前 Runner、改用受支持模型”之间取舍。正式失败还证明 Lab
cache ownership 与回滚重入需要代码修复；二者完成无 GPU 验证前，不得请求新的 GPU
维护窗口。

## 2026-10-22 M5-E 模型兼容性修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D084 | 新单 GPU smoke 模型 | 保留 D079 的固定 Runner digest，模型改为 `Qwen/Qwen2.5-0.5B-Instruct` revision `7ae557604adf67be50417f59c2c2f167def9a775`，目标路径为 `/home/wujiaxing2/flowscale-system-validation/models/Qwen2.5-0.5B-Instruct`。Lab name 使用 `m5e-qwen25-05b-gpu0`，served name 使用 `qwen2.5-0.5b-m5e`；GPU0、42000、TP=1、max model length 2048、GPU memory utilization 0.5、dtype auto 与 eager 不变。使用模型内置 chat template，不传旧 Qwen-7B ChatML 或 `--trust-remote-code` | 该公开非 gated 模型仅约 1 GB，架构为当前 vLLM 支持的 `Qwen2ForCausalLM`，能同时覆盖 models、completion 和 chat 验收，并避免为了旧 `QWenLMHeadModel` 降级 Runner。固定 revision 和本地 manifest 防止上游 main 漂移。 |

D084 模型 revision 由 10 个顶层文件组成，总计 999,604,126 bytes；
`model.safetensors` 为 988,097,824 bytes，其上游 LFS SHA-256 为
`fdf756fa7fcbe7404d5c60e26bff1a0c8b8aa1f72ced49e7dd0210fe288fb7fe`。正式下载须固定
revision，并对全部文件生成本地 SHA-256 manifest。优先经本机 VPN 下载后通过局域网 SSH
传输；下载、传输和完整性检查均不授权停止 Python Worker、创建 Lab 容器或使用 GPU。

## 2026-10-22 M5-E 清理与回滚修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D085 | 容器运行身份与回滚重入 | 共享 workload 契约升级为 `WorkloadSpecV2` 和 schema label `2`；把 Worker 进程的有效数字 `UID:GID` 作为 `container_user` 写入规范化 spec、spec hash 和 Docker `user`，并由 Worker 固定 `USER=gpustack`、`LOGNAME=gpustack`、`HOME=<deployment-cache>/home` 及四个 cache 环境变量。`lab stop` 在记录的容器已经缺失或没有 container ID 时直接收敛为 `STOPPED`，不执行 Docker 变更；容器仍存在时继续要求完整 ownership tuple 后才能 stop | 让 Runner 写入的 cache 与宿主 Rust Worker 属主一致，消除需要 root 修复容器的清理路径；同时使 `status → stop → remove` 能在中断后安全重入，而不降低对仍存在容器的失败关闭边界。运行身份会改变容器行为，因此必须进入 spec hash 并显式升级 schema。 |

D085 实施时 Lab 中没有 deployment、container 或 cache，只有可继续使用的本地 owner 记录，
因此没有迁移活动 workload。旧 schema manifest 在读取时继续失败关闭，不做静默转换。
该修订只授权无 GPU、无网络、无模型 mount 的 Runner 探针；不授权停止 Python Worker、
申请 GPU 或重新运行 M5-E.1。

## 2026-10-23 M6-A Managed 文件准备设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D086 | M6-A 状态边界 | M6-A 只实现并验证 `SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING` 与 ModelFile `downloading -> ready/error`；`--managed-file-only` 到 `STARTING` 即停止协调动作，不连接 Docker、不创建容器、不运行 vLLM、不把实例写为 `RUNNING` | 先独立证明 Server/Worker 状态所有权和文件准备协议，避免把真实 Server 写入与 Docker/GPU runtime 风险混在同一实现门禁。 |
| D087 | Managed 端口责任纠正 | 以固定 v2.2.3 源码为准：Worker 在处理 `SCHEDULED` 时从 `40000-40063` 分配或复用服务端口，并把 `port`、`ports` 与 `INITIALIZING` 一起完整写回；分配必须排除权威实例已占端口、执行 Worker IP 真实 bind 检查、拒绝处置未知占用者 | 旧设计中“Server 分配 Managed 端口”的表述与兼容 oracle 不符；Python Worker 的 `_assign_ports` 明确在 Worker 侧、写 `INITIALIZING` 前完成分配。 |
| D088 | 本地 ModelFile 解析 | R1 仅支持允许根目录内的绝对 `local_path`。解析必须 canonicalize symlink、拒绝越界或不存在路径；目录和普通文件返回 canonical path，分片文件验证编号完整、总数一致并稳定排序；递归计算大小。成功写 `resolved_paths`、`size`、`download_progress=100`、`ready`，失败写脱敏有界消息与 `error`，不进行网络下载 | 让本地模型与远程模型一样经过 ModelFile 控制链，同时把路径安全和不完整分片阻断在容器启动之前。 |
| D089 | 协调与全量更新 | watch/full-sync 只触发按 ID 去重的协调。每次 ModelInstance/ModelFile PUT 前必须重新 GET 最新 public 对象，复核 Worker assignment、状态、source 与关键输入，再从最新对象构造完整 update；状态已经前进、assignment 改变或不在 R1 范围时不写入 | v2.2.3 使用完整替换且没有 ETag；刷新不能消除所有竞态，但能避免从陈旧 watch cache 主动覆盖已知字段，并使重复事件保持幂等。 |
| D090 | M6-A CLI 前移与补充 | 把 `context add/use/list/remove` 和 `model deploy/list/get/status/delete` 的控制面实现前移到 M6-A；`model logs` 与 `inference models/chat/completion` 仍留在 M6-B。新增 `worker maintenance enable/disable <worker>`，所有命令通过 Context 的运维凭据调用 Server，Model CLI 不直接访问 Docker | M6-A 真实验证不能依赖 Web UI 或未文档化的 curl；显式 maintenance CLI 补齐了让保留 Rust Worker 临时可调度并安全恢复的运维缺口。 |
| D091 | M6-A 分段门禁 | M6-A.0 冻结契约；M6-A.1 离线实现端口、文件解析和协调器；M6-A.2 离线实现 Context/最小 Model/maintenance CLI；M6-A.3 另获授权后执行真实 Server、无 Docker 的文件准备 smoke。真实 smoke 精确调度到 Rust Worker GPU0，停在 `STARTING`，随后删除测试资源、恢复 maintenance 和原 Python Worker | 把源码正确性、CLI 对等、真实控制面写入及服务维护拆开授权；任一阶段失败都能停在没有 vLLM/GPU workload 的明确边界。 |

D087 仅取代 D068 中“Managed 使用 Server 分配端口”的责任表述；D068 关于 Lab 使用
loopback、`42000-42063` 端口池及其隔离理由继续有效。Managed 端口以 D087 的 Worker
侧 `40000-40063` 分配规则为准。

用户接受 D086–D091 只解锁 M6-A.1 的离线实现、fixture 和 fake/mock 测试。它不授权读取
运维凭据、改变 Worker maintenance、创建或删除真实 Model/ModelInstance/ModelFile、停止
Python Worker、连接 Docker、创建容器、申请 GPU 或运行推理。M6-A.2 仍是离线 CLI
实现；M6-A.3 的真实 Server 写入和维护窗口必须在前两段分别报告并获接受后另行授权。

## 2026-10-24 M6-A.2.1 Managed 生产入口接线修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D092 | 增设离线接线门禁 | 在 M6-A.2 与 M6-A.3 之间增设 M6-A.2.1，只实现并离线验证 `worker run --managed-file-only` 的正式 CLI 与 supervisor 接线；M6-A.3 继续作为单独授权的真实环境门禁 | M6-A.1 已实现协调器、M6-A.2 已实现控制面 CLI，但正式 `worker run` 尚不能启动协调器。若直接进入真实 smoke，测试命令与生产代码路径不闭合。 |
| D093 | Managed file-only runtime 组成 | `--managed-file-only` 与其他 Worker mode 互斥；复用 resource-api-only 的持久 Worker identity、真实 system/NVML 资源、Worker API、metrics 和 control plane，并接入 `ManagedCoordinator`。启动时要求目标 Worker 已处于 maintenance，但进程不得自动修改 maintenance；模式内不得构造 Docker client、WorkloadSpec、容器或 vLLM runtime | 该模式只负责把 Server 托管状态推进到文件准备边界，同时保留 M4 已验证的只读资源面和显式运维所有权，避免离线接线阶段扩大外部副作用。 |
| D094 | 观察性与接受边界 | supervisor 以脱敏结构化事件记录 ModelInstance/ModelFile ID、观察状态、分配或复用端口、文件结果和 `STARTING` no-op；优雅退出输出有界摘要。实现只运行 fixture/fake/mock、fmt、check、Clippy、test、doc-test 和 build，完成后状态为 `ready_for_review` 并交付 D033 详细报告 | 真实 smoke 前必须能审计 Worker 看到了什么、做了什么和为何停止；离线证据不能被误写成真实 Server、Docker 或 GPU 证据。 |

D092–D094 是对 M6-A 门禁拆分的纠正，不改变 D086 的状态所有权和 `STARTING` 边界，
也不扩大 R1 能力范围。用户接受该修订只授权 M6-A.2.1 的文档、源码和离线测试；不授权
读取真实 token、连接真实 Server、改变 maintenance、停止 Python Worker、访问 Docker
socket、创建容器、申请 GPU 或运行推理。M6-A.3 仍须在 M6-A.2.1 报告获接受后另行授权。

## 2026-10-24 M6-A.2.2 ModelFile 清理 CLI 修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D095 | 增设 ModelFile 清理门禁 | 在 M6-A.2.1 与 M6-A.3 之间增设 M6-A.2.2，增加 `model file get <id>` 和 `model file delete <id> --yes`，并先以 mock transport 和离线质量门禁验证 | Server 删除 Model 时会级联删除 ModelInstance，但独立 ModelFile 缓存记录不会自动删除；若直接执行真实 smoke，现有 CLI 无法满足 D091 的测试资源清理要求。 |
| D096 | 删除安全语义 | `model file delete` 只接受正整数 ID，删除前 GET 最新对象，只允许有明确 Worker 归属和非空本地路径的 `local_path` ModelFile；必须显式确认，并固定调用 `DELETE /v2/model-files/{id}?cleanup=false`。Server 仍被 ModelInstance 引用时的冲突门禁保持权威 | 精确 ID、最新对象检查和 Server 引用检查共同限制误删；`cleanup=false` 只删除 Server 元数据，绝不删除 90 主机上的共享模型文件。 |
| D097 | 授权和证据边界 | M6-A.2.2 只修改 Rust client/CLI、契约测试和文档；通过后状态为 `ready_for_review`，交付详细实现报告并等待用户接受。它不读取真实凭据、不连接真实 Server、不改变 maintenance、不停止 Python Worker，也不访问 Docker 或 GPU | 清理能力本身先在离线边界内验收，不能因为它服务于 M6-A.3 就提前获得真实环境权限。 |

D095–D097 是对 D091 回滚闭环的必要补充，不改变 M6-A 的状态边界、模型、GPU、Runner、
Worker 身份或正式 smoke 解释。M6-A.3 仍拆为独立只读预检和另行授权的维护窗口。

## 2026-10-24 M6-A.3 真实文件准备验证手册冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D098 | 两级执行授权 | 把 M6-A.3 明确拆为 M6-A.3.0 独立只读预检和 M6-A.3.1 真实维护窗口。预检可以核对 Git/二进制/Server/Worker/模型/GPU/端口/Docker/Python Worker 基线并在 Git 外准备受保护证据，但不启动 Rust Worker、不修改 Server 资源或 maintenance、不停止 Python Worker。预检通过和共同审阅后，M6-A.3.1 仍须新的明确授权 | 可提前发现 identity、冲突和回滚材料问题，又不让“方案已接受”或“预检通过”被误解为允许真实写入和服务切换。 |
| D099 | 固定 smoke 输入和正确终点 | 唯一测试 Model name 为 `m6a3-qwen25-05b-gpu0`，固定 Qwen2.5 revision/local path、Runner digest、Rust Worker、GPU0、TP=1、max model length 2048、GPU memory utilization 0.5、dtype auto 和 eager。部署不得使用 `--wait`；通过终点是 Server 权威 `STARTING` 保持 60 秒和 Rust no-op，不是 `RUNNING` | `model deploy --wait` 只在 `RUNNING` 成功，而 M6-A.3 按 D086 有意不启动 runtime；禁止 `--wait` 防止把正确的 `STARTING` 误判为失败或诱导实现越界。固定 name 和 spec 让清理与证据能按精确 ID 归因。 |
| D100 | 状态链和零 runtime 门禁 | 300 秒内用 Rust 结构化事件、CLI 与 Server 快照共同证明 `SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING` 和 ModelFile `downloading -> ready`；同时证明没有 Docker client/container、vLLM、inference listener、GPU compute process、可归因显存增长或 `RUNNING` 写入 | 最终状态本身不能证明端口和 ModelFile 责任正确；组合时间线验证各层所有权。零 runtime 证据确保 M6-A 和 M6-B 的风险边界没有漂移。 |
| D101 | Python Worker 隔离和有界时限 | 即使 GPU0 预检空闲，正式 M6-A.3.1 仍只在维护窗口内停止并最终恢复精确 `gpustack-worker` 容器；Server 始终运行。Rust 启动、状态链、`STARTING` 保持和总 watchdog 分别使用 120、300、60 和 900 秒的有界时限，失败不在同一 run 内临时换输入或无限延长 | Python 与 Rust Worker 同时报同一物理 GPU 会削弱调度和状态证据的归因，即使没有即时 compute process。固定时限让失败可判定，避免观察结果后调整协议。 |
| D102 | 清理、恢复和证据 | 清理顺序固定为先恢复 Rust maintenance，再删除精确 Model/ModelInstance，随后重新 GET 并以 `cleanup=false` 删除精确 ModelFile 元数据，核对本地模型未变，停止精确 Rust PID，最后恢复原 Python Worker 并做资源 ID/容器/端口/GPU 零残留差分。任何恢复或清理失败都使正式 run 失败。Git 外证据不得包含 secret | Server 删除 Model 不自动删除独立 ModelFile；先隔离调度再窄范围删除可避免新任务和误删。`cleanup=false` 保留共享模型数据，最终恢复门禁确保成功状态链不能掩盖环境破坏。 |

D098–D102 的完整检查组、停止条件、执行顺序、回滚和证据契约见
`m6a3-managed-file-runbook.md`。固定 ModelFile 冲突检查是硬门禁：若 Rust Worker 已有同一
`local_path` 的 ready 记录，正式 run 会复用缓存而不能证明 `downloading -> ready`，因此
预检必须停止且不得自行删除该记录。

用户接受本手册只把 M6-A.3.0 标记为 `frozen`，不授权实际连接 90 环境执行预检。
M6-A.3.0 和 M6-A.3.1 的执行必须分别获得后续明确授权；M6-A.3.1 的授权还必须明确包含
停止和恢复 Python Worker、改变精确 Rust Worker maintenance 以及创建和删除唯一测试
Model/ModelInstance/ModelFile。两段均不授权 Docker workload、GPU workload 或推理。

## 2026-10-24 M6-A.2.3 只读预检 CLI 补全

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D103 | 增设只读 CLI 前置门禁 | 在 M6-A.2.2 与 M6-A.3.0 之间增设 M6-A.2.3，实现 `worker get <worker-id-or-exact-name>` 和 `model file list --worker <worker-id-or-exact-name>`，只使用 Context 的运维身份和类型化 Server client | M6-A.3.0 必须用产品 CLI 核对精确 Worker 和同 Worker 的 ModelFile 冲突；Web UI 或临时 curl 会破坏 D090 的 CLI-first 证据链。 |
| D104 | Worker 安全投影 | `worker get` 的数字 selector 按 ID 查询，其他 selector 只接受精确名称；无结果和重名均失败关闭。JSON 与 table 只输出明确白名单字段，不透传 Worker `extensions`、provider config、principal ID 或未知扩展；固定 v2.2.3 的 public 响应没有 `worker_uuid` 时不伪造该字段 | Worker public schema 会展平服务端扩展，直接序列化完整对象可能把与预检无关的敏感或不稳定字段带入终端和证据。精确解析避免因模糊匹配检查错误节点。 |
| D105 | 按 Worker 的 ModelFile 列表 | `model file list` 必须显式提供 `--worker`，先按 D104 解析唯一 Worker，再请求 `/v2/model-files?page=-1&worker_id=<id>`；结果按 ModelFile ID 稳定排序。JSON 返回与 `model file get` 相同的 `ModelFilePublic` 数组，table 固定显示 ID、Worker ID、source、state、local path、size、progress 和更新时间；空列表是成功 | 强制 Worker scope 可避免全局枚举和错误归因；稳定顺序和一致 schema 便于预检比较及自动化取证。 |
| D106 | 实现与授权边界 | M6-A.2.3 只修改 Rust CLI、mock/fixture 测试和治理文档，不新增依赖，也不实现 ModelInstance list。通过离线质量门禁后状态为 `ready_for_review`，必须交付 D033 详细报告并等待用户接受；M6-A.3.0 仍需单独明确授权 | 只读命令的实现不能被解释为允许读取真实 token、连接真实 Server 或开始预检，更不能授权维护窗口、Docker、GPU 或推理操作。 |

D103–D106 只关闭 M6-A.3 手册已经识别的产品 CLI 缺口，不改变 D086–D091、D098–D102
的状态链、回滚和分段授权。用户接受本设计只授权文档、源码和离线测试；不授权读取真实
凭据、连接真实 Server、改变 maintenance、停止 Python Worker、访问 Docker 或使用 GPU。

## 2026-10-24 M6-A.3 operator Context 准备门禁

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D107 | operator 凭据类型 | Context 必须使用固定 v2.2.3 Server 创建的正式 API Key，不使用 `/auth/login` 产生的 session JWT，也不复用 Cluster registration token 或 per-Worker token | 源码核对确认 `/auth/login` 只把 120 分钟 JWT 写入 cookie；Rust CLI 固定发送 Bearer，而 Server 会把 Bearer 解析为 API Key。把 session JWT 写入 token 文件会稳定认证失败，其他系统凭据则具有错误身份和权限。 |
| D108 | 最小权限与生命周期 | 通过本地管理员的隐藏式交互登录创建唯一 `rust-worker-m6a3-operator-20261024` API Key，scope 仅为 `management`，有效期固定 7 天。M6-A.3.1 完成、项目中止或凭据不再需要时，删除该 Key 和本地 Context/token；过期不得被解释为预检失败，必须重新走凭据准备门禁 | M6-A.3 只需要 Worker、Model 和 ModelFile 管理 API，不需要 inference scope。短期、阶段专用凭据限制泄露窗口，又为预检审阅与维护窗口授权保留合理时间。 |
| D109 | secret 输入与落盘 | 用户只在 90 主机终端以无回显方式输入用户名和密码；密码、cookie、API Key 完整创建响应只进入 mode `0600` 的临时文件，且不进入参数、shell history、聊天、Git 或证据。最终 token 文件固定为 `/home/wujiaxing2/.config/gpustack-rs/credentials/m6a3-operator.token`，Context 固定名 `lab90`，Server URL 为 `http://127.0.0.1/`；临时 secret 在 Context 只读验证后逐文件清除 | Rust Context 只保存 token 文件引用；受限文件和最小暴露面符合既有 credential 契约，并避免再次把密码或 token 带入聊天及进程参数。 |
| D110 | 失败证据保留与重跑路径 | 已停止的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal` 永久保留为 attempt 1，不删除、不改名、不覆盖。下一次获授权的完整预检固定使用尚未创建的 `m6a3-formal-attempt-2`。Context 准备成功只解除前置条件，不自动重跑 M6-A.3.0，也不授权 M6-A.3.1 | 证据路径是原协议的一部分；显式滚动到新目录既保存失败链，也避免通过覆盖历史制造看似首次通过的结果。重新执行仍需外部漂移检查和新的明确授权。 |

用户已明确授权 D108 所述的一次 API Key 创建写入和 D109 所述的本地 Context/token
准备；授权不包含改变 Worker maintenance、创建 Model/ModelInstance/ModelFile、停止 Python
Worker、启动 Rust Worker、访问 Docker、使用 GPU 或重跑 M6-A.3.0。由于密码必须仅在用户
终端隐藏输入，该门禁在交互命令成功前保持 `authorized_pending_human_secret_entry`。

## 2026-10-26 M6-A.3 operator Context 认证恢复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D111 | 已认证 Web 会话恢复路径 | 用户确认此前 401 来自密码误输后，不再猜测本地密码；允许使用用户当前已认证的 Web 管理会话调用正式 `/v2/api-keys` 创建 endpoint。完整 Key 不进入聊天或工具参数，只由用户从一次性创建响应直接无回显写入 90 主机 mode 0600 文件 | 仍通过正式 Server API 创建用户拥有的 API Key，同时避免继续处理或恢复管理员密码；浏览器 session cookie 不导出、不写入 Rust Context。 |
| D112 | API 权威元数据与最小权限修复 | 创建后必须以 `/v2/api-keys` 返回的 `scope` 和 `expires_at` 为准，不以 UI 标签为验收证据。若 Key 为永久或包含 `inference`，使用短期、仅 `management` 的桥接 Key 先保留管理能力，再删除不合规 Key、创建同名 7 天仅 `management` Key、原子替换本地 token，最后删除桥接 Key 和恢复文件 | UI 的“平台管理”和过期显示不能替代 API 契约；桥接顺序避免先删除唯一凭据导致无法完成收紧，也保证任何中断都有 mode 0600 恢复凭据。 |
| D113 | Context 就绪不扩展执行授权 | 正式 Key 仅允许用 `context list` 和 `worker get rust-m3d-r760xa` 验收。成功状态为 `operator_context_ready`；第二次 M6-A.3.0 仍须新的明确授权并使用 `m6a3-formal-attempt-2`，M6-A.3.1 仍须预检审阅后的独立维护授权 | 凭据准备是预检前置条件，不是预检本身；不能把一次 Server API Key 写入扩展为模型、maintenance、Worker 或 workload 操作授权。 |

D111–D113 是 D107–D110 的受限恢复路径，不改变最终 Key 名称、scope、7 天生命周期、token
文件或 Context 契约，也不改变 D098–D102 的两级执行边界。

## 2026-10-26 M6-A.3 Worker identity 恢复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D114 | 当前 Worker identity 选择 | M6-A.3 后续固定使用 `/home/wujiaxing2/.local/state/gpustack-rust-worker/1`。其中持久 identity 为 Worker ID 5、名称 `rust-m3d-r760xa`、UUID `7c4e07a3-6b97-4577-9ff0-1fc6c2319596`；其 per-Worker token 必须通过 `GET /v2/workers?me=true` 只读认证为唯一 ID 5/name。`me` 不返回 UUID 时继续按 D035 使用受保护本地元数据，不伪造 Server 字段 | 第二次预检证明旧 `m3d` 目录的 ID 2 已与当前 Server 漂移；只读诊断和独立 token 验证则证明 `/1` 是当前 ID 5 的完整持久身份。直接采用现有目录不复制凭据，也不引入新的 Worker 注册或 Server 写入。 |
| D115 | 权限收紧与历史保留 | 将 `/1` 顶层目录从 mode 0775 收紧为 0700；`managed/` 保持 0700，identity/token 保持 0600 和单链接。旧 `m3d` 目录及 ID 2 identity/token 不移动、不覆盖、不删除，只作为历史恢复证据保留 | 顶层目录收紧消除不必要的遍历权限；保留旧身份与前两次停止证据，可解释身份漂移并避免通过改写历史制造通过结果。 |
| D116 | 第三次预检证据与授权 | 第三次 M6-A.3.0 若另获明确授权，固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-3`。`m6a3-formal` 和 `m6a3-formal-attempt-2` 均保持不可变；身份恢复完成不自动开始第三次预检，更不授权 M6-A.3.1 | 每次正式尝试使用唯一证据目录，保持失败链可审计。冻结恢复输入与授权执行仍是两个独立门禁。 |

D114–D116 只修订 M6-A.3 的当前持久身份输入和后续证据路径，不改变固定 Worker name、
Server、模型、GPU、状态链、通过标准或回滚顺序。恢复操作不得修改 Server、maintenance、
Python Worker、Docker 或 GPU workload。

D116 冻结的 attempt 3 随后已执行，但因 `context list` 被错误传入全局 `--context` 而在
CLI 本地参数检查阶段拒绝。该目录已作为非评分 `INVALIDATED` 证据封存，不能删除、覆盖或
解释为正式预检失败；新的重试证据路径和执行授权尚未冻结。

## 2026-10-26 M6-A.3 第四次预检修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D117 | 第四次证据路径 | 第四次 M6-A.3.0 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-4`；attempt 1、attempt 2、无效 attempt 3 和 identity 恢复证据均保持不可变 | attempt 3 已被无效调用占用；滚动到唯一新目录可保留完整证据链，避免覆盖后看似首次通过。 |
| D118 | Context 命令边界 | 本地 Context 枚举固定使用不带 selector 的 `gpustack-rs --output json context list`；只有 Worker、Model 和 ModelFile 等 Server 命令使用 `--context lab90`。不得修改 Context 内容来适配预检 | `context list` 管理的是本地 Context store，产品契约明确拒绝 `--context`；Server 命令才需要选择认证上下文。该修正只纠正调用语法，不改变凭据、Server 输入或验收标准。 |
| D119 | 第四次执行授权 | 用户接受 D117–D118 并授权第四次 M6-A.3.0 的冻结构建、真实只读查询和 Git 外证据写入；仍不授权 Server 写入、maintenance 变化、停止 Python Worker、启动 Rust Worker、Docker/GPU workload 或推理 | 将无效尝试后的方法修订与新一次执行范围明确绑定，同时保持 M6-A.3.1 独立维护授权门禁。 |

D117–D119 不改变 D098–D102、D114–D116 的 Worker identity、模型、GPU、状态链、通过条件
或回滚方案。任一硬门禁失败仍立即停止，不能在同一 attempt 中通过换输入或改命令继续。

D117 冻结的 attempt 4 随后在 GPU0 空闲硬门禁返回 `STOP/gpu0_not_idle`。占用来自既有
Rust Lab `qwen2.5-0.5b-m5e` 及其唯一容器，不是本次预检创建的资源；该证据按正式
`stopped_preflight` 保存。停止/删除既有 Lab、新证据路径和再次执行授权均尚未冻结。

### 第四次预检后的外部状态变化

用户确认 `qwen2.5-0.5b-m5e` 是此前测试部署，并自行停止和删除。后续只读复核确认精确
Lab 容器和部署状态文件均不存在，GPU0 显存占用与利用率为 0、没有 compute process；固定
Qwen2.5 模型目录仍存在，Server、Python Worker health/metrics 均为 200，Rust Worker
进程和 `20150/20151` 监听均为 0。该事实只解除 attempt 4 当时观察到的外部 GPU blocker，
不改变 attempt 4 的 `STOP/gpu0_not_idle` 历史判定，也不冻结第五次证据路径或授予新的
M6-A.3.0/M6-A.3.1 执行权限。

## 2026-10-26 M6-A.3 第五次预检修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D120 | 第五次证据路径 | 第五次 M6-A.3.0 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-5`；attempt 1～4 和 identity 恢复证据均保持不可变 | attempt 4 已被有效 GPU 硬停止占用；新目录保持每次正式尝试唯一且可审计。 |
| D121 | 重试执行边界 | 第五次必须从源码、构建、Context、identity、资源、模型、GPU、端口、Docker/Python Worker 恢复、回滚 CLI 和全局 ID 基线开始完整重跑，不能从 attempt 4 的停止位置续跑 | GPU blocker 的外部消失不补齐 attempt 4 未执行的门禁，也不能把旧结果拼接成一次通过。 |
| D122 | 第五次执行授权 | 用户在 blocker 清理检查点后回复“没问题”，授权第五次 M6-A.3.0 的冻结构建、真实只读查询和 Git 外证据写入；仍不授权 Server 写入、maintenance 变化、停止 Python Worker、启动 Rust Worker、Docker/GPU workload 或推理 | 将新的证据身份与本次只读执行范围明确绑定，同时保持 M6-A.3.1 独立维护授权门禁。 |

D120–D122 不改变固定 Server、Worker ID 5、模型、Runner、GPU、状态链、通过条件或回滚
方案。任一硬门禁失败仍须立即停止并封存 attempt 5。

D120 冻结的 attempt 5 随后因预检脚本在仓库根目录而不是 `rust/` workspace 执行
`cargo clean -p gpustack-cli`，被 Cargo 以“找不到 `Cargo.toml`”和退出码 101 拒绝。该错误
发生在源码身份记录之后、构建和全部真实查询之前，属于执行器调用错误；attempt 5 按非评分
`INVALIDATED/invalid_cargo_working_directory` 保留，不能解释为代码或环境预检失败。新的
证据路径、修正脚本和执行授权尚未冻结。

## 2026-10-26 M6-A.3 第六次预检修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D123 | 第六次证据路径 | 第六次 M6-A.3.0 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-6`；attempt 1～5 和 identity 恢复证据均保持不可变 | attempt 5 已被无效执行器调用占用；滚动到唯一新目录才能维持正式尝试边界。 |
| D124 | 脚本修正与预执行审计 | Cargo 命令必须显式使用 `$REPO/rust/Cargo.toml`；attempt 6 前必须在证据目录外通过 `bash -n`、`cargo metadata --manifest-path ...` 和修正差异审计。脚本日志改为同步写入 evidence，最终摘要走独立文件描述符，并把 attempt 5 manifest 加入不可变前序证据检查 | 修正唯一已知调用错误，同时避免 seal 后的摘要尾写改变 `live.log`、导致 manifest 与最终文件不一致；预执行审计不得冒充正式门禁结果。 |
| D125 | 第六次执行授权 | 用户在 attempt 5 无效报告后回复“没问题”，授权第六次 M6-A.3.0 的脚本审计、冻结构建、真实只读查询和 Git 外证据写入；仍不授权 Server 写入、maintenance 变化、停止 Python Worker、启动 Rust Worker、Docker/GPU workload 或推理 | 把执行器修正、新证据身份和本次只读执行范围明确绑定，保持 M6-A.3.1 的独立维护授权。 |

D123–D125 只修正预检执行器，不改变固定输入、正式检查顺序、停止条件、通过标准或回滚
方案。任一硬门禁失败仍须立即停止并封存 attempt 6。

attempt 6 的证据目录外静态审计与完整只读预检随后全部通过。证据固定在
`/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-6`，其
`manifest.sha256` 文件 SHA-256 为
`984919960979ff8d0df503da0a0355d5b703850ad162bd4f585e0c4a0ea04c59`。M6-A.3.0 状态为
`passed_preflight`；该结果只解除 M6-A.3.1 的讨论前置条件，不修改 D125 的授权边界，也不
授权 maintenance、Server 资源写入、Python Worker 维护窗口、Docker/GPU workload 或推理。

## 2026-10-26 M6-A.3.1 第一次真实无 Docker 维护窗口

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D126 | 第一次 smoke 证据路径 | M6-A.3.1 attempt 1 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-1`；M6-A.3.0 attempt 1～6 和 identity 恢复证据保持不可变 | 把只读预检与真实写路径分离，并保证正式 smoke 的失败、回滚和结论可独立审计。 |
| D127 | 第一次维护窗口授权 | 用户在 M6-A.3.0 PASS 报告及精确授权范围后回复“没问题”，授权停止并恢复预检记录的唯一 `gpustack-worker`、切换 Worker ID 5/name `rust-m3d-r760xa` maintenance、创建并清理唯一测试 Model/ModelInstance/ModelFile，以及启动并停止 `worker run --managed-file-only` | M6-A.3.1 的真实状态链必须产生受控 Server 写入并隔离 Python Worker；授权与 D098–D102 的固定执行和回滚边界一致。 |
| D128 | 授权排除项与失败关闭 | 本次不允许创建或运行 Docker/vLLM workload，不允许 GPU compute、推理、`RUNNING` 或临时更换固定输入。任一硬门禁失败时，先恢复 maintenance、停止精确 Rust PID、恢复原 Python Worker，再按已捕获 ID 清理本次资源并封存证据；不得自动换输入重试 | 防止文件准备 smoke 漂移成 runtime 验证，并确保服务恢复优先于实验结论。 |

D126–D128 不改变固定 Server、Worker、模型、Runner、GPU、端口策略、状态链、900 秒总时限、
证据要求或回滚顺序。执行前仍须复核 attempt 6 manifest、源码 identity、外部服务状态和新
证据路径；复核失败令 attempt 1 保持未开始，不得进入维护窗口。

attempt 1 随后通过源码、构建、Server/Context 和外部漂移门禁，但在读取当前持久 identity
时把文件契约中的 `worker_id` 错写为 `.id`，因此以
`STOP/persisted_worker_id_mismatch` 在维护窗口之前 fail-closed。证据目录已封存，不能修改
或续跑。由于运行前全局 ID 基线尚未建立，通用 cleanup/final-check 又因缺少
`before-global-ids.json` 把 `cleanup_ok` 记为 0；独立审计确认这不是资源残留：停止 Python
Worker、解除 maintenance、模型部署和 Rust Worker 启动的 artifact 均未生成，当前服务、
Worker maintenance、资源、端口和 GPU 与运行前一致。下一次执行器必须同时修正 identity
字段和“基线尚未建立”的 pre-window cleanup 分支，并使用新的证据路径、新的执行授权；
D126–D128 不能自动延伸为 attempt 2 授权。

## 2026-10-27 M6-A.3.1 第二次真实无 Docker 维护窗口修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D129 | 第二次 smoke 证据路径 | M6-A.3.1 attempt 2 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-2`；attempt 1 正式证据及两个 watchdog 补充目录均保持原样 | attempt 1 已被有效 pre-window STOP 占用；新路径防止修正执行器后覆盖失败历史或把两次运行拼成一次通过。 |
| D130 | identity 与 pre-window cleanup 修正 | 持久 identity 必须读取 `worker_id`、`worker_name`、`worker_uuid`。执行器新增显式 `baseline_ready`：运行前全局 ID、Docker、Worker 和模型基线全部完成后才置 1；若在此之前失败且 `window_entered=0`，finalizer 不运行依赖 baseline 的资源删除或前后集合比较，只执行无写的服务、maintenance、目标资源、端口、进程和 GPU 安全复核并封存 `STOP`。一旦 `baseline_ready=1` 或进入窗口，继续使用 D128 的完整精确回滚 | 修正 attempt 1 的唯一 identity 字段错误，同时让 pre-window STOP 不再因尚不存在的 baseline 产生误导性 `cleanup_ok=0`；不能放宽维护窗口后的清理门禁。 |
| D131 | 准备与执行授权分离 | 用户回复“没问题”只接受 D129–D130 的方案冻结、执行器准备、证据目录外静态审计和只读漂移检查；attempt 2 的停止 Python Worker、maintenance 写入、测试资源创建和 Rust Worker 生命周期仍需下一次明确维护窗口授权 | 执行器修订可以先验证，但 attempt 1 的 D127 授权不能自动延伸到新的正式尝试。 |

D129–D131 不改变 Server、Worker ID 5、模型、Runner、GPU0、端口池、状态链、60 秒
`STARTING` 保持、900 秒 watchdog、成功标准或 M6-B 排除项。attempt 2 在执行授权前只能
达到 `ready_for_authorization`，不得创建正式证据目录或进入维护窗口。

## 2026-10-27 M6-A.3.1 第二次真实无 Docker 维护窗口执行

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D132 | 第二次维护窗口授权 | attempt 2 的执行器静态审计、pre-window failure injection 和完整只读漂移门禁通过后，用户在明确列出停止/恢复 `gpustack-worker`、maintenance 切换、唯一测试资源创建/清理和 `--managed-file-only` 生命周期的范围后回复“没问题”，授权执行一次 attempt 2；仍禁止 Docker/vLLM workload、GPU compute、推理和 `RUNNING` | 把 D131 的准备权限与真实维护窗口权限分开，同时让授权精确覆盖固定 runbook 的必要写操作。 |

attempt 2 随后在维护窗口之前以 `STOP/persisted_worker_name_mismatch` fail-closed。执行器已
正确读取 `worker_id`，但把同一文件契约中的 `worker_name` 错写为 `.name`；权威文件实际为
`worker_id=5`、`worker_name=rust-m3d-r760xa` 和固定 UUID。`baseline_ready=0`、
`window_entered=0`、`cleanup_ok=1`，因此没有停止 Python Worker、改变 maintenance、创建
测试资源或启动 Rust Worker。正式证据与 watchdog 补充证据均已封存，下一次重试必须冻结
新的证据目录、只把该读取修正为 `.worker_name`，重新完成静态/只读门禁并取得新的维护窗口
授权；D132 不自动延伸为后续授权。

## 2026-10-27 M6-A.3.1 第三次真实无 Docker 维护窗口

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D133 | 第三次 smoke 证据路径 | M6-A.3.1 attempt 3 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-3`；attempt 1、attempt 2 及各自 watchdog artifact 保持不可变 | attempt 2 已被有效 pre-window STOP 占用，新目录防止覆盖失败证据或拼接不同执行。 |
| D134 | Worker name 窄修正 | attempt 3 从已封存的 attempt 2 executor 派生，只把持久 identity 名称读取从 `.name` 修正为权威 `.worker_name`，并更新 attempt、证据路径、源码提交和脚本 identity；`worker_id`、`worker_uuid`、`baseline_ready`、完整回滚、固定输入、状态链和成功标准均不改变 | 权威 identity 文件的 schema 已由受保护文件和 Rust 实现共同确认；最小差异可避免把重试变成方法变更。 |
| D135 | 第三次维护窗口授权 | 用户在 attempt 2 STOP、零副作用审计和精确授权文本后回复“没问题”，授权准备并在静态/failure-injection/只读漂移门禁全部通过后执行一次 attempt 3：停止并恢复精确 `gpustack-worker`、切换 Worker ID 5 maintenance、创建并清理唯一测试资源，以及启动并停止 `--managed-file-only`；仍禁止 Docker/vLLM workload、GPU compute、推理和 `RUNNING` | 将本次授权绑定到唯一新证据路径、唯一字段修正和 fail-closed 前置门禁，避免把旧授权无界延伸。 |

D133–D135 不授权跳过任何前置门禁，也不改变 900 秒 watchdog、60 秒 `STARTING` 保持、
固定模型/Runner/GPU/端口或恢复顺序。静态或只读门禁失败时 attempt 3 保持未开始；正式运行
开始后任一硬门禁失败都必须先执行精确恢复并封存结果，不得自动进行 attempt 4。

attempt 3 随后通过源码、identity、资源基线和 Python Worker stop 门禁，首次启动了真实
`--managed-file-only`。但启动轮询中的 `api_code="$(curl ...)"` 和
`metrics_code="$(curl ...)"` 仍受顶层 `set -e` 约束；API 尚未监听时第一次 curl 返回 7，
shell 在 120 次轮询语义生效前触发 EXIT trap。Rust Worker 随后实际完成启动并上报 ID 5、
maintenance-required 和两张 GPU，但 cleanup 已开始，因此被精确 SIGINT/SIGTERM 停止，
Python Worker 随后恢复。结果为 `FAIL/maintenance_window_or_cleanup_failed`、
`baseline_ready=1`、`window_entered=1`、`cleanup_ok=1`；没有解除 maintenance、创建模型、
Docker/GPU workload 或推理。任何 attempt 4 必须冻结新目录、仅让这两个 readiness probe
在连接尚未建立时返回可比较的空值/HTTP code 而不触发 `errexit`，并重新取得授权。

## 2026-10-27 M6-A.3.1 第四次真实无 Docker 维护窗口

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D136 | 第四次 smoke 路径与窄修正 | attempt 4 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-4`；从 attempt 3 封存 executor 派生，仅将两个 readiness probe 改为 `curl ... || true`，使连接尚未建立时得到可重试结果而不触发顶层 `set -e`。attempt/路径/HEAD/脚本 identity 随新尝试更新，其余逻辑与固定输入不变 | attempt 3 已证明 Worker 稍后正常启动，失败来自 probe 与 `errexit` 的组合；窄修正恢复原已冻结的 120 次轮询语义。 |
| D137 | 第四次维护窗口授权 | 用户在 attempt 3 完整恢复和精确授权文本后回复“没问题”，授权在增强静态/合成/只读门禁全部通过后执行一次 attempt 4；允许的维护写操作和禁止项与 D135 相同 | 将授权绑定到唯一证据目录和唯一修正，同时避免重复征询已经明确接受的同一维护范围。 |
| D138 | 同类执行器缺陷的有限自主处理 | 对不修改 Rust 产品代码、正式输入、资源范围、超时、成功标准或回滚协议的执行器字段、shell 错误处理、传输和证据封装缺陷，执行者可在上次 attempt 已封存且恢复审计通过后，使用新证据目录、最小差异和完整前置门禁直接修正并继续，无须逐次询问。涉及产品行为、模型/Worker/GPU/Runner、维护范围、验收标准、破坏性清理，或恢复状态不确定时仍必须停止并询问 | 用户明确要求同类问题后续直接解决、必要时再询问；该边界减少无效往返，同时不把操作授权扩展到方法或风险变化。 |

attempt 4 在正式执行前额外要求一个 synthetic readiness fixture：前两次 probe 模拟 curl 7，
第三次返回 200，并证明 `set -e` 下循环继续且成功退出。还须审计执行器中所有用于等待预期
瞬态状态的外部命令，避免同类未保护命令再次绕过重试语义。

attempt 4 的增强门禁全部通过，正式运行也通过 source/build、identity/resource/environment
和 Python Worker stop 门。Rust Worker 随后以持久 ID 5 正常启动，并在冻结 Worker IP
`10.213.80.90:20150/20151` 返回 200；但执行器仍只探测 `127.0.0.1`，120 次轮询最终以
`rust_worker_startup_gate_timeout` 失败。cleanup 精确停止 Rust Worker、恢复原 Python Worker，
且 `cleanup_ok=1`；未解除 maintenance、创建模型、Docker/GPU workload 或推理。

## 2026-10-27 M6-A.3.1 第五次真实无 Docker 维护窗口

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D139 | 第五次 smoke 路径与 Worker 地址窄修正 | attempt 5 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-5`；从 attempt 4 封存 executor 派生，仅把两个 readiness probe 的目标从 `127.0.0.1` 改为冻结 Worker IP `10.213.80.90`，并更新 attempt/路径/HEAD/脚本 identity。其余正式输入、资源范围、超时、成功标准和回滚不变；按 D138 在全门禁通过后可直接执行 | Rust Worker 明确只绑定配置的 Worker IP，现场已同时证明该地址为 200、loopback 为 000；这是执行器传输地址修正，不是产品行为或实验方法变化。 |

attempt 5 仍须完成最小差异审计、ShellCheck/`bash -n`、同时覆盖 Worker IP 成功与 loopback 失败的
合成/现场探针、pre-window failure injection 和完整只读漂移门禁。任一门禁失败不得进入维护
窗口；正式失败仍须先封存、恢复和审计，再判断是否符合 D138。

attempt 5 证明 Worker IP 上的 API/metrics 均为 200，但 readiness 同时要求
`.state == "ready"`。Server 的实际安全状态为 `state="maintenance"`、
`maintenance.enabled=true`、`unreachable=false` 和两张 GPU，与既有 M3-D 协议和 M6-A.3
runbook 一致；因此仍在 120 次循环后以 `rust_worker_startup_gate_timeout` 失败。cleanup 和
恢复审计通过，未改变 maintenance、创建模型、Docker/GPU workload 或推理。

## 2026-10-27 M6-A.3.1 第六次真实无 Docker 维护窗口

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D140 | 第六次 smoke 路径、状态窄修正和整体下游排练 | attempt 6 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-6`；从 attempt 5 封存 executor 派生，仅把 readiness 的 Worker 状态断言从 `ready` 改为 `maintenance`，并同时要求 `maintenance.enabled=true`、`unreachable=false`、双 GPU。attempt/路径/HEAD/脚本 identity 随新尝试更新，其他语义不变。正式运行前一次性排练后续 CLI JSON、状态链 jq、事件正则和 cleanup 选择器 | 固定 v2.2.3 在 maintenance 开启时权威状态就是 `maintenance`；该修正收紧而非放宽安全门。整体排练用于避免继续逐次发现执行器假设，不改变正式证据或成功标准。 |

D140 的下游排练已覆盖 CLI Managed 17 个测试、协调器 8 个测试、STARTING no-op 事件测试，
以及正式表达式对 ModelInstance STARTING、ModelFile ready、端口、事件链和 cleanup ID 的合成
输入；共 26 个测试和表达式演练全部通过。attempt 6 仍须重新执行最小差异、ShellCheck、真实
attempt 5 状态 fixture、pre-window failure injection 和完整漂移门禁。

attempt 6 随后首次通过 `rust_worker_start_gate` 并成功解除 maintenance，但 `model deploy`
被 Server 以 HTTP 400 拒绝：手工 GPU 选择缺少 cluster context，无法验证目标 Worker。只读
核对确认 Worker ID 5 的 `cluster_id=1`；Rust `ModelCreate` 当前没有 `cluster_id` 字段，deploy
也没有在创建 Model 前解析目标 Worker 所属集群。这是 Rust CLI 产品契约缺口，不属于 D138
授权的执行器窄修正。cleanup 已恢复 maintenance/Python Worker并通过零残留审计，Model 未创建。

待共同决定的产品修正是：在 tolerant `WorkerPublic` 中显式解析可选 `cluster_id`，让 deploy
先唯一解析目标 Worker并拒绝缺失集群的 Worker，再把该非空 ID 写入 `ModelCreate.cluster_id`；
同时增加请求体和缺失 cluster 的回归测试。该方案在接受前不分配决策 ID，不创建 attempt 7。

## 2026-10-27 M6-A.3.1 cluster context 产品修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D141 | 手工 GPU 部署的集群上下文 | 保持 `model deploy` CLI 不变；先用现有精确选择规则唯一解析目标 Worker，从其 typed `WorkerPublic.cluster_id` 取得集群；缺失时在 Model POST 前 fail closed，否则写入 `ModelCreate.cluster_id`。保留 `WorkerPublic` 对未知 Server 字段的 tolerant 扩展；增加请求体、无集群拒绝和既有 wait 流程回归测试 | 固定 v2.2.3 Server 按集群验证手工 GPU ID，attempt 6 已证明缺失该字段必然 HTTP 400。由唯一目标 Worker 推导集群避免新增易错参数，且不扩大 Worker/GPU/Runner 或调度范围。用户已授权这类范围明确问题由执行者直接修复，风险操作仍另行询问。 |

D141 实现在代码检查点 `208ac76dfd78beca4c697afd05235e0c974bdd8d`。90 上格式门、
Server v2.2.3 契约测试 6/6、Managed CLI 测试 18/18、相关 crate 全 target Clippy 和整个 Rust
workspace 150 个测试全部通过。该检查点只接受产品修复及离线验证，不授权停止 Python Worker
或执行 attempt 7 维护窗口。

## 2026-10-27 M6-A.3.1 第七次真实无 Docker 维护窗口准备

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D142 | 第七次 smoke 路径与方法 | attempt 7 固定使用尚未创建的 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-7`，watchdog 使用对应 `-watchdog` 目录。执行器从 attempt 6 封存副本派生，只更新 attempt/路径/HEAD/已接受代码/预检 identity，并把遗留恢复消息中的错误 attempt 2 改为 attempt 7；固定 Server、Worker、模型、Runner、GPU0、端口、状态链、超时、成功标准和 cleanup 不变 | D141 只修复创建请求缺失的集群上下文，无需改变正式工作负载或解释规则；新路径防止覆盖 attempt 6，有界差异保持结果可归因。 |

attempt 7 的独立只读预检 `m6a3-formal-attempt-7` 已 `PASS`，清单文件 SHA-256 为
`f018b990caf44cf2201101d6468aebb2421e2b978eae69d170b70b3c58ef622a`；预窗口故障注入以
`STOP/source_head_mismatch`、`baseline_ready=0`、`window_entered=0`、`cleanup_ok=1` 通过。
外部漂移门确认 Worker `cluster_id=1`、maintenance、目标资源为零、Python Worker健康，GPU0
和受管端口空闲。attempt 7 正式维护窗口仍须用户单独明确授权。

## 2026-10-27 M6-A.3.1 健康状态上报修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D143 | `managed-file-only` 健康状态语义 | 保留启动时 maintenance 要求和 operator 显式解除 maintenance；运行期间 `managed-file-only` 的健康 `WorkerStatusReport.state_message` 必须为 `null`，使 Server 在 maintenance 解除、heartbeat 正常且 Worker 可达时计算为 `ready`。`resource-api-only` 继续上报受限模式消息并保持不可调度。增加两种模式的状态报告回归测试 | attempt 7 已证明 Model 创建携带正确 `cluster_id=1`，但实例保持 `pending`，调度详情为 `Matched 0/1 workers by READY status`。Rust 每次健康上报仍携带“runtime execution disabled”，固定 Server 会把 `NOT_READY + 非空 state_message` 视为显式故障并停止重新计算。该修复实现架构中已经冻结的“调度状态由运维显式控制”，不启用 Docker/runtime，也不改变正式状态链或验收标准。 |

attempt 7 是有效 `failed_during_window`：创建了 Model 10 和 ModelInstance 25，后者在 300 秒
观察期内始终为 `pending`、未分配 Worker，未创建 ModelFile、端口、Docker/vLLM workload、
GPU compute 或推理。统一 cleanup 恢复 maintenance 和原 Python Worker，删除本次资源并通过
前后全局 ID、Docker、GPU 和模型 manifest 比较。D143 只授权实现和离线验证；任何新的正式
维护窗口仍须新证据路径、完整门禁和单独明确授权。

D143 实现在代码检查点 `85d6b8f478de2b096e35d0c22ddaa8ab1768fa39`。`resource-api-only`
继续报告受限模式消息，`managed-file-only` 的周期健康状态改为空消息，注册时的 maintenance
消息保持不变。90 上目标测试 6/6、整个 Rust workspace 150/150、全 workspace/all-targets
Clippy `-D warnings` 和 rustfmt 全部通过。

## 2026-10-27 M6-A.3.1 第八次真实无 Docker 维护窗口准备

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D144 | 第八次 smoke 路径与方法 | attempt 8 只使用新的 `m6a3-formal-attempt-8`、`m6a3-managed-file-smoke-attempt-8` 和对应 watchdog 路径；执行器从 attempt 7 封存副本派生，只更新 attempt/路径/HEAD/代码与预检 identity。固定 Server、Worker、模型、Runner、GPU0、端口、状态链、超时、成功标准和 cleanup 均不变 | attempt 7 已完整恢复，D143 只修正阻塞 READY 的健康消息语义。新路径与全量门禁保证结果不与旧失败证据拼接，并保持可归因。 |

D144 只授权准备脚本、静态审计、冻结构建、真实只读查询和 Git 外受保护证据；不授权停止
Python Worker、切换 maintenance、创建 Server 测试资源或启动 Rust Worker。准备门全部通过后
状态只能成为 `ready_for_maintenance_authorization`，真实 attempt 8 仍须单独明确授权。

attempt 8 的只读预检已 `PASS`，证据目录为 `m6a3-formal-attempt-8`，其
`manifest.sha256` 文件 SHA-256 为
`2acf1400baea3948a5e823ea91100c8728431d500794cd7822053f104b5ff777`。预窗口故障注入按预期以
`STOP/source_head_mismatch`、`baseline_ready=0`、`window_entered=0`、`cleanup_ok=1` 结束，
清单文件 SHA-256 为 `e94f833beceb96bf3ba881cc4619803d31ba9cf42dc35650f07b8679fa732262`。
准备过程没有切换 maintenance、停止 Python Worker、启动 Rust Worker、写 Server 资源或创建
Docker/GPU workload。提交本检查点后还须把正式 executor 绑定到最终治理 HEAD并重跑外部
只读门，才能成为 `ready_for_maintenance_authorization`。

## 2026-10-27 M6-A.3.1 Worker 资源保留字段修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D145 | `system_reserved` 上报契约 | 在 Rust client 中用强类型 `SystemReserved { ram, vram }` 取代该请求字段的任意 JSON；所有 Worker 模式的注册请求和周期状态报告均显式发送 `{ram: 0, vram: 0}`。不新增 CLI 配置，不改变 Server schema、资源探测、调度范围、状态链或 runtime 边界；为 resource-api-only 与 managed-file-only 增加双零回归断言 | attempt 8 已证明 D143 生效并通过 READY 门，但固定 Server 的调度资源计算直接读取 `worker.system_reserved.vram`。Python Worker 始终发送双零对象，Rust 的 `null` 导致 `Failed to find candidate: 'NoneType' object has no attribute 'vram'`。双零与未配置系统保留量的既有 Python 语义一致，是恢复固定 v2.2.3 wire contract 的最小修复。 |

attempt 8 是有效 `failed_during_window`：在冻结 HEAD
`57a47a92cb425152ec455e768fc69c71f723ea86` 上创建 Model 11/Instance 26 后，实例在 300 秒
内保持 `pending`、`worker_id=null`，未创建 ModelFile、分配端口、Docker/GPU workload 或
执行推理。统一 cleanup 恢复 Worker maintenance 和原 Python Worker，删除本次资源并通过
服务、全局 ID、Docker、GPU、端口、模型 manifest 和仓库状态复核，`cleanup_ok=1`。

正式证据的两份 `docker inspect` 快照最初包含现有 Python Worker 的 `GPUSTACK_TOKEN`
环境项。该值从未进入 Git 或聊天，证据目录始终为 0700、文件为 0600；发现后立即只对这两
个字段做 `<redacted>` 替换，并在 `security-redaction.txt` 保存原清单及快照哈希、脱敏后哈希和
`experiment_result_changed=false`。脱敏后 72 个 manifest 条目全部通过，清单文件 SHA-256 为
`efdf1c89566cf9936bdb8bf066b66c262367e04065e2246b9eb487ea4a7bb735`。后续正式脚本不得再保存
未过滤的容器环境。

D145 实现在代码检查点 `8b06832440f222600721171f8d1ede7e9bab4004`。90 上
`cargo test --workspace --all-targets --locked --offline` 共 153 个测试通过；
all-features/all-targets Clippy `-D warnings`、rustfmt 和 workspace build 均通过。该检查点只
接受兼容性修复和离线验证；attempt 9 必须使用新证据路径并重新完成全部准备门，真实维护窗口
仍须单独授权。

## 2026-10-27 M6-A.3.1 第九次真实无 Docker 维护窗口准备

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D146 | 第九次 smoke 路径与证据安全 | attempt 9 只使用尚未占用的 `m6a3-formal-attempt-9`、`m6a3-managed-file-smoke-attempt-9`、对应 `-pre-window-injection` 和 `-watchdog` 路径。执行器从 attempt 8 封存副本派生，只更新 attempt/路径/HEAD/D145 代码与前置证据 identity；所有 `docker inspect` 证据在写盘前通过 `jq` 删除 `Config.Env`，未过滤输出不得落盘。固定 Server、Worker、模型、Runner、GPU0、端口、状态链、超时、成功标准和 cleanup 不变 | D145 只修复固定 Server 已要求的资源保留字段，不需要改变正式方法。attempt 8 的恢复审计已通过，但其证据暴露了快照落盘秘密风险；预落盘删除整个环境数组比枚举单一 token 名更稳健，并且不影响容器 ID、镜像、命令、restart policy、network、mount 或运行状态的恢复证明。新路径和全量门禁保持可归因且不覆盖既有失败。 |

D146 只授权脚本准备、静态/最小差异审计、冻结构建、pre-window failure injection、真实只读
查询和 Git 外受保护证据写入。准备过程不得停止 Python Worker、切换 maintenance、创建或删除
Server 测试资源、启动 Rust Worker、创建 Docker/GPU workload 或执行推理。全部准备门通过后
状态最多为 `ready_for_maintenance_authorization`；真实 attempt 9 仍须用户单独明确授权。

attempt 9 的只读预检已 `PASS`：`m6a3-formal-attempt-9` 为 0700，45 个文件全为 0600，
44 个 manifest 条目校验通过、秘密扫描为 0；清单文件 SHA-256 为
`c1e7fcbdea35d2a142c8259a5abc724e8a35e414fcfaf0ac8907d270d6d2fb1d`。预窗口故障注入按
预期以 `STOP/source_head_mismatch`、`baseline_ready=0`、`window_entered=0`、
`cleanup_ok=1` 结束；18 个 manifest 条目通过、秘密扫描为 0、容器快照不含 `Config.Env`，
清单文件 SHA-256 为 `1cdb433cf52ba63d681b79ed39cffabd371511eefbb6deb79d1095fa86bf4743`。
准备过程没有改变 maintenance、停止 Python Worker、启动 Rust Worker、写 Server 资源或创建
Docker/GPU workload。提交本检查点后还须把最终 executor/supervisor 绑定到新的治理 HEAD并
重跑外部只读门，才能成为 `ready_for_maintenance_authorization`。

## 2026-10-27 M6-A.3.1 单 Worker 分布式占位契约与第十次准备

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D147 | `distributed_servers` 的 R1 Managed 范围判定 | 与 Python `ModelInstance.spans_workers` 对齐：缺失 `distributed_servers`，或其 `subordinate_workers` 为 null/空数组时按单 Worker 处理；只有非空从属 Worker 列表才判为跨 Worker 推理并拒绝。未知的非对象/非数组结构 fail closed。客户端 update 校验和 Worker 协调器共用同一判定 | attempt 9 已由真实 Server 证明，即使模型没有启用跨 Worker 推理，调度器也会写入 `mode=initialize_later` 且 `subordinate_workers=null` 的默认对象。用对象是否存在判断分布式会误拒绝合法单 Worker任务；是否存在实际从属 Worker 才是固定 Python schema 的权威语义。 |
| D148 | 第十次 smoke 路径与最小差异 | attempt 10 使用全新的 `m6a3-formal-attempt-10`、`m6a3-managed-file-smoke-attempt-10`、对应 `-pre-window-injection` 和 `-watchdog` 路径。从 attempt 9 封存脚本派生，只更新 attempt、路径、HEAD、接受 D147 的代码检查点和前序证据 identity；继续保留所有 `Config.Env` 预落盘删除、固定输入、状态链、超时、成功标准和 cleanup | D147 只修复 Server 单 Worker占位对象的解释，无需改变实验方法。新路径和最小差异保证 attempt 9 证据不可覆盖且结果可归因。无中断准备可直接执行；停止 Python Worker、切 maintenance 和创建测试资源仍须单独明确授权。 |

attempt 9 是有效 `failed_during_window`：Model 12/Instance 27 已被正确调度到 Worker ID 5，
但 Rust 对默认分布式占位对象记录 scope no-op。统一 cleanup 和独立恢复审计通过，没有 ModelFile、
端口、Docker/GPU workload、推理或残留。D147 已在
`50bc840b5b00cdedbde4cd3e32676054f1cc91e6` 完成，并通过 156 个 all-target 测试、
all-features/all-targets Clippy、格式和 workspace build。D148 只授权 attempt 10 的无中断准备门。

attempt 10 的只读预检与预窗口故障注入均已通过。预检清单文件 SHA-256 为
`9cd18a8398d0e4b940456df7b2b4405a11020149d1c8a065ce6840f3015bfde7`；故障注入清单文件
SHA-256 为 `cc7403475b5646bf09f30b01ce0647df09559a4f5c85434f13bb61ad26f89086`，且容器
inspect 不含 `Config.Env`。准备未改变 maintenance、停止 Python Worker、启动 Rust Worker、
写 Server 资源或创建 Docker/GPU workload。最终脚本仍须绑定提交准备记录后的治理 HEAD并通过
最后一次只读漂移门，真实维护窗口仍须单独明确授权。

## 2026-10-27 M6-A.3.1 第十次结果与第十一次协议修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D149 | `cleanup_on_delete` 的固定 Server 语义 | 对 `local_path` ModelFile，把 `cleanup_on_delete=null` 和 `false` 都解释为不随元数据删除宿主机文件；正式 smoke 的 ready 断言和精确 ModelFile cleanup 归属断言必须同时接受这两种值。`true` 仍不属于本阶段允许的清理对象 | 固定 v2.2.3 Server 创建本地 ModelFile 时字段默认是 null；Python Worker 也只在该字段 truthy 时删除文件。attempt 10 的 Rust Worker原样保留 null，与原实现一致。把 null 强制解释为失败会错误拒绝真实 Server 的正常对象。 |
| D150 | 第十一次 smoke 的状态链硬门禁 | attempt 11 增加独立 `state_chain_complete` 标志，只在同一次权威快照同时满足 Instance=`starting`、目标 ModelFile=`ready`、进度 100、精确 size/path、`cleanup_on_delete` 为 null/false 时置 1；300 秒结束后必须断言该标志为 1。cleanup 使用同一字段语义。除 attempt/路径/HEAD/前序证据 identity 外，不改变 Server、Worker、模型、Runner、GPU0、端口、60 秒隔离、900 秒 watchdog 和成功标准 | attempt 10 的循环虽然没有满足完整 ready 谓词，却只检查了 `reached_starting` 和非空 ModelFile ID，因而在 300 秒耗尽后错误进入保持阶段。显式复合标志保证超时无法被部分条件绕过，同时保持结果可归因。 |

attempt 10 在明确授权下进入维护窗口。D147 修复生效：Model 13/Instance 28 被调度到 Worker
ID 5 的 GPU0，分配端口 40000；Rust 完成 `scheduled -> initializing/downloading -> ready ->
starting`，ModelFile 7 的规范路径、999604126 bytes 和 100% 进度正确，`starting` 隔离保持超过
60 秒，期间没有 inference listener、Docker/GPU workload、推理、`RUNNING` 或 `ERROR`。

正式结果仍为 `FAIL/maintenance_window_or_cleanup_failed`，其中 `smoke_passed=1`、
`cleanup_ok=0`。原因不是产品状态机，而是执行器把合法的 `cleanup_on_delete=null` 错误限定为
`false`：它因此等待满 300 秒，并拒绝删除自己创建的 ModelFile 7。正式证据保持不可改写；
窄范围事后审计确认 ModelFile 7 不在基线且完全匹配固定 Worker/path 后删除该元数据，宿主机模型
文件未删除。最终全局资源 ID、Docker ID、服务、maintenance、进程、端口和 GPU 均恢复基线。

D149-D150 是观察真实 wire shape 后对验收脚本的显式修订，不修改 Rust 产品代码或既有阶段
能力边界。attempt 11 必须使用新的预检、故障注入、正式、watchdog 和事后审计路径，先完成
无中断准备门；再次停止 Python Worker和写 Server 资源仍须新的明确维护窗口授权。

attempt 11 无中断准备门已通过。只读预检 `m6a3-formal-attempt-11` 为 0700，45 个文件全为
0600，44 个 manifest 条目通过、秘密扫描为 0，清单文件 SHA-256 为
`ec5cb0c271285f79e243bc8b8ac699d149dd86f1e50d7f667bb936925b24b1d7`。预窗口故障注入以
`STOP/source_head_mismatch`、`baseline_ready=0`、`window_entered=0`、`cleanup_ok=1` 封存；
19 个文件/18 个条目通过、秘密扫描为 0、容器快照不含 `Config.Env`，清单文件 SHA-256 为
`c4d7841b520c4823bf056c56085b0496a2d9d080cb9355d66b489874a182a2f2`。准备期间没有改变
maintenance、停止 Python Worker、启动 Rust Worker、写 Server 资源或创建 Docker/GPU workload。

提交本准备记录后，仅允许把最终 executor/supervisor 绑定到新的治理 HEAD并执行最后一次无写
漂移门；通过后状态为 `ready_for_maintenance_authorization`，真实 attempt 11 仍须单独明确授权。

## 2026-10-27 M6-A.3.1 第十一次结果与阶段边界

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D151 | M6-A.3.1 正式接受与 M6-B 边界 | attempt 11 在冻结治理 HEAD、脚本和输入上通过最终漂移门、完整状态链、60 秒无 runtime 隔离、统一 cleanup 与独立事后审计，因此 M6-A.3.1 更新为 `accepted`。该结论只覆盖 Managed ModelFile 准备到 Instance `starting`；M6-B 的 Docker/vLLM runtime、GPU workload 与推理仍为未开始，必须先共同冻结设计并另行授权风险操作 | 预先冻结的成功标准全部满足，且正式证据、watchdog 和独立审计三条证据链同时证明资源、服务、Docker、端口和 GPU 完整恢复。把 M6-A.3.1 的结论限制在已观测能力，避免用无 runtime smoke 外推尚未验证的启动与推理能力。 |

attempt 11 使用治理 HEAD `0c1ff02ab4b3d30f4cf1fb71ebdacf9e62c2ed12`。Model 14、
Instance 29 和 ModelFile 8 完成 D149-D150 的复合状态门，端口 40000 在 60 秒保持期间没有
listener，Docker ID 不变且 GPU0 无 compute/显存占用。正式、watchdog 和独立审计清单文件
SHA-256 分别为 `737d35976a595cadc3f21fdff8e67e603656e43ef5bd95cb6d5ab046f2e64a3a`、
`768cd133fbf7d026c7d684f36c5dfd3ae165e4c826f05ca96ab9472eebebaa0b` 和
`2dffa63f45943d0b630d5f4e1d41a5fcc8988d5a9b7ddcccdaf7c39aae930613`；三处秘密扫描均为 0，
原 Python Worker、maintenance、资源集合、Docker、端口和 GPU 均恢复到运行前基线。

M6-A.3.1 接受后已执行 D108 的凭据生命周期清理：唯一阶段 API Key ID 19 删除返回 200，原
token 随后返回 401，`lab90` Context 和 token 文件均已删除。退役证据清单文件 SHA-256 为
`a30b8840776ea7b7bbd16c4e894208de81f900a4f096813341dce377ade8f605`，秘密扫描为 0。M6-B
若需要 operator 权限，必须创建新的阶段专用最小权限凭据，不能恢复或复用该 Key。

## 2026-10-28 M6-B Managed 单 GPU runtime 设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D152 | 显式 runtime 模式与阶段边界 | M6-B 新增 `gpustack-rs worker run --managed-runtime`，与 `--control-plane-only`、`--resource-api-only`、`--managed-file-only` 互斥。它复用 M6-A 控制面和文件准备能力，并且只在该模式初始化 Docker、vLLM、推理代理和动态 readiness。启动时继续要求 Worker 处于 maintenance，解除 maintenance 只能由 operator CLI 显式完成 | 把真实 workload 风险限制在一个可辨识、可回滚的阶段模式中，同时保持前三种已验证安全模式的语义不变。M6-B 不提前决定 R1 之后普通 `worker run` 的默认行为。 |
| D153 | 状态所有权与写前权威刷新 | Server/Scheduler 继续负责 `PENDING -> ANALYZING -> SCHEDULED`，Rust Worker 负责 `SCHEDULED -> INITIALIZING`，Server Controller 负责 `INITIALIZING -> DOWNLOADING -> STARTING`，Rust Worker只在权威 `STARTING` 后启动或接管 runtime，并在健康门通过后写 `RUNNING`，失败写 `ERROR`。创建、启动、写状态和清理前都重新 GET 实例并复核 Worker、GPU、port、state 与 spec；写回使用最新对象构造完整 update | Docker running 不是模型就绪，缓存事件也不能授权副作用。写前刷新避免 assignment 或删除漂移后仍启动容器或覆盖 Server 新字段。 |
| D154 | 共享 runtime 核心与 Managed 所有权 | 从 Lab 中提取聚焦的 Docker 生命周期、所有权校验、vLLM 健康、失败诊断和日志读取原语；Lab 与 Managed 保持独立状态机和协调器。Managed 容器的精确标签 tuple 为 `implementation=rust`、`mode=managed`、Worker UUID、ModelInstance ID、spec hash、`component=vllm`。零个精确匹配时创建；恰好一个完全匹配时幂等接管；多个、缺标签或 spec 冲突时 fail closed，绝不修改 Python、Lab 或未知容器 | 复用已经真实验证的 runtime 原语而不把 Lab 的本地状态误当 Server 权威状态。完整 tuple 使接管和删除都能证明资源归属。 |
| D155 | R1 workload 与参数边界 | 只支持 `local_path`、固定 digest Runner、vLLM、单 Worker、单 NVIDIA GPU、TP=1、host network 和 `40000-40063` 端口。使用 Server 在 `STARTING` 前写入的 `resolved_path`，canonicalize 后必须仍位于允许模型根目录；GPU index 必须解析为当前稳定 UUID。参数只接受已结构化支持的 max model length、GPU memory utilization、dtype、trust remote code 和 eager；未知或能覆盖 Worker安全参数的 flag 拒绝。M6-B 不自动 pull image | 先闭合最小可证明的单 GPU 托管链，避免自由参数、路径、镜像或 GPU 映射绕过安全计划。多 GPU、跨 Worker、LoRA、draft model 和 Kubernetes 继续排除。 |
| D156 | Worker 推理代理与模型路由 | M6-B 把 Managed Model 的 `enable_model_route` 设为 true。Server 的 `/v1/chat/completions` 和 `/v1/completions` 仍负责用户认证与模型路由，再携带 Worker 系统凭据和 `X-GPUStack-Model-Instance` 请求 Rust Worker `20150`。Worker只接受明确支持的 OpenAI 路径，用严格 parser 取出实例 ID，并仅从内部健康 route table 选择目标端口；客户端不能提供任意 upstream。转发前删除 Worker Authorization 与 hop-by-hop headers，同时支持 buffered 和 SSE streaming | 固定 Python v2.2.3 的真实链路不是 Server 直连实例端口。内部 route table、受限路径和 header 清理既保持兼容，也防止 Worker API 变成开放代理或把系统凭据转发给 vLLM。 |
| D157 | 日志与 CLI 契约 | runtime stdout/stderr 写入 `<log_dir>/serve/<instance-id>.<restart-count>.log`，M6-B 的 restart count 固定为 0、文件 mode 0600；既有 Worker `/serveLogOptions/{id}` 和 `/serveLogs/{id}` 继续提供日志，`model logs <model> [--tail N] [--follow] [--previous]` 只调用 Server 日志 API。新增 `inference models`、`inference chat` 和 `inference completion`，只调用 active Context 的 Server `/v1/...`，流式响应增量输出，绝不直连或回退到 vLLM | 日志和推理都沿用 Server 的认证、租户可见性和路由边界；CLI 能完整演示正式托管能力而不产生第二条旁路。M6-B 只保证当前 session 日志，完整轮转和 previous 语义留给 M7。 |
| D158 | readiness、删除和恢复边界 | `managed-runtime` 只有在资源采集、Docker 先决条件和首次权威 runtime 收敛成功后 `/readyz` 才返回 200；单个模型是否 RUNNING 不决定 Worker readiness。Worker退出不删除健康 Managed 容器。模型被权威删除后，协调器再次确认删除事实并只移除完整 owned tuple 的容器、route、cache 与辅助 manifest；未知或冲突资源只报告。M6-B 只验收同进程重复事件的幂等接管，不宣称 Worker crash/restart 恢复 | Worker服务就绪与单个 workload 就绪必须分离。删除前权威确认和精确所有权避免 watch/cache 短暂空缺导致误删；完整崩溃恢复、restart-on-error 和日志轮转需要 M7 的独立故障证据。 |
| D159 | 分段门禁、正式输入与凭据 | M6-B 依次执行 B.0 文档冻结、B.1 共享 runtime/planner 离线实现、B.2 reconciler/健康/日志/清理离线实现、B.3 推理代理/readiness/CLI 离线实现、B.4 90 只读预检与故障注入、B.5 独立授权的 GPU0 正式 smoke。正式输入沿用 Qwen2.5-0.5B 固定 revision/local path、固定 Runner digest、GPU0 UUID、TP=1、max length 2048、GPU memory 0.5、dtype auto、eager 和无 trust-remote-code。B.5 必须证明完整状态链、Server 推理与日志、精确删除零残留、Python Worker恢复和 GPU1/未知容器不变。真实阶段使用全新最小权限短期 API Key，验收后退役 | 离线、只读与风险窗口分开授权，避免设计接受被解释为允许停止服务或占用 GPU。复用已验证模型和 Runner 降低变量，新的阶段凭据避免恢复 M6-A 已撤销权限。 |

M6-B.0 的通过只冻结上述设计和后续门禁。当前允许直接进入 M6-B.1 离线实现；它不授权
连接真实 Docker socket、写真实 Server、停止 Python Worker、解除 maintenance、占用 GPU
或执行真实推理。每个实现门禁仍须完成自动化验证和 D033 详细实现报告后由用户共同审阅。

## 2026-10-28 M6-B.5 正式 Managed smoke 方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D160 | 三段授权门 | M6-B.5 拆为 B.5.0 文档冻结、B.5.1 短期凭据与最终只读准备、B.5.2 独立授权的正式维护窗口。B.5.1 不得停止 Python Worker、写业务资源或使用 GPU；B.5.2 必须在新的明确授权后才能执行 | 把凭据/执行器准备和高风险服务切换分离，避免方案接受被解释成维护窗口授权。 |
| D161 | 阶段凭据 | 新建名称 `rust-worker-m6b5-operator-20261028`、有效期不超过 24 小时的平台管理 API Key，token 由用户直接写入 90 的 0600 文件，Context 固定为 `m6b5-operator`。不能复用 Cluster token 或 M6-A 已退役 Key；验收后删除 Key、Context 和 token，并验证旧 token 为 401 | 满足真实 maintenance、Model 和 ModelFile 运维权限，同时限制凭据用途、生命周期和泄漏面。 |
| D162 | 唯一 workload | Model/served name 固定为 `m6b5-qwen25-05b-gpu0`，复用固定 Qwen2.5 revision/path、Runner digest、GPU0 UUID、TP=1、max length 2048、GPU memory 0.5、dtype auto、eager 和无 trust-remote-code。端口仍由 Worker 从 `40000-40063` 分配 | 复用 M5/M6-A/M6-B.4 已验证输入，使正式差异只来自 Managed runtime、代理、日志和清理链路。 |
| D163 | watchdog 与窗口进入 | 最终漂移门后先启动独立 1200 秒 watchdog，再精确停止预检记录的 Python Worker container ID。Rust Worker以 maintenance 启动，全部基础门通过后才显式解除 maintenance；PID 操作必须同时匹配 PID/starttime/exe/hash | SSH 或主执行器失败时仍能恢复服务，并防止按名称误杀或在 Rust Worker 未就绪时让 Server 调度任务。 |
| D164 | 正式能力门 | CLI transition/watch 必须记录完整 `PENDING -> ANALYZING -> SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING -> RUNNING`；随后只经 Server 验证 models、buffered/streaming chat、completion、tail/follow logs。RUNNING 后等待至少 6 秒覆盖三轮 2 秒重复协调，容器 ID、端口、route 和单实例语义必须不变 | 同时证明状态所有权、健康门、Server 数据面、日志链和同进程幂等，不用额外 Server 写入制造重复事件。 |
| D165 | 清理、恢复和证据 | 推理后先恢复 maintenance，再删除精确 Model；Rust Worker保持运行直到权威 Instance 404 后完成完整 owned tuple 清理。独立 local-path ModelFile 只删除元数据且保留文件。最后优雅停止精确 Rust PID并恢复精确 Python Worker。正式、watchdog 和独立事后审计使用分离的 0700/0600 证据链；未知资源、标签冲突或 Server 状态不明时 fail closed | 把零残留和 Python Worker恢复作为成功的一部分，并防止清理测试资源时误伤用户资源。 |

D160-D165 只授权记录方案。下一项允许在用户直接创建阶段 API Key 后执行 B.5.1 凭据验证、
只读预检和执行器准备；它们不授权 B.5.2 的服务停止、maintenance 变化、Server 业务写入、
Docker/GPU workload 或推理。

| D166 | operator Key scope 与生命周期修订 | 用户首次创建的 Key ID 20 只有 `management` scope 且有效期 7 天，不能通过独立的 inference scope 门，也不满足 24 小时上限。经用户明确接受后，用它创建 Key ID 21、名称 `rust-worker-m6b5-operator-20261028-v2`、scope `management,inference`、有效期精确 86400 秒；新 Key 在 90 上分别通过 management 和 inference GET 后原子替换同一路径 token，旧 Key ID 20 随后删除并验证返回 401 | 正式 M6-B.5 同一 Context 既要完成控制面运维，也要只经 Server 完成推理；v2.2.3 对两种 scope 独立校验。显式修订并退役错误 Key 比放宽验收或保留多余长期凭据更安全。 |

D166 只修订 D161 的 Key 名称、scope 和精确生命周期；Context、文件路径、workload、
maintenance 授权边界、正式状态链、推理方法、watchdog、清理与验收标准均不变。

## 2026-10-28 M6-B.5.2 attempt 1 判定与 retry 修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D167 | attempt 1 正式判定 | attempt 1 固定判为 `failed_during_window`，正式目录未完成封存，watchdog 为 FAIL；独立事后审计 PASS 只证明恢复完成，不能把业务尝试改判为通过。attempt 1 的正式、watchdog、紧急清理和事后审计目录全部保持原样 | 该次运行真实暴露了 READY 竞态、删除收敛滞后和退出阻塞；恢复成功不等于验收成功，保留失败证据才能维持可审计性。 |
| D168 | READY 与状态链观测修订 | 解除 maintenance 后必须连续两次确认 Worker `ready`、reachable、maintenance=false 且两张 GPU 上报正常，之后才创建模型。`model deploy --wait` 必须在创建模型前建立 ModelInstance watch，并原样保存重复状态；正式门要求七个必需状态按顺序构成子序列，不再把合法的重复 `PENDING` 当成失败，也不允许缺少任何必需状态 | attempt 1 在 Worker 尚未 READY 时创建模型，Scheduler 先进入 `ANALYZING` 后回退 `PENDING`；创建后的 500ms 轮询还漏掉了最初的 `PENDING`。预先 watch 和稳定 READY 门既保存真实时间线，也不放宽完整状态链要求。 |
| D169 | 删除收敛与退出上界 | 默认权威 full sync 从 5 分钟缩短为 30 秒；watch 仍只负责加速。Managed file/runtime 协调中的异步操作必须同时监听 shutdown，顶层 surface join 设 15 秒硬上界。watchdog 对精确 PID 依次使用 SIGINT、SIGTERM；只有进程身份仍完全匹配且该 Worker 的 Rust-managed 容器为零时才允许 SIGKILL | 固定 Server 的删除 watch 可能过滤或漏送删除事件，5 分钟超过 180 秒 cleanup 门；协调 future 若阻塞会令进程无限等待。30 秒权威刷新和有界退出恢复了既有 D158/D165 的收敛、精确所有权和 fail-closed 语义。 |
| D170 | retry 2 唯一路径与授权 | 下一次准备门使用全新的 `m6b5-preflight-attempt-4` 和对应 `m6b5-managed-runtime-smoke-attempt-4-pre-window-injection`；正式 retry 使用 `m6b5-managed-runtime-smoke-attempt-2`、`m6b5-managed-runtime-watchdog-attempt-2` 和 `m6b5-managed-runtime-post-audit-attempt-2`。脚本 attempt 号改为强制输入。只读准备通过后仍须用户重新明确授权 B.5.2；attempt 1 的授权不得自动延伸 | 每次证据路径唯一并显式携带 attempt，可防止覆盖、错误标号或把两次运行拼成一次通过；代码修复与维护窗口授权继续分离。 |
| D171 | 产品检查点滚动与第五次预检 | preflight attempt 4 保持 `STOP/source_and_scripts`：它在任何凭据、服务、Docker 或 GPU 检查前，正确发现脚本仍将旧产品提交 `c78cfc5652808ee5c16b40b11df411dadc7d6b6d` 作为固定检查点，而 D167-D169 的已验证修复使 `rust/crates` 相对该提交发生预期变化。retry 2 的产品代码检查点显式滚动为 `e66634c523ca37c2e08d50a7656710cb6b16480b`；下一次准备使用全新 `m6b5-preflight-attempt-5` 和 `m6b5-managed-runtime-smoke-attempt-5-pre-window-injection`，正式 attempt 2 三个路径不变 | 旧门禁的安全停止不能被覆盖或改判；把修复提交作为新的显式输入并递增证据目录，既承认预期产品变化，又不放宽源码漂移检查、业务验收或维护授权边界。 |
| D172 | 远端跟踪引用同步与第六次预检 | preflight attempt 5 保持 `STOP/source_and_scripts`：90 工作树和 GitHub 分支都已是治理提交 `5912b4eedc1cf983acb0775d1f1004441a84d27c`，但此前由本机推送，90 的本地 `origin/codex/rust-worker` 远端跟踪引用仍停在 `2817aef01e93a61f0889399d4511fb41054ac7ef`。精确 `git fetch origin codex/rust-worker` 已把该引用同步到 `5912b4ee`。下一次准备使用全新 `m6b5-preflight-attempt-6` 和 `m6b5-managed-runtime-smoke-attempt-6-pre-window-injection` | 预检要求 HEAD、GitHub 身份和远端工作副本三者一致；缓存引用不一致也必须 fail closed。保留 attempt 5 并在真实 fetch 后递增，避免手工伪造远端引用或覆盖失败证据。 |
| D173 | retry 2 准备门通过与停止边界 | preflight attempt 6 和对应无写注入均通过独立清单、权限和秘密扫描复核，外部运行状态前后不变。当前状态为 `ready_for_maintenance_authorization`；只有用户针对正式 B.5.2 attempt 2 再次明确授权后，才允许停止/恢复精确 Python Worker、切换 maintenance、创建和删除唯一测试资源、创建和删除唯一 Rust vLLM 容器以及使用 GPU0。此前任何授权均不延伸 | 准备门只证明输入、执行器、恢复材料和当前环境满足进入条件，不等于授权或业务验收。把状态停在授权门可避免只读检查自动触发高风险窗口。 |
| D174 | attempt 2 正式判定与恢复证据 | attempt 2 固定判为 `failed_during_window`：七状态链完整，但在 Server-only 推理前因 `server_running_preceded_runtime_health` 失败。正式目录和 watchdog 均为 FAIL，不能因 `cleanup_ok=1`、`recovery_ok=1` 或独立事后审计 PASS 而改判。第一次事后审计因零秘密匹配触发 `pipefail`、未生成清单，保持不可采纳；全新 `m6b5-managed-runtime-post-audit-attempt-2-retry-1` 才是恢复证据 | 业务验收失败与环境恢复成功是两个不同结论；保留正式失败、封存失败和有效恢复三类 artifact，避免把恢复证明冒充 smoke 通过。 |
| D175 | 健康先于 RUNNING 的可审计时间 | 健康门本身不变。Rust 在 vLLM Ready 后、Server `RUNNING` update 前捕获 Unix 纳秒时间，并把 `health_ready_at_unix_nanos` 带入随后输出的 `outcome=running` 事件；executor 将该值与 Server watch 的 RUNNING 观察时间统一转换为 Unix 纳秒再比较。产品检查点滚动为 `799351f1068adabfded57ab2a6cd2a56749352e6`；下一次使用 preflight/injection attempt 7 和 formal/watchdog/post-audit attempt 3，准备通过后仍须新的维护授权 | attempt 2 的产品顺序正确，但 `outcome=running` 日志在 Server update 返回后才输出，导致日志时间晚约 20 ms，无法证明先后关系。捕获写回前时间恢复证据能力，不增加容差、不改变状态机，也不把“近似同时”当成通过。 |
| D176 | retry 3 准备门通过与授权边界 | preflight attempt 7 和无写注入通过，外部服务、资源、Docker、GPU、端口和进程前后不变。当前状态为 `ready_for_maintenance_authorization`；formal attempt 3 只能在用户针对 D175 修复和唯一 attempt-3 路径重新明确授权后执行，attempt 2 授权不延伸 | 产品修复和只读准备已验证，但它们不构成再次停止 Python Worker、切换 maintenance 或使用 GPU0 的权限。独立授权维持每次真实窗口的可控范围。 |

D167-D176 不改变唯一模型、Runner、GPU0、TP、Server-only 推理、日志、三轮幂等、零残留、
Python Worker恢复和凭据退役等原验收标准。它们只修复观测完整性、权威删除收敛、退出安全
和重试产品身份治理。

## 2026-10-28 M6-B.5.2 attempt 3 判定与 retry 4 修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D177 | attempt 3 正式判定 | attempt 3 固定判为 `failed_during_window`：七状态链、健康先于 `RUNNING` 和 `inference models` 已通过，但第一条 buffered chat 在 Rust Worker认证层返回 401。正式与 watchdog 均为 FAIL；`cleanup_ok=1` 和有效事后审计 PASS 只证明环境恢复，不能改判业务结果。首次 post-audit 因传输末尾回车污染清单后日志而不可采纳，只有 `m6b5-managed-runtime-post-audit-attempt-3-retry-1` 是恢复证据 | 真实数据面没有完成 chat、completion、日志和幂等门，失败结果必须保留；把业务通过与恢复成功分开，防止以清理证据代替推理验收。 |
| D178 | Managed 推理凭据最小兼容 | 只有 `--managed-runtime` 的 `POST /v1/chat/completions` 与 `POST /v1/completions` 接受 per-Worker token 或 Cluster registration token；`/token-auth`、文件、日志、config 和其他受保护路由继续只接受 per-Worker token。Managed runtime 必须从受保护 `token_file` 加载 registration token，两种凭据均 constant-time 比较，Bearer 继续优先。产品检查点滚动为 `e3028fae364b299091b5e93be9b30d15815689ca` | 固定 v2.2.3 ai-proxy 对自托管模型使用 Cluster registration token，Python Worker也接受该凭据；Rust 若只认 per-Worker token 会确定性拒绝 Server 路由。限定到两个数据面路径可恢复兼容，同时不扩大控制面和文件/日志接口权限。 |
| D179 | retry 4 证据与授权边界 | 下一次只读准备使用 `m6b5-preflight-attempt-8` 和 `m6b5-managed-runtime-smoke-attempt-8-pre-window-injection`；正式 retry 使用 formal/watchdog/post-audit attempt 4。执行器为每个推理和日志 CLI 命令显式记录失败原因。preflight 通过后状态仍只能是 `ready_for_maintenance_authorization`，formal attempt 4 必须重新取得用户明确授权 | 新路径防止覆盖 attempt 3；精确失败原因避免 shell `errexit` 把真实门压缩成通用错误。产品修复与再次停止 Python Worker、切换 maintenance 和使用 GPU0 的权限继续分离。 |
| D180 | retry 4 准备门通过与停止边界 | preflight attempt 8 和对应无写注入在治理 HEAD `9024116de93a1d2ce4a4dcb5b99cf9bc344f96d6` 通过，独立复核确认清单、权限、无写停止原因和外部不变式均通过。当前状态为 `ready_for_maintenance_authorization`；formal attempt 4 只有在用户针对唯一 attempt-4 路径重新明确授权后才能执行，attempt 3 授权不延伸 | 只读准备证明当前输入、代码、执行器、恢复材料和环境可进入窗口，但不构成停止 Python Worker、改变 maintenance、创建资源或使用 GPU0 的权限。 |

D177-D180 不改变模型、Runner、GPU、状态机、Server-only 推理方法、幂等、清理或恢复成功
标准。`e3028fae` 已在 90 通过聚焦鉴权测试、131 个 Worker 单元测试、workspace 190 个测试、
all-features/all-targets Clippy `-D warnings`、doc-tests、格式、shell 语法与 locked/offline build；
验证期间没有停止服务、写 Server、创建容器或使用 GPU。

## 2026-10-28 M6-B.5.2 attempt 4 判定与执行器修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D181 | attempt 4 正式判定 | attempt 4 固定判为 `failed_during_window`：最终漂移门和 Python Worker stop 已完成，但 Rust Worker因执行器未传 `token_file` 在启动阶段立即退出；没有创建 Model、ModelInstance、ModelFile 或 vLLM 容器。正式与 watchdog 均为 FAIL，`cleanup_ok=1`、`recovery_ok=1` 只证明精确 Python Worker和外部基线恢复 | 该运行已进入维护窗口且业务 smoke 未开始，不能重用证据目录或把启动失败改判为无效尝试。保留精确失败阶段可区分产品缺陷和执行器输入缺陷。 |
| D182 | Cluster token 输入和 retry 5 门禁 | executor 的固定 Worker 参数必须传 `--token-file /home/wujiaxing2/.config/gpustack-rust/m3d-registration-token`，并在 `validate-config` 结果中核对精确路径。preflight 必须在进入窗口前验证该文件非 symlink、0600、owner、单链接和只读认证 200，静态审计还必须确认 executor 包含 `--token-file` 与 `CLUSTER_TOKEN_FILE`。下一轮使用 preflight/injection attempt 9 和 formal/watchdog/post-audit attempt 5；正式 attempt 5 仍须新的明确授权 | D178 的产品实现正确地 fail closed，但 attempt 4 的执行器沿用了修订前参数集。把运行时必需输入提升到准备门可在停止服务前发现缺失，并避免把 operator API Key误作 Cluster registration token。 |

D181-D182 不改变 D178 的产品代码或鉴权范围；产品检查点仍为 `e3028fae`。脚本修复只增加
既有受保护文件的路径引用，不读取、记录或传递 token 值。正式 retry 前必须先完成独立事后
审计、新证据路径和全量 preflight。attempt 4 独立事后审计已 PASS，21 个清单条目全部
复核通过，清单文件 SHA-256 为
`93db665b14f6a0eac63f95abb3d521b47610d46b12e278a7e91983fb6e2de3ca`。

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D183 | retry 5 准备门通过与停止边界 | preflight attempt 9 和对应无写注入在治理 HEAD `dd8406df05bbdb915252894ca5bce12b407d02ba` 通过；新增 Cluster token 文件安全、只读认证和 executor 参数门均通过，外部状态前后不变。当前状态为 `ready_for_maintenance_authorization`；formal attempt 5 只有在用户针对唯一 attempt-5 路径重新明确授权后才能执行 | attempt 4 的授权只覆盖已经结束并恢复的窗口。新的只读证据证明修复已进入正式输入，但不能替代再次停止 Python Worker、切换 maintenance 和使用 GPU0 的授权。 |

## 2026-10-28 M6-B.5.2 attempt 5 判定与 retry 6 修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D184 | attempt 5 正式判定 | attempt 5 固定判为 `failed_during_window`：Rust Worker、稳定 READY、完整七状态链、健康先于 `RUNNING` 和 `inference models` 均通过；第一条 buffered chat 在 Rust Worker路由头解析层返回 HTTP 400。正式与 watchdog 均为 FAIL；`cleanup_ok=1`、`recovery_ok=1` 和独立事后审计 PASS 只证明 Model 18、Instance 33、ModelFile 12、唯一 owned 容器、端口和 GPU0 workload 已清理且 Python Worker与外部基线恢复 | chat、stream、completion、logs 和三轮幂等尚未执行，业务验收不能通过。保留完整成功前缀和精确失败层，避免把恢复证据或部分状态链成功误作 M6-B.5 通过。 |
| D185 | Gateway destination 头兼容 | Managed 推理路由头只接受原 GPUStack 网关格式 `model-<model_id>-<instance_id>[-<alias>].<registry_type>`，从中提取正整数 Instance ID；仍要求恰好一个头，拒绝纯数字、零值、空 alias、缺少 registry type 和非数字 ID。转发 vLLM 前继续删除该内部路由头和全部凭据头。产品检查点滚动为 `c725436bb2e117228866441f59715c332bfa042a` | 固定 v2.2.3 Server 在 `X-GPUStack-Model-Instance` 中发送 `model-18-33.static`，Python Worker也按该复合格式解析。Rust 仅接受纯数字会在认证成功后确定性返回 400；按 Server 契约解析可恢复兼容，同时不放宽目标选择、认证或敏感头边界。 |
| D186 | retry 6 路径与授权边界 | 下一轮只读准备使用全新的 `m6b5-preflight-attempt-10` 和 `m6b5-managed-runtime-smoke-attempt-10-pre-window-injection`；正式 retry 使用 formal/watchdog/post-audit attempt 6。preflight 必须冻结新产品提交并静态/测试验证复合路由头解析。只读准备通过后状态最多为 `ready_for_maintenance_authorization`，formal attempt 6 仍须新的明确授权 | attempt 5 的路径和授权已消耗。产品修复、离线质量门与恢复审计不构成再次停止 Python Worker、切换 maintenance、创建资源和使用 GPU0 的权限。 |
| D187 | retry 6 准备门通过与停止边界 | preflight attempt 10 和对应无写注入在治理 HEAD `255f87c916462b485e4ddb69bd4bf9d65de262a9` 通过；新产品提交、复合路由头回归测试、清单、权限、秘密扫描和外部不变式均通过。当前状态为 `ready_for_maintenance_authorization`；formal attempt 6 只有在用户针对唯一 attempt-6 路径重新明确授权后才能执行 | 准备结果证明已知 400 根因修复进入正式输入，但不证明真实 chat 已通过，也不构成再次停止 Python Worker、切换 maintenance、创建资源或使用 GPU0 的权限。 |

D184-D186 不改变唯一模型、Runner、GPU0、状态链、Server-only CLI、日志、三轮幂等、清理或
恢复标准。`c725436b` 已在 90 通过 17 个 Worker API 聚焦测试、131 个 Worker 测试、workspace
190 个测试、格式、all-features/all-targets Clippy `-D warnings`、doc-tests 和 locked/offline
build；验证期间没有写 Server、停止服务、创建容器或使用 GPU。

## 2026-10-29 M6-B.5.2 attempt 6 判定与 retry 7 修订

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D188 | attempt 6 正式判定 | attempt 6 固定判为 `failed_during_window`：复合 destination 解析、Rust Worker、稳定 READY、完整七状态链、健康先于 `RUNNING` 和 `inference models` 均通过；第一条 buffered chat 在 Rust Worker访问 vLLM 时返回 502，Server外层为 503。正式与 watchdog 均为 FAIL；`cleanup_ok=1`、`recovery_ok=1` 和独立事后审计 PASS 只证明 Model 19、Instance 34、ModelFile 13、owned 容器、端口和 GPU0 workload 已清理且 Python Worker与外部基线恢复 | 数据面尚未完成 buffered/streaming chat、completion、logs 和三轮幂等，不能用完整状态链或恢复成功替代正式验收。 |
| D189 | Managed upstream 使用 Worker地址 | Managed API state 必须保存已验证的 `worker_ip`，推理目标用 `SocketAddr(worker_ip, route.port)` 构造；缺少 `worker_ip` 时构建失败。vLLM 继续只监听冻结 workload 的 Worker IP，不改为 loopback 或扩大到 `0.0.0.0`。产品检查点滚动为 `d4920e71b89d6507f8e82fb2aff7dfbb24490103` | host-network vLLM 的命令和健康探针都使用 `10.213.80.90:40000`，原 Python Worker也通过配置的 Worker IP代理；固定 `127.0.0.1` 与实际监听地址不一致。复用同一地址契约比扩大监听面更安全，也使健康与数据面检查同源。 |
| D190 | retry 7 路径与授权边界 | 下一轮只读准备使用全新的 `m6b5-preflight-attempt-11` 和 `m6b5-managed-runtime-smoke-attempt-11-pre-window-injection`；正式 retry 使用 formal/watchdog/post-audit attempt 7。preflight 必须固定 D189 产品提交并运行真实 Worker地址代理回归测试。只读准备通过后最多进入 `ready_for_maintenance_authorization`，formal attempt 7 仍须新的明确授权 | attempt 6 的路径和授权已经消耗。产品修复、离线门和恢复审计不构成再次停止 Python Worker、切换 maintenance、创建资源和使用 GPU0 的权限。 |

D188-D190 不改变唯一模型、Runner、GPU0、状态链、Server-only CLI、日志、三轮幂等、清理或
恢复标准。`d4920e71` 已在 90 通过真实节点地址回归、17 个 Worker API 测试、131 个 Worker
测试、workspace 190 个测试、格式、all-features/all-targets Clippy `-D warnings`、doc-tests
和 locked/offline build；验证期间没有写 Server、停止服务、创建容器或使用 GPU。

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D191 | retry 7 准备门通过与停止边界 | preflight attempt 11 和对应无写注入在治理 HEAD `76c0f5d855de3878fefb0a826da64053d070bd76` 通过；新产品提交、Worker地址代理回归、清单、权限、秘密扫描和外部不变式均通过。当前状态为 `ready_for_maintenance_authorization`；formal attempt 7 只有在用户针对唯一 attempt-7 路径重新明确授权后才能执行 | 准备结果证明已知 502 根因修复进入正式输入，但不证明真实 chat 已通过，也不构成再次停止 Python Worker、切换 maintenance、创建资源或使用 GPU0 的权限。 |

## 2026-10-29 M6-B.5.2 attempt 7 正式判定

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D192 | attempt 7 正式判定 | formal attempt 7 固定判为 PASS：完整七状态链、健康先于 `RUNNING`、Server-only models/buffered/streaming chat/completion、错误模型拒绝、tail/follow logs、三轮同进程幂等和幂等后 chat 全部通过；正式与 watchdog 完成封存，`smoke_passed=1`、`cleanup_ok=1`。独立 post-audit 22 个条目和最终现场复核证明 Python Worker、maintenance、Server 资源、Docker、两张 GPU、端口、本地状态、固定模型与仓库恢复基线 | attempt 7 首次覆盖 M6-B.5 冻结的完整业务与恢复门，不再用部分成功或仅恢复成功替代业务验收。三条独立证据链及 manifest 校验使 PASS 可复核。 |
| D193 | 通过后的审阅与凭据边界 | attempt 7 通过后状态只进入 `ready_for_review`。用户审阅详细报告前不得标记 `accepted` 或进入 M7；用户接受后先按 D161 删除阶段 API Key、Context 和 token 文件并验证旧 token 返回 401，凭据退役证据通过后才把 M6-B.5 标记为 `accepted` | 正式 smoke 通过不替代用户的阶段审阅，也不能让短期管理凭据无限保留。把业务 PASS、用户接受和凭据退役分开记录，既保护验收权，又闭合安全生命周期。 |
| D194 | M6-B.5 最终接受 | 用户已接受 attempt 7 详细报告；API Key ID 21 删除返回 200，旧 token 返回 401，`m6b5-operator` Context 与 operator token 文件已删除，Cluster registration token 保持不变。退役证据和独立复核通过后，M6-B.5 状态更新为 `accepted`；下一步只允许讨论和冻结 M7，不自动授权其真实执行 | D192 的业务门、D193 的用户审阅门和 D161 的凭据生命周期门已全部闭合。把下一阶段重新放回设计与授权门，避免前一阶段验收被解释成新的维护或 GPU 操作权限。 |

## 2026-10-29 M7 恢复与双 GPU 设计冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D195 | M7 角色与 M8 边界 | M7 继续使用宿主机 Rust Worker，完成进程重启接管、故障恢复、restart-on-error、日志代际和本机双 A100 TP=2。M7 证据只验收宿主机阶段能力；M8 再实现 Worker 容器化，并以容器化 Worker 重跑单/双 GPU 和恢复套件后才能形成 R1 candidate | 实现计划已经把可靠宿主机 Worker 和容器化 candidate 分在 M7/M8；同时章程要求最终发布形态和恢复证据来自 Worker 容器。显式区分阶段证据与最终证据可避免提前宣称 R1 通过。 |
| D196 | 启动接管判定 | 启动时联合 Server 权威 full sync 与 Docker 枚举。唯一完整 ownership tuple 且 spec hash 匹配的健康容器原位接管，并重建端口、route、manifest 与日志跟踪；零匹配只在权威期望要求运行时创建；多匹配、标签缺失或 spec 冲突 fail closed。Worker退出不删除健康 Managed 容器 | Server 与 Docker 分别拥有期望状态和实际状态，本地 manifest 不能单独授权副作用。严格 tuple/spec 判定既支持 crash recovery，也防止误接管或误删未知/Python/Lab workload。 |
| D197 | 自动重启与日志代际 | 对齐固定 Python Worker：`restart_on_error=true` 时延迟为 0、10、20、40、80 秒并以 300 秒封顶；进程内连续失败计数在重新健康进入 `RUNNING` 后清零。每次重启递增 Server 持久 `restart_count` 并写 `last_restart_time`，重新经过权威调度/启动状态；关闭策略时停留 `ERROR`。只保留当前和上一代日志，`--previous` 读取上一代，永久删除清除全部日志 | 直接对齐已部署兼容 oracle，避免 Rust 引入第二套重启语义。区分持久 restart count 和暂态连续失败计数，既支持审计，也避免恢复后继承无限退避。 |
| D198 | Server、watch 与 Docker 故障模型 | 短暂 Server/watch 故障保留健康 workload，禁止从空缓存推导删除，恢复后强制 full sync；Docker API 短暂故障进入健康降级和重试，不立即把全部实例写为失败，恢复后重新枚举。90 上只通过 Rust Worker 专用 TCP/Unix socket 代理制造中断，不停止真实 GPUStack Server 或宿主机 Docker daemon | 共享 Server 和 Docker daemon 的全局停止会影响现有系统且扩大授权面；Worker 专用代理能验证相同客户端错误路径，同时把故障隔离在 Rust 实验范围内。 |
| D199 | 单 GPU 恢复窗口 | M7-E 拆为三个独立授权窗口：GPU0 上精确终止/重启 Rust Worker并接管同一健康容器；精确终止 owned vLLM 并验证 ERROR、退避、restart count、新容器、两代日志和推理恢复；中断 Rust Worker 专用 Server/Docker 代理并验证 workload 保留及恢复收敛。每个窗口都独立 watchdog、cleanup、Python Worker恢复和事后审计 | 把不同故障源拆开可明确归因、缩短 GPU 占用并限制单次失败面；上一窗口通过不能自动授权下一窗口。 |
| D200 | 双 GPU TP=2 固定输入 | M7-F 复用固定 Qwen2.5-0.5B revision/local path 和固定 Runner digest，按稳定 UUID 有序分配 GPU0/GPU1，并设置 `tensor_parallel_size=2`。阶段必须证明两卡真实活动、完整 Managed 状态链、Server-only 推理/日志、幂等和删除零残留 | 复用已验证的小模型和镜像减少下载、模型兼容性与启动时间变量，使结果主要归因于多 GPU planner、Docker分配和 vLLM tensor parallel 路径。 |
| D201 | 门禁、凭据与授权 | M7 依次执行 M7-0 文档冻结、M7-A/B/C 离线实现与验证、M7-D 90 只读预检、M7-E 三个单 GPU 窗口和 M7-F 双 GPU 窗口。设计接受只解锁 M7-A 离线实现，不授权真实 Docker/Server/GPU 操作。真实阶段凭据按阶段临时创建，用户审阅后退役并验证失效；M7 接受不自动进入 M8 | 离线实现、只读准备和风险窗口分离，延续已经验证的最小授权、证据与凭据生命周期，避免设计或前一窗口被解释成后续外部写权限。 |

M7-0 当前为 `accepted`。下一项只允许执行 M7-A 启动接管的离线实现、测试和详细实现报告；
不得连接真实 Docker socket、写真实 Server、停止 Python Worker、切换 maintenance、创建
workload、使用 GPU 或创建阶段凭据。

## 2026-10-29 M7-A 启动接管接受

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D202 | M7-A 接管与 M7-B 边界 | M7-A 接受产品提交 `852e16c87be2f6dfb6b0d0b9bc1c925399bb04a5`：首次权威 full sync 后，唯一完整 tuple/spec 匹配且健康的 Server-`RUNNING` 容器原位接管并重建 route、manifest、cache 和当前日志跟踪；重复调和保持 `Noop`。缺失、不健康、冲突或非零 restart generation 的 `RUNNING` runtime 在本阶段 fail closed。只有既有权威 `STARTING` 路径可创建容器；缺失 runtime 的自动重启、日志代际和连续健康监测由 M7-B/C 实现 | 用户已审阅逐项实现、失败边界、197 项测试和未执行风险操作并接受 M7-A。把创建授权继续约束到 `STARTING` 可避免在尚未实现 restart policy、退避和日志代际时把 `RUNNING` 缺失误当成普通首次启动。 |

M7-A 状态为 `accepted`。下一项只允许进入 M7-B restart-on-error 与日志代际的离线源码复核、
实现、fake/mock 测试和详细报告；不得连接真实 Docker socket、写真实 Server、停止 Python
Worker、切换 maintenance、创建真实 workload、使用 GPU 或创建阶段凭据。

## 2026-10-29 M7-B 自动重启与日志代际接受

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D203 | M7-B 重启恢复与 M7-C 边界 | M7-B 接受产品提交 `421e5d3232a1890064729fedc8163b2dd9db3d0c`：权威 `RUNNING` runtime 确认终止或缺失后先写 `ERROR`；启用策略时按进程内连续失败计数执行 0、10、20、40、80、160、300 秒封顶退避，在重新确认 Server、spec 和完整 ownership 后清理精确失败容器，把持久 `restart_count` 加一、写 `last_restart_time` 并返回 `SCHEDULED`；健康 `RUNNING` 清零暂态退避，关闭策略保持 `ERROR`。日志只保留当前和上一 restart generation，永久删除清除全部精确代际 | 用户已审阅状态链、重启授权、持久/暂态计数分离、日志代际、203 项测试、安全边界和未执行真实操作并接受 M7-B。M7-C 仍需独立覆盖 watch/Server/Docker 故障、启动与健康失败、端口冲突、退避期间删除和未知容器保护，不能从 M7-B 的聚焦测试外推。 |

M7-B 状态为 `accepted`。下一项只允许进入 M7-C 离线故障矩阵的源码复核、实现、fake/mock
测试和详细报告；不得连接真实 Docker socket、写真实 Server、停止 Python Worker、切换
maintenance、创建真实 workload、使用 GPU 或创建阶段凭据。

## 2026-10-29 M7-C 离线故障矩阵接受

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D204 | M7-C 故障矩阵与 M7-D 边界 | M7-C 接受产品提交 `0d861a4c9d5502341cbc78eefc60e30bb32c24fd`：控制面和 runtime fake/mock 矩阵覆盖 Worker crash 接管、watch/full sync、Server/Docker/健康探针暂时不可达、启动失败、健康超时、端口冲突、退避及删除竞态和未知/冲突容器。`STARTING` 只把确定性的 invalid spec、planner、ownership 或 workload 故障写为 `ERROR`，基础设施不确定性保持本地失败并保留 Server 状态与 runtime | 用户已审阅完整矩阵、唯一产品修正、212 项测试、隔离边界和真实证据限制并接受 M7-C。下一阶段只能用 90 上只读检查冻结真实输入与恢复材料，不能把离线结果直接提升为真实恢复通过。 |

M7-C 状态为 `accepted`。下一项只允许执行 M7-D 90 只读预检：冻结源码、构建、Server、Runner、
模型、GPU、端口、Python Worker恢复材料和代理注入边界；不得停止服务、切换 maintenance、创建
workload、使用 GPU、创建凭据或执行 M7-E。M7-D 通过后仍须另行取得每个 M7-E 窗口的明确授权。

## 2026-10-29 M7-D 只读预检通过

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D205 | M7-D 固定输入与 M7-E 授权边界 | M7-D attempt 3 在治理 HEAD `d6bba026d818370cae3ed0b46e6958ec3af693b0` 通过：固定 Server v2.2.3、Worker ID 5/UUID、Rust binary、`Cargo.lock`、Python Worker恢复对象、Runner digest、Qwen revision/manifest、两张 A100 identity、端口、短期凭据准备条件，以及只注入 Rust Worker 的 loopback TCP/独立 Unix socket 代理边界。49 个受保护证据文件、秘密扫描、manifest 和 13 组 before/after 外部不变式通过，证据清单文件 SHA-256 为 `6a2fcd779b51f20c0e31fc62c8c00c22d227912cadcfd57e521c7a8e323957c2`。状态只进入 `ready_for_maintenance_authorization` | 该结果证明正式输入与恢复材料可用、专用代理不会要求停止真实 Server/Docker daemon，但没有实际停止 Python Worker、创建 workload、启动代理、使用 GPU 或证明恢复行为。M7-E.1/E.2/E.3 和 M7-F 必须分别获得精确授权，上一窗口通过不能外推为下一窗口授权。 |

M7-D 当前为 `ready_for_maintenance_authorization`。下一项只允许共同冻结 M7-E.1 的资源名称、
watchdog、停止/恢复顺序、故障动作、验收与 cleanup，然后请求该唯一窗口的明确授权；不得自动
执行 M7-E.1，也不得预授权 M7-E.2、M7-E.3 或 M7-F。

## 2026-10-30 M7-E.1 协议接受与正式工具链

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D206 | M7-E.1 同容器接管协议与脚本授权 | 用户接受 M7-E.1：固定 GPU0、TP=1、Qwen2.5-0.5B、Runner digest、Worker ID 5 和既有 data/log；只对经 PID/starttime/executable/binary/参数/PGID/SID/listener owner 重复验证的 Rust Worker发送精确 SIGKILL。PASS 必须证明 Worker缺席期间直连 vLLM 成功，重启后 container ID、StartedAt、端口、ownership/spec、Server资源、restart count、last restart和 generation 0 日志不变，Docker event 无生命周期动作，Server-only 推理/日志和三轮幂等通过。授权仅覆盖五份正式脚本的编写和静态审计 | 把 Worker crash 与 vLLM crash、Server/Docker 代理故障分开，可精确证明健康 runtime 的原位接管。独立 session watchdog、权威优先 cleanup、完整 ownership fallback、Python Worker安全恢复和 post-audit 限制故障面；方案接受不构成凭据、维护窗口、Server写入、容器、GPU 或 SIGKILL 授权。 |
| D207 | M7-E.1 静态门与下一停止点 | 正式工具链固定在提交 `d549825c1a0069ee75ea56895eda9d58f0e87551`。五份脚本在本机和 90 的 `bash -n` 通过，90 上 ShellCheck 0.9.0 零告警；精确 SIGKILL、同容器 Docker event、ownership fallback、1200 秒独立 session watchdog、Python Worker安全恢复和秘密排除必需模式通过，宽进程终止、宽清理和危险 Git/Docker模式缺失。只读复核保持三个健康端点 200、Rust容器/进程 0、两卡 0 MiB/0% | 静态门只证明正式工具链可进入下一准备阶段，不证明凭据、外部 preflight 或真实恢复。状态停在 `credential_pending`；必须另行授权准备最长 24 小时的阶段凭据和运行只读 preflight/错误 HEAD 无写注入，之后仍须新的 formal maintenance 授权。 |

M7-E.1 协议状态为 `accepted`，正式工具链静态门已通过。当前停止在 `credential_pending`；
凭据准备、只读 preflight/无写注入和 formal attempt 1 必须分别遵守后续授权停止点。

## 2026-10-30 M7-E.1 凭据准备与 preflight 身份绑定

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D208 | M7-E.1 阶段凭据 | 创建唯一 API Key ID 23、名称 `rust-worker-m7e1-operator-20261030`、scope `management,inference`、生命周期精确 86,400 秒；完整 token 只写入 90 的 `/home/wujiaxing2/.config/gpustack-rust/m7-operator-token`，文件为 0600、owner `wujiaxing2:wujiaxing2`、单硬链接。Context 固定为 active `m7e1-operator`，Server URL `http://127.0.0.1/` | 网页最短有效期为 7 天，但 Server v2.2.3 的正式 API 支持任意正秒数。使用精确 24 小时凭据可同时满足冻结生命周期和双 scope 门，不需要放宽协议；秘密不进入聊天、参数、日志、Git 或证据。 |
| D209 | preflight 与正式脚本身份绑定 | executor 在接受 preflight PASS 前，除清单复核外还必须逐项核对 preflight `governance_head`、产品提交、Cargo.lock、lib、executor 和 watchdog SHA；post-audit 复核 HEAD、产品提交、lock 和 lib。修正后重新执行语法与 ShellCheck 静态门，并在新的治理 HEAD 上运行 attempt 1 preflight | 仅校验旧 preflight 清单完整且 PASS 不能证明其对应当前源码和脚本。显式绑定所有正式输入可阻止旧预检被误复用于新执行器，不改变实验目标、工作负载、成功标准或维护授权边界。 |

当前状态为 `credential_ready / preflight_pending`。用户已授权只读 preflight 和错误 HEAD 无写
注入；该授权不包含停止 Python Worker、改变 maintenance、创建模型/容器、使用 GPU 或真实
SIGKILL。preflight 通过后最多进入 `ready_for_maintenance_authorization`。

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D210 | preflight attempt 1 判定与 retry 2 | preflight attempt 1 固定判为 `STOP/fixed_runtime_inputs`：前四步和第五码身份检查前半段通过，随后 `m7e1_gpu_memory_used` 以 gawk 内置函数名 `index` 作为 `-v` 变量而退出。该目录 700、40 个文件全为 0600、无 symlink，目录内容树 SHA-256 为 `35fbcbf969adf8da3107faa0c41d41da31218275d6d2fb647ba9e8f25209dc0f`，双 token 扫描零命中；原 attempt 1 injection 路径未创建。只把变量窄改为 `gpu_index`，新 preflight/injection 使用 attempt 2 路径并从头执行全部八步 | 失败发生在维护窗口前的只读 GPU 基线函数，没有外部写入或业务结论。保留失败目录并滚动新路径可避免覆盖历史；变量改名只修复 gawk 可移植性，不改变 GPU 判定、正式工作负载、成功标准或 formal attempt 1 授权边界。 |

当前状态为 `preflight_retry_2_pending`。formal、watchdog 和 post-audit 仍保持 attempt 1 identity
且尚未创建；preflight attempt 2 通过后仍须新的维护窗口授权。

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D211 | preflight attempt 2 判定与 retry 3 | attempt 2 固定判为 `STOP/no_write_executor_injection`：前六步通过，错误 HEAD executor 已在 `window_entered=0` 停止，但封存时 secret scanner 把复制的 `lib.sh` 内自身 `Cookie:` 正则源码误判为敏感内容，故 injection 被标为 FAIL。preflight 目录为 700、43 个文件全 0600、内容树 SHA-256 `f5c7abb1081c7dcf2bb372389b0c777f3b9014bf47519cd5af6cee25d2795d91`；injection 目录为 700、11 个文件全 0600、manifest 文件 SHA-256 `dad9ffe2576c8911c5284cae666252a7b621fdbee199623cdf757a48e957ab1e`，两目录双 token 精确扫描均为零。scanner 改为由不含冒号的 header 片段在运行时组装同一正则，源码零命中，合成 Cookie/Bearer/API Key 各一命中；retry 使用 attempt 3 路径 | 误报发生于窗口前封存，不代表 token 泄漏；真实 token 精确扫描为零，服务、容器和 GPU 未变化。运行时组装避免正则扫描自身，同时不排除脚本或缩小扫描文件范围，保持原秘密门强度。 |

当前状态为 `preflight_retry_3_pending`。formal attempt 1 仍未授权；attempt 3 必须从头重跑全部
八步，不能把 attempt 1～2 的成功前缀拼接为 PASS。

## 2026-10-30 M7-E.1 preflight attempt 3 与 formal attempt 1 判定

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D212 | preflight attempt 3 通过与 formal 授权消费 | preflight attempt 3 在治理 HEAD `acf46012136bcd473027b478ed3e1fffc66f4deb` 从头通过八步；preflight/injection manifest 文件 SHA-256 分别为 `7df6fdc823df2c1cb004bbd2ed3b07b3bd147aaa12fadd6b4a50c5ff227da4b4` 和 `f94f8cb0173921d3107c74feecbd62c8f34f73e81aeab0ebd0dc3c19c19c71a4`。错误 HEAD 注入保持 `window_entered=0`，前后服务、资源、Docker、GPU、端口和进程不变；随后用户明确授权 formal attempt 1 的唯一维护窗口 | attempt 3 首次同时满足冻结身份、动态 cleanup 回归、秘密扫描和外部不变式。formal attempt 1 的授权只覆盖该次唯一资源和回滚，执行后即消费，不能延伸到 retry。 |
| D213 | formal attempt 1 判定与恢复 | attempt 1 固定判为 `failed_during_window`。完整状态链、Server/直连推理、精确 SIGKILL 退出 137 和 Worker缺席期间同一 vLLM 连续性通过；重启 Rust Worker因 Server Worker 已退出 maintenance 而触发启动安全不变量，未进入同容器接管判据。formal/watchdog manifest 文件 SHA-256 分别为 `141517ae2694dcb22888da7a748d48678afb587a069ff581bfce03885cc52a89` 和 `d9a4bc49c5f133938af4584b67fa61411854e0d42f1768f94d701bf95a19efd4`，两者均为 FAIL。精确补救删除唯一 stopped Rust容器并启动同一 Python Worker ID；脱敏后的补救 manifest 为 `132e45918cc1632069c2c61f6c0cf96ee721d755f4ab4dc83e866cc12f8b6daf`，独立恢复审计 attempt 2 manifest 为 `5e4ec4568e51a47bab4da4ccb7e0d1f3c0e92781366af0ab875cd8b6c3dc2477` 且 PASS | 业务失败发生在接管逻辑之前，不能判定产品接管失败或成功。恢复成功只证明环境已回到安全基线，不能改写 formal FAIL。手工补救最初保存的完整 Python `docker inspect` 含 Cluster token 环境字段；内容未输出，两个文件已立即白名单脱敏、记录原/新哈希、重建 manifest，并以真实双 token 和通用模式零命中复核。 |
| D214 | retry 2 工具链修订与授权边界 | retry 在 SIGKILL 前重新 enable maintenance，并验证 Worker maintenance、原 runtime identity、直连与 Server推理均不变；精确 fallback cleanup 把 ownership/spec 身份验证与运行态验证分开，允许删除同一已停止容器，也容忍 `docker stop` 返回错误但随后确认容器确已停止；watchdog 对已不存在模型的删除保持幂等；pre/post 基线不再要求已停止 Rust Worker仍为 reachable。preflight 增加 maintenance 重入顺序和 stopped-container mock 回归。下一轮使用全新 preflight/injection attempt 4、formal/watchdog/post-audit attempt 2 路径 | 启动安全不变量要求 maintenance，故障前重新启用只阻止新调度，不改变已运行 vLLM。cleanup 必须能处理 Docker“未收到 exit event”后实际变为 stopped 的状态，同时继续用完整 identity fail closed。attempt 1 路径、证据和授权已消费；修订验证和只读 preflight 可继续，任何 formal attempt 2 仍需新的明确维护授权。 |

当前状态为 `retry_2_validation_pending`。只允许完成脚本质量门、提交同步以及全新的只读
preflight/injection attempt 4；不得自动停止 Python Worker、创建模型/容器、使用 GPU0 或执行
formal attempt 2。API Key ID 23 仍为阶段凭据，最终接受前必须退役并证明旧 token 返回 401。

## 2026-10-30 M7-E.1 formal attempt 2 判定与 retry 3

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D215 | formal attempt 2 判定与恢复 | preflight/injection attempt 4 通过后，用户明确授权 formal attempt 2。执行器停止精确 Python Worker并启动 Rust Worker，但在创建模型、容器、使用 GPU 或发送 SIGKILL 前以 `FAIL/initial_rust_worker_ready_timeout` 停止。Rust Worker API、ready、metrics 和新心跳实际已就绪；Server Worker 保持 maintenance、`gpu_count=2`，但 `unreachable=true`。formal/watchdog/post-audit manifest 文件 SHA-256 分别为 `b94d5bfc2a65daebc9e92c1c97656a80cb66fc948d2d7570106f9d5d672a144c`、`b68d0f78e60f7e2a49cb6bc983695db6718d88dfa79076dfa48d217dcf01ad0f` 和 `9bc77c4ebcd04290ae899f85a226f4f3deaf753266575e275e347428c0aa0360`；cleanup、watchdog recovery 和独立 post-audit 均通过 | 正式窗口已经进入，故结果必须保持 `failed_during_window`，不能改写为 STOP。零模型、零容器、零 GPU、零 SIGKILL只限定失败发生位置；恢复 PASS 只证明同一 Python Worker、Server资源、端口和双卡回到基线。 |
| D216 | maintenance 就绪证据 | retry 3 的 maintenance 启动/重启门不再要求 `unreachable=false`，改为同时要求三个 Worker端点 200、20150/20151 监听 owner 为精确 Rust PID、进程 identity 匹配、Worker ID 5、maintenance/state 正确、`gpu_count=2`，以及 Server `heartbeat_time` 严格晚于启动前快照。非 maintenance 的稳定 READY 门继续要求 `unreachable=false`。preflight 增加 stale-unreachable/new-heartbeat 正反回归；下一轮使用 preflight/injection attempt 5 和 formal/watchdog/post-audit attempt 3 | Server v2.2.3 的同步器只在计算出的 state/message 变化时持久化 reachability；maintenance 固定 state 后，独立 `unreachable` 字段可能保留启动前旧值。attempt 2 已证明心跳从 `2026-10-30T03:11:07Z` 推进到 `2026-10-30T07:24:39Z` 而该字段仍为 true。新判据验证真实进程、网络端点和 Server控制环，不把陈旧派生字段当作维护态存活真值，也不放宽可调度 READY。 |

当前状态为 `retry_3_validation_pending`。formal attempt 2 授权已经消费；修正、质量门、提交同步和
全新只读 preflight/injection attempt 5 可以继续，但 formal attempt 3 必须再次取得精确维护窗口
授权，且不得扩展到 M7-E.2、M7-E.3 或 M7-F。

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D217 | retry 3 准备门与正式授权 | 治理 HEAD `3dc036f12ad141faafda96f82af7a9d5ce0a4bec` 上的 preflight/injection attempt 5 通过；manifest 文件 SHA-256 分别为 `b0e7a6a472432ebae9ed9d59d92a977c9e6712e488f7df0bc52904e3be57cb8c` 和 `607419375060707275afee447feb01e3df170b6eed87ddcbf1d1962137fc291f`。stale-unreachable/new-heartbeat 正反回归和全部外部不变式通过。用户随后按精确范围授权一次 formal attempt 3 | 新准备门同时证明 D216 的替代证据在 90 的真实 Bash/jq/date 环境成立，并保持错误 HEAD 注入 `window_entered=0`；授权只覆盖本次唯一维护窗口，不能延伸。 |
| D218 | formal attempt 3 PASS 与审阅停止点 | formal attempt 3 以 Worker PID `1616884` 的精确 SIGKILL/137 验证 Worker缺席连续性和同容器接管。Model 23、Instance 38、ModelFile 17、端口 40000、容器 `0fb3c4c4b6b024fcbe8d27f06f7531c2dcaf7a4eafe825a732f0ed0124c89416` 和 spec hash 全程固定；crash-to-adoption 没有容器生命周期事件，restart count 保持 0、last restart 为空、日志保持 generation 0，三轮调和无漂移。formal/watchdog/post-audit manifest 文件 SHA-256 分别为 `eaf2bdba3403d7bec847284f73ccf482c34febe2fc7beead1ad8c786aff66d98`、`8447cb8230ae9ba57f97b5c4f11fce381a1d313cf71373fdd056eff7f50b0d4e` 和 `5f9e1a639571eae646c00afcc95bf7c34f7c4a8ddd5cd4a6becf4b98bba919ed`，结果均为 PASS | 证据直接支持“宿主机 Rust Worker crash 后可接管同一健康 vLLM，且服务不中断、runtime 不重建”的 M7-E.1 主张。它不回答 vLLM crash、Docker/Server故障或跨 Worker恢复。完整 cleanup 恢复同一 Python Worker和双卡基线，当前只能进入 `ready_for_review`；用户接受后才退役 API Key ID 23、Context 和 operator token并证明旧 token 401。 |

当前状态为 `ready_for_review`。M7-E.1 尚未因技术 PASS 自动标记为 `accepted`；下一项只允许
用户审阅本次结论，接受后执行阶段凭据退役。不得自动进入 M7-E.2、M7-E.3 或 M7-F。

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D219 | M7-E.1 验收与凭据退役 | 用户接受 formal attempt 3 报告后，精确删除 API Key ID 23；Server DELETE 返回 200，原 token随后访问 `/v2/workers/5` 返回 401。只删除 `m7e1-operator` Context和 `/home/wujiaxing2/.config/gpustack-rust/m7-operator-token`，其他 Context保持不变，Cluster registration token identity/content保持不变。退役证据目录含 23 个 0600 文件，manifest 文件 SHA-256 为 `1b92ded9aa88df05390345e3b8827259c266ffe879a28983a60391700dfa3614`，复算、秘密扫描和独立现场审计通过 | 短期凭据生命周期是 M7-E.1 的接受条件，不是可选清理。401、Context/token缺失、Cluster token保留和运行基线共同证明只退役本阶段权限，未破坏 Worker注册或其他阶段材料。 |

M7-E.1 状态更新为 `accepted`。该状态只接受 Worker crash 后同一健康 vLLM接管结论；下一项最多
讨论和冻结 M7-E.2 的 vLLM crash恢复协议，不自动授权创建凭据、停止 Python Worker、创建
workload、使用 GPU或执行 M7-E.2/M7-E.3/M7-F。

## 2026-10-30 M7-E.2 vLLM crash协议接受

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D220 | M7-E.2 单故障目标 | GPU0 上建立固定 TP=1健康 workload后，只对完整 ownership/spec匹配的唯一 Rust-owned vLLM容器执行一次精确 `docker kill --signal KILL <full-id>`；Rust Worker、Server、Docker daemon、Python/未知容器和 GPU1不作为故障对象。正式状态子序列固定为 `RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING` | 单一容器故障可把结果归因于 Rust Worker的 terminal detection、ERROR写回和 runtime重建；不同时引入 Worker crash或连接故障，维持 M7-E三个独立窗口的边界。 |
| D221 | maintenance 与 ModelFile复用 | 首次部署时暂时解除 maintenance完成调度；稳定 RUNNING后重新启用并在整个故障恢复期间保持。实例已经绑定 Worker ID 5，Rust Worker可在 maintenance中把同一实例写回 SCHEDULED并继续协调。固定 Server复用同一 ready/100% ModelFile，重启子链允许从 INITIALIZING直接进入 STARTING，不要求再次 DOWNLOADING | Rust受限模式的启动安全不变量要求 maintenance；故障前重新启用只冻结新调度，不停止现有 runtime。同一 ready ModelFile不应因 runtime crash重新下载，固定 v2.2.3 Controller也会直接完成 ready文件同步。 |
| D222 | 真实退避证据范围 | formal attempt只验证健康 RUNNING后的首次 0 秒层级：无非零 `RestartPending`，出现 `restart_scheduled restart_count=1`，并正确写入 `last_restart_time`。不在 replacement健康前再次制造启动失败；完整 0、10、20、40、80、160、300 秒序列继续由 M7-B/C离线测试证明，真实 10 秒层级若需要则另立 M7-E.2b | 健康 RUNNING会清零进程内连续失败计数。要触发 10 秒必须叠加第二次启动期故障，会改变独立变量、扩大窗口并降低归因清晰度；一次真实 crash足以验证本窗口的主要自动恢复链。 |
| D223 | 新容器、代际与数据面门 | PASS要求持久 restart count从 0精确增至 1，新容器 ID/StartedAt变化，但端口、Runner digest、模型路径、GPU0、spec hash、ownership和 Model/Instance/File identity不变；只保留 generation 0/1，`model logs`与 `--previous`分别读取当前/上一代；Server-only models/chat/completion/logs、直连推理和三轮幂等全部通过 | 这些条件联合区分“真正由 Worker重建并恢复”与 Docker自重启、手工替换、重复容器或仅表面 RUNNING。持久状态、实际容器、日志和数据面四条证据链缺一不可。 |
| D224 | 工具、凭据与授权停止点 | 新增中文 runbook，并在后续使用 `rust/scripts/m7e2/` 的 lib/preflight/executor/watchdog/post-audit、1200 秒独立 watchdog、attempt专用证据路径、精确 fallback cleanup和独立 post-audit。M7-E.1凭据不得复用；新凭据最长 7 天且验收后立即退役。协议接受只授权文档和工具链静态实现，不授权凭据、维护窗口、Server写入、容器或 GPU操作 | 把设计、无副作用工具实现、凭据/preflight和真实窗口继续分段，可以复用 M7-E.1 已验证的安全框架，同时避免前一阶段权限或证据串用。 |

M7-E.2 当前状态为 `accepted / tooling_pending`。下一项只允许实现五份正式脚本并执行语法、
ShellCheck、必需/禁止模式、fake/mock和静态隔离门；不得自动创建凭据、停止 Python Worker、切换
maintenance、创建 workload、使用 GPU或执行容器 SIGKILL，也不得进入 M7-E.3 或 M7-F。

## 2026-10-30 M7-E.2 正式工具链静态门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D225 | M7-E.2 五脚本工具链与下一停止点 | 正式工具固定在提交 `b6ec4eac6c506e6d7a3ad96011c5b8b58d35f24d`。executor只精确 KILL完整 ID的旧 vLLM并保持 Rust Worker identity；同时采集 Server watch、Docker wait/events、旧/新容器、restart字段、ModelFile、GPU0和两代日志，完成直连/Server推理与三轮幂等。lib/watchdog可在完整 ownership/spec匹配时逐个清理最多两代容器，post-audit独立复核基线。ShellCheck、90 Bash语法、locked/offline workspace build、9 项精确定向测试、状态链与双代 cleanup mock均通过 | 静态门证明工具表达了冻结协议并具有失败闭合回滚，但不证明真实 Server调度、GPU runtime重建或数据面恢复。状态停在 `tooling_ready / credential_pending`；必须另行授权最长 7 天的双 scope阶段凭据和只读 preflight/错误 HEAD无写注入，之后仍须新的 formal maintenance授权。 |

本次没有创建或读取 M7-E.2 operator credential，没有停止服务、切换 maintenance、创建 workload、
使用 GPU或注入容器故障。M7-E.3 与 M7-F仍未授权。

## 2026-10-30 M7-E.2 凭据准备与 preflight attempt 1

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D226 | 阶段凭据、只读预检与正式窗口停止点 | 用户授权准备 M7-E.2阶段凭据和运行只读 preflight/错误 HEAD无写注入。创建 API Key ID 24、名称 `rust-worker-m7e2-operator-20261030`、scope `management,inference`、生命周期 604,800 秒，token只写入90的 `m7e2-operator-token` 0600文件；active Context固定为 `m7e2-operator`。preflight attempt 1八组门全部通过，错误 HEAD注入为预期 `STOP/source_head_mismatch/window_entered=0`。credential、preflight、injection manifest文件 SHA-256依次为 `3030c072729685874cad12d2ae86cb6378ebdcb8e37fd3b145abe7523f48082b`、`4f38f32c855ed094aa1608e547f20058b9f99f0a574b45e812f978e5aec61209`、`dcddc7cf5c0c97555d7efae5b12b246d24bd7a5be2eaa9d21977189e61a94e6f` | 把凭据与只读准备同真实维护窗口分离，使源码、脚本、Runner、模型、Worker、GPU、cleanup和秘密边界在任何服务写入前先被冻结。三套证据分别为9、67、11个0600文件且无symlink，manifest独立复算通过；现场三个健康端点200、Rust进程与GPU计算进程为0。状态只提升到 `ready_for_maintenance_authorization`，正式 attempt 1必须取得新的明确授权。 |

API Key ID 24到期时间为 `2026-11-06T11:49:31.342438Z`；正式验收后必须删除该 Key、Context和
token文件并证明旧 token返回401。M7-E.3与 M7-F仍未授权。

## 2026-10-31 M7-E.2 formal attempt 1失败与兼容修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D227 | formal attempt 1判定与证据保留 | attempt 1固定判为 `FAIL/automatic_vllm_recovery_timeout`。精确 SIGKILL/137、Rust Worker存活、`ERROR -> SCHEDULED`、restart count 1和 last restart均成立，但 replacement容器未创建，不能满足完整恢复链。formal/watchdog/post-audit manifest文件 SHA-256分别为 `5a5c1f6d123af25d1cbd7934325df900451bad45b26f55559fcc203599b0aef3`、`d8b1e4791071009d18643c3ee30045d94cdb98b47be56f9912988c7ddd9714d9`和 `e78aff45d13d6abe9e2ba22a1d4c6906e5052722d1502323838371f937782652`；`cleanup_ok=1`、`recovery_ok=1`和 post-audit PASS只证明安全恢复，不改变正式失败 | 冻结协议要求 `SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`、新容器、日志和推理恢复。保留失败结论可避免用局部状态链或成功 cleanup替代核心产品能力，同时三份清单证明现场已安全恢复，可继续离线诊断。 |
| D228 | 空 LoRA表示与 retry授权边界 | R1把 Server的 `mounted_loras: []`视为没有挂载 LoRA，允许单 Worker vLLM实例继续初始化；非空数组和非数组值仍超出 R1范围。提交 `d2f7044dc89db74466be96fc2fda3c3a72eb9ec9`加入空/非空正反回归，格式、155项 Worker测试和 all-targets/all-features Clippy通过。下一步只允许建立 attempt 2新路径、更新工具 identity并运行新的离线/只读 preflight；formal retry须重新明确授权 | attempt 1证据中该空数组出现5次，Rust事件连续9次以 `outside the R1 Managed scope`拒绝同一 SCHEDULED实例；这直接解释了无 replacement。把空集合按语义空值处理修复 Server往返表示差异而不扩展 LoRA能力。attempt 1授权已经消费，代码修复和只读验证不能自动授权下一次服务中断、GPU使用或 SIGKILL。 |

## 2026-11-02 M7-E.2 formal attempt 2判定与时间证据修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D229 | formal attempt 2判定与可支持结论 | attempt 2固定判为 `FAIL/last_restart_time_outside_recovery_window`。旧容器 `f1280d419f184d22fa8cae872d9299dca391f8236e4c33f36f45721650cbdb18`精确 SIGKILL/137后，新容器 `692e9ca63972e8ef32d81da80bcad2ed321cba5c4fd2ec6a185dc05a6e84249b`成功建立，Server观察到完整六状态链，restart count为1；但 executor在后置功能、日志和幂等门前失败。formal/watchdog/post-audit manifest文件 SHA-256分别为 `2316e8de4e410c232625c700bb736bee69599c7f151bc40fc827f3d948ed2295`、`6c718e20887cb099e1fc70ec31e1f0446d214f665527a5366f25fa9f4ff221d1`和 `29c2e428ef8b03e6a573194117b28ff916accdfa109623aced0d0e3d1c151b54` | 已观察证据支持“产品已自动替换容器并返回 RUNNING”，但不支持完整 M7-E.2 PASS所需的恢复后推理、日志代际和幂等结论。失败结论和未执行门必须保留；cleanup、watchdog recovery和 post-audit PASS只证明安全恢复。 |
| D230 | Server无时区 UTC解析与下一授权边界 | 对严格形状 `YYYY-MM-DDTHH:MM:SS[.fraction]`补 `Z`后解析；已有 `Z`或显式 offset保持原义，其他格式失败闭合。API Key生命周期、Worker心跳、last restart和 scheduled时间统一使用共享函数，并以 attempt 2原值验证无后缀、`Z`和`+08:00`都得到 epoch `1793414986`。下一步只运行全新 preflight/injection attempt 4；formal attempt 3须重新授权 | v2.2.3 watch给出无后缀 UTC `2026-10-31T02:49:46.306224`，原 `date -d`在 CST主机得到比正确值小8小时的 epoch，而带 `Z`的 last restart正确。严格归一修复实验工具的时区依赖，不放宽恢复窗口、不修改产品行为或正式成功条件，也不继承已消费的 attempt 2授权。 |

当前状态为 `retry_preflight_pending`。90 上五脚本 `bash -n`和时间解析正反自测、本地 ShellCheck
0.11.0五脚本零告警已通过；90 当前没有 ShellCheck二进制。M7-E.3和 M7-F仍未授权。

## 2026-11-02 M7-E.2 formal attempt 3判定与 Worker API取证修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D231 | formal attempt 3判定与可支持结论 | attempt 3固定判为 `FAIL/two_log_generation_contract_failed`。旧容器 `1c228092197f1016dd71e12df1e124f913e6cf44b744a310b1a6fd4fdbc25d7d`精确 SIGKILL/137后，新容器 `7de388d2b2f3a0d9a836df76afb05a9d4caf896775d640072d62f57a6f8e4d11`成功建立，自动恢复、时间窗口、Docker生命周期及恢复后直连/Server推理通过；current/previous CLI日志分别3865/3853字节且 SHA不同，持久文件为`41.0.log`/`41.1.log`。formal/watchdog/post-audit manifest文件 SHA-256分别为 `43bedbbba5b71cb56690706b1ea4d176df6ba934049b4e9ec86d407dc9dda193`、`f246038d3ae4ef7b9f74406a41a2e5892b7f8203e702f19745de6d7970ebe8d5`和 `2c82078b7193744d7115e8271892e4809fd1b195efce1eced11f79a902e284cc` | 直接 `serveLogOptions`校验收到401，导致完整日志契约门失败且三轮幂等未执行。已有证据支持产品自动重建、推理恢复和两份不同日志存在，但不支持完整 formal PASS；cleanup和恢复审计不能改判。 |
| D232 | Worker API认证主体与秘密边界 | `/serveLogOptions`使用 Rust Worker注册后持久化的0600 Worker token；Cluster registration token仍只用于其既有 Server/推理边界。preflight验证 Worker token文件身份、mock principal dispatch和失败 raw清理；formal/watchdog/preflight/post-audit对 operator、cluster、worker三种 token执行精确值扫描并保留通用模式扫描。下一步只运行新 preflight/injection attempt 5，formal attempt 4须重新授权 | Worker API受 `require_worker_token`保护，而 attempt 3原始响应明确为401；current/previous CLI日志和两代文件证明日志本身存在。切换取证 principal修复认证错误，不改变产品、故障变量、日志成功条件或已消费授权；扩大秘密扫描防止新使用的 Worker token进入证据。 |

当前状态为 `retry_preflight_pending`。attempt 3的三套封存证据分别含137/17/27个0600文件、无
symlink且 manifest复算通过；Server、同一 Python Worker、资源、容器、端口和双 GPU已恢复基线。
M7-E.3和 M7-F仍未授权。

## 2026-11-02 M7-E.2 formal attempt 4通过与审阅停止点

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D233 | formal attempt 4判定与可支持结论 | attempt 4判为 PASS。旧容器 `372882403fb047f42985d5964104f72379816be96bb5d1ca06538bd911883329`经唯一 SIGKILL以137退出，Rust Worker保持存活并创建新容器 `5f2a2ca810bf45db2c9805c3d4397614161e0d03e8fe18195f779be6bd185341`；完整六状态链、restart count 1、首次0秒退避、同一 ModelFile/端口/Runner/GPU0/spec/ownership、双代日志、恢复后直连与 Server-only推理和三轮幂等全部通过。formal/watchdog/post-audit manifest文件 SHA-256分别为 `73668123892189d0ef2ec0b90f28db1e561bd3792e01afc9192d2325ecb8f26e`、`1540d66e8cbd7e5972f6a021567a3f81fbe29e7690ccf0a122c665e180b8468e`和 `f83247ca03c22a02efbfb71e87c02fdf354e3f7da8fbaa4401293676d0bcadf8` | attempt 4首次满足冻结的全部产品、日志、幂等、cleanup、watchdog、post-audit和秘密门，因此支持“存活 Rust Worker可在唯一 vLLM容器 crash后自动重建同一实例并恢复推理”的 M7-E.2主张。该结论不外推到 Worker crash、Server/Docker连接故障、GPU1或跨 Worker恢复。 |
| D234 | 用户审阅与阶段凭据边界 | 技术结果只进入 `ready_for_review`。用户接受详细报告后，才允许精确删除 API Key ID 24、`m7e2-operator` Context和 operator token文件，并验证旧 token返回401；Cluster registration token和 persisted Worker token不属于该退役范围。完成凭据退役证据后才能把 M7-E.2标记为 `accepted` | 正式 PASS不替代用户验收，也不应让短期管理权限长期保留。把业务结果、用户接受和凭据退役分开，可同时保留验收权与最小权限生命周期。 |

当前状态为 `ready_for_review`。三个健康端点、同一 Python Worker、Server资源、Rust进程/容器、
端口和双 GPU已恢复基线；M7-E.3和 M7-F仍未授权。

## 2026-11-02 M7-E.2最终验收与凭据退役

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D235 | M7-E.2验收与阶段凭据退役 | 用户接受 attempt 4详细报告。retirement attempt 1因删除前 JSON shape检查错误以外部零变更 STOP，manifest文件 SHA-256为 `09fe39a471dcc97d3a461c101bf774c080a6a2ffeb4757aeb9014db31077644b`；attempt 2精确删除 API Key ID 24并获得DELETE 200，旧 token访问`/v2/workers/5`返回401，只删除`m7e2-operator` Context和 operator token文件。其他 Context、Cluster registration token和 persisted Worker token保持不变；29个0600文件、0 symlink、清单复算、秘密扫描和独立现场审计通过，manifest文件 SHA-256为 `78660c810f862ac9b10bdfe809831e621dbb4cdba828e331ce48dc7275e80a9b` | D233业务门、D234用户审阅门和短期凭据生命周期门现已全部闭合，因此 M7-E.2更新为 `accepted`。删除前 STOP保留为非变更证据，不影响最终退役；post-delete进程正则和零匹配pipefail只是审计观察器修正，没有改变删除对象、权限边界或运行状态。 |

当前状态为 `accepted`。下一项只允许讨论和冻结 M7-E.3；不得从本次验收继承创建凭据、停止
Python Worker、启动代理、使用 GPU或注入连接故障的权限，M7-F仍未授权。

## 2026-11-02 M7-E.3 凭据准备与只读 preflight

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D236 | M7-E.3阶段凭据、只读预检与正式窗口停止点 | 用户授权创建最长7天的双scope阶段凭据，并运行只读preflight和错误HEAD无写注入。创建API Key ID 25、名称`rust-worker-m7e3-operator-20261102`、scope `management,inference`、生命周期604,800秒；token只写入90的`m7e3-operator-token` 0600文件，active Context固定为`m7e3-operator`。治理HEAD `6a86b6e9b98a431293c24093511061c6331e6e12`上的preflight attempt 1八组门全部通过，错误HEAD注入按预期为`STOP/source_head_mismatch/window_entered=0` | 把凭据和只读验证同真实维护窗口分离，可以在任何服务停止、代理启动、workload创建或GPU使用前验证源码、恢复测试、双scope、固定runtime identity、串行故障工具、回滚和秘密边界。credential/preflight/injection三套证据分别含12/65/11个0600文件、无symlink且manifest复算通过；状态只提升到`ready_for_maintenance_authorization`，正式attempt仍须新的明确授权。 |

API Key ID 25创建/到期时间为`2026-11-02T08:00:20.452609Z`和
`2026-11-09T08:00:20.377427Z`。阶段验收后必须删除该Key、Context和token文件并证明旧token
返回401。记录本检查点会推进治理HEAD，因此正式窗口前必须在新HEAD重新运行完整只读
preflight/错误HEAD注入；本授权不包含停止Python Worker、启动代理、创建workload、使用GPU、
执行真实连接故障或进入M7-F。

## 2026-11-02 M7-E.3 formal attempt 1判定与代理身份修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D237 | formal attempt 1判定、恢复证据与代理exec竞态修复 | attempt 1固定为`FAIL/server_proxy_start_failed`。Python Worker精确停止后，`setsid socat`的后台PID在`exec`前被记录为`/usr/bin/setsid`，身份门拒绝继续；没有启动Rust Worker、创建模型/容器或使用GPU。随后同一PID已成为预期`socat1`并继续监听18080，但因`server-proxy-current.txt`尚未发布，原cleanup未识别它，watchdog又错误地把“探针可达”当作安全代理而报告`recovery_ok=1`。首次post-audit在残留监听处失败并阻止错误恢复结论。精确补救按PID/starttime/PGID/SID/executable/cmdline重新验证后只终止该专用进程组，supplemental recovery audit attempt 2证明最终基线恢复。工具改为等待exec完成后才发布代理身份；watchdog对可达但无匹配身份的代理失败闭合 | `setsid`/shell到`socat1`的短暂exec窗口是进程身份采集竞态，不是产品连接恢复结果。保持formal失败并单独证明恢复，避免把未进入故障阶段的运行解释为产品失败或成功；等待最终executable和cmdline后再发布identity，同时拒绝未归因可达代理，关闭残留进程和错误`recovery_ok`两条路径。 |

formal目录含56个0600文件、0 symlink，但精确补救终止残留代理时，仍持有日志FD的`socat1`在
封存后向`server-proxy-initial.log`写入唯一一行退出记录，因此formal manifest固定标记为
`INVALIDATED`，不得用于通过性证明。原proxy recovery目录也因封存后`tee`摘要写入而有一个
`console.log`哈希漂移；该证据只作诊断，不作最终恢复证明。最终supplemental recovery audit
attempt 2含26个0600文件、0 symlink，manifest文件SHA-256为
`8d5589ce89768113730fcc790fc0d2b3c6c6ee41b2f0f483c9678cc2a7ac7093`并复算通过。修复后本地
ShellCheck通过，90上四脚本Bash语法和Server/Docker各20次真实代理identity循环通过。下一步只
允许提交同步并在新HEAD运行全新的只读preflight/injection；formal retry须重新明确授权。

## 2026-11-02 M7-E.3修复后preflight attempt 3

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D238 | 代理身份修复后的只读门与下一停止点 | 修复提交`777506c53c66aa75ee41fe9c5c8a0054dc3240b6`上的preflight/injection attempt 3全部通过。preflight包含65个0600文件，manifest文件SHA-256为`17eb437eb8d75b3469cb28dbc2d1dda4a4a20617e82caa9adba3c8a778d51a04`；错误HEAD注入包含11个0600文件，按预期为`STOP/source_head_mismatch/window_entered=0`，manifest文件SHA-256为`c289aa0c8fd1a5285cec5cf0f9890d759d88114850257794e00f4efef3c64883`。两目录均为0700、无symlink且清单复算通过 | 新门证明修复后的脚本identity、locked/offline构建、八项恢复测试、双scope、固定输入、代理exec等待、watchdog失败闭合、错误HEAD无写和外部不变式成立。记录本决定会推进治理HEAD，因此还须在最终文档HEAD运行一次全新preflight；任何formal retry仍须新的明确维护授权。 |

## 2026-11-02 M7-E.3 formal attempt 2判定与Worker身份修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D239 | formal attempt 2判定与证据保留 | attempt 2固定判为`FAIL/initial_rust_worker_start_failed`。formal在停止精确Python Worker、建立双代理后停止，未创建Model、ModelInstance、ModelFile或vLLM容器，也未进入两个连接故障子阶段。formal/watchdog manifest文件SHA-256分别为`516f4f29c6275e7c4331bf2818d57c88e88f5016415978ee89abb9efd25a1a79`和`d7ee34fd49b4b4d202a3b1375587301cc728ba669853b65b1efca2e154e8633a`，两者均为FAIL；独立post-audit在`watchdog_recovery=0`证据链门停止且没有manifest。精确Worker补救和attempt 1孤儿代理清理manifest文件SHA-256分别为`9843fac5ebf1a52adc387a65c76470a9d2acc528e77a0383143e5d01a90ef04f`和`ff72ddb97735bdefad803157295b65e0e9da8c153093dc9e3db0658dd65ba46d` | 本次故障来自实验工具在`setsid`完成exec前采集Worker身份，不能解释为产品连接恢复失败或成功。formal失败、watchdog恢复失败和post-audit停止必须分别保留；精确补救只证明现场恢复，不能填补未执行的Server/Docker故障证据。 |
| D240 | Worker最终身份发布与下一授权边界 | 提交`e994ed68e0bb134083a42094b3000f78ea5c0409`把Worker身份记录统一为最多10秒等待最终exec，只在role、固定`gpustack-rs`、完整cmdline SHA及PID=PGID=SID同时匹配后发布；executor/watchdog终止前使用Worker专用验证，缺少身份时立即fail closed，不再进入无限`wait`。preflight新增静态使用门和延迟身份转换回归。下一步只运行新治理HEAD的全新只读preflight/错误HEAD注入；formal attempt 3仍须重新明确授权 | 该修复关闭与代理相同的exec竞态，同时保持未知进程绝不按名称终止的安全边界。它不改变模型、Runner、代理、故障时长、成功标准或产品实现，因此可作为有界工具修复；attempt 2授权已经消费，且新的外部状态必须重新门禁。 |

恢复期间GPU0曾被另一用户`sco`的宿主机vLLM benchmark占用；进程不属于GPUStack、Docker或本
项目，未被停止或修改。最终只读复核时该进程已自行结束，Server、同一Python Worker和metrics均
为200，Rust/代理进程、18080监听和Docker代理socket为零，两张GPU均为0 MiB/0%。

## 2026-11-02 M7-E.3 formal attempt 3判定与数据面连续性修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D241 | preflight attempt 5与formal attempt 3判定 | 最终治理HEAD`055cabdc31a36ecd3046c23bd32c79d4697f44d6`上的preflight/injection attempt 5通过后，用户授权formal attempt 3。attempt 3固定为`FAIL/server-outage-40s_server_inference_failed`：唯一workload已到`RUNNING`，Server代理中断约40秒时直连vLLM、同一容器、`RUNNING`实例、restart count 0、端口/spec/ownership和generation 0均保持，但Server-only chat返回503；故障不足70秒且Docker子阶段未执行。formal/watchdog manifest文件SHA-256分别为`70342776a72066ad0083f1e73a4ac899fc4309ebf9c82beb0c5765c01d5ddd7d`和`f73ab46479d530bad0e1dd28370434f8eeb948edd5e66093d180f7582f8414fb`，均为FAIL；post-audit在证据链门停止且无manifest | 冻结主张明确要求故障期直连和Server-only推理都连续、Server故障至少70秒且两个子阶段都通过。直连成功和runtime不变只证明vLLM未受影响，不能替代经Server的数据面连续性，也不能跳过未执行的Docker故障。 |
| D242 | 控制面readiness与最后确认数据面路由分离 | `/readyz`继续反映Managed协调器是否健康；chat/completion代理不再用全局readiness作为前置拒绝条件，而是只在已认证请求携带有效ModelInstance目标且registry仍有最后确认路由时转发。路由缺失仍返回404，上游不可达仍返回502，Worker/Cluster token认证和敏感header剥离均不改变。新增回归同时断言readyz为503而已发布路由仍可返回200 | attempt 3的2秒事件证明Server GET失败会形成`outcome=failed`并把readiness置0，但容器、直连健康和Server权威状态都未变化。冻结恢复语义要求不确定基础设施错误保留最后确认状态；把控制面健康位用于数据面熔断会违背该语义，并且同样会破坏计划中的Docker代理故障推理连续性。 |
| D243 | watchdog已退出Worker身份语义、产品基线与下一授权边界 | 正常cleanup已精确停止记录Worker时，watchdog把“identity文件存在、记录PID已不存在”视为幂等成功；只有PID仍存在时才要求role、二进制、cmdline、starttime及PID=PGID=SID完整匹配后终止。格式错误、未知或存活但不匹配的PID继续fail closed。preflight增加实际已退出/格式错误identity正反测试和静态使用门。数据面修复提交`2f72d2bd46bdb6e71ea3f4df7d32fb98e375925c`成为新的M7-E.3 `PRODUCT_COMMIT`；attempt 6因旧产品基线在第1组安全STOP且外部零变更。下一步只用全新attempt 7运行完整preflight/injection，formal attempt 4必须重新授权 | attempt 3 formal的`cleanup_ok=1`和补充现场审计均证明Worker已安全退出，但watchdog因仍保留正式identity文件写出`recovery_ok=0`。幂等恢复必须区分“已完成终止”和“未知存活进程”；产品代码确有修复时又必须显式推进冻结基线，不能绕过`rust/crates`漂移门。两项修复都不继承已消费的维护授权。 |

preflight/injection attempt 5目录分别含66/11个0600文件、无symlink，manifest文件SHA-256分别为
`897a1b130e872cd241801051f85d54aa0ec037ce7775d59b785a6efe953a1d45`和
`22ac7e81b216621ca684ed172115c94dc14b691ca22a8dfaeb5a174ed4f0bc3f`。formal/watchdog分别含
158/23个0600文件、无symlink且清单复算通过；post-audit含7个诊断文件，无manifest，保持FAIL。
补充现场审计含21个0600文件、无symlink，manifest文件SHA-256为
`1c4b25523a58cfde2a2bfb52f72972ab7cb84ad0de3865ec0bb86283e1472f83`，只支持服务、资源和双GPU
恢复基线。当前为`retry_preflight_pending`；M7-F未授权。

## 2026-11-02 M7-E.3数据面修复后preflight attempt 7

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D244 | 数据面与watchdog修复后的只读门 | 治理HEAD`eb10dd63f8f9c636e255686b1a35d5b990076fce`上的preflight/injection attempt 7全部通过。preflight含68个0600文件、0 symlink，manifest文件SHA-256为`2f68debd7207735769e9b08d5d4e05aa675f1dce52c32858dba7a302c01c55a2`；错误HEAD注入含11个0600文件、0 symlink，按预期为`STOP/source_head_mismatch/window_entered=0`，manifest文件SHA-256为`8ee991ed6229138570d5becc712f9487b22556ed5eb09dbb8f4de5a3e9cba812`。两清单独立复算通过 | 门禁证明新`PRODUCT_COMMIT`、九项恢复测试、readiness降级时已发布路由连续、已退出/格式错误identity正反语义、双scope、固定输入、脚本身份、错误HEAD无写和外部不变式成立。记录本决定会推进治理HEAD，故还须在最终文档HEAD运行attempt 8；formal attempt 4仍须新的明确授权。 |

## 2026-11-03 M7-E.3 formal attempt 4判定与Docker恢复门修正

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D245 | 最终只读门与formal attempt 4判定 | 治理HEAD`027e42aa9bbfea6be21e1711b09578873e6bb1e3`上的preflight/injection attempt 8通过，manifest文件SHA-256分别为`ced62732015f07e45ae15d804a899524a92e3d88eb83e2e4198ca767a1d10c35`和`055492a3f09db6a08fed5952e76ad3e382f40a25bf6e8291564667fcd1455f1d`。用户随后授权formal attempt 4。该次运行完成GPU0唯一workload、Server代理70秒故障和恢复屏障；即时、40秒、70秒的Server-only推理及直连推理全部成功。Docker代理故障期readyz降级且直连/Server-only推理继续成功，代理恢复后同一实例每2秒产生`noop/already adopted`并保持原容器，但冻结观察器只接受`outcome=running`，最终以`FAIL/docker_runtime_reenumeration_timeout`停止 | Server子阶段已经满足冻结门，Docker恢复日志也证明运行时重新可见；但正式观察器没有确认其唯一接受的日志形状，且后续连接证据、三轮幂等和正常cleanup未完整执行，因此attempt 4必须保持FAIL，不能由事后解释拼接成M7-E.3通过。 |
| D246 | Docker恢复证据契约与Python Worker回滚边界 | 提交`8427f657940fa80b5326b3e28eda9939445db7dd`让恢复门接受同一实例的两种合法结果：重新采用时的`running`，或已采用时的`noop/already adopted`；门后仍严格比较容器ID、端口、spec、ownership和完整runtime contract。Python Worker恢复只要求Rust进程、Rust托管容器和专用监听全部消失，不再要求宿主机所有GPU计算进程为零；preflight新增错误观察起点、错误实例、失败事件、错误容器和两种成功形状的正反回归 | Python Worker是宿主机GPU观察者，外部GPU任务不应延长其控制面停机；真正的安全边界是本实验Rust资源全部清除。attempt 4期间外部DiffKV任务进入GPU，旧回滚门因整机GPU非空拒绝启动Python Worker。修订保持未知Rust进程和残留监听fail closed，同时避免把无关GPU任务当成本实验所有物。 |

attempt 4的formal/watchdog分别含215/23个0600文件、0 symlink，manifest文件SHA-256为
`3208d53fc1eef34001f2ed8aa3a46f86e1c5ba65fdd0bec22fb881f3eb2d251f`和
`a1fd74f945fd9af018536135eec3500bb3cf62b7ded5b39a35a9a8850543d422`，均保持FAIL。标准post-audit
在`watchdog_recovery=0`证据链门停止，含7个文件且无manifest。精确恢复审计含22个0600文件、
0 symlink，manifest文件SHA-256为
`1fb0e21bfe960578951943dfd3f032c05ba8701483ed42d3050f0302f8d7b04a`；它证明同一Python Worker、
Server资源、Rust资源、端口和代理已恢复，但因外部DiffKV仍占用GPU1，将完整基线明确标为
`DEFERRED_EXTERNAL_GPU_ACTIVITY`。外部任务自然结束后，补充恢复审计重新比较全局资源ID、Docker
ID、同一Python Worker、端口、代理、本地实例残留和双GPU，23个0600文件、0 symlink、秘密扫描和
清单复算通过，manifest文件SHA-256为
`fb6ff649fe9fa64428ddd13b6cdc2fcdbadc60f9981994a6782e1359e0ea4e67`；完整恢复基线现为PASS，但
formal/watchdog/post-audit仍保持FAIL。当前为`retry_preflight_pending`；attempt 4授权已消费，
M7-F未授权。

## 2026-11-03 M7-E.3共享GPU门禁修正

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D247 | GPU0排他、GPU1只观测 | preflight attempt 9在治理HEAD`f3bbc1c98f6925a232cac471f5776677a1bd3682`通过前四组后，于`fixed_runtime_inputs`因外部DiffKV重新占用GPU1而安全STOP；未创建injection目录或进入维护窗口。提交`8fb4d3e761a045958d72c41ade37ded1bbc8c3c2`把M7-E.3资源边界固定为GPU0排他、GPU1只观测：preflight和executor只要求GPU0预先空闲；容器identity必须且只能请求GPU0 UUID，managed manifest必须精确记录`host_index=0`与GPU0 UUID；所有故障采样继续比较完整容器和manifest，GPU1活动只进入证据而不作为成败门 | 用户冻结的正式范围一直是唯一GPU0、TP=1，且90是共享双卡主机。Docker DeviceRequests和managed manifest已提供比“GPU1整机空闲”更直接的归属证明。错误观察起点、错误实例、失败事件、错误容器、GPU1 device request和两种合法Docker恢复形状均有正反回归；未知Rust资源仍fail closed。 |

attempt 9目录为0700，含43个诊断文件、0 symlink且无manifest；结果保持
`STOP/fixed_runtime_inputs`，不得作为维护授权证据。当前为`retry_preflight_pending`；下一步只在
包含D247的最终治理HEAD运行全新preflight/injection attempt 10，formal attempt 5仍须新的明确
维护授权，M7-F未授权。

| D248 | attempt 10自指静态门停止与修正 | attempt 10在治理HEAD`1f0653a68da1cc4ccd047545844afb2a99eaa312`通过前五组后，于`script_static_audit`安全STOP；GPU1外部任务活跃时GPU0排他门和固定identity已通过。失败来自preflight扫描自身并匹配到“禁止GPU1硬门”检查语句中的字面量，不是实际GPU1门。提交`af8bbf13f84f46606ff85c06399c5dec865c1cac`把字面量扫描限定到executor/post-audit，preflight自身由第4/5/8组动态验证 | 自指扫描必然误报，不能证明策略回归。限定到被审计的运行与事后脚本保留静态防回退；preflight在GPU1活跃现场已动态证明只检查GPU0。attempt 10含44个诊断文件、0 symlink、无manifest且未创建injection目录，必须保留为STOP。下一次使用全新attempt 11。 |

## 2026-11-03 M7-E.3 formal attempt 5判定与启动重入修复

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D249 | attempt 11与formal attempt 5判定 | 最终治理HEAD`954b1a393607284c3a1648c0bf2a572fdfc20ad3`上的preflight/injection attempt 11通过，manifest文件SHA-256分别为`c90e6e2d4e3f6efa2598aa8f25f7586f242c26790b284341f8525adae396ff1d`和`4435f46889b391a02f638b78efa29f8ab37c995b94079a910ad783e6ed33fa47`。用户随后授权formal attempt 5；GPU0空闲且GPU1外部DiffKV只观测。运行通过源码、外部漂移、Python Worker停止、双代理和Rust Worker启动门，但唯一实例45在首次`STARTING`后两次进入`ERROR`，消息均为`GPU index 0 has active compute processes`。未进入Server或Docker故障子阶段，formal固定为FAIL | 取证显示第一次runtime协调已经成功启动唯一GPU0容器，下一轮在Docker仍短暂报告`Created`时再次执行新部署GPU空闲授权，把该容器自己的GPU进程误判为外部占用。该结果不支持也不反驳连接恢复主张；GPU1从未被请求、停止或清理。formal cleanup、watchdog recovery和独立post-audit分别证明失败闭合及现场恢复，不能把恢复审计提升为正式通过。 |
| D250 | 成功start的持久授权与新产品基线 | 产品提交`e842c01ffbe011cda45c6b0e4447e5bea95288ac`在Docker `start_container`成功后立即把manifest的`last_observed_state`持久为`starting`。后续若同一完整ownership/spec容器仍短暂显示`Created`且manifest已为`starting`，协调器只继续日志和健康观察，不再次执行GPU空闲授权或Docker start；若第一次start真实失败，manifest仍为`created`，既有恢复路径仍会重新授权并重试。M7-E.3 `PRODUCT_COMMIT`推进到该提交，preflight固定加入该竞态回归 | GPU空闲门只应授权第一次启动，不能把已获授权的同一容器进程当成外部竞争者。持久状态把“start已成功返回”和“start尚未成功”区分开，同时保留外部GPU进程阻止首次创建、未知容器fail closed、Docker start失败可恢复和同一实例唯一容器边界。 |

attempt 5的formal/watchdog/post-audit目录分别含84/23/27个0600文件、0 symlink，manifest文件
SHA-256分别为`ceda8d49ce881e61edc1681776bb311de458ced092b0ce7de80f94a25e458c86`、
`f1e23e5fadb17f1a71ca6826ddcad0bc99e9faa701fdc614c7c3ed03369439da`和
`5f60ac45a7de9830ce8631f5152136b551fc646ef1257bba73f7cc024200bc89`；三份清单、权限和秘密扫描
均通过。formal为FAIL/cleanup_ok=1，watchdog为FAIL/recovery_ok=1，post-audit为PASS且只证明
`recovery_baseline=restored`。修复后30项managed reconciler测试、完整workspace 216项测试、
格式检查和Worker all-targets/all-features Clippy通过。当前为`retry_preflight_pending`；下一步只在
包含D249/D250的新治理HEAD运行preflight/injection attempt 12，formal attempt 6仍须新的明确
维护授权，M7-F未授权。

| D251 | M7-E.3协议正文GPU边界纠偏 | 协议正文中遗留的“双GPU均空闲”“无GPU1活动”和“恢复前双GPU为空”表述统一修正为D247已接受的GPU0排他、GPU1只观测：GPU0必须在窗口前空闲，唯一容器DeviceRequests和managed manifest必须只绑定GPU0；GPU1宿主机活动只记录，不参与调度、容器、清理或Python Worker恢复门 | D247、formal工具和attempt 11现场已经采用该边界，旧正文会让后续操作者误以为外部GPU1任务能阻塞或归属于实验。本修正消除文档矛盾，不改变产品、故障变量、GPU0安全门、归属证据或formal验收结论。 |

D251记录后治理HEAD会推进，因此attempt 12必须使用包含该纠偏的最终HEAD；此前未创建attempt 12
目录或执行任何预检步骤。formal attempt 6仍须attempt 12通过后的新维护授权。

## 2026-11-04 M7-E.3 formal attempt 6通过与审阅边界

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D252 | attempt 12与formal attempt 6判定 | 治理HEAD`cd24ac93e218c09de9bb2fe70d2cfff4e21647fa`上的preflight/injection attempt 12通过后，用户明确授权formal attempt 6。唯一GPU0 workload达到健康`RUNNING`；Server代理中断70秒并恢复，独立屏障通过后Docker代理中断20秒并恢复。全程同一实例46、容器`a9eab8be38788148a8f8e7dec4cfc1b2049249262da4a993a10cd97fda01b332`、端口40000、spec和ownership保持，restart count为0、last restart为空、ModelInstance watch只见`RUNNING`、Docker生命周期事件为零，直连与Server-only推理持续成功，三轮后置协调幂等。formal、watchdog和post-audit分别为PASS/cleanup_ok=1、PASS/recovery_ok=1和PASS/recovery_baseline=restored | attempt 6逐项满足冻结的Server/Docker连接故障时长、数据面连续、同容器恢复、GPU0归属、无重启/无生命周期变化、幂等和完整回滚门。GPU1外部DiffKV在前后保持同一PID、进程名和显存，只作为观察证据。该结果支持M7-E.3可证伪主张，但按照凭据生命周期协议仍先进入`ready_for_review`；只有用户接受报告并完成阶段凭据退役后才标记`accepted`，且不自动授权M7-F。 |

attempt 12的preflight/injection目录分别含73/11个0600文件、0 symlink，manifest文件SHA-256为
`06dd06441c1a737c7b999283d3e722f4fc4d4cf90093480d21ace0b8420f071e`和
`5e055ef42949cdc408dbb5b2577721c65d69693c0c6de1799a0b64cec240388e`。formal/watchdog/post-audit
目录分别含280/8/27个0600文件、0 symlink，manifest文件SHA-256为
`5107479bbee63b56a7e2f205ad1381bbb0723475c2146b76e2f1f0806330f4f3`、
`8fdeddf319ad5f679a7301c840accd20641cc0915fdac8139ca848b398795462`和
`3bc303086e1557188d25542914eecf1409d6b09905671f18f3461e060e32a208`；三套清单、权限和秘密扫描
均通过。当前停止位置为`ready_for_review`，API Key ID 25、Context和operator token在用户接受前
保持不变。

## 2026-11-04 M7-E.3验收与阶段凭据退役

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D253 | M7-E.3验收与阶段凭据退役 | 用户接受formal attempt 6详细报告。精确删除API Key ID 25返回200，删除前保留在内存中的原token访问`/v2/workers/5`返回401；只删除`m7e3-operator` Context和`m7e3-operator-token`文件。Cluster registration token、persisted Worker token和其余Context前后不变。退役证据目录含32个0600文件、0 symlink，manifest文件SHA-256为`22e1d453bc4d1a0dd1b43c129ef7b4af450cd92b2f4b8b11d6bd43ff0a2e5161`，清单、秘密扫描及独立服务/残留复核通过 | D252业务门、用户审阅门和阶段凭据生命周期门已经全部闭合，因此M7-E.3更新为`accepted`。该接受只覆盖Rust Worker专用Server/Docker连接故障恢复，不授权M7-F双GPU TP=2真实窗口；下一步只能讨论和冻结M7-F，任何凭据、服务停止、maintenance变化、Server资源、容器或GPU操作仍须独立授权。 |

## 2026-11-04 M7-F 双GPU TP=2方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D254 | Managed双GPU产品契约 | Managed workload支持同一Worker上1～2张GPU；CLI把index规范化为升序，Server assignment必须严格递增且不重复。所有index解析为稳定UUID，首次创建要求全部选中GPU空闲；TP等于GPU数量，显式参数必须一致。WorkloadSpec、spec hash、manifest、Docker DeviceRequests和vLLM命令保存同一有序列表。Lab继续只允许单GPU/TP=1 | 当前CLI wire已可表达两张GPU，但Worker planner、reconciler和WorkloadSpec仍硬编码单GPU。把变化限制在Managed契约并让完整spec承担identity，可实现D200而不放宽Lab、跨Worker或unknown容器边界。顺序规范化避免同一GPU集合产生不同spec hash。 |
| D255 | M7-F固定输入与正式验收 | 固定Qwen2.5-0.5B revision/local path、Runner digest、GPU0后接GPU1、TP=2、max length 2048、GPU memory utilization 0.5、dtype auto和eager。正式门要求Server assignment、spec、DeviceRequests、两卡可归因计算/显存、完整状态链、Server-only推理/日志、三轮幂等、删除零残留和Python Worker恢复全部通过；本阶段不作性能结论 | 复用已验证模型、镜像和控制面链路，把差异集中到双GPU planner与vLLM TP路径。两卡活动必须映射到唯一owned容器，不能用宿主机无关进程替代。 |
| D256 | M7-F分段授权 | M7-F.0只冻结文档；M7-F.1/2只允许离线实现和质量门；M7-F.3凭据与只读preflight、M7-F.4真实双GPU窗口分别需要新的明确授权。formal通过后仍需用户审阅和凭据退役才能标记accepted，且不自动进入M8 | GPU1当前有外部DiffKV任务，真实TP=2必须等两卡同时空闲。把离线代码、只读准备和双GPU维护窗口分开，既允许立即推进实现，也避免本次方案确认被解释为可停止外部任务或占用GPU。 |

M7-F.0现为`accepted`，M7-F.1离线实现已获授权。下一步只允许修改Rust产品代码、fixture/tests和
治理记录并运行不接触真实Server/Docker/GPU的质量门；M7-F.3和M7-F.4均未授权。

## 2026-11-04 M7-F离线阶段验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D257 | M7-F离线阶段验收 | 用户接受M7-F.1产品实现与M7-F.2离线质量报告。提交`240a5409fee2abde1f8f798148edfe4856784e8f`贯通CLI、WorkloadSpec、Managed planner、调度前置条件和runtime的同Worker双GPU TP=2契约；223项workspace测试、Rustfmt、Clippy `-D warnings`和locked/offline build通过 | 离线代码与质量门已经满足D254/D256的阶段条件，可标记`accepted`。本决定只接受fake边界证据，不把它提升为真实双GPU部署结论，也不授权M7-F.3凭据/preflight或M7-F.4维护窗口。 |

M7-F.1与M7-F.2现为`accepted`。下一步只允许讨论并冻结M7-F.3方案；创建阶段凭据和执行90只读
preflight仍须新的明确授权，真实双GPU维护窗口另须之后再次授权。

## 2026-11-06 M7-F.3凭据与只读preflight

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D258 | M7-F.3阶段凭据与停止点 | 用户授权创建最长7天的`management,inference`阶段Key、Context和受保护token文件，并运行只读preflight及错误HEAD无写注入，不授权M7-F.4。创建API Key ID 26、名称`rust-worker-m7f-operator-20261106`、生命周期604,800秒；错误HEAD注入为`STOP/source_head_mismatch/window_entered=0`且外部状态不变。正式preflight attempt 1在`before_snapshot`安全STOP：Server 200，Python Worker/metrics均为000 | 固定Python Worker容器仍要求`runtime=nvidia`，但2026-11-05重启后的Docker daemon只注册`runc`，daemon配置只含镜像源；NVIDIA toolkit二进制本身完整。preflight不得绕过恢复基线，也不能把凭据授权解释成修改root配置、reload Docker或启动容器的权限。M7-F.3标记`baseline_repair_required`，M7-F.4仍未授权。 |
| D259 | Python Worker恢复与M7-F.3 attempt 2判定 | `wujiaxing2`的sudo请求在权限检查阶段被拒绝，root修复脚本未执行；随后Docker的`nvidia` runtime由外部操作恢复，本项目不声明其来源。只使用用户已授权的Docker权限启动同一固定Python Worker，恢复证据通过。治理HEAD`525de611fd3bfecf4cc42cad45508931dd64b039`上的preflight attempt 2及错误HEAD注入通过，三套清单、权限、秘密扫描和现场基线独立复核通过 | 把外部runtime修复与本项目启动固定容器分开归因，避免把未执行的root脚本记作成功。attempt 2证明当前输入满足只读门，但记录该结果会改变治理HEAD；正式窗口必须引用同一HEAD的preflight，因此先提交记录，再在新HEAD运行attempt 3。M7-F.4仍需独立授权。 |
| D260 | formal attempt身份修正与GPU1外部占用 | 用户授权M7-F.4 formal attempt 1。进入窗口前发现post-audit把preflight attempt与formal attempt错误绑定，提交`942ec5a8a17d7f07365f688858f02c7527c5fa6c`只分离证据编号。新HEAD preflight attempt 4在`fixed_runtime_inputs`因GPU1外部PID 2807639占用约41 GiB安全STOP，injection未创建、window未进入、Python Worker保持健康 | preflight重试次数不能冒充formal业务尝试次数；分离后仍保持同一证据链。双GPUTP=2冻结条件要求两卡同时空闲，不能改为GPU0或停止外部用户任务来迁就结果。formal attempt 1授权未消费，待GPU1自然释放后在新治理HEAD重新preflight。 |

## 2026-11-09 M7-F formal attempt 1通过与审阅边界

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D261 | M7-F formal attempt 1判定 | 治理HEAD`c5ae5e3c52d1cae0c2da37cb8ca88841d4891e62`上的preflight/injection attempt 5通过后，用户已授权的formal attempt 1完成唯一Model 33、Instance 48、ModelFile 27、端口40000和双GPU TP=2容器。完整七状态链、两个固定UUID的spec/DeviceRequests/vLLM命令、两卡可归因活动、Server-only models/chat/completion/logs、错误模型拒绝、三轮幂等和精确cleanup全部通过；formal/watchdog均为PASS | 结果逐项满足D254/D255的双GPU可证伪门，且没有用外部进程替代实验活动。cleanup恢复同一Python Worker、maintenance、三端点和双GPU基线，因此该formal是有效业务PASS，但仍须独立post-audit、用户审阅和凭据退役。 |
| D262 | post-audit工具兼容与最终判定 | post-audit attempt 1因formal结束后外部用户新占用GPU1而环境STOP；attempt 2暴露awk局部变量`index`与内置函数冲突。只把该变量改名为`gpu_index`，门禁、输入和判断完全不变；兼容工具SHA-256为`da939f9aa3e6aad55ab432fed481d64ae8744c476b9811898929b0ad3ffcb9d0`。GPU1释放后attempt 3通过证据链、冻结源码、服务、固定Python Worker、资源/端口零残留及双GPU归零，manifest文件SHA-256为`7dbba49d28326f07219ac3474c5156cfa1712c44b47608e15ecc42604e6cb9ce` | 外部任务不能被本项目停止，也不能把formal PASS改判；工具命名冲突同样不是Worker失败。语义不变的兼容修复保留原验收逻辑并使独立恢复门真实执行。M7-F当前只进入`ready_for_review`；用户接受并退役Key ID 26、Context和token、证明旧token 401后才能标记`accepted`，且不自动授权M8。 |

## 2026-11-09 M7-F验收与阶段凭据退役

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D263 | M7-F验收与阶段凭据退役 | 用户接受formal attempt 1详细报告。精确删除API Key ID 26后，旧token访问`/v2/workers/5`返回401；只删除`m7f-operator` Context和身份再次匹配的阶段token文件。管理token、Cluster registration token、persisted Worker token和其他Context前后不变。退役证据含27个0600文件、0 symlink，manifest文件SHA-256为`75602c50d11aa578c6d7888654ec869f73996bafeac6b73295b406a0c96b7653`，清单、秘密扫描和独立状态复核通过 | D261业务门、D262独立审计、用户审阅和阶段凭据生命周期现已全部闭合，因此M7-F更新为`accepted`。该接受完成宿主机Rust Worker的M7验证，但不自动授权M8；容器化Worker的镜像、权限、部署与真实GPU回归须另行讨论、冻结和授权。 |

## 2026-11-09 M8-0容器化Worker方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D264 | M8容器化边界与门禁 | 使用独立多阶段Rust Worker镜像，不修改Python/Server `pack/Dockerfile`，镜像不包含Python/CUDA/vLLM/模型；以host network、宿主机Docker socket、NVIDIA runtime/NVML、相同绝对路径mount、持久状态/日志和`unless-stopped`运行。候选首先采用宿主UID/GID加socket supplementary GID的非特权模式；失败不得静默退回`--privileged`。M8按0/A/B/C/D/E/F/G推进，容器化重跑资源语义、单GPU、三类恢复和双GPU，最后完成镜像/性能/回滚/凭据审计 | 把最终部署形态和宿主机阶段证据明确分开，并把差异集中在Worker容器边界。独立小镜像维持Worker与Runner职责；相同路径保证宿主Docker daemon可正确挂载模型；分段授权避免设计接受被解释为可以构建、停服务或使用GPU。Docker socket仍视为宿主机高权限能力，非root只改善文件权限而不虚构隔离。 |

M8-0现为`accepted`。下一步只允许在另获用户同意后执行M8-A离线容器化实现；本决定不授权在90
构建镜像、停止Python Worker、启动容器化Rust Worker、修改Server、创建模型/Runner或使用GPU。

## 2026-11-10 M8-A生产启动收敛方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D265 | 统一启动与防回归迁移 | R1公开Worker daemon只保留普通`worker run`，删除四个阶段模式参数；在容器打包前按A.1特征测试、A.2统一bootstrap/supervisor/readiness、A.3首次注册与maintenance、A.4 CLI切换/适度拆分、A.5删除旧编排/完整回归、A.6离线容器打包推进。迁移期先新增统一入口并保留旧入口作离线对照，CLI切换后才删除旧实现；不借机重写Server协议、WorkloadSpec、ownership、GPU/TP、reconciler、恢复策略或Lab | 四个模式是M3～M7隔离副作用的实验门而非产品能力，直接固化进镜像会形成错误部署接口。启动编排、任务生命周期、readiness、身份和maintenance共同决定容器PID 1与Server调度安全，必须在打包前收敛；分提交、先保护不变量、后切换再删除，可把中高风险重构限制在离线门内。 |

M8-A方案修订现为`accepted`，但尚未授权产品实现。下一步只允许在用户另行同意后执行
M8-A.1现有行为特征测试；不得跳到统一入口、CLI删除、Dockerfile、90镜像构建或真实服务/GPU操作。

## 2026-11-10 M8-A.6离线容器打包

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D266 | Worker镜像与受保护生命周期契约 | 独立多阶段Dockerfile固定Rust 1.99.1 slim-bookworm索引摘要和Debian 12 slim linux/amd64 manifest摘要，使用完整源码commit与locked release构建；运行层只含`gpustack-rs`和CA证书，默认非root，entrypoint/CMD固定为普通`worker run`。构建、运行和停止脚本分别验证源码/镜像身份、host network、NVIDIA runtime、宿主UID/GID与socket GID、相同绝对路径mount、只读根文件系统、Worker专属标签及精确删除边界 | 镜像身份和运行权限必须在真实构建前可离线审阅。把Worker容器标签与Managed Runner ownership分开，并要求停止脚本同时匹配完整image ID、revision、名称和组件标签，可防止部署工具误删Python、Lab、Runner或未知容器。Docker socket仍是高权限控制面，非root不被解释为强安全隔离。 |
| D267 | A.6验证与停止位置 | 产品提交`420fb027592f9fef9e11c7561b8ebd9342d2df24`通过静态package validator、6项fake Docker正反测试、232项workspace测试、Rustfmt、Clippy `-D warnings`、doc-tests和locked/offline release build；秘密扫描无命中。90未安装ShellCheck，因此没有声明该门通过。本阶段没有调用真实Docker、连接Server、停止服务、访问NVML或使用GPU | A.6只证明Dockerfile与脚本契约以及错误身份fail-closed，不能证明基础镜像可拉取、镜像可真实构建、容器中的socket/NVML/路径/权限可用或Worker可注册。阶段只能进入`ready_for_review`；用户接受后才能另行讨论和授权M8-B镜像与只读能力验证。 |

## 2026-11-10 M8-A.6验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D268 | M8-A.6与M8-A阶段验收 | 用户审阅A.6镜像边界、受保护生命周期脚本、测试结果、ShellCheck缺口和未验证真实能力后明确接受。产品提交`420fb027592f9fef9e11c7561b8ebd9342d2df24`及治理提交`c80fa7cec144f0af34160b17a024d3867c61100d`支持该结论；A.1～A.6均更新为`accepted`，M8-A完成 | 本次接受确认离线生产入口与容器打包契约，但不把fake Docker证据提升为真实镜像或运行证据，也不自动授权M8-B。下一步只能讨论并冻结M8-B构建与只读验证方案；真实Docker、候选容器、Server、服务或GPU操作仍需单独明确授权。 |

## 2026-11-11 M8-API Worker接口文档方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D269 | Worker接口正式文档契约 | OpenAPI 3.1是唯一机器可读接口契约；使用`utoipa + utoipa-axum`从Rust类型、handler注解和实际路由构造生成，公开`GET /openapi.json`；使用vendored `utoipa-swagger-ui`在`GET /docs`提供交互视图。规范描述现有probe、受保护资源接口和Managed推理代理，显式记录认证、header、错误及流式边界，绝不嵌入真实凭据。metrics因独立listener不伪装为同端口OpenAPI路径，由人工指南说明；同时提交同源生成的版本化JSON和使用指南 | Swagger UI只是OpenAPI的视图，不能替代稳定契约。路由与规范同源可降低手写YAML漂移，vendored资源适合90弱外网环境；静态JSON支持离线审阅、客户端生成和兼容性diff，人工指南补充状态所有权和运行语义。 |
| D270 | M8-API插入位置与权限边界 | 在已接受M8-A与尚未开始的M8-B之间插入M8-API.0～API.3，不重开M8-A或改变M8-B～G验收。API.1/2只允许Rust依赖、Worker API文档实现、测试、静态artifact、人工指南和离线质量门；不授权真实Docker build/run、Server写入、停止Python Worker、创建Runner/模型或使用GPU。M8-B必须从M8-API接受后的新HEAD构建 | OpenAPI依赖与端点必须进入第一次真实候选镜像，晚于M8-B加入会使镜像证据立即过期。该横切能力不改变Worker业务范围，但公开HTTP表面和依赖需要独立审阅、规范diff和完整回归。 |

## 2026-11-11 M8-API离线实现完成

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D271 | M8-API.1/2实现判定与停止位置 | 产品提交`019423f9f0c94c04ebc10c6d165e54bb645c1840`从实际Axum路由同源生成OpenAPI 3.1，在`/openapi.json`和vendored `/docs`公开12条路径，并提交静态JSON与中文使用指南。规范以Bearer或`X-API-Key`表达Worker认证，标明Managed推理header、JSON/SSE响应和独立metrics listener；三项契约/路由测试及独立`oas3`解析防止漂移。235项workspace测试、Rustfmt、Clippy `-D warnings`、doc-tests、locked/offline release build和M8-A.6 package validator通过 | 实现满足D269/D270的离线范围，且未改变现有认证中间件、业务handler、Server协议或metrics端口。静态规范SHA-256为`504afc6dda260e4beb566b3a67fe33f209edbba60aa3eb566a5a32d218f2bf4d`；本阶段没有真实Docker、Server写入、服务停止、Runner/模型或GPU操作。状态只能更新为`ready_for_review`，用户验收前不得标记`accepted`或进入M8-B。 |

## 2026-11-11 M8-RS Rust Server联调方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D272 | 兼容权威与差异归属 | Rust Worker与`http://10.213.80.106:18091` Rust Server联调以原GPUStack v2.2.3源码commit`1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`、90同版本Python Server真实行为、已接受fixture和原Python Worker wire为权威，OpenAPI只作辅助。Worker偏离就修Worker，Server偏离就修Server，只有文档偏离就修文档；双方碰巧互通不能替代标准 | 把协议oracle固定在联调前，避免结果驱动地放宽身份恢复、状态所有权、完整PUT、watch或fail-closed规则，也让不同维护者能依据同一证据确定修复归属。 |
| D273 | M8-RS门禁与权限边界 | 在M8-API之后、M8-B之前插入RS.0～RS.7：方案冻结、离线契约审计、无凭据/认证只读、隔离注册、宿主机空载Worker、资源/watch、GPU0端到端和差异闭环。RS.1可与待审阅的M8-API并行，但RS.2及以后必须等待两者验收并逐段授权；GPU0正式门另需维护窗口，GPU1永不参与 | 先用宿主机Worker隔离Server协议变量，再进行容器化，能避免把wire错误误判为镜像或权限错误。离线、只读、注册、空载、资源和GPU阶段拆开，可限制每一步的外部写入和回滚范围。 |
| D274 | 106只读初始基线 | 2026-11-11无凭据GET确认`/healthz`为200/`"ok"`，`/version`为v2.2.3、git commit`1cfcbbf`、implementation`rust`、build version`0.1.0`，未认证workers list为标准401错误。OpenAPI 3.0.3共634,702字节，SHA-256为`ea8c08f107d0a3ce7493711648d9e1c9ee460bc626347ecfb10e7add836e9635`；文档暂见registration响应、heartbeat/status、`me`/`worker_id`过滤、完整update schema、watch编号和v1推理等高风险差异 | 这些GET只证明服务身份、基础健康和错误外形，文档差异既不能判定运行实现错误，也不能证明兼容。它们作为RS.1审计输入保留；正式归属必须由后续脱敏wire证据对照原始oracle判定。 |

## 2026-11-11 M8-RS.1离线契约审计实现完成

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D275 | M8-RS.1实现判定与停止位置 | 产品提交`69e812076b13a9333377ce66d890d66d483ed499`新增只读取本地普通JSON文件的OpenAPI审计example、12项稳定差异矩阵、synthetic正反fixture、5项测试和中文联调runbook。输入拒绝symlink和超过16 MiB的文件，不接受URL/header/token；报告只保留固定摘要，不复制examples或完整watch描述。正向fixture为12/12通过、退出码0，反向fixture为2/12通过、退出码2且失败ID为RS-C001～RS-C010；所有运行状态固定为`unverified`。240项workspace测试、Rustfmt、Clippy `-D warnings`、doc-tests、locked/offline release build和M8-A.6 package validator通过 | synthetic结果只证明审计规则能识别已冻结的文档差异类别，不是106运行证据。实现没有新增依赖或修改`Cargo.lock`，也没有访问106、读取凭据、注册Worker、写Server、调用Docker/NVML、停止服务或使用GPU。阶段只能进入`ready_for_review`；M8-API与RS.1均由用户接受且RS.2另获授权前，不得开始真实只读联调。 |

## 2026-11-11 M8-API与M8-RS.1验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D276 | 两项离线门验收与真实联调粒度 | 用户审阅M8-API.1/2和M8-RS.1的实现、验证、限制与证据后明确接受，两项均更新为`accepted`。RS.2及以后按单一接口或单一功能门逐步推进：每门单独冻结请求和预期、执行、解释结果并停止，下一门须由用户继续确认；一次授权不得扩展为同阶段批量探测或任何未声明写操作 | 逐接口联调能把传输、身份、认证、分页、watch和后续状态机问题分别归因，防止多个差异叠加后无法判断责任方。离线验收只解除RS.2的前置依赖，不把synthetic/OpenAPI结果提升为真实兼容证据，也不授权RS.3资源写入、M8-B容器化或GPU操作。 |

## 2026-11-13 Worker统一Server版本兼容门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D277 | Worker对Server的产品级兼容性校验 | 首次注册、持久身份恢复和缺失Worker token后的恢复式注册统一只要求`GET /version`中的`version`严格等于`v2.2.3`。`implementation`、`git_commit`和`build_version`均为可选诊断字段，不要求存在或匹配固定值；Worker注册请求仍声明`worker_version=v2.2.3`。原GPUStack固定commit继续作为联调行为oracle，但不作为运行时注册条件 | 固定commit会阻断同版本Server的正常迭代，`implementation=rust`还会错误排除原Python Server。把唯一硬门放在协议发布版本上，可以同时维持原版兼容和明确的版本边界；构建身份仍可用于日志与证据归因，而不会冒充协议兼容条件。 |

## 2026-11-13 Worker版本门与RS.4.0验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D278 | 统一版本门实现及RS.4.0只读预检验收 | 用户审阅版本唯一硬门的运行语义、三条identity bootstrap路径、错误版本fail-closed、实际Server诊断字段、OpenAPI同步、239项测试和三方Git状态后明确确认没有问题；D277产品实现与RS.4.0 attempt 2均更新为`accepted` | 实现与冻结决策一致，完整质量门通过，RS.4.0已证明身份、端口、凭据、隔离资源和现有服务基线满足下一阶段讨论条件。验收不授权maintenance写入、Worker启动、Docker/GPU操作或直接进入RS.4.2。 |

## 2026-11-13 M8-RS.4.1 maintenance安全边界冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D279 | Worker 16空载启动前maintenance屏障 | 在重新通过最小只读门后，只对Cluster 3中唯一Worker ID 16发送一次完整PUT；请求保留即时name和全部labels，仅设置`maintenance.enabled=true`及固定message。成功后保持maintenance供RS.4.2使用；请求结果不明确时先GET且不盲重试，发现并发字段变化立即停止，只有能够证明本次写入所有权且不会覆盖并发更新时才允许恢复原maintenance | 显式maintenance是Worker开始上报真实GPU和ready状态前的Server调度屏障。把屏障写入与Worker启动拆成两个授权门，可在没有进程、容器或GPU副作用时先证明完整PUT字段保留和隔离有效；保留安全状态比失败后无条件关闭maintenance更稳妥。 |

## 2026-11-13 M8-RS.4.1正式执行完成

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D280 | Worker 16 maintenance写入判定与停止位置 | 冻结HEAD`8276e95830fb62b6308c2644e6e4380fef927a26`上的最小只读门通过后，只发送一次`PUT /v2/workers/16`；HTTP 200且完整请求保留name与`implementation=rust`标签，只设置固定maintenance。即时响应已含maintenance但state仍为`not_ready`，随后独立GET收敛为`state=maintenance`和固定message；隔离资源、进程、端口及现有服务门全部通过 | 该状态变化符合Server控制器异步派生state语义，不是第二次写入或Worker上报。安全屏障已真实生效且保留，结果进入`ready_for_review`；用户验收前不得启动Worker或进入RS.4.2。 |

## 2026-11-13 M8-RS.4.1验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D281 | RS.4.1 maintenance安全屏障验收 | 用户审阅唯一PUT的作用、完整请求、HTTP 200响应、异步`not_ready`到`maintenance`收敛、字段保留、零隔离资源、现有服务健康以及证据权限与秘密扫描后确认没有问题；RS.4.1更新为`accepted`，Worker 16继续保持固定maintenance | 已生效maintenance是RS.4.2空载启动的必要调度屏障。验收只确认该屏障，不授权启动Worker、关闭maintenance、停止Python Worker或操作Docker/GPU。 |

## 2026-11-13 M8-RS.4.2统一Worker空载方案冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D282 | 生产`worker run`空载验证门 | 从冻结HEAD重新构建精确二进制，以Worker 16既有身份、21150/21151、`m8rs3`数据目录和`m8rs4/logs`运行约130秒；maintenance全程保持。验证七项本地readiness、heartbeat/status/full sync/watch、双GPU资源和空desired状态，允许只创建生产runtime私有目录/锁文件，不允许容器或reconciliation；SIGINT后15秒内退出并通过零残留审计 | 130秒覆盖控制循环、周期full sync和watch idle边界。把本地`readyz`健康与Server maintenance调度隔离同时验证，可以证明统一生产生命周期可运行而不会把空载测试变成模型部署。失败始终保留maintenance并只清理精确进程。 |

## 2026-11-13 M8-RS.4.2 formal attempt 1失败与Server归因

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D283 | 空载运行结果与跨Cluster可见性差异 | 冻结HEAD`5f00536b29a6319b7381269b876c537051be0252`的Worker完整运行130秒并优雅退出，readiness、heartbeat/status/full sync/watch、maintenance、零reconciliation、容器不变和清理全部通过；但总结为`desired_models=5`。Worker token直接GET确认106向Cluster 3 SYSTEM主体返回Cluster 1的5个Model及其他Worker的4个ModelFile，故formal attempt 1固定为`FAIL/unexpected_desired_models`、cleanup PASS | 原v2.2.3的`tenant_list_conditions`及Model/ModelFile watch filter会把Cluster绑定SYSTEM主体限制到本Cluster或NULL cluster。106响应违反该隔离语义，问题归属Rust Server；Worker对ModelInstance/ModelFile的本地worker_id二次过滤已阻止副作用，不能通过放宽验收或增加迁就分支把Server数据隔离缺口标记为兼容。 |

## 2026-11-15 M8-RS.4差异暂存与后续联调推进

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D284 | 跨Cluster可见性缺口的临时推进策略 | 保留RS.4.2 attempt 1的`FAIL/unexpected_desired_models`和D283归因，不把差异改写为通过；问题已转交Rust Server开发者，等待修复期间将RS.4标记为`complete_with_open_server_difference`并逐门进入RS.5。后续只操作管理主体精确创建在Cluster 3且绑定Worker 16的唯一资源，保留maintenance、本地所有权检查和前后资源/容器审计；不得使用跨Cluster响应构造写请求。RS.7前必须完成Server修复以及Model/ModelFile list、watch和RS.4.2重跑 | 本次失败没有触发reconciliation、容器或GPU副作用，Worker的身份、heartbeat/status、readiness、full sync/watch连接和优雅退出均已得到正式证据，因此可继续验证其他接口和状态所有权。继续推进不改变原版兼容标准，也不降低最终验收门；附加隔离约束把已知Server缺口限制为可追踪风险。 |

## 2026-11-15 M8-RS.5.1唯一停止态Model创建门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D285 | RS.5第一个隔离资源写入 | 只向106发送一次`POST /v2/models`，创建`rust-rs5-scope-90-20261115`：cluster_id 3、replicas 0、Qwen2.5-0.5B本地路径、vLLM、固定Runner digest、Worker 16名称selector、无GPU selector且禁止分布式推理。成功后以管理GET和Worker SYSTEM GET核对精确ID/归属/停止态及零Instance/File，并保留Model供后续RS.5使用；结果不明确时只GET判定，禁止盲重试或自动删除 | `replicas=0`使本门只验证Model创建与范围语义，不进入调度或runtime。精确Cluster、名称和Worker selector满足D284隔离约束；保留资源可让后续list/watch/完整PUT逐门使用同一对象，同时避免失败时无证据删除。用户已审阅并同意RS.5.1计划。 |

## 2026-11-15 M8-RS.5.2 Model完整PUT与watch门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D286 | 停止态Model更新与实时事件 | 先以Worker 16 Token建立Model watch并确认Model 6初始回放，再从即时Model快照构造白名单完整PUT，只修改description。要求HTTP 200、独立GET保持Cluster 3、replicas 0、source/path、backend参数和selectors，并在同一watch收到恰好一个Model 6 type=2事件；全程无Instance/File、Worker、Docker或GPU动作。原版会对非Custom backend清空image_name/run_command，两字段单独按oracle审计；结果不明确时只GET且不重试 | 该门以无调度副作用的description变化验证Rust Server完整更新和Rust Worker真实watch wire，同时保持D284隔离边界。把原版特殊字段归零语义与普通字段保留分开，避免把已知oracle行为误判为Server字段丢失。用户已同意执行该下一步。 |

## 2026-11-15 M8-RS.5.2差异暂存与RS.5.3实例创建门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D287 | Model PUT忽略字段的临时推进策略 | RS.5.2保持`FAIL/update_ignored_description`：唯一PUT HTTP 200但响应、GET和UPDATED watch均保留旧description，事件changed_fields为空；问题归属Rust Server并在RS.7前修复回归。等待期间继续RS.5，不重试、不回滚Model 6，也不在Worker增加迁就逻辑 | watch连接和事件传输已经证明可用，但Server未应用有效更新字段。问题有独立报告、正式证据和零副作用审计，可与D284一样隔离暂存；保留失败结论和最终硬门避免降低原版兼容标准。用户同意记录并继续。 |
| D288 | 唯一pending ModelInstance创建 | 按原版只发送一次`POST /v2/model-instances`，创建`rust-rs5-instance-90-20261115`并精确绑定Model 6、Cluster 3和Worker 16；state为pending，端口/PID/GPU/distributed/draft/LoRA字段为空，不启动Worker。106 OpenAPI当前缺少POST，运行时若404/405即判定Server缺失接口并停止，不通过数据库或Model扩容绕过；成功资源保留供后续watch/完整PUT | pending不满足Rust Worker只接管scheduled实例的前置条件，且Worker 16保持maintenance/停止，能够在无Runner/GPU风险下验证原版核心创建接口、归属过滤和后续状态所有权前置资源。单次真实POST比仅依据不完整OpenAPI更能确定运行实现。 |

## 2026-11-15 M8-RS.5.3 ModelInstance创建接口裁决

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D289 | 缺失ModelInstance集合POST的归因与停止 | 唯一合法POST返回HTTP 405且空body，管理和Worker SYSTEM后置list均为0；判定`FAIL/missing_model_instance_create`并归属Rust Server。禁止第二次POST、数据库直写、Model扩容或复用其他Cluster实例；Model 6和Worker 16原样保留，等待用户决定修复后复测或作为RS.7硬门暂存 | 原版v2.2.3明确注册集合POST，106 OpenAPI和运行时都缺少该方法；请求未进入解析/持久化，更未到达Worker。单次请求加零资源后审足以区分Server路由缺口与Worker行为，同时不扩大故障面。 |

## 2026-11-15 M8-RS.5.4 Server驱动实例生成门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D290 | 正常部署链与新增隔离Model | 暂存D289为RS.7硬门并继续正常主链。保留证据Model 6不变，使用非active Context `m8rs-rs5-control`只执行一次无`--wait`的CLI `model deploy`，创建`rust-rs5-server-driven-qwen25-05b-gpu0`；固定Cluster 3、Worker 16、GPU0、Qwen2.5-0.5B、Runner digest和vLLM参数。Worker 16继续停止且maintenance，只接受Server内部生成一个pending实例，禁止scheduled/runtime副作用 | `model deploy`只POST Model，Server controller内部创建Instance，不依赖缺失的外部Instance POST。第二个唯一Model避免通过已知有问题的Model PUT改写Model 6及其RS.5.1/5.2证据；maintenance加停止进程形成双重执行屏障。用户在两条链路解释后同意继续。 |

## 2026-11-15 M8-RS.5.5 ModelInstance只读wire门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D291 | Instance精确读取与watch回放 | 管理主体只读GET Model 7和Instance 14；Worker 16 SYSTEM Token建立短时`GET /v2/model-instances?watch=true`，要求初始type=1事件精确回放Instance 14一次且字段与GET一致。其他Cluster额外事件按D284单独记录，不影响目标门；前后执行完整零副作用审计，curl观察窗口超时28为预期结束 | 该门直接验证Rust Worker实际消费的Instance list/watch wire，同时不需要外部创建接口、Server写入或运行Worker。以目标ID做本地精确过滤可在不掩盖跨Cluster缺陷的前提下继续主链证据。用户接受RS.5.4结果和该只读下一步。 |

## 2026-11-15 M8-RS.5.5更新时间戳裁决

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D292 | pending调度重试的`updated_at`处理 | 保留原始`FAIL/gate_mismatch`，但将其标记为非评分harness分类失败；用独立、零网络请求的离线裁决删除`updated_at`后比较完整Instance对象。规范化对象相同且GET/watch/其余隔离门通过时，RS.5.5判PASS | 唯一变化字段是`updated_at`，业务状态、归属和分配均不变；原v2.2.3 scheduler在无候选Worker时也会调用ModelInstanceService.update。冻结协议要求资源语义不变，没有把调度重试时间戳定义为不可变；字节级cmp是实现过严，不应否定有效wire证据。 |

## 2026-11-15 M8-RS.6端到端阶段与只读预检

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D293 | RS.6分段与GPU边界 | 复用Model 7/Instance 14，按只读预检、maintenance下启动、maintenance下修复worker-name、watchdog保护下解除maintenance并跑完整状态链、推理/日志、恢复maintenance与清理六段推进；每段独立验收。Worker可上报双GPU，但调度/容器只允许GPU0，GPU1和Python/用户Worker完全不操作 | 复用已证明的Server内部实例避免再造资源；maintenance内先验证Worker和标签，把宿主启动、Server写入和GPU运行风险分开。精确GPU selector和容器设备审计可在GPU1有外部任务时仍保证隔离。用户审阅并接受该方案。 |
| D294 | RS.6失败回滚 | 解除maintenance前启动独立watchdog；失败时先恢复Worker 16 maintenance，再停止精确Rust PID并仅在完整ownership匹配后停止/删除Instance 14容器。故障时保留Model 7/Instance 14作证，不自动删除；Server不可达也执行本地安全回滚。正常清理另按maintenance、Model、Instance/container、孤立ModelFile cleanup=false、Worker顺序执行 | 先阻断新调度再释放GPU0最安全；保留控制面资源避免故障证据丢失。Server不可用时不能让GPU容器无人管理，ownership tuple防止误删其他容器。 |
| D295 | RS.6.0正式预检 | 只读验证源码/二进制/Server/资源/凭据/Context、端口池、Docker+nvidia runtime、Runner digest、本地模型、GPU0排他、既有服务和预留路径；允许locked/offline build和Git外证据写入，禁止Server写入、进程/容器生命周期、镜像拉取和GPU任务。通过只解锁RS.6.1讨论 | 在任何真实启动前重新固定全部可变外部状态，能把环境问题与后续Worker/Server状态链问题分离；GPU1仅观察使门与用户只用GPU0的约束一致。 |
| D296 | RS.6.0预检harness裁决 | 保留loopback地址、版本路径、`(deleted)`可执行文件名和`jq`优先级导致的原始未完成/STOP证据；不重放已经通过的业务请求。最终组合证据以正确宿主IP、OpenAPI确认的`/version`、PID+`comm`+argv0+端口+health以及加括号的Context谓词完成余下门，输入证据逐文件哈希，全部业务状态前后规范化一致时判PASS | 四个停止点均发生在本地预检工具，不是Server、Worker或GPU状态失败。离线构建替换二进制inode时运行进程显示`(deleted)`是Linux正常语义；组合裁决既保留失败链又避免重复构建和无意义网络重放，没有放宽任何资源、隔离或秘密门。 |
| D297 | RS.6.1空载启动与成功终态 | 使用普通`worker run`和m8rs3持久身份，在maintenance下监听21150/21151并观察至少90秒；短时watchdog保护maintenance、Instance 14、目标容器和GPU0。通过时Worker进程保持运行供RS.6.2使用，maintenance不变；失败只停止精确PID，并仅在完整ownership匹配时处理目标容器 | RS.4.2已证明统一入口和优雅运行能力，本门复用同一路径但面对现有pending Instance，必须把启动、补标签和解除maintenance继续分开。保留成功进程可避免下阶段重启引入变量，maintenance和缺失selector标签共同阻止调度。GPU1外部负载不影响只用GPU0的约束。 |
| D298 | RS.6.1 attempt 1瞬时GPU0触发 | 第16秒检测到GPU0 compute-app后严格按D297判FAIL并停止精确PID；不因回滚后GPU0为空或GPU1任务同期换PID而追溯改判。GPU1外部任务重启仅记为强相关推断。新尝试必须重新授权、先做GPU0稳定窗口，并在触发分支先落盘完整compute-app快照再回滚 | 触发进程身份未被原watchdog保存，无法证明来自Worker或外部任务；GPU0排他是RS.6硬门，证据不足时必须fail closed。Worker控制面和空载计数成功不能抵消GPU门失败。 |
| D299 | RS.6.1 attempt 2 GPU稳定与取证 | 启动前90秒每秒保存完整compute-app快照，GPU0任一命中即STOP且不启动；GPU1仅记录。运行watchdog同样先保存完整GPU进程身份和总览再判定，观察至少90秒。使用全新attempt2 control/log/evidence子目录，其他D297成功和回滚门不变 | attempt 1证明只记录计数不足以归因瞬时GPU进程。前置稳定窗口降低外部任务重启污染，触发前落盘身份保证后续能区分Worker、外部进程和harness；新目录避免把失败attempt日志混入正式结果。用户明确授权该重试。 |
| D300 | attempt 2外部GPU0占用 | 第一次稳定采样捕获用户`ckpt`的PID 3547519在GPU0运行，attempt 2判`STOP/external_gpu0_occupied`且Worker不启动。不得停止、暂停或修改该进程；不轮询后自动续跑。等待用户确认GPU0空闲后再授权全新尝试，并重新执行完整稳定窗口 | 增强取证已把attempt 1的未知瞬时进程风险解析为真实外部工作负载。继续启动会违反GPU0排他和他人任务隔离；资源空闲是新的外部前置条件，不是Worker实现问题。 |
| D301 | Model 7/Instance 14外部漂移后的替代资源 | 保留Model 7 replicas 0，不走已知字段丢失的Model PUT；使用非active管理Context只执行一次CLI deploy，创建`rust-rs6-server-driven-qwen25-05b-gpu0-attempt3`，完整复用Cluster 3、Worker 16/GPU0、Qwen、Runner和vLLM参数。Server生成的新pending Instance通过只读门后，其ID替代Model 7/Instance 14用于余下RS.6；旧Model 7最终统一清理 | 用户确认GPU0空闲并接受推荐恢复方案。新资源避免修改有历史证据的Model 7，也绕开106的Model PUT字段保留缺陷；配置、负载和隔离条件不变，属于对外部资源漂移的有意修订。 |
| D302 | 替代资源的GPU前置边界与新ID | 纯控制面Model创建允许记录但不要求外部GPU0空闲，因为Worker停止、maintenance启用且缺少selector标签，POST不会调用本机容器/GPU；Worker启动的90秒GPU0空闲硬门不变。正式结果固定为Model 9、Instance 19，替代Model 7/Instance 14供余下RS.6使用 | 第二次资源执行器在POST前因外部GPU0任务停止，属于把后续运行门过早应用到控制面恢复。解耦两门避免外部长期任务阻塞无GPU写入，同时不放宽任何Worker/runtime排他条件。唯一POST和零runtime副作用证据证明恢复可归因。 |

## 2026-11-17 M8-RS.6删除Worker后的替代身份

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D303 | Worker 16删除后的replacement身份 | 保留Worker 16陈旧身份、Model 9和同名注册HTTP 409为历史证据；使用新名称`rust-rs3-worker-90-20261113-r2`和全新data dir `/home/wujiaxing2/.local/state/gpustack-rust-worker/m8rs6/replacement-worker-r2`，通过Cluster 3注册主体只注册一次。注册请求直接设置maintenance、`implementation=rust`和规范`worker-name`，成功后只验证新ID/UUID/token和零runtime副作用，不启动Worker。后续RS.6须创建绑定新名称/GPU0的新Model资源，不修改Model 9来迁就新身份 | 106删除Worker后隐藏旧记录但同名重注册返回409，与原版本地Worker硬删除语义不一致。新名称和隔离目录绕开Server残留唯一性约束，同时不改Worker实现、GPU0工作负载、Runner或vLLM参数；maintenance和Cluster 3零活动资源保证注册不会进入调度。用户明确接受该有意基线变更。 |
| D304 | Worker 23的replacement Model控制面恢复 | 使用非active管理Context只执行一次无`--wait`的`model deploy`，创建`rust-rs6-worker23-qwen25-05b-gpu0`；固定Cluster 3、Worker 23名称selector、该名称对应的唯一GPU0 selector、Qwen2.5-0.5B本地路径、既有Runner digest和TP=1/max len 2048/memory utilization 0.5/dtype auto/enforce eager。Worker 23保持maintenance且停止，只接受Server内部生成一个pending未分配Instance；Model 9保持零副本历史状态。通过后冻结新Model/Instance ID，不自动启动Worker | replacement Model只恢复被删除身份打断的RS.6控制面输入，不改变工作负载和GPU实验变量。maintenance、停止进程和精确selector阻止调度/runtime；一次POST与无`--wait`避免含糊结果下重复创建。Model 9已绑定旧名称且106存在Model PUT字段问题，创建新资源比改写历史资源更可归因。用户审阅并接受该方案。 |
| D305 | pending Instance的未分配GPU规范化 | 保留原始`STOP/instance_gate_mismatch`，把只接受`gpu_indexes=null`的门标记为非评分harness错误；pending实例在`worker_id`和`port`为空时，`gpu_indexes=null`或空数组均判定为未分配。使用既有响应做离线裁决，并以独立GET复核Model 14、Instance 29和Worker 23，不重放POST | 实际唯一差异是`gpu_indexes=[]`；原版`ModelInstance`字段为`Optional[List[int]]`但默认值就是空数组。空数组没有分配任何GPU，与冻结门中的“GPU indexes为空”一致；其余Model配置、pending状态、maintenance和零runtime门全部通过。规范化表达语义而非放宽调度或GPU隔离。 |
| D306 | Worker 23的maintenance空载启动门 | 在包含本决策的干净冻结HEAD上使用独立Cargo target构建，不替换用户`worker-90`正在执行的binary；启动前连续90秒每秒记录完整GPU compute-app，GPU0任一命中即STOP且不启动。通过后以普通`gpustack-rs worker ... run`和replacement持久身份启动唯一精确PID，在maintenance下观察至少120秒；要求21150/21151健康、Worker 23身份和心跳正常，同时Model 14/Instance 29保持pending未分配、无目标容器、无40000-40063监听且GPU0始终无compute-app。GPU1只记录，`worker-90`及20150/20151完全不操作。成功终态保留Worker进程和maintenance供下一独立阶段；任一异常只停止本次精确PID，并仅在完整ownership tuple匹配时处理目标容器，不自动解除maintenance或调度模型 | replacement身份和控制面输入已经恢复，但仍需先证明统一正式入口能够安全连接106、维持readiness并在调度屏障下不消费pending实例。独立构建隔离用户进程，90秒稳定窗口和运行期watchdog隔离外部GPU0漂移；maintenance、精确selector和零runtime门把Worker启动与真实vLLM调度分开。临时管理密钥已过期不影响本门，因为本门不写Server，Worker 23持久Token已验证可读自身及其Model/Instance；maintenance若发生任何漂移则立即停止并判STOP。用户于2026-11-20审阅并授权执行。 |
| D307 | maintenance启动attempt 1的探针裁决 | 保留attempt 1的原始`STOP/worker_health_not_200`和完整回滚证据，将其判为非评分harness失败；健康探针从loopback改为冻结配置中的Worker IP `10.213.80.90`，其他输入、门禁、观察时长和解释均不变。attempt 2使用全新证据和log/control目录，并重新执行完整90秒GPU0稳定窗口后才允许启动 | Worker日志证明它按配置只监听`10.213.80.90:21150/21151`，同时持久身份、心跳、状态、全量同步和watch均正常；失败来自探针错误访问`127.0.0.1`。精确PID通过SIGINT停止后，maintenance、pending Instance、零容器/端口/GPU0以及`worker-90`全部恢复，说明不是Worker业务失败。修正探针目标是对齐既有冻结输入，不放宽成功标准。 |
| D308 | Worker 23 maintenance空载启动验收 | attempt 2在同一冻结HEAD和隔离binary上通过第二次90秒GPU0稳定窗口，以PID 3689884运行并完成122秒watchdog。health/metrics为200，ready/heartbeat/status均为1，三类watch连接为1且重连为0；Worker 23保持maintenance，Model 14 ready 0、Instance 29 pending未分配，无目标容器、runtime端口或GPU0 compute。成功终态保留该PID和maintenance，下一步只能单独讨论并授权解除maintenance后的Server调度与vLLM状态链 | 独立后审复核了进程inode、监听、Server资源、GPU和用户`worker-90`，与watchdog结论一致。结果证明统一生产入口能够在真实Rust Server下建立持久身份、readiness、心跳、全量同步和watch，同时maintenance可靠隔离pending工作负载；它不证明模型容器、推理或清理链，这些仍属于后续阶段。 |
| D309 | Worker 23解除maintenance与GPU0 vLLM状态链 | 使用新的7天平台管理API Key和非active Context，只对精确Worker 23执行一次maintenance disable。写入前重新验证PID 3689884、Worker/Model 14/Instance 29、90秒GPU0稳定窗口、零目标容器/端口和`worker-90`；先启动独立watchdog。目标状态链固定为`pending -> analyzing -> pending -> scheduled -> initializing -> downloading -> starting -> running`，允许重复pending但不得缺少Worker/Server各自拥有的关键状态。Instance须绑定Worker 23、`gpu_indexes=[0]`和唯一40000-40063端口；ModelFile须验证既有local path、999604126 bytes、100%进度和cleanup null/false；只允许一个使用固定Runner、完整ownership、仅GPU0可见且restart count 0的容器，vLLM健康时间不得晚于Server running写回。成功终态保留running模型和maintenance disabled供后续独立推理/日志阶段，不在本门发起推理或清理。失败优先恢复maintenance，再停止精确Worker PID，并只处理完整匹配Instance 29、Worker UUID、managed/vLLM和spec ownership的容器；Server不可达时仍执行本地安全回滚，Model/Instance保留取证 | 本门只验证Server调度、文件准备、Docker/GPU runtime和状态所有权，不把数据面推理混入同一判定。新的短期管理凭据支持单次写入及优先恢复maintenance，90秒GPU0门和独立watchdog防止外部负载或会话中断造成无监管运行；完整ownership tuple保护其他容器、GPU1、Python Worker和用户`worker-90`。用户于2026-11-20审阅并接受该边界。 |
| D310 | RS.6.3短期平台管理凭据裁决 | 采用用户在106 Web界面创建并直接保存到90受保护文件的7天API Key。106的权威wire表示为`scope=["*"]`，`is_custom=false`不参与平台管理权限判定；以唯一Key元数据、所有者、精确有效期以及对Worker 23、Model 14和Instance 29的HTTP 200读取作为就绪门。把要求`scope=["management"]`、`is_custom=true`以及错误的证据指针/loopback探针全部判为非评分harness错误。正式结果更新为`credential_ready`，但不自动授权maintenance写入 | Web UI、106 OpenAPI和实际授权结果共同证明平台管理在当前Rust Server上使用通配scope；附加不存在的字段约束会误拒绝有效凭据。修正后的门同时验证0600秘密边界、7天生命周期、精确资源读取和零runtime副作用，足以解除D309的凭据前置条件，同时保留正式调度前的独立用户授权与GPU/watchdog门。 |
| D311 | RS.6.3 attempt 1外部GPU0占用与证据封存裁决 | 90秒稳定门的第1个样本捕获用户`sco`的宿主机vLLM基准任务PID 644337在GPU0使用约19.2 GiB，attempt 1固定为`STOP/external_gpu0_occupied`且不得操作该进程；maintenance disable、watchdog和调度均未开始。原预检manifest因封存后`tee`追加输出而无效，保留原目录并用独立裁决目录对最终静态内容和后置安全状态重新哈希。下一尝试须修正封存顺序、使用全新证据并在用户确认GPU0空闲和重新授权后重做完整90秒门 | GPU0排他是D309的写入前硬门，外部任务存在时继续会把调度结果和他人负载混合。立即停止且不自动续跑保护外部工作负载；独立裁决不改原证据，并明确区分业务STOP与harness manifest错误，避免用无效哈希冒充封存证据。 |
| D312 | Rust Server联调实验迁移到106 | 90继续作为Rust Worker主开发、Git和常规部署验证环境；只把当前Rust Worker与Rust Server联调计划的实验执行迁到独占106。保留90的Worker 23、Model 14、Instance 29和D309/D311证据，不搬迁或删除；106复用现有Cluster 1 Worker 17 `jiaxingHaoyuNB-106`，使用唯一RTX 5090 host index 0、本地Qwen路径和固定Runner创建全新精确资源。现有Worker二进制commit `b530fb9f`到当前HEAD只有文档差异，不因commit字符串重启。执行前另行冻结maintenance屏障、稳定显存基线、凭据和回滚；Worker 22/24的Instance及Worker 17历史ModelFile均不操作 | 106的GPU由联调环境独占，可以消除90上其他用户任务对正式状态链的反复污染；只迁移联调执行而保留90主开发职责，避免把环境调整扩大为项目部署策略变化。新资源和精确ownership隔离106已有对象；代码内容等价允许继续使用现有Worker进程，同时保持Rust Server共机场景的服务边界。用户明确纠正并接受该范围。 |
| D313 | 106联调平台管理凭据迁移 | 经用户明确同意，将90上仍有效的Key 32通过106到90的直接SCP复制到106独立0600文件；使用临时路径和目标不存在门防止覆盖，密钥不经过本地磁盘或终端输出。以唯一Key安全元数据、七天有效期、`scope=["*"]`、Worker 17/API Key列表HTTP 200、秘密扫描和封存manifest作为就绪门；不创建active Context且不执行Server写入 | 独立watchdog必须在执行宿主本地持有恢复maintenance所需的凭据，直接远端复制比剪贴板或本地中转减少暴露面。文件权限、只读授权和证据扫描证明迁移可用且没有扩大权限；凭据就绪只解除执行前依赖，maintenance和模型操作仍需单独冻结与授权。 |
| D314 | 106 Worker 17 maintenance安全屏障 | 在即时只读门确认Worker 17为ready、无归属Instance、无Rust managed运行容器、无40000段监听和无GPU compute后，通过隔离Context只执行一次maintenance enable；完整保留即时name与labels，只设置固定message。独立GET须收敛为state maintenance且进程、端口和资源隔离不变。成功后保留maintenance供下一独立Model创建门使用；结果不明确时只GET、不盲重试、不disable回滚，也不在本门创建模型或启动runtime | ready状态下创建replicas 1 Model可能立即完成Instance分配和容器启动，无法在watchdog及GPU稳定门前检查控制面输入。maintenance把资源创建与真实调度拆开，且只减少调度资格、不停止Worker控制循环。106已知Model PUT字段应用缺口使replicas 0后再更新不够可靠，因此显式maintenance是当前最小且可恢复的安全屏障。用户审阅两种方案后接受推荐方案。 |
| D315 | 106 maintenance attempt 1外部运行实例漂移 | 正式写入前发现Model 12/Instance 71已在Worker 17、GPU0和端口40000上running，attempt 1固定为`STOP/external_model_running_on_worker17`；不得通过maintenance、容器停止或Model删除改变该外部资源。原执行器因未捕获Python断言而留下未封存目录，保留并用独立裁决目录证明`write_attempted=0`、maintenance null和外部资源归属；后续断言必须显式进入统一seal。只有用户确认该模型可停止/删除且GPU/runtime重新为空后，才允许全新attempt执行D314 | maintenance只阻止新调度，不会终止既有Instance；单张RTX 5090已被该vLLM占用约30.9 GiB，继续创建目标资源既违反排他门也可能导致OOM。即时STOP保护外部工作负载，独立裁决区分业务漂移和harness封存缺口，用户所有权确认是扩展操作范围前的必要授权。 |
| D316 | 106 maintenance屏障顺序修订 | 因Model 12停止后Model 8/Instance 76立即补位，取消“零Instance后才允许enable”的竞态前置条件；经用户同意，在精确保存Instance 76、容器、端口和GPU运行基线后，只对Worker 17执行一次maintenance enable。通过必须证明Worker收敛为maintenance，而Instance 76及其runtime身份、状态和restart count完全不变；本门不得停止模型或操作Docker。成功后先保留外部实例运行和maintenance，再由用户停止Model 8，防止其他replicas 1 Model继续补位 | ready Worker会持续接收队列中的现有模型，逐个停止后再写maintenance无法形成稳定空窗。maintenance按设计只影响新调度，不终止已运行实例，因此先封住调度再释放现有runtime既能消除竞态，也不扩大到外部模型生命周期。精确前后身份比较保证Server实现若错误影响既有任务会立即被发现。用户明确接受该修订。 |
| D317 | 106 Worker 17 maintenance屏障正式结果 | 外部Model 8在attempt 3写入前已停止，故该尝试以零写入STOP；attempt 4在空载即时门通过后只执行一次maintenance enable。CLI响应确认Worker 17从null maintenance变为固定enabled对象，独立GET收敛为state maintenance；Worker身份、标签、端口、进程、health/metrics不变，Instance、Rust runtime、40000段监听和GPU compute均为0。正式结果更新为`ready_for_review`并保留maintenance | 结果证明Rust Server的Worker完整更新接口和Rust CLI maintenance编排在106真实联调环境中可用，且安全屏障没有产生模型或GPU副作用。此前调度竞态由成功屏障关闭；下一门可在不可调度状态下创建并检查唯一pending Model资源，但必须单独冻结和授权。 |

## 2026-11-24 Rust Worker模型路径与启动配置对齐

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D318 | 删除应用层模型根目录约束 | Rust Worker统一删除CLI `--model-root`、YAML `model_roots`和环境变量`GPUSTACK_RS_MODEL_ROOTS`；旧CLI/YAML明确报错。Managed ModelFile、Managed planner、Worker文件API和Lab接受进程可见的现存绝对路径，解析symlink后使用canonical path。继续保留相对路径与`..`拒绝、存在/类型、分片完整性、大小溢出、配置文件白名单与上限、GPU门和vLLM只读mount。容器化时由部署者把计划使用的路径映射到Worker容器内同一绝对路径，Worker不自动挂载宿主机根目录 | 原Python Worker不要求模型路径属于应用层allowlist；90上宿主机进程使用`/opt/models/Qwen--Qwen3.8-27B-FP8`时，Rust专属根目录检查造成不兼容失败。统一四条路径消除Lab/Managed/API分歧，并把安全边界放回操作系统权限、容器可见性和具体文件读取白名单。该决策只改变路径准入，不放宽模型状态机、Docker ownership或GPU隔离。用户审阅详细计划后接受执行。 |
| D319 | Managed常用vLLM参数兼容 | Managed参数解析器新增`--kv-cache-dtype`、`--max-num-seqs`和`--enable-prefix-caching`。KV cache dtype只接受`auto`、`fp8`及三个明确FP8变体；最大序列数必须为正整数；prefix caching必须是无值开关。三者通过`VllmExtraArg`形成独立argv并进入spec hash，继续拒绝未知参数以及可覆盖模型路径、监听地址、端口、GPU、凭据或TLS边界的参数。90真实实例91使用`fp8`、1和prefix caching后从error进入starting/running，并通过Worker推理代理返回HTTP 200和`OK` | Python Worker会把用户vLLM参数传给后端，而Rust R1此前的最小allowlist使Server生成的正常模型在路径修复后停于`unsupported backend parameter --kv-cache-dtype`。只增加本次真实输入所需且可结构化校验的三项，既恢复原版常用部署能力，又不把任意后端参数提升为可信输入。真实容器命令、单GPU隔离和推理结果证明参数不仅被接受，也确实传入vLLM。 |
| D320 | vLLM参数分层解析与安全透传 | Rust只结构化解析影响Worker资源契约或已有稳定配置面的参数，包括TP、最大模型长度、显存比例、dtype、remote code、eager以及D319三项；继续验证数量、范围、GPU assignment和重复项。其余合法`--flag`按Python Worker的拼接argv语义保序透传，支持空格/等号形式、重复参数、多值、引号、行继续符和内联JSON，不维护易漂移的vLLM全量allowlist。模型路径、监听地址/端口、served name、并行/设备所有权、下载目录、凭据、TLS和`--config`及其下划线别名进入保护列表，禁止透传覆盖。畸形引用、NUL、孤立值和无效flag继续fail closed；最终业务值域由固定Runner中的vLLM解析 | vLLM参数面随版本快速变化，原Python Worker本质上把用户参数传给后端；Rust逐项追赶会持续把合法Server输入误判为不支持。分层方案保留Worker必须拥有的调度、安全和可复现边界，同时恢复与Python Worker一致的扩展能力。空`extra_argv`不序列化，确保既有实例spec hash不因数据结构升级而漂移。用户审阅并接受该方案；产品提交`c0ee0c1a`及90无重建接管验证支持实现。 |

## 2026-11-24 M8-EMB文本embedding横切阶段

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D321 | embedding能力接入统一Worker | 在M8-B前增加M8-EMB.0～EMB.7；公开启动仍只有普通`worker run`，不恢复任何历史模式参数，也不增加daemon、supervisor或全局readiness分支。Model使用`categories=["embedding"]`；Worker在同一推理router和runtime registry中代理`POST /v1/embeddings`；CLI使用Server托管链提供`model deploy --category embedding`和非流式`inference embeddings`。首版只支持vLLM文本embedding，明确排除rerank、私有pooling、多模态/稀疏向量、跨Worker、embedding Lab和其他后端 | Python GPUStack已由通用OpenAI路由暴露`/v1/embeddings`并按embedding category选择语义健康端点，而Rust Worker、client和CLI尚未覆盖。横切现有控制面和数据面能保持正式Server调度、认证和路由语义，避免为演示创建第二套Worker或直连实例流程。用户审阅完整计划后明确接受。 |
| D322 | pooling参数与最新HEAD对齐 | `--runner=pooling`复用D320已验收的安全`extra_argv`层，必须保序进入WorkloadSpec、spec hash、manifest和最终命令，并补embedding专用正反测试；不新增专用allowlist、重复VllmOptions字段或embedding runtime。只有冻结Runner的真实证据证明需要其他参数时才另行修订 | 用户接受计划后复核最新HEAD `981594fa`，确认`c0ee0c1a`已在原计划审计基线之后完成通用参数透传。继续按旧计划扩展专用解析器会重复机制并违背D320；这项修订只更新局部实现方法，不改变embedding范围、公开接口、验证环境或验收标准。 |
| D323 | category与vLLM runner解耦 | `model deploy`增加独立`--runner auto|pooling`。默认auto且不向Server请求加入runner参数；显式pooling才生成`--runner=pooling`并走D320 `extra_argv`。`--category embedding`只写Model categories，不能隐式选择runner；正式模型在预检时明确冻结auto或pooling。EMB.2验证默认请求不漂移、pooling参数贯穿spec hash/manifest/最终命令以及其他值被Clap拒绝 | category由GPUStack控制面消费，runner由vLLM运行时消费；原catalog中既有显式pooling模型，也有依赖vLLM自动识别的embedding模型。把二者绑定会隐藏重要运行输入并可能对无需显式runner的模型过度配置。用户在EMB.1报告后询问并明确接受该修订。 |

## 2026-11-25 vLLM参数安全透传阶段验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D324 | vLLM参数安全透传阶段验收 | 用户审阅D320实现范围、保护边界、离线质量门、90上Instance 95无重建接管、推理、清理和证据封存结果后明确接受。产品提交`c0ee0c1a`和治理提交`981594fa`支持验收，本阶段更新为`accepted`。真实新通用参数的端到端样本作为未来增量证据，不阻塞本次验收；M8容器化继续暂停，不由本次接受自动启动 | 已有证据证明解析与命令构造契约、旧manifest兼容以及运行中vLLM无重建升级；用户接受使阶段可以正式收口。把未来样本和容器化保留为独立工作，避免将尚未执行的证据或阶段权限混入当前结论。 |

## 2026-11-25 M8-EMB.6 Python Server兼容门冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D325 | embedding真实兼容门与106 workload维护边界 | 固定`BAAI/bge-small-zh-v1.5` revision `7999e1d3359715c523056ef9478215996d62a620`、512维CLS pooling、固定Runner digest和GPU0。先独立完成模型/工具准备，再分别授权凭据与只读preflight、正式维护窗口、审阅与凭据退役。正式窗口不删除106的Model、Instance或原容器：先封存原Worker进程、二进制、NUL argv及容器身份，启用maintenance后精确停止原Worker并只停止原容器；实验结束清除唯一Python Server资源，再原样启动原容器和原Worker并恢复窗口前maintenance。GPU1只观察，禁止进入DeviceRequest或生命周期操作 | 现场GPU0已被连接106的统一Rust Worker及Instance 95占用，直接启动第二个vLLM会破坏排他和显存边界；删除控制面对象又会扩大恢复风险。分段授权把无副作用准备、凭据、控制面写入和真实GPU窗口隔开，精确identity、watchdog、cleanup及独立post-audit保证失败时可归因且可恢复。用户接受完整方案，并只授权EMB.6A准备阶段。 |
| D326 | EMB.6迁移到106执行并保留最新Worker | Python兼容目标仍为90既有Server，但Rust Worker、模型和GPU实验迁移到106。106仓库直接更新并在既有target构建，不保留或恢复旧二进制；窗口后以最新二进制复用原token、data和identity恢复Worker 17，并原样恢复Model 21、Instance 87及既有容器。实验使用唯一Worker/端口/目录/Context及106唯一GPU0；旧`m8emb6`脚本保留为历史证据但禁止正式执行，改用106专用工具。正式窗口仍需在只读preflight后单独授权 | 90的GPU持续被其他任务占用，而106已有可精确停止和恢复的Rust Worker模型现场，并能双向访问90 Python Server。分离控制面兼容目标与GPU执行主机可避免操作90外部任务；保留最新Worker符合重写项目的升级目标，恢复稳定的Server/模型身份比恢复旧可执行文件更重要。用户明确接受直接更新最新二进制、实验后恢复原模型实例，并允许连接90 Python Server验证。 |

## 2026-11-25 M8-EMB.6验收与凭据退役

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D327 | M8-EMB.6正式验收与106副本退役 | 接受工具HEAD`668bf92b`的最终正式结果及完整恢复证据，把M8-EMB.6标记为`accepted`。精确删除106实验专用operator token副本、registration token副本、隔离Context和一次性授权输入；保留固定BGE模型、证据链和日常代码维护SSH密钥。因本阶段未新建90 Server API Key，90共享operator及Cluster原始凭据保持不变。下一步只讨论和冻结EMB.7，不自动授权真实操作或M8-B | 正式attempt 4同时满足Server/Worker两条embedding路径、编码与维度、幂等、cleanup、post-audit及原现场恢复。只退役执行主机副本可缩小秘密暴露面，又不会撤销被现有Worker和其他实验共享的90凭据；固定模型与证据保留可避免重复下载并支持复验。用户审阅详细报告后明确接受。 |

## 2026-11-25 M8-EMB.7外部Server开发等待门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D328 | 等待Rust Server新embedding接口完成 | M8-EMB.7停在`waiting_on_rust_server_embedding_interface`。开发期间只保留一次无凭据基线，不把临时404或进程重启判为最终兼容失败；不在Worker仓库实现Server路由，不让CLI直连Worker绕过Server。Rust Server开发方明确提供已部署commit/版本后，重新冻结OpenAPI、认证与路由，再分别讨论无GPU控制面验证和真实BGE端到端门 | 106 Server源码属于独立、当前账号不可读的工作树，且用户确认新`/v1/embeddings`仍在开发。现在继续测试会把移动目标当成产品结果并制造低价值失败；等待明确构建身份后重测，能保持问题归属清晰，也避免提前准备凭据或扰动现有Worker、模型和GPU现场。 |

## 2026-11-25 M8-EMB.7新接口测试裁决

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D329 | 非阻塞接口差异与最终链停止门 | 按用户决定，不以embedding未进入OpenAPI和无凭据不存在模型返回404阻断本次功能测试；两项仍记录为Rust Server差异。现成Worker 24模型只验证Server新接口功能，最终验收仍必须是Rust CLI→Rust Server→Worker 17→vLLM。唯一Model 23在字段正确但长期没有Instance时判`STOP/server_did_not_create_model_instance`，精确删除并恢复现场；禁止手工创建Instance或Worker直连绕过，等待Rust Server副本控制器修复 | 现成模型的float/base64、双输入和重复请求已证明新路由可用，但不能替代目标Rust Worker链。Model 23在Server持久化后始终没有Instance，失败发生在Worker、Docker和GPU之前；绕过副本控制器会破坏Server托管验收含义。精确cleanup保住原Qwen并给开发方留下单一、可复现的控制面问题。 |

## 2026-11-26 M8-EMB.7租户可见性归因修正

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D330 | 撤销D329的副本控制器归因 | D329的安全停止、禁止绕过和精确cleanup仍有效，但`STOP/server_did_not_create_model_instance`结论由本决策取代。Model 23历史结果改记为`inconclusive_due_to_tenant_visibility`；副本控制器已由隔离普通/embedding测试、现场数据对账、线上Model 24/Instance 111及项目Model 25/Instance 112验证。确认问题是Model/Instance使用Cluster owner 1，而管理Key list/watch使用个人principal 4，导致实例在数据库存在但Key不可见。`page=-1`不取消权限过滤 | Model 23没有保留数据库快照或Server日志，不能用Key的可见列表反推数据库不存在实例。Model 25复验同时观测到数据库Instance 112和Key列表0，直接证明假阴性。归因修正避免继续修改正常副本控制器，也把修复范围收敛为创建、list和watch的统一TenantContext。 |
| D331 | M8-EMB.7最终运行采用隔离维护窗口 | 最终运行复用M8-EMB.6-106的精确进程/容器封存、maintenance屏障、隔离Worker、一次性授权、watchdog和幂等cleanup；只停止、不删除原Worker 17对应进程和Instance 87容器，实验结束恢复同一Model/Instance/容器、原maintenance和Qwen健康。106当前仍是修复前旧Server进程，阶段先保持`waiting_on_rust_server_visibility_fix_deployment`；新进程通过无GPUlist/watch门后才进入`ready_for_isolated_maintenance_authorization` | Model 25已经到达Worker，真实运行阻断是原Qwen占用GPU0并触发Worker的计算进程排他保护；同时旧进程上的管理Key仍看不到实例。显存比例0.1不是共享GPU授权。先验证新Server权限语义、再申请隔离窗口，能避免为了一个仍不可观察的控制面结果中断原Qwen；任何实际停止操作仍须用户另行明确授权。 |

## 2026-11-26 M8-EMB.7修复后组织授权门

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D332 | 新Server拒绝平台管理Key选择Default Cluster | M8-EMB.7改为`waiting_on_rust_server_admin_cluster_authorization`，不通过数据库手工membership、Cluster registration token或Worker SYSTEM token绕过。Server端须明确采用平台admin跨组织管理、Default ORG membership或显式cluster_access之一；同一管理Key必须先通过Model创建、Instance list/watch和CLI status，之后才能申请GPU维护窗口 | 修复后PID 1186032把Key 32创建请求以“selected cluster does not belong to current organization”拒绝。Default Cluster owner为ORG 1，Key owner为admin USER 4，membership和cluster_access均为空。两个SYSTEM类token读取ModelInstance又返回401，不能代表平台操作员。直接改库会掩盖初始化/授权缺陷，也不能证明正式API语义。 |
| D333 | M8-EMB.7管理员session临时绕过 | 接受用户要求，在D332修复前使用短期管理员Web session继续Worker/embedding运行时诊断。session cookie和可选Bearer JWT只保存在106的0600单链接文件；先验证cookie和Bearer分别对Model/ModelInstance的授权，再选择HTTP或CLI路径。绕过不得修改数据库membership/access，不得重分类API Key门，结束后必须删除session材料 | 管理session是开发者已确认的无租户限制管理员路径，可把Server授权缺陷与Worker/runtime测试解耦。先探测Bearer兼容可以避免错误假设CLI接受session JWT；无论使用哪条路径，M8-EMB.7仍保持未正式通过，确保临时绕过不掩盖平台API Key缺陷。 |
| D334 | M8-EMB.7 cookie诊断运行协议 | 管理员cookie访问Model和ModelInstance均为200、同session的Bearer JWT均为401，因此控制面只使用受保护cookie HTTP工具，不创建session JWT CLI Context。真实诊断复用M8-EMB.6-106的精确封存、maintenance、watchdog、cleanup和post-audit，只替换操作员传输与embedding评分；固定独立Worker、BGE、Runner digest和唯一GPU0。工具通过只读preflight后仍须把精确HEAD和manifest绑定到新的一次性维护授权。即使运行全部通过也只记`diagnostic_pass`，D332和API Key正式兼容保持未通过 | cookie无GPUcreate/list/watch已经证明管理员路径可把Server租户缺陷与Worker运行时解耦，而Bearer 401证明现有Rust CLI不能承载该session。复用已验收的生命周期减少恢复变量；旧M8-EMB.6常量保持默认、M8-EMB.7仅在导入模块中覆盖阶段标签，避免放宽历史授权门。把诊断结论与API Key验收分开，可以推进Worker测试而不掩盖Server安全语义缺陷。 |

## 2026-11-26 M8-EMB.7 Worker诊断与Server兼容门拆分

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D335 | 状态链双结论与精确ModelFile数据库兜底 | 用户同意把M8-EMB.7重命名为Worker embedding诊断：Worker门仍强制`pending→scheduled→initializing→starting→running`有序完整；Server完整兼容门继续要求七状态，只允许把已确认缺失的`analyzing/downloading`记录为独立Server FAIL，不能用诊断PASS覆盖。cleanup先调用公开ModelFile DELETE；仅在精确返回405时，才允许对`rust-server-db-1/gpustack223`执行单事务兜底，事务必须同时匹配ModelFile ID、Worker ID、cluster 1、owner 1、固定BGE路径，并证明主模型和draft两个关联表均无引用后只删除一行。preflight只读固定数据库容器/表和零既有孤儿，post-audit同时检查API与数据库零残留。任何新GPU窗口仍须最终HEAD只读preflight和绑定manifest的新明确授权 | attempt 1已经证明Worker和vLLM可到running，但Rust Server省略其拥有的两个状态；继续要求七状态会在推理前重复阻断Worker能力诊断，直接放宽又会伪造Server兼容。双结论保持归因和最终标准不变。Rust Server同时缺少ModelFile DELETE并会留下孤儿元数据；严格API优先、405专用、引用为零和精确单行事务把已授权的数据库补救限制为可审计恢复机制，而不是一般数据库管理接口。 |

## 2026-11-26 M8-EMB.7软删除名称隔离

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D336 | attempt 3使用全新Model名称并扩展preflight | attempt 2保持`FAIL/model_create_http_409`且不计入Worker运行时评分。后续实验Model固定改名为`m8emb7-bge-small-zh-106-attempt3`；preflight除API不可见性外，必须直接只读数据库并要求该名称在活动和软删除Model行中的总计数为0。不得硬删除历史软删除Model 28来迁就测试，也不得把409归因给Worker | 数据库确认Model 28软删除后仍保留原实验名称，API list不可见但唯一约束使同名POST返回409。此次失败发生在新Model持久化、vLLM和推理之前，cleanup与独立post-audit完整通过。使用新名称并让preflight覆盖软删除行可以消除harness身份冲突，同时保留历史证据和Server软删除语义。 |

## 2026-11-26 M8-EMB.7容器参数表示兼容

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D337 | 容器命令参数按语义解析 | runtime身份门对有值参数同时接受唯一的`--option=value`与`--option value`表示，但目标值不变：runner必须恰好为`pooling`，max-model-len必须恰好为`512`；缺失、空值、重复或不同值仍失败。容器inspect必须在参数断言前写入证据 | attempt 3的真实容器命令包含`--max-model-len 512`，工具只接受等号形式而产生假失败。Docker argv的两种形式对vLLM语义等价；解析后仍要求唯一精确值不会放宽产品门。提前封存inspect保证未来参数差异可直接归因。 |

| D338 | 每次正式重试使用全新Model名称 | Rust Server保留软删除Model且名称唯一，因此每次正式重试必须在代码中冻结全新名称并由preflight同时验证活动及软删除同名行总数为0；当前attempt 4固定为`m8emb7-bge-small-zh-106-attempt4`。不得复用旧名或硬删除历史软删除行 | attempt 2已证明API不可见不等于数据库名称可复用；attempt 3正常cleanup又产生新的软删除Model 29。逐次固定名称保持历史证据并让授权、源码和资源身份可追踪。 |

## 2026-11-26 M8-EMB.7 Worker诊断正式结果

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D339 | attempt 4双结论裁决 | attempt 4技术结果进入`ready_for_review`：Worker embedding诊断PASS，覆盖核心五状态、固定pooling容器/GPU0、Server float/base64、Worker直连和三次幂等；Rust Server完整七状态契约继续FAIL，明确缺少`analyzing/downloading`。不得把前一结论用于宣称Server状态机、API Key或多租户正式兼容。cleanup、精确数据库兜底和独立post-audit均须作为Worker诊断PASS的组成部分 | D335预先冻结了双结论解释，attempt 4证据满足全部Worker诊断门且完整恢复现场，同时再次稳定复现Server拥有状态缺失。分别报告可以确认Worker能力而不改写已知Server缺陷。用户审阅详细报告并退役管理员session材料后，才把M8-EMB.7诊断标记为`accepted`。 |

| D340 | M8-EMB.7 Worker诊断验收与session退役 | 用户审阅attempt 4详细报告后确认没有问题，Worker embedding诊断由`ready_for_review`更新为`accepted`。管理员session先调用`POST /auth/logout`并把清除响应写回受保护cookie jar，同一cookie访问Model list由200变401后删除文件；可选Bearer token和一次性授权均不存在。Rust Server完整状态契约、API Key和多租户兼容仍保持FAIL/开放，不因诊断验收关闭 | logout接口通过响应清除客户端cookie；写回jar后再验证401可证明本地会话材料已失效。凭据退役、独立清单校验和五端点健康复核闭合了诊断生命周期，同时保留双结论边界。 |

## 2026-12-01 M8-ACC多加速卡范围与Runner行为冻结

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D341 | R1多加速卡范围修订 | 在M8-B前插入M8-ACC，保留NVIDIA CUDA/A100全部既有证据并增加海光DCU/DTK x86_64与昇腾910B3/CANN arm64。每种后端分别报告可发现、可调度、可运行；国产卡首期只做单Worker、单一后端、单设备vLLM。通用AMD ROCm、其他国产厂商、Kubernetes、跨Worker和混合后端实例继续排除 | 三台主机已通过Tailscale建立控制面连通，用户要求继续纳管海光和昇腾。分级能力和独立证据避免把设备枚举误报为完整推理支持，也不改写原NVIDIA结论。本决策显式修订D003和原R1非目标。 |
| D342 | 加速卡Provider架构 | Worker拆分`AcceleratorProvider`、`AcceleratorRegistry`、`ContainerInjector`和`RunnerCompatibility/Resolver`。设备模型区分逻辑index、稳定物理ID、运行时ID和容器注入ID；compute capability及温度、功耗等厂商字段均按能力可选。一个workload只能使用同一accelerator backend | 当前NVML、`GPU-` UUID和NVIDIA DeviceRequest假设横跨资源、planner与runtime，单加命令解析不能形成可运行支持。统一抽象先保持CUDA回归，再按Provider隔离厂商差异。 |
| D343 | 厂商探测与原生边界 | 生产实现不依赖Python subprocess或PyO3；允许Provider隔离层动态加载厂商管理SDK并把`unsafe`/FFI限制在适配边界。`npu-smi`等CLI解析只用于只读诊断、环境盘点和早期oracle，不作为稳定生产契约 | 厂商管理库是可靠身份、指标和运行时信息的权威接口；完全禁止FFI会迫使生产代码依赖易漂移的命令文本。本决策窄化修订D007，同时保留Rust独立部署目标。 |
| D344 | Server与Worker职责 | Server继续拥有模型规格、显式镜像覆盖、调度位置、设备类型约束和期望生命周期；Worker拥有真实硬件/运行时检测、最终Runner解析、镜像拉取与digest固定、容器注入和运行状态。注册兼容仍只校验`version`，设备/Runner兼容属于调度与启动门，不重新引入git commit身份校验 | 同一模型可能落到CUDA、DTK或CANN以及amd64/arm64，只有目标Worker知道实时运行时和平台。Server必须防止混合后端调度，但不能用全局Model镜像替各节点推导最终Runner。 |
| D345 | Runner选择对齐Python v2.2.3 | 以部署基线commit`1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`和`gpustack-runner==0.1.27.post4`为行为oracle。选择优先级固定为显式`Model.image_name`、推理后端版本配置、Worker按backend/variant/runtime/service version/platform查询catalog、无候选硬失败。Rust使用版本化catalog数据和原生算法，不执行Python；catalog标签经registry规则解析并在`if-missing`拉取后inspect为不可变digest，实际容器及本地manifest使用digest。`model deploy --image`改为可选，Lab暂时保留显式镜像 | 当前Rust只接受CLI/Server显式digest且只inspect本地镜像，与原Worker自动选择和拉取不一致。直接复现原优先级和匹配规则可以支持CUDA/DTK/CANN并保持兼容；本地digest固定增强可复现性而不改变外部选择语义。本决策取代D006作为当前Runner规则，并扩展D005。 |
| D346 | M8-ACC阶段与真实操作边界 | M8-ACC按设计冻结、通用抽象/NVIDIA回归、双厂商只读Provider、Server调度干跑、无模型容器注入、两个独立单设备vLLM、三后端回归、多架构容器化顺序推进。先在宿主机进程验证硬件支持，再处理Worker容器化；第一种端到端国产后端在只读盘点后按镜像、注入、空闲设备证据选择。每次容器或设备操作仍需独立授权和现场空闲复核 | 海光为x86_64、昇腾为arm64，若同时引入硬件后端和Worker容器架构会难以归因。分阶段和按证据选择首个后端可降低变量；网络互通不构成GPU/NPU使用授权。 |
| D347 | M8-ACC.1分段与统一盘点语义 | M8-ACC.1A先实现`AcceleratorProvider`、`AcceleratorRegistry`、通用设备快照和单一NVIDIA Provider；Worker资源上报与Managed运行时共享同一registry，独立Lab进程复用同一Provider实现。设备占用固定为`Idle/Busy/Unknown`，Managed与Lab对`Unknown`失败关闭；现有Server `GpuDeviceInfo`、WorkloadSpec、Docker NVIDIA DeviceRequest、spec hash和ownership标签保持不变。ContainerInjector与RunnerResolver留到M8-ACC.1B，不能用1A结果宣称国产卡可发现或可运行 | 先消除资源、Managed和Lab三套NVML实现，可在不改变线协议和容器语义的前提下建立厂商扩展边界。占用查询不确定时阻止部署能避免错误共享设备；把Injector与Runner解析留作独立增量可缩小CUDA回归面。用户审阅范围后明确接受。 |
| D348 | M8-ACC.1B容器注入与Runner解析边界 | `ContainerInjector`只能生成设备请求、`/dev`映射、环境变量、挂载和可选容器runtime，不能修改镜像、命令、网络、标签或privileged；registry拒绝空选择、重复设备、混合backend和未知backend。NVIDIA实现继续生成完全相同的UUID DeviceRequest。`RunnerResolver`把选择与镜像物化分开，本阶段只实现显式不可变digest候选并携带backend、runtime、service和真实宿主平台输入，不引入catalog、拉取或标签解析。现有`WorkloadSpecV2`继续解释为CUDA兼容格式，其序列化和spec hash不得变化；非NVIDIA线协议留到后续独立门 | 把厂商差异限制在白名单计划可防止Provider取得任意Docker权限；把Runner选择与inspect、pull和digest固定分层，可逐步对齐Python oracle而不扩大本次回归面。保持V2二进制身份稳定可让既有Managed恢复、ownership和characterization证据继续有效，同时避免用CUDA字段伪装国产卡。用户接受设计后实施。 |
| D349 | M8-ACC.2海光优先与ROCm SMI边界 | 昇腾主机暂时不可连接时不阻塞海光子门；M8-ACC.2拆为海光`implemented_and_verified`和昇腾`waiting_for_connectivity`，总阶段仍未完成。海光Provider通过独立内部crate动态加载HYHAL提供的`librocm_smi64.so`，只封装设备身份、BDF、显存、利用率、温度、计算单元和进程占用所需的最小ROCm SMI ABI；`unsafe`只允许出现在私有FFI模块，生产路径不解析`hy-smi`文本。Provider注册backend=`dtk`并保持Python v2.2.3的`GPU-{unique_id_hex}`稳定身份；进程快照失败时占用状态为`Unknown`而非空闲。此子门只证明`discoverable`，不实现Server调度、DTK容器注入、Runner选择或vLLM | 海光节点已经具备可动态加载的管理库，而昇腾连接属于独立外部前置条件。按厂商拆分可继续安全推进且不伪造双厂商完成状态；最小FFI和失败关闭语义避免把厂商CLI格式或不稳定进程查询变成生产契约。真实Z100L主机与`hy-smi`逐字段一致，足以接受设备发现，但不能提升为`schedulable`或`runnable`。 |
| D350 | M8-ACC.3H CLI设备类型绑定 | `model deploy`保留本地参数先校验，再解析唯一Worker；随后只从Server返回的该Worker `status.gpu_devices`读取所选index的`type`，生成`resolved-worker-name:type:index`。每个index必须恰好匹配一个设备，类型必须有效且本次选择只能包含一种backend；缺失、重复、非法或混合类型都在创建Model前失败。CLI不再硬编码`cuda`，也不从主机本地探测或用户输入猜测backend | CLI运行在操作端，可能不位于目标Worker主机；Server保存的Worker设备清单是本次显式Worker选择可用的控制面事实。两阶段构造保留参数错误不访问网络的既有行为，并让CUDA、DTK和后续CANN共享同一selector语义。离线请求构造通过只证明客户端门，不能替代Rust Server真实调度干跑或提升海光为`schedulable`。 |
| D351 | M8-ACC.3H海光调度干跑裁决 | 接受Rust Server `v2.2.3` commit `3438a8e`上的隔离synthetic干跑作为海光`schedulable`证据：唯一临时Cluster/Worker上报一张无CUDA compute capability的`dtk`设备；Worker详情、GPU设备API和`vLLM 0.8.5` backend catalog均保持DTK；显式`worker:dtk:0`的Model evaluation必须返回compatible及该Cluster资源声明。干跑不得创建Model/Instance、Worker进程或容器，结束后按Worker、Cluster逆序删除并恢复基线。该结论不等于真实海光容器注入或vLLM运行 | M8-ACC.2H已经用真实Z100L证明Worker可发现设备，本门独立验证Rust Server能保存、筛选并调度同一backend，符合预先冻结的Server干跑门。synthetic资源把调度逻辑与Docker、镜像和设备占用隔离，成功后只把海光从`discoverable`提升到`schedulable`；`runnable`仍须后续真实设备注入和推理证据。 |
| D352 | M8-ACC.4H海光直接设备注入边界 | 以GPUStack v2.2.3的`gpustack-runtime==0.2.1`海光CDI行为为语义oracle，但不要求宿主机预装CDI。Rust Worker按实时`HygonProvider`快照精确解析唯一DTK选择，并只映射公共`/dev/kfd`、`/dev/mkfd`与所选卡的一对`/dev/dri/cardN`、`/dev/dri/renderDN`；设置`HYGON_VISIBLE_DEVICES=void`、`seccomp=unconfined`和`label=disable`，不切换runtime、不映射整个`/dev/dri`、不使用`privileged`。设备缺失、非字符设备、身份不一致、不完整节点或多卡选择均失败关闭。`WorkloadSpecV2`继续保持CUDA契约，非CUDA Managed线协议留到M8-ACC.5独立门 | 海光主机只有默认`runc`且没有CDI spec目录，SELinux为Enforcing；直接映射与Python runtime生成的CDI设备集合等价，并兼容该主机已有的厂商容器安全选项。把解析绑定实时inventory并限制为单卡，可避免陈旧调度身份或宽泛设备映射越权；保持V2不变则不影响既有CUDA序列化、spec hash和恢复证据。离线实现通过只能证明注入计划正确，不能提升海光为`runnable`。 |
| D353 | 106管理Key 437保留边界 | 按用户最新决定保留M8-ACC.3H创建的短期平台管理Key ID 437及106上的受保护密钥文件，供后续控制面工作按需复用；本决定取代D351执行记录中的“用户审阅后立即删除”计划。密钥不得写入Git、日志或聊天，不构成任何后续Server写入、容器、模型或设备操作授权；使用前仍须核对有效期、权限、文件保护和当前阶段授权 | 用户明确要求暂不删除该Key。把“凭据仍存在”与“允许执行某项操作”分离，可以保留后续联调便利，同时防止历史凭据被误当作跨阶段授权。 |
| D354 | M8-ACC.4H海光驱动包只读注入修订 | D352的精确设备映射继续保持不变，同时海光Injector增加唯一只读挂载`/usr/local/hyhal:/opt/hyhal:ro`，并在创建容器前要求宿主源路径存在且为目录。不得改为映射整个`/dev/dri`、privileged、其他runtime或可写驱动目录。诊断readiness只验证镜像可加载宿主DTK、HIP版本可读且`torch.cuda.device_count()==1`，不调用会触发更深设备初始化的名称查询；等待上限为60秒并在失败中保留有界日志。此门通过只证明真实单DCU容器注入，不等于vLLM或模型`runnable` | Python `gpustack-runtime`海光CDI只生成设备节点和环境变量，但真实可工作的厂商容器还依赖Runner/部署层注入宿主HYHAL。attempt 2在精确设备映射下因`librocm_smi64.so.2`缺失退出；历史工作容器和宿主目录共同确认唯一缺失契约。只读挂载后分阶段探测得到HIP 6.3和单设备枚举，正式Rust DockerRuntime诊断通过且DCU1不可见。该修订补齐驱动用户态库而不扩大设备或容器权限。 |
| D355 | M8-ACC.5H非CUDA工作负载身份与正式Runner候选 | CUDA工作负载继续使用schema v2，序列化时省略默认`accelerator_backend=cuda`并保持既有spec hash；非CUDA工作负载使用schema v3并显式保存规范化backend，首期只允许单设备及TP=1。Managed与Lab必须从统一Provider库存保留backend，混合backend、同一host index跨backend歧义、未知占用和非规范backend全部失败关闭。海光正式候选固定为DTK 26.04、`quay.io/gpustack/runner:dtk26.04-vllm0.18.1`的linux/amd64 manifest digest `sha256:e0901159d230171a3091531e35ac7918462ed9c86a895425bf1f92ce50bdd2d4`，模型固定为主机已有`/data/models/gpupilot-qwen25-05b`；主Docker根目录空间不足时使用`/data`上的隔离临时Docker data-root/socket，禁止删除或复用主daemon的未知镜像、容器和数据。Runner自动catalog选择仍按D345作为后续独立实现，不用显式候选的成功替代 | 原schema v2把所有选择硬编码为CUDA，导致Server虽能调度DTK，Worker仍会生成NVIDIA注入选择；增加版本化backend身份可以打通Provider到Injector，同时让旧CUDA manifest可继续恢复。只读盘点确认海光宿主为DTK 26.04，固定`gpustack-runner==0.1.27.post4`官方catalog仅为该运行时列出vLLM 0.18.1；候选manifest为linux/amd64。主Docker根分区只有约17 GiB可用而候选压缩层约8.28 GiB，隔离data-root避免清理不属于本实验的22个停止容器和既有镜像。 |
| D356 | M8-ACC.5H正式编排与授权边界 | 正式工具运行在106，只通过受保护management Key和海光SSH Key控制唯一实验。preflight必须构建并冻结最终HEAD的`gpustack-rs`、模型逐文件哈希、Runner amd64 digest、Server名称零冲突、主Docker全量清单、保留目录/端口和两张DCU空闲；授权文件以0600单链接绑定HEAD、preflight manifest、固定stage和nonce。正式执行只在`/data/gpustack-rust-worker/m8acc5h`与`/run/gpustack-rust-m8acc5h`启动独立dockerd，按digest pull，创建唯一Cluster/Worker/Model并只选择`dtk:0`。通过门要求Worker五状态、schema v3/backend、精确四设备节点、只读HYHAL、非privileged、Server/Worker推理、日志和三次幂等；finally、watchdog和独立post-audit必须按记录ID逆序删除资源、停止精确PID、删除三个固定目录并证明主Docker清单未变。任何preflight通过都不自动授权真实运行 | 海光主Docker含未知用户资源且根盘不足，控制面又需要临时Cluster token和可恢复的多阶段生命周期。把二进制、外部输入、唯一资源和清理身份全部封入同一证据链，可以在慢Tailscale和长镜像pull下安全失败；把授权与最终代码/证据逐值绑定，可防止修改执行器后误用旧批准。用户已接受先完成工具和只读预检、真实操作另行授权的推进方式。 |
| D357 | 主Docker快照按语义规范化 | preflight和post-audit继续冻结主daemon全部容器与镜像，但在比较前解析Docker CLI逐行JSON；以ID排序记录、以JSON key排序字段，并对`Labels`、`Mounts`、`Networks`和`Ports`这些无序集合排序。缺少分区、重复分区、缺失ID或重复ID全部失败关闭。旧的原始文本基线不得与新实现混用，修复后必须用最终HEAD重跑preflight | formal attempt 1在任何资源写入前因SSH超时停止，恢复连接后的审计显示22个容器和3个镜像的全部语义字段完全相同，但Docker CLI改变了多个逗号集合的呈现顺序，导致逐字节比较假失败。规范化只消除无意义顺序噪声，不忽略增删记录、ID、状态、命令、挂载内容或镜像属性变化；回归测试固定同一语义必须产生相同快照。 |
| D358 | 海光硬NAT下的正式SSH稳定窗口 | 106和海光继续使用Tailscale地址，但正式编排先建立唯一调用用户所有的OpenSSH control master；连接建立最多重试5次、每次只尝试一次握手且间隔15秒。开始任何Server或海光写入前，必须在同一master上完成5个间隔30秒的只读样本，每个样本同时验证海光hostname和海光反向访问Rust Server health 200，形成120秒稳定窗口。正式远端命令执行前必须确认master仍可用；业务写命令本身永不自动重试。preflight、cleanup和post-audit分别建立或复用同一固定socket并在封存前精确关闭，socket父目录、类型和属主不匹配时失败关闭。长期仍优先由网络侧把海光NAT改为固定UDP映射，无法改网关时部署稳定Peer Relay | 现场`netcheck`显示106为`MappingVariesByDestIP=false`，海光为`true`，两端`PortMapping`均为空；历史连接只经跨区域DERP且重启`tailscaled`只能临时恢复TCP。单次preflight成功不能证明几分钟后的握手仍可用。连接阶段的有限重试和两分钟稳定样本能过滤瞬时DERP故障，control master减少重复NAT/DERP握手；不重试业务写命令则避免响应丢失后重复创建资源。该加固改变执行器HEAD，旧preflight和formal授权不得复用。 |
| D359 | 海光formal使用release Worker和哈希后原子发布 | M8-ACC.5H preflight改为locked/offline构建`target/release/gpustack-rs`并冻结其版本、SHA-256和动态依赖。formal只把该release工件以SSH压缩复制到保留目录内的隐藏临时文件，传输预算固定600秒；随后在海光端验证临时文件为非symlink普通文件且SHA-256等于preflight值，成功后才`chmod 0755`并原子改名。任何传输、哈希或改名失败都不得发布Worker，业务复制不自动重试，由cleanup删除保留目录。旧debug二进制和旧preflight不得继续用于授权 | attempt 2的120秒SSH稳定窗口和Cluster创建均成功，但190,817,488字节debug二进制在复制时出现`lost connection`，Worker/Model/容器尚未创建。独立诊断中同一master传输原始工件420秒仍未完成；启用压缩后600秒仍触发诊断上限，master始终健康，说明DERP吞吐而非SSH身份或SFTP能力是主要约束。相同提交的release工件只需20.75秒构建且为19,458,752字节。改用生产型release工件、临时路径和哈希后发布，同时降低链路暴露时间并确保部分文件永不成为可执行Worker。 |
| D360 | Rust Server离线时formal与恢复审计一律失败关闭 | 正式稳定窗口中的任一样本只要海光反向访问Rust Server不是HTTP 200，就必须在任何Cluster、目录、Worker、Docker或Model写入前停止。即使runtime state没有资源ID且主cleanup通过，只要Server离线使兜底cleanup或独立post-audit无法核对API资源零残留，本次formal仍为FAIL且恢复状态不得标记PASS；授权必须退役。先确认Server归属并恢复原部署，再在新的治理HEAD运行全新只读preflight和独立恢复审计，后续formal仍需新授权 | attempt 3第一个稳定样本正确识别海光hostname，但Rust Server health为000且10秒超时；随后106本机18091也拒绝连接，`gpustack-server`进程不存在。执行器未产生任何资源ID，主cleanup通过，但watchdog cleanup和post-audit均因Server拒绝连接失败。该现象与release Worker复制修复无关，也不能仅凭“没有执行写入”跳过控制面零残留验证。 |
| D361 | 海光formal改用物理SSH反向Server隧道 | M8-ACC.5H不再依赖不稳定的Tailscale DERP链路。106以既有受保护密钥连接`root@192.168.10.15`，唯一SSH master必须使用`ExitOnForwardFailure`并建立远端loopback转发`127.0.0.1:28091 -> 106 127.0.0.1:18091`。海光Worker的Server URL固定为`http://127.0.0.1:28091/`，但Worker身份保持真实`192.168.10.15`和`enp1s0`；106直接访问Worker API/metrics的22150/22151。preflight要求转发端口唯一监听并完成Server health，正式120秒稳定窗继续复用同一master；关闭master即撤销转发。不得把Worker伪装为106或loopback地址，也不依赖本机常驻进程 | 关闭Tailscale后106可到达海光物理地址，但海光不能直接到达106；本机虽可中继，依赖桌面会话不适合正式watchdog。106主动建立SSH时，远端端口转发可以在同一受保护长连接中承载反向控制面。诊断证明106物理SSH成功、DCU经28091连续三次访问Server均为200，关闭master后端口归零；106直连DCU 22150/22151的临时HTTP探针均为200，精确清理后监听、进程和目录归零。 |
| D362 | 物理SSH隧道改用Unix Socket和受控回环代理 | D361的物理SSH、Worker真实身份和106直连Worker方向保持不变，但直接TCP `-R`被本决策取代。SSH master只允许建立`/run/gpustack-m8acc5h-server-forward.sock -> 106 127.0.0.1:18091`，远端Socket必须为root所有、0600、单链接且在`/proc/net/unix`恰好一个监听；preflight和120秒稳定窗直接用`curl --unix-socket`并要求28091零TCP监听。正式流程在启动Worker前才复制哈希固定的Python字节流代理，代理硬编码只绑定IPv4 `127.0.0.1:28091`并按精确PID回收；cleanup先停Worker和代理，再安全unlink Socket并关闭master。预先存在的Socket只有在同一身份且不活跃时可删除，其他对象一律失败关闭 | 海光`sshd -T`实际为`gatewayports=yes`。attempt 10虽能经28091访问Server，但请求的`127.0.0.1`远端转发被sshd扩成`0.0.0.0:28091`和`[::]:28091`两个LAN可达监听，违反控制面不暴露约束，不能通过调整监听计数接受。Unix Socket诊断已证明root/0600单链接、Server health 200且无28091 TCP监听；Socket在master退出后需显式安全unlink。受控回环代理保留Worker标准HTTP URL，又把绑定和清理语义从sshd的GatewayPorts配置中解耦。 |
| D363 | 海光formal重试轮换软删除Cluster名称 | formal attempt 4保持`FAIL/create_cluster_http_409`，不计入Worker、Runner、Docker或DCU运行时评分。Rust Server明确返回同名旧Cluster已删除但仍占用名称；下一次把唯一Cluster从`m8acc5h-dtk-cluster-a1`轮换为`m8acc5h-dtk-cluster-a2`，Worker、Model、模型、Runner、DCU0、端口、状态链和成功标准全部不变。不得硬删除Server历史软删除行，也不得复用attempt 4授权或证据；新HEAD必须通过全新preflight后才能请求formal attempt 5授权 | attempt 2曾创建并正常删除a1 Cluster，API list因软删除不可见，attempt 4预检因而通过名称零冲突，但POST仍被数据库唯一约束拒绝。轮换名称与Rust Server现有软删除语义兼容，并保持历史证据；删除历史行或把409当成功会掩盖真实控制面行为。attempt 4的两次cleanup和独立post-audit均PASS，证明本次修订只处理harness身份冲突。 |
| D364 | 海光formal探针与Unix监听判定修正 | formal attempt 5保持`FAIL/start_worker`，不计入Model、vLLM或DCU运行时评分。Worker readiness必须探测其冻结的真实绑定IP，而非固定loopback；Unix转发验证只统计`/proc/net/unix`中带`SO_ACCEPTCON`标志的唯一监听条目，不能把同一路径的已建立连接误计为额外监听。cleanup在Worker已注册但状态文件尚未持久化ID时，可在Cluster、主机、IP、接口、端口和Rust标签全部匹配后恢复唯一ID并精确删除。新工具HEAD必须通过两端self-test、全新preflight和新授权后才能进行下一次formal | attempt 5成功创建Cluster 7、拉取固定Runner并注册ready Worker 423及两张空闲DCU，但执行器用`127.0.0.1`访问只绑定`192.168.10.15`的端点而误判失败；活动代理又让同一Unix路径同时出现监听与连接条目，使两次自动cleanup错误停止。恢复流程按精确PID、ID和名称删除全部资源，独立post-audit为PASS。修正探测地址、监听语义和注册/状态写入竞态可消除harness假失败，同时保持身份冲突时失败关闭。 |
| D365 | formal attempt 6轮换已使用的Cluster与Worker身份 | attempt 5已创建并删除Cluster `m8acc5h-dtk-cluster-a2`与Worker `m8acc5h-dtk-worker-a1`；attempt 6分别固定为`m8acc5h-dtk-cluster-a3`和`m8acc5h-dtk-worker-a2`。Model继续使用未被创建过的`m8acc5h-qwen25-05b-a1`。Runner、模型文件、DCU0、端口、生命周期和验收标准不变。preflight attempt 17虽通过，但因冻结旧身份而不得用于formal授权；新身份必须进入新HEAD和全新preflight | Rust Server软删除会让列表API显示零匹配，但数据库唯一约束仍可能拒绝复用名称；attempt 4已用Cluster a1稳定证明该行为。attempt 5正常恢复又使a2 Cluster与a1 Worker成为历史身份。主动轮换所有已创建资源比等待正式POST返回409更安全，也保留历史证据，不需要硬删除数据库记录。 |
| D366 | attempt 6失败诊断、清理顺序与Runner缓存 | formal attempt 6保持`FAIL/wait_instance`：唯一Instance 123进入starting后，固定Runner容器以exit code 1退出，公开状态只保留了截断的vLLM EngineCore traceback，不能据此猜测最终根因。清理必须先封存Worker、serve和容器日志，再停止精确Worker、隔离daemon与代理，最后删除Model和Server资源；不得再在活动代理存在时先要求28091零监听。隔离daemon改用固定、root所有且不可被其他用户写入的持久data-root，只允许固定Runner digest且启动时要求零容器；缓存命中直接复用，缺失才pull，普通实验清理不得删除缓存。下一次轮换为Cluster a4、Worker a3、Model a2，并重新经过最终HEAD的preflight与独立授权 | attempt 6删除Model后，Worker按权威删除正常清除了`worker-logs/serve`和失败容器，导致完整Python异常在取证前丢失；cleanup又在停止loopback代理前校验28091无监听，使主cleanup与watchdog都停止。授权内恢复已精确停止三个PID、删除Worker 424/Cluster 8并通过独立post-audit。Runner的33.5 GB解压镜像此前位于随实验删除的data-root，重复pull是目录生命周期设计造成的，不是镜像变化。持久专用缓存既不接触主Docker，也不会保留工作负载容器。 |
| D367 | attempt 7 Runner兼容性裁决与Docker namespace清理 | formal attempt 7保持`FAIL/wait_instance`。固定Runner成功命中缓存、完成DTK单卡注入和Qwen2权重加载，但在KV-cache分析的dummy forward执行`vllm_hcu`自定义RMSNorm算子时返回`HIP error: invalid device function`；该digest不再作为下一次formal候选，后续先进入`runner_compatibility_decision_pending`。不能用架构环境变量、禁用算子或设备覆盖变量把本次结果改判为PASS；任何新Runner、HCU/vLLM版本或参数均须作为新冻结输入单独诊断、评审和授权。cleanup允许在三个精确临时根的所有权/规范路径检查后，只对唯一固定`docker-exec/netns/default`执行root/普通文件/`net:[...]`/`nsfs`身份检查和普通`umount`，拒绝其他、歧义、force或lazy unmount，再递归删除固定临时根 | 完整容器日志证明模型加载已结束，异常精确落在`torch.ops.vllm.hcu_rmsnorm_forward_autograd`，因此问题位于Runner/HCU算子兼容层而非Rust Worker调度、设备注入或模型文件。主cleanup和watchdog都只因隔离dockerd遗留的单一`nsfs`挂载在删除目录时收到`EBUSY`；授权内普通解除该精确挂载后，恢复cleanup与独立post-audit均PASS，主Docker、Server资源、端口、进程、缓存和两张DCU全部回到基线。把已验证的精确恢复步骤纳入cleanup可保持失败关闭，同时避免再次人工补救。 |
| D368 | Z100L Runner候选与分级诊断门 | GPUStack现有Runner catalog没有可直接接受的Z100L镜像，D367失败的DTK 0.18.1 digest永久退出本轮候选。首个候选固定为海光机已有的DTK 26.04/vLLM 0.21.0基础镜像ID与RepoDigest，加哈希固定的gfx906 Triton wheel和`sitecustomize.py`；社区输入只作为诊断候选，不声明厂商或GPUStack正式支持。诊断依次要求无卡元数据、DCU0 Torch/Triton、vLLM RMSNorm数值对照、Qwen2.5-0.5B健康/模型发现/三次确定性推理，同时证明DCU1不可见且空闲。所有运行只进入独立dockerd，主Docker只读导出已有镜像；完整finally、watchdog、精确netns清理和独立post-audit恢复。真实运行必须由最终HEAD和preflight manifest绑定的新授权解锁；四级通过后才构建派生Runner并重新进入Managed门 | 当前官方GPUStack catalog只含已失败的DTK vLLM 0.18.1等条目，HYGON-AI公开镜像适用硬件也未列Z100L；仅换tag或设置架构变量不能证明算子ABI兼容。海光机已有的0.21.0镜像和历史gfx906产物提供了无需网络拉取的最小可归因候选，但其社区来源要求把“技术可执行”“可复现派生镜像”和“产品正式支持”拆成三个独立结论。分级门可在模型启动前精确定位失败层，并维持单卡与主Docker隔离。 |
| D369 | Z100L首轮只读preflight与最终HEAD边界 | 治理HEAD`163bb8732edfb22096d28c7e336a727212dc7a7c`上的preflight a1通过，manifest文件SHA-256为`3903b937fecffdd3e39f8917a59ec621f13e975e6b44a4b8b29673845041f1a9`。镜像ID与RepoDigest、wheel和补丁哈希、999,602,609字节/10文件模型、四个DCU0设备节点、主Docker身份、目标进程/端口零占用和两张DCU空闲均通过。记录本结果会改变HEAD，因此a1只证明工具和环境准备，不得用于真实诊断授权；新治理HEAD必须运行全新只读preflight，只有其通过才进入`ready_for_diagnostic_authorization` | 授权文件逐值绑定Git HEAD和preflight manifest。若先记录结果再复用旧manifest，授权保护会失效；若不记录首轮结果，长期证据链又缺少工具准备依据。把首轮验证和最终授权preflight分开，可同时保持记录完整与授权身份精确。preflight没有启动Docker、容器、模型服务或DCU工作负载。 |
| D370 | Z100L窗口进入前即时复核 | 执行器在授权和preflight manifest验证后、设置`window_entered`及创建任何远端目录前，必须重新读取海光hostname、可用空间、基础镜像ID/RepoDigest、wheel/补丁哈希、模型大小/文件数和逐文件SHA-256、目标进程/端口/容器、保留路径、缓存身份、全部设备节点和两张DCU空闲状态；还必须把主Docker容器ID与镜像ID集合和preflight基线逐字比较。任一漂移均以`pre_mutation_gate`失败并保持`window_entered=0`，不得启动独立dockerd。D369后的a2因GitHub TLS失败仍绑定旧HEAD，保留为superseded证据，不得授权；工具修订后重新走最终HEAD preflight和新授权 | 已封存preflight只能证明采样时刻，不能排除等待用户授权期间DCU被占用、主Docker变化或固定输入被替换。把即时门放在所有写操作之前可关闭time-of-check/time-of-use窗口，并使拒绝保持远端零变更。授权针对旧工具身份，不能扩展到新增执行逻辑。 |
| D371 | 首次D370 formal拒绝与生成脚本语法门 | D370 formal a1固定为`FAIL/pre_mutation_gate/window_entered=0`：所有远端事实值均正确，但即时门把`hy-smi`分隔线传给严格`key=value`解析器，得到`duplicate fact`；后续不得据此评价候选Runner。watchdog cleanup又因外层Python字符串少一层反斜杠转义，使生成的远端Python在mountinfo转义表处语法失败。独立post-audit为PASS且授权已退役。修复把`hy-smi`改为独立证据流，只解析其设备行；cleanup转义表生成字面`\\040`/`\\011`/`\\012`/`\\134`，self-test必须对实际生成的完整Bash运行`bash -n`并对内嵌Python运行`compile`。新工具HEAD重新走preflight和授权 | 本次在`window_entered=0`停止，没有创建远端目录、dockerd、容器或DCU负载，故是harness拒绝而不是运行时失败。只检查外层`runtime_tool.py`语法不能发现运行时生成脚本的二次转义错误；直接编译生成产物可覆盖真实执行边界。post-audit证明现场干净，但不把失败cleanup改判为通过。 |
| D372 | Z100L镜像进入独立daemon的固定digest通道 | formal a2在`start_docker`停止：主Docker的`image save`先在`/var/lib/docker/tmp`生成导出层，而根分区仅余约17.7GB，固定镜像约32GB，因此报`no space left on device`；尚未运行元数据、Torch/Triton、RMSNorm或vLLM门，不能评价候选Runner。主Docker不得因实验改配置、重启或迁移临时目录。新通道由独立dockerd按冻结RepoDigest直接从已验证可达的registry拉取到`/data`，拉取后仍要求image ID与冻结值一致；preflight和窗口前门都验证该digest可访问。cleanup对dockerd可执行文件和四个精确argv逐项无序匹配，不再依赖参数排列 | `image save`的空间消耗发生在主daemon根目录，即使输出通过管道写往`/data`也无法规避；清理或重配主Docker会扩大实验影响。固定digest拉取只写独立data-root，并维持来源身份。formal a2的cleanup又证明按“data-root先于socket”的字符串顺序匹配会拒绝真实自身进程；无序精确参数集合既保持fail-closed，也符合进程argv语义。 |
| D373 | vLLM算子探针上下文与语言无关恢复 | formal a3成功按冻结digest构建31GB独立缓存，无卡元数据门和DCU0 Torch/Triton门通过；RMSNorm在层构造前因缺少vLLM 0.21.0要求的当前配置上下文而退出，没有运行算子或数值比较，vLLM模型门未开始，不能判定候选兼容性。探针必须按镜像源码使用`with set_current_vllm_config(VllmConfig())`，继续调用公共RMSNorm而不禁用自定义算子。cleanup生成的`tr`参数必须双层转义且实际生成脚本不得含NUL；失效PID允许幂等继续，但删除前扫描`/proc`精确参数。缓存身份用`test -d`与数值mode/uid校验，不依赖本地化的`stat %F` | traceback和缓存镜像源码证明失败发生于CustomOp读取配置阶段，而非HCU kernel；镜像内也存在`with set_current_vllm_config(VllmConfig())`用例。中文locale把`%F`输出为“目录”，固定比较`directory`会制造恢复和preflight假失败。31GB缓存已完整拉取并验证image ID，保留它可避免重复下载；独立恢复和语言无关post-audit证明主Docker、DCU和运行资源已回到基线。 |
| D374 | 独立镜像缓存完整ID复用门 | formal a4在`start_docker`、容器和DCU动作前拒绝：独立daemon从缓存恢复镜像成功，但`docker image ls -q`返回12位短ID，工具把它与冻结的完整`sha256:`ID比较而失败。枚举必须使用`--no-trunc`，随后仍用`image inspect`再次核验完整ID；self-test固定该参数。attempt a4不能用于评价RMSNorm或vLLM | 缓存首次为空时不会进入枚举循环，因此formal a3没有暴露短ID问题；只有真实复用缓存才触发。短ID不是身份边界，不能和完整digest混用。cleanup与标准post-audit均PASS，证明D373恢复修复有效且本轮无运行时残留。 |

## 2026-12-06 Z100L候选运行时裁决

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D375 | DTK 26.04/vLLM 0.21.0候选退出 | formal a5固定判为`FAIL/vllm-readiness`：无卡元数据、DCU0 Torch/Triton和独立RMSNorm数值门均通过，Qwen2.5-0.5B权重也成功加载；但vLLM在KV cache profile run调用`vllm_hcu.ops.rms_norm.forward_hip`时返回`hipErrorInvalidDeviceFunction`，EngineCore无法启动。该候选不得烘焙为派生Runner、不得进入Managed attempt 8，也不得用独立探针走通的`native` RMSNorm替代真实模型路径。下一候选必须来自明确包含Z100L目标架构内核的镜像，或使用匹配DTK/PyTorch/vLLM-HCU源码与工具链重新编译后按D368四级门从头验证 | 日志同时证明基础HIP设备、Triton计算、模型文件和显存准备均已越过，失败精确位于镜像预编译的HCU RMSNorm内核。独立探针在默认`VllmConfig`下选择`native`实现，而真实模型注册了`vllm_hcu`替换实现，两者不是同一执行路径；因此数值门PASS只能证明基础运行时能力，不能抵消真实模型的架构不兼容。watchdog cleanup与独立post-audit均PASS，候选缓存保留但不再具有Runner晋级资格。 |

| D376 | Z100/gfx906官方旧版候选优先于源码重编译 | 下一候选固定为SourceFind `vllm:0.8.5-ubuntu22.04-dtk25.04.1-py3.10`的linux/amd64 manifest digest `sha256:92edff609d044adf5e2b7d42828c34df68e50e95aec3476907628bcd6711959b`，config/image ID为`sha256:4fb54ad6960d23a4166126b5b8186bbc671862e53f8709e70886e11be9d8ffc9`，28层压缩总计6,633,316,596字节。GPUWorks catalog只把同一tag声明为Z100候选而非Z100L，因此它仍是待验证候选；Z100和当前Z100L节点都报告gfx906只构成选择依据，不构成兼容结论。诊断不注入外部Triton、`sitecustomize`或`vllm_hcu`强制开关，使用独立目录、端口、owner label和镜像缓存，从无卡元数据、DCU0 Torch/Triton、镜像原生vLLM RMSNorm到Qwen2.5-0.5B端到端四级重跑。只读preflight通过后仍须独立授权；失败后才进入`z100-vllm` gfx906源码构建路线 | 该tag由公开GPUWorks目录用于Z100 Qwen3-0.6B/vLLM，且官方registry仍可按不可变digest访问；与1.5至3小时、至少150GB工作空间的社区源码全量构建相比，它是更小、更可归因的先验候选。移除候选1的覆盖层和HCU环境变量可以直接评价镜像自带DTK/vLLM内核，避免把已排除候选的运行时组合带入结论。按新缓存隔离又能保留D375证据并保证主Docker不变。 |

| D377 | DTK 25.04.1/vLLM 0.8.5候选退出并转入gfx906源码构建 | formal a1固定判为`FAIL/torch_triton`：镜像无卡元数据门通过，包版本为Torch `2.4.1+das.opt1.dtk25041`、Triton `3.0.0+das.opt1.dtk25041`、vLLM `0.8.5.post1+das.opt1.dtk25041`；单DCU容器能够进入Torch探针，但第一个Triton kernel在HCU编译器的LLIR阶段明确返回`unsupported target: 'gfx906'`。不得跳过该门尝试RMSNorm或模型，也不得继续仅凭Z100标签枚举未知镜像。下一候选固定转为审计过的`sibadaaa/z100-vllm` `gfx906/main`提交`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`源码路线：使用DTK 26.04、匹配Torch、其修订Triton 3.6和vLLM 0.11.2，所有扩展显式只编译gfx906；先构建可复现镜像并记录源码提交、基础digest、wheel哈希、包清单、SBOM和许可，再复用四级诊断门。构建不自动授权DCU运行，完成镜像后仍需新的只读preflight和独立授权 | 候选2比候选1更早失败，证明“Z100”产品标签不能代替真实编译目标；当前三条预构建路径分别在vLLM 0.18.1 HCU RMSNorm、vLLM 0.21.0 HCU RMSNorm和vLLM 0.8.5 Triton gfx906目标处失败，继续盲试tag的边际价值已很低。社区源码明确以Z100/Z100L gfx906为构建目标，能把最终二进制架构从假设变为可审计输入。formal、watchdog cleanup和独立post-audit均封存且PASS恢复，候选2缓存保留供证据复核但不再具有Runner晋级资格。 |

| D378 | gfx906源码构建输入与空间回收门 | 源码构建固定使用Z100 fork提交`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`、Triton v3.6.0提交`7c56a5e40f7fd928dfd5c72902d5def0097db73a`、gfx906 patch SHA-256 `1a77af76fc6557a4b8039a593416fbee20b6eb6985c60305111bc99528294e28`和SourceFind DTK 26.04基础镜像manifest digest `sha256:d1c08bf30382f6d8f49e0ad7130ceb4e3a31484ce4bdd3b1aeb7787b5d2fb14e`。上游构建脚本映射全部设备并使用主Docker，不直接执行；本项目必须用独立data-root、显式`PYTORCH_ROCM_ARCH=gfx906`且构建期零设备映射。当前`/data`约150GiB空闲，不满足88.5GB基础镜像加约150GB构建空间的安全预算；三条已正式排除的隔离缓存合计占用92,400,238,592字节且无活动进程或mount。只有用户明确批准删除这三个精确缓存、删除后可用空间不低于220,000,000,000字节，才进入构建preflight；证据目录、Git记录、模型和主Docker不得删除 | 构建文档明确说明镜像自带Triton不支持gfx906、全量编译需1.5至3小时并建议约150GB工作区。直接在当前空间启动会在镜像解压或四扩展编译中途耗尽磁盘。三个缓存对应已经裁决退出的vLLM 0.18.1、0.21.0和0.8.5候选，独立证据已封存；但删除后若需复核必须重新下载，因此仍作为独立破坏性操作等待明确授权。构建期不需要DCU，移除上游脚本的设备映射可缩小权限和共享资源风险。 |
| D379 | 已排除Runner缓存回收与源码构建空间放行 | 用户批准的三个精确缓存已在attempt 4完成删除；按逐项目录值重新计算的正确合计为92,400,234,496字节，D378记录的合计多4,096字节但不改变目录范围。删除前逐项验证规范路径、父目录、root所有权、非symlink、零mount和固定字节，删除使用`--one-file-system`；删除后要求三个路径不存在、主Docker快照不变、源码提交和工作树不变且`/data`可用字节不少于220,000,000,000。实际可用空间为253,434,241,024字节，独立post-audit为PASS。状态进入`source_build_harness_pending`，回收授权不扩展为基础镜像拉取或长时间源码构建授权 | 前三次尝试都在删除前因安全校验器语义或合计门停止，证明破坏性操作保持失败关闭；第四次使用逐项目录值消除了错误合计的歧义。主Docker哈希前后一致、源码仍为干净固定提交且没有构建进程，说明回收只影响三条已退出候选缓存。被删缓存如需复核只能按固定digest重新下载；把长时间构建保留为后续独立步骤，可继续控制约19.07GB压缩基础镜像、约88.5GB展开镜像和1.5至3小时构建带来的资源风险。 |
| D380 | gfx906源码构建只读门与依赖锁边界 | 新工具生成固定基础digest、固定源码/Triton提交、`PYTORCH_ROCM_ARCH=gfx906`、独立dockerd和零设备映射的构建配方；构建期不检查或占用DCU。preflight同时验证九个关键源码哈希、基础镜像manifest/config/层数/压缩字节、两个厂商wheel的HTTP状态和Content-Length、内存/磁盘、预留路径、目标进程及主Docker目标容器。代码HEAD`de1522e0`的a2全部通过，manifest文件SHA-256为`f5736edb6413b69d451bd55757e5255fb2f006f306d5a1c67553ebc50b91e457`。但`requirements/common.txt`中的范围依赖必须先解析为带逐文件哈希的wheelhouse；在依赖锁和正式executor完成前，不拉基础镜像、不运行长编译、不把配方标为可复现Runner | 上游脚本把所有设备和主Docker直接带入构建，扩大了权限和共享资源风险；零设备独立daemon足以完成编译，又允许GPU继续被其他任务使用。固定直接wheel的URL和大小只能防明显漂移，不能固定PyPI范围依赖的解析结果；若直接在线Docker build，同一源码可能在不同日期得到不同依赖集合。先形成wheelhouse和解析报告，再离线编译，才能把网络获取与CPU编译拆成可审计的两个阶段。a2证明环境和配方可进入下一门，但治理记录改变HEAD后不构成写操作授权。 |
| D381 | gfx906依赖锁执行器与正式授权边界 | 依赖获取必须由独立dockerd拉取D380固定基础digest，在联网阶段使用`pip install --dry-run --report`解析范围依赖并用`pip download --only-binary`形成wheelhouse；随后生成逐文件SHA-256约束的`resolved-requirements.txt`，在`--network=none`容器中用`--require-hashes`完成离线安装复核。执行器不映射DCU、不访问主Docker写接口，精确cleanup保留身份完整的基础镜像缓存并删除不完整依赖锁；watchdog负责异常退出后的独立收敛。提交`43efea9c`、`e47eded9`和`11c5efc2`分别实现执行器、强化缓存恢复和限制慢网络探测。最终只读preflight a6在HEAD`11c5efc2`上PASS，manifest文件SHA-256为`617a3fb701b0595e83c59c79e1b70c277fd33534d96c3eb9d68a4cb0809ba4f7`，证明253,434,241,024字节磁盘、130,496,499,712字节内存、固定源码/镜像/wheel和零设备边界均满足。文档提交会再次改变HEAD，因此a6仍只作工具与环境证据；必须在最终治理HEAD上运行新preflight并获得用户对`M8-ACC.5H-Z100L-gfx906-dependency-lock`的明确授权，才可拉取约19.07GB压缩基础镜像和下载依赖 | 联网解析与离线安装分离后，后续长编译只消费有哈希的wheelhouse，不再把执行日期带来的PyPI解析漂移混入镜像结果。基础镜像展开约88.5GB，依赖锁会写入持久缓存，即使不占用DCU也属于显著资源操作，不能由只读preflight或旧授权隐式放行。a4因SSH网络上限STOP、a5因106远端跟踪引用漂移STOP，均在远端清单或写入前失败关闭；修正引用后a6通过，说明安全门没有为推进实验而降级。 |
| D382 | 主Docker快照语义规范化 | 主Docker基线、窗口前和窗口后快照继续比较完整容器/镜像记录，但比较前必须按ID排序记录、按JSON键排序字段，并对Docker CLI中语义无序的`Labels`、`Mounts`、`Networks`和`Ports`逗号集合排序。依赖锁formal attempt 1因原始字符串顺序变化在`window_entered=false`时停止；用既有D357规范化逻辑重算后，preflight、窗口前和窗口后三份快照完全相等。该尝试不得记为依赖锁执行失败或主Docker真实漂移，旧授权退役；修复后必须重新提交、self-test、最终HEAD preflight和一次性授权 | Docker CLI不保证多个无序集合的显示顺序，同一容器的mount和label在相邻调用中会重排。逐字比较原始JSON会把等价库存判为漂移，并在post-audit再次覆盖真正失败步骤。按稳定ID、键和集合规范化仍会检测容器/镜像增删以及任何字段值变化，同时消除纯表示顺序造成的随机假失败。attempt 1没有创建远端根目录、缓存、独立dockerd或依赖锁，watchdog cleanup和post-audit均证明状态归零。 |
| D383 | 厂商Triton覆盖层与隔离daemon恢复语义 | `requirements/dcu-build.txt`中的Torch 2.11与厂商Triton wheel元数据声明的`torch==2.10.0`不能交给通用解析器同时求解。依赖锁必须继续固定两份原始wheel，但把厂商Triton从普通解析集合中排除：普通依赖生成`resolved-requirements.txt`并用哈希离线安装，厂商Triton单独生成`vendor-overrides.txt`，记录wheel内METADATA版本和SHA-256，并仅以`--no-deps --require-hashes`安装；若普通解析器自行选择任何Triton则失败关闭。cleanup读取`/proc/<pid>/cmdline`时必须先把NUL正确转换为换行再做无序精确argv匹配，并只允许卸载本实验`docker-exec/netns/*`下的残留network namespace；其他mount一律拒绝。 | formal attempt 2证明固定基础镜像可复用，但pip因Torch版本元数据冲突返回`ResolutionImpossible`。上游已经归档的成功构建明确以`pip install --no-deps`组合这两份固定wheel，因此拆分覆盖层是在保留上游实际安装语义的同时，不伪造或修改厂商元数据。attempt 2还暴露生成脚本中的NUL转义错误和dockerd正常退出后的netns残留；精确修复这两个恢复边界可以清理自身资源，又不会扩大为终止其他daemon或卸载未知mount。源码编译仍未授权。 |
| D384 | Torch与Triton双覆盖锁 | D383的“普通解析器不得选择任何Triton”被本决定收窄：解析器必须看到固定Torch并形成完整传递依赖报告，因此允许且要求报告同时出现固定Torch和它声明的公共Triton；生成最终锁时验证Torch报告哈希等于固定厂商wheel，删除解析器选择的公共Triton归档，并把固定Torch与固定厂商Triton共同写入`vendor-overrides.txt`。其余完全展开依赖写入`resolved-requirements.txt`；两份锁都只使用`--no-deps --require-hashes`离线安装，lock summary记录被丢弃公共Triton的名称、版本和哈希。 | formal attempt 3去除显式厂商Triton后成功越过原冲突，但Torch 2.11自身解析出公共`triton==3.8.0`；此外`timm/torchvision`等传递依赖会再次要求Torch。单独过滤文本无法表达“使用厂商Torch和Triton，但仍解析所有其他依赖”。保留完整解析报告、再按已验证上游`pip install --no-deps torch triton`语义生成双覆盖锁，既不篡改wheel元数据，也能让离线复核不重新进入依赖求解。任何Torch哈希漂移、覆盖wheel身份错误或报告/wheelhouse不完整仍失败关闭。 |
| D385 | 依赖锁内部清单可迁移性 | `lock-files.sha256`必须在临时锁目录内用相对文件名生成；原子改名到最终`dependency-lock`后，post-audit必须在最终目录重新执行`sha256sum -c lock-files.sha256`和`sha256sum -c wheelhouse.sha256`。attempt 4虽然完成150个普通包、两个厂商覆盖包的离线安装并由旧post-audit报告PASS，但其清单保存了`.dependency-lock.tmp`绝对路径，移动后不能自校验，因此不得接受为最终依赖锁。该产物在验证精确路径、root所有权、完成标记、零进程、零mount和已知错误形态后删除；基础镜像缓存继续保留。 | 依赖锁的目标是供后续独立源码构建消费，校验清单若绑定生成时临时路径，就无法在最终目录或后续阶段复核。下载内容和包锁正确不等于artifact完整；把最终目录自校验加入post-audit，可让路径错误与内容篡改都在formal成功前失败。当前产物可由固定输入重建，删除不可自校验结果不会丢失唯一来源证据，formal证据仍完整保留。 |
| D386 | gfx906依赖锁完成与源码构建入口 | 接受formal attempt 5生成的最终依赖锁：152个wheel的逐文件SHA-256清单、6个锁元数据文件的相对路径清单、150个普通包、固定Torch 2.11和厂商Triton 3.6双覆盖、公共Triton 3.8丢弃记录全部存在；联网解析后，两份锁在无网络容器中以`--no-deps --require-hashes`安装PASS。最终目录内再次校验两级清单PASS，绝对清单路径为0；主Docker规范快照相等，cleanup、post-audit和watchdog均PASS，一次性授权已消费。状态进入`source_build_executor_pending`，不得直接把依赖锁成功解释为源码镜像已构建或Z100L已可运行。 | attempt 5绑定最终工具HEAD与只读preflight，并补上D385要求的移动后artifact复核，消除了attempt 2至4分别暴露的元数据冲突、传递Triton和绝对路径问题。依赖锁固定了后续构建的全部Python归档及哈希，但尚未执行Triton/vLLM-HCU源码编译、ELF架构审计、SBOM生成或DCU四级诊断；把长编译保持为新的执行器、preflight和独立授权阶段，才能继续分离网络依赖、CPU构建与真实设备验证。 |
| D387 | gfx906离线源码构建执行器与授权边界 | 正式Docker build必须使用`--network=none`、零设备映射和独立dockerd，只能安装D386的两份`--require-hashes`锁；固定Triton源码允许在构建前联网获取完整提交及子模块，校验提交和干净状态后复制进受保护context并生成逐文件清单，网络获取不得发生在镜像构建层。成功输出必须包含linux/amd64 image ID、压缩镜像归档及SHA-256、Python包清单、SPDX 2.3 SBOM、LICENSE/NOTICE、源码与Triton提交、所有扩展ELF头/哈希及至少一个包含gfx906目标的二进制记录。cleanup只删除本阶段临时context和不完整构建结果，保留已验签依赖锁与基础镜像缓存；主Docker仍只做规范快照，DCU不参与。当前只读现场探测PASS，但长编译必须等待最终治理HEAD的正式preflight和用户对`M8-ACC.5H-Z100L-gfx906-offline-source-build`的一次性明确授权。 | 依赖锁解决了Python包解析漂移，却不能证明Dockerfile没有再次联网、源码身份可追溯或最终二进制确实面向gfx906。把Triton获取限定为构建前准备，并将Docker build网络关闭，可以同时保留固定源码获取能力和离线编译结论；镜像、SBOM、许可与ELF证据形成同一不可变artifact清单。独立授权继续隔离约1.5至3小时CPU编译、可能超过100GB的镜像归档和缓存写入；即使构建PASS也只进入DCU四级诊断preflight，不能直接宣称Runner可运行。 |
| D388 | Triton固定提交改用不可变源码归档 | D387的完整Git clone获取方式由固定GitHub codeload归档取代：URL绑定提交`7c56a5e40f7fd928dfd5c72902d5def0097db73a`，冻结长度6,613,750字节与SHA-256 `8ba190385454224199d1561f0330f88bcf4df5097973fffb9980b82082e1822f`；归档1,692个条目且无`.gitmodules`。构建准备阶段允许带有界超时和重试地下载该6.6MB归档，必须先验证字节数与哈希，再去掉唯一顶层目录解包并生成context逐文件清单；Docker build继续`--network=none`。formal attempt 1因海光直连GitHub完整clone在136秒后超时而`FAIL/offline_source_build`，未启动dockerd或编译；formal cleanup与独立watchdog均PASS并恢复全部临时状态。修复后必须使用新HEAD、新preflight和新一次性授权，旧授权不得复用。 | 完整Git传输包含构建不需要的历史和协议往返，在受限链路上失败面远大于固定提交归档。相同归档已分别经本机VPN和海光直接流式读取，字节数与SHA-256完全一致，证明codeload路径可用且内容稳定；无submodule意味着归档没有缺失递归源码。三重身份门比依赖远端Git工作树状态更小、更易重试，同时仍保留提交、归档和解包后文件三级证据。attempt 1在失败后`/data`空间恢复、构建/run目录消失、相关进程为0，说明改变获取策略不需要扩大清理范围。 |
| D389 | 主Docker快照移除相对时间漂移 | 主Docker规范快照继续保留容器ID、命令、镜像、State、退出码、健康状态、挂载、网络、端口和其他稳定字段，但删除纯展示字段`RunningFor`；`Status`规范为稳定语义：运行态只保留`Up`及可选健康状态，退出态保留`Exited (exit-code)`，重启态保留`Restarting (exit-code)`，去掉“几秒/几周前”等相对时间。formal attempt 2在`window_entered=false`时因同一停止容器从`3 weeks ago`滚动为`4 weeks ago`而STOP；唯一差异是`RunningFor`和`Status`中的相对时间，容器ID及全部稳定字段相同。旧授权未消费并按精确HEAD/stage/preflight身份退役；修复后必须新HEAD、新preflight和新授权。 | D382已规范无序集合，却仍保留Docker CLI随墙钟变化的两个展示字段，使完全静止的主Docker也必然在周/月边界产生假漂移。直接删除整个`Status`会遗漏退出码和健康状态，因此只剥离相对时间，并新增回归测试证明相同退出码跨周相等、不同退出码仍不相等。attempt 2没有进入写窗口，cleanup、post-audit、主Docker事后快照和独立watchdog均PASS；该修复不放宽对容器增删、配置、稳定状态或退出语义的检测。 |
| D390 | 源码构建context使用唯一配置路径 | Docker build的context必须直接使用`Config.remote_build_context`，即`/data/gpustack-rust-worker/z100l-source-build/.source-build.tmp/context`，不得在`build_plan.py`中从`remote_root`重新拼接旧路径；self-test固定断言构建argv最后一项等于该配置值。formal attempt 3已成功下载并校验D388归档、准备context、启动独立dockerd并验证基础镜像，随后因构建argv仍指向不存在的旧`remote_root/context`而`FAIL/offline_source_build`，尚未进入Dockerfile步骤或源码编译。cleanup、post-audit、主Docker前后比较与独立watchdog均PASS，空间和临时状态完全恢复。 | D387把临时context移入`.source-build.tmp`以便失败时原子清理，但旧草图中的`build_command()`仍独立拼接路径，静态测试只验证网络、内存与设备参数，未锁定最后的位置参数。让所有生产者消费同一个配置字段并增加精确argv断言，可消除路径演化后的双重真相；该修复不改变归档、依赖、网络、设备或清理边界。attempt 3的一次性授权已消费，修复后仍需新HEAD、新preflight和新授权。 |
| D391 | Triton离线构建使用提交匹配的固定LLVM输入 | Triton提交`7c56a5e40f7fd928dfd5c72902d5def0097db73a`必须使用其`setup.py`固定的LLVM提交`f6ded0be897e2878612dd903f7e8bb85448269e5`。构建前在宿主侧按8 MiB范围分片获取官方`llvm-f6ded0be-ubuntu-x64.tar.gz`，每片校验长度，合并后校验1,234,838,471字节及SHA-256 `7c1a2eb0a80c216f7e44e436e2293cd94bdaded31c1710013b8a4753995227f3`；解包context还须包含`llvm-config`、LLVM及LLD CMake配置和LLVM许可。Docker层设置`TRITON_OFFLINE_BUILD=1`、`LLVM_SYSPATH=/opt/triton-llvm`、`TRITON_BUILD_PROTON=OFF`和仅AMD codegen，继续使用`--network=none`、零设备映射。formal attempt 4因未提供该输入而在真实Triton wheel构建阶段尝试下载CUDA NVCC并正确被离线网络门阻止；本次保持FAIL，旧授权已消费。修复后须新HEAD、自测、全新只读preflight和新授权。 | attempt 4证明D388源码归档、D386 wheel锁、补丁应用和离线Docker边界均已生效；失败URL属于Triton构建工具链自动获取，而不是vLLM依赖或DCU运行。复用厂商镜像中的DTK LLVM无法证明与Triton固定提交ABI匹配，复用历史Triton 3.5 LLVM也会造成版本漂移。把官方固定LLVM提升为有长度、哈希、许可和context清单的显式输入，既满足上游离线开关契约，也不放宽Docker网络、主Docker或DCU边界。 |

## 2026-12-08 M8-ACC.5H Triton双后端构建图

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D392 | 恢复固定Triton提交的默认后端构建图 | 删除`TRITON_APPEND_CMAKE_ARGS=-DTRITON_CODEGEN_BACKENDS=amd`，让固定Triton提交按上游默认同时生成`nvidia`和`amd`后端；继续固定`TRITON_OFFLINE_BUILD=1`、`LLVM_SYSPATH=/opt/triton-llvm`、`TRITON_BUILD_PROTON=OFF`、Docker `--network=none`、零设备映射和最终`gfx906`目标。计划证据显式记录`triton_codegen_backends=[nvidia, amd]`。本决策仅取代D391中的“仅AMD codegen”，其固定LLVM、离线、隔离和恢复边界保持不变。 | formal attempt 5已完成全部离线wheel安装、gfx906补丁和165个C++目标，随后在`TritonInstrumentToLLVM`编译中因缺失NVIDIA生成头失败。该固定提交的核心转换代码无条件引用NVGPU/TritonNvidiaGPU，而上游`setup.py`默认复制两套后端；AMD-only覆盖删除了生成这些头所需的NVIDIA后端。恢复默认构建图只满足编译依赖，不会下载CUDA工具链：离线模式会跳过工具下载，Docker仍无网络且没有设备映射。attempt 5保持FAIL并已完整回滚；修复后必须使用新HEAD、新只读preflight和新的一次性授权。 |

## 2026-12-08 M8-ACC.5H DTK运行库环境

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D393 | 显式持久化DTK内置ROCm SMI路径并使用Bash构建vLLM | 在已完成Triton wheel的层之后增加`LD_LIBRARY_PATH=/opt/dtk/.hyhal/rocm_smi/lib:$LD_LIBRARY_PATH`，随后用Docker `SHELL ["/bin/bash", "-c"]`执行vLLM构建及最终导入检查。构建计划记录`rocm_smi_library_path`和`vllm_build_shell`；固定输入、离线网络、零设备、gfx906及独立dockerd边界不变。 | formal attempt 6已完整生成275,802,582字节Triton wheel并链接`libtriton.so`，随后vLLM `setup.py`导入Torch时因找不到`librocm_smi64.so.2`停止。只读镜像缓存证明该SONAME及软链接存在于`/opt/dtk/.hyhal/rocm_smi/lib`，但基础镜像持久化`LD_LIBRARY_PATH`没有该目录；`/opt/dtk/env.sh`又依赖Bash专有`BASH_SOURCE`，而历史RUN记录使用`/bin/sh -c`。运行库路径必须成为镜像配置而非依赖临时source副作用；把新ENV/SHELL放在Triton层之后还能安全复用已验证缓存。attempt 6保持FAIL且完整回滚，修复后仍需新HEAD、新preflight和新授权。 |

## 2026-12-09 M8-ACC.5H triton_kernels离线源码

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D394 | 冻结并本地注入vLLM所需的ROCm triton_kernels源码 | 固定`ROCm/triton@669b31acc1dd1b3fd93286afd5db67f65d9f7557`的官方codeload归档，冻结长度7,713,147字节和SHA-256 `81849d1a06ae9c6ed272cbf5fbc7857f6be943b229f72440150217d50ed49d7f`。宿主在Docker build前下载、验证并解包，生成独立context清单和许可证据；Dockerfile在已缓存Triton构建层之后复制该源码，并把`TRITON_KERNELS_SRC_DIR`设为其`python/triton_kernels/triton_kernels`目录。Docker build继续`--network=none`、零设备映射并使用独立dockerd。 | formal attempt 7证明D393有效：Torch和DTK运行库正常，vLLM进入CMake配置且识别ROCm/gfx906；随后上游`triton_kernels.cmake`按固定提交尝试从GitHub克隆ROCm/triton，离线门按设计阻止访问。该CMake文件原生支持`TRITON_KERNELS_SRC_DIR`本地覆盖，因此无需修改冻结vLLM源码或放开构建网络。把COPY放在Triton层后保留已验证重型缓存，同时把新的远程输入纳入长度、哈希、清单和许可证据。attempt 7保持FAIL并完整回滚；formal attempt 8仍需新HEAD、新preflight和新的明确授权。 |

## 2026-12-09 M8-ACC.5H DTK HSA头文件发现

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D395 | 显式绑定DTK镜像内的HSA头文件根目录 | 在vLLM构建层source `/opt/dtk/env.sh`后，先要求`/opt/dtk/.hyhal/include/hsa/hsa.h`存在，再通过上游setup.py已支持的`CMAKE_ARGS=-DHSA_HEADER=/opt/dtk/.hyhal/include`把头文件根传给CMake。不得修改厂商`hip-lang-config.cmake`、创建系统级软链接或放开Docker网络；`TRITON_KERNELS_SRC_DIR`、零设备映射和独立dockerd边界保持不变。保留已验证的约119.7 GB隔离Docker缓存，把构建前可用空间门从140 GB调整为120 GB，构建后40 GB门不变。 | formal attempt 8证明D394有效：本地`triton_kernels`源码被CMake接受，固定Triton重建并成功链接；随后DTK的`hip-lang::device`导入目标因`HSA_HEADER-NOTFOUND`停止。基础镜像的`/opt/dtk/include/hsa`最终指向空的`/opt/hyhal`，真实头文件位于`/opt/dtk/.hyhal/include/hsa`。显式CMake cache变量直接满足厂商配置的查找结果，又不改变冻结源码。当前`/data`可用130,559,819,776字节，120 GB门仍保留约10.6 GB即时余量，并与40 GB构建后门形成80 GB最大新增占用预算；删除缓存会丢失已验证的重型Triton层并显著增加重编译风险。attempt 8保持FAIL且完整回滚；formal attempt 9仍需新HEAD、新preflight和新的明确授权。 |

## 2026-12-09 M8-ACC.5H Python 3.10源码运行布局

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D396 | 编译后的vLLM按源码树运行而不执行wheel安装 | 保留`python3 setup.py build_ext --inplace`，随后仅用`python3 setup.py egg_info --egg-base .`生成CLI版本查询所需的本地元数据；不得使用`pip install .`、`--ignore-requires-python`或修改冻结源码的`pyproject.toml`。镜像继续把`/opt/gpustack-z100-vllm`置于`PYTHONPATH`，并以`/usr/local/bin/vllm`包装标准`python3 -m vllm.entrypoints.cli.main`入口。构建层及最终审计必须验证`vllm --help`成功、模块文件和分发元数据均来自冻结源码根。cleanup在删除临时目录前最多等待30秒让精确source-build进程自然收敛，超时仍失败关闭，不新增杀进程范围。 | formal attempt 9证明D395有效：HSA头目录进入真实编译参数，vLLM全部55个目标完成编译和链接；失败发生在之后的`pip install .`，因为冻结分支的`pyproject.toml`声明Python `>=3.11,<3.15`，而同一分支的README、BUILD及DTK cp310轮子明确要求Python 3.10并推荐`build_ext --inplace + PYTHONPATH`生产运行。源码树方案遵循该分支实际部署契约，避免绕过元数据约束。attempt 9的首次正式post-audit因进程收敛时序返回FAIL，稍后执行完全相同的只读审计已PASS；增加有界等待可消除竞态而不减弱最终零残留门。attempt 9保持FAIL，formal attempt 10仍需新HEAD、新preflight和新的明确授权。 |

## 2026-12-09 M8-ACC.5H Python 3.10 typing兼容层

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D397 | 用最小`sitecustomize`补齐Python 3.10缺失的typing符号 | 在独立目录`/opt/gpustack-python-compat`生成`sitecustomize.py`，仅当标准库缺少符号时，从已锁定且带哈希的`typing_extensions==4.16.0`补入`Never`、`Self`、`Required`、`NotRequired`和`assert_never`；把该目录置于`PYTHONPATH`首位。不得逐文件改写冻结第三方源码，也不得覆盖Python 3.11以上已存在的标准库实现。Docker构建层和最终镜像审计必须验证五个`typing`符号与`typing_extensions`对象逐一同一，并继续要求标准`vllm --help`通过。NumPy 2.2.6警告记录为后续真实DCU运行风险，本决策不改变其已冻结依赖。 | formal attempt 10再次完成全部55个gfx906扩展目标，`egg_info`和标准CLI包装均生成成功；首个`vllm --help`在`vllm/utils/import_utils.py`的`from typing import Never`处失败。源码全量静态扫描确认Python 3.10还缺少`Self`、`Required`、`NotRequired`和`assert_never`，且这些符号在多个CLI/配置模块直接导入；锁中已有`typing_extensions 4.16.0`。集中式只补缺失符号比修改几十个第三方文件更小、更可审计，并保持Python 3.11以上行为不变。attempt 10保持FAIL且cleanup、post-audit、主Docker比较和watchdog均PASS；formal attempt 11仍需新HEAD、新preflight和新的明确授权。 |
| D398 | 使用冻结源码自带的text-only torchvision shim | 保留依赖锁中用于构建解析的公共`torchvision`归档，但在vLLM扩展与本地元数据生成完成后卸载`torchvision`和`torchaudio`，再从冻结且校验SHA-256的`tools/dcu/install_torchvision_shim.sh`提取其容器内安装主体，安装到当前Python 3.10的`purelib`。构建层与最终镜像审计必须证明shim版本为`0.0.0+shim`、`__shim__=True`、真实`torchvision`分发元数据不存在、基础插值枚举可导入，且实际`ops`调用以`NotImplementedError`失败关闭。此Runner继续只支持文本模型，不宣称多模态能力。 | formal attempt 11证明D397有效，五个typing对象身份门通过；`vllm --help`随后在公共`torchvision 0.26.0`注册`torchvision::nms`时失败。锁中Torch是DTK厂商`2.11.0+das...`，而该公共wheel虽声明`torch==2.11.0`，却没有与厂商Torch匹配的自定义算子。冻结源码的`requirements/dcu.txt`明确说明DTK没有兼容`torchvision/torchaudio`，同一提交又提供text-only shim，专门覆盖transformers/vLLM的导入表面并让真实多模态调用报错。因此复用源码自带兼容层比猜测公共wheel版本、放宽ABI或静默实现空操作更符合该分支契约。attempt 11保持FAIL且完整回滚；修复后仍须新HEAD、新preflight和新的明确授权。 |

## 2026-12-09 M8-ACC.5H Z100L源码Runner制品验收

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D399 | 接受Z100L gfx906离线源码Runner为真实设备诊断候选制品 | 接受formal attempt 12生成的镜像归档`image.tar.gz`及配套SBOM、ELF审计、运行时版本、CLI验证和逐文件哈希清单，作为后续真实Z100L四级诊断的唯一候选制品。候选制品仍限定为文本模型；必须先验证归档SHA-256，再导入隔离Docker，并按“无卡静态检查、单卡Torch/Triton、RMSNorm/自定义算子、Qwen vLLM就绪与推理”逐级执行。任何真实DCU访问、镜像导入或推理运行都需要新的固定stage、只读preflight和一次性明确授权；本次验收不等同于真实设备兼容性结论。 | formal attempt 12在`--network=none`、零设备映射和独立dockerd中完成固定LLVM/Triton/vLLM构建，`vllm --help`、text-only shim门、295包SPDX SBOM和7个含gfx906的ELF审计全部通过；最终归档28,883,153,937字节，SHA-256为`b327f839556cbc2e86d3ae353754a7676901a14695bed020de5a348182a2cdde`。cleanup、post-audit、主Docker比较和watchdog全部PASS，证明制品可重现地生成、审计和回滚；但构建过程未映射DCU，因此不能据此宣称设备执行、算子正确性或模型推理已经通过。 |

## 2026-12-09 M8-ACC.5H Z100L源码Runner真实设备诊断

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D400 | 复用受保护源码构建缓存验证镜像归档并执行四级单DCU诊断 | 将现有`m8acc5h_z100l_106`诊断工具从公共vLLM 0.8.5候选改为D399接受的源码镜像。preflight同时冻结归档大小与SHA-256、制品清单、镜像ID/架构/展开大小、Qwen模型清单、DCU节点、主Docker基线和80 GB可用空间门；不得访问Registry。正式窗口复用`dtk26.04-z100l-source-build`隔离Docker data-root，要求精确镜像配置已存在且没有使用该data-root的dockerd或挂载，再流式执行`gzip -cd image.tar.gz | docker image load`验证归档可导入。随后依次运行无卡元数据、仅DCU0的Torch/Triton、RMSNorm数值对照及Qwen健康/模型列表/三次推理；前一级失败不得进入后一级。DCU1必须不可见且持续空闲，主Docker只读，cleanup保留构建缓存但删除精确容器和临时run root。 | 当前`/data`仅有约100.03 GB可用，而镜像展开大小为87.26 GB；另起空data-root会把空间压到不可接受水平。源码构建缓存仍占约122.96 GB并包含精确镜像配置，因此复用它既避免第二份展开层，又能通过重新读取完整28.88 GB归档验证交付物。若缓存镜像不存在则失败关闭，不以低空间重建。独立socket、exec-root、容器标签、端口23260和watchdog仍与主Docker隔离；缓存并发进程和mount均纳入前置及恢复门。 |

## 2026-12-09 M8-ACC.5H Z100L直接CustomOp测试上下文

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D401 | RMSNorm直接探针按冻结vLLM配置契约初始化 | 在RMSNorm探针中创建默认`VllmConfig`，通过`set_current_vllm_config`覆盖层构造、权重设置和一次前向调用；保留原确定性输入、Torch参考公式、误差容限、DCU0独占映射、DCU1拒绝注入及失败即停语义。该修复只纠正测试夹具，不修改Runner镜像或冻结第三方源码，也不把attempt 1提升为算子失败。 | formal attempt 1的Torch/Triton门通过，RMSNorm容器随后在`CustomOp.__init__`读取编译配置时因没有当前`VllmConfig`退出，kernel尚未执行。冻结fork的异常文本和`tests/conftest.py`都把默认配置上下文定义为直接测试CustomOp的必要条件。旧self-test反而禁止该上下文，与真实版本契约冲突；将其改为强制检查上下文既消除假阴性，又不改变数值验收标准。attempt 1保持FAIL且完整回滚；修复后仍需新HEAD、新preflight和新的一次性授权。 |

## 2026-12-10 M8-ACC.5H Z100L NumPy ABI兼容层

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D402 | 在已验收源码Runner上构建零设备薄兼容层 | 以镜像ID`sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892`为唯一基础身份，离线安装固定PyPI wheel NumPy 1.26.4和OpenCV headless 4.11.0.86；其大小与SHA-256分别固定为18,240,889字节/`ffa75af20b44f8dba823498024771d5ac50620e6915abac414251bd971b4529f`和49,969,856字节/`0e0a27c19dd1f40ddff94976cfe43066fbbe9dfbb2ec1907d66c19caef42a57b`。只允许把冻结源树`requirements/common.txt`中的单一`numpy`行和单一`opencv-python-headless >= 4.13.0`行替换为精确版本，随后重生成源码树`egg-info`。Docker build固定`--network=none`、零设备映射、不重新编译gfx906扩展；验收必须包含`pip check`、Torch tensor与NumPy双向互转、OpenCV导入、标准`vllm --help`、运行包清单、SPDX SBOM和镜像身份。构建结果通过后仍须以新镜像从四级单DCU诊断第一门重新执行，不继承attempt 2的前三门结论。 | formal attempt 2已经证明Torch/Triton、gfx906 RMSNorm和模型文件路径可执行，失败点是厂商Torch按NumPy 1.x ABI编译而运行环境被解析为NumPy 2.2.6；同一环境的OpenCV 5.1又要求NumPy 2，所以只降NumPy会留下破损依赖。固定OpenCV 4.11与NumPy 1.26同时修正运行二进制和声明元数据，能以最小层复用已验证的重型编译产物。零设备构建不需要占用DCU，但仍会写隔离Docker缓存，必须绑定最终Git HEAD、只读preflight manifest和新的单次明确授权，并由watchdog及post-audit收敛。用户于2026-12-10确认该方案。 |
| D403 | 相对基础镜像执行完整`pip check`并移除CUDA专用CuPy | 构建层在任何修改前运行完整`pip check`，把去重排序后的输出和退出码保存在镜像；安装NumPy/OpenCV兼容对之前，必须确认并卸载精确`cupy-cuda12x==14.0.1`。重生成vLLM元数据后再次运行相同完整检查，候选输出必须逐字节等于基础输出，不允许新增、删除或改写任何其他依赖问题；两份输出、退出码和移除记录进入正式制品与SBOM。冻结DCU requirements和vLLM源码须继续证明不包含CuPy依赖或导入。 | formal attempt 1证明两个固定wheel成功下载、校验和安装，但绝对`pip check`因基础镜像已有多项厂商版本错配、可选包缺失以及text-only torchvision shim无分发元数据而失败；这些问题在薄层之前已经存在，不能在本阶段扩张为全环境重锁。NumPy降为1.26.4还使基础镜像遗留的NVIDIA包`cupy-cuda12x 14.0.1`新增`numpy>=2`冲突。只读审计确认该包不在`common.txt`、`dcu.txt`、DCU依赖锁或vLLM源码导入中，删除它符合海光运行面；基础/候选全量差分门同时防止用允许列表掩盖新的破损依赖。attempt 1保持FAIL且已完整回滚，新方案仍需新HEAD、新preflight和新的一次性授权。 |
| D404 | 依赖基线差异必须在失败证据中完整可见 | 保持D403的逐字节相等门不变，但用Python unified diff替代无上下文的`cmp`。候选与基础不一致时，正式日志必须包含完整的基线/候选差异并立即失败；不得预设允许项、过滤差异或在同一attempt内自动调整依赖。比较器源码进入preflight证据与工具哈希，self-test验证差异输入会失败且输出双方行。 | formal attempt 4已经完成CuPy移除、NumPy/OpenCV替换和`egg_info`重生成，却只得到“第1字节不同”；失败清理按设计删除未完成候选层，事后无法判定真实变化。增加诊断输出不会放宽验收条件，却能让下一次正式尝试直接给出可行动根因，避免继续盲目重试。attempt 4保持FAIL，授权已消费；attempt 5仍须绑定新HEAD、新preflight和新的明确一次性授权。 |
| D405 | 依赖差分只接受两条冻结的NumPy旧冲突消失 | 候选`pip check`必须严格等于基础结果删除两条精确文本：`amd-quark 0.11.1`不接受NumPy 2.2.6，以及`cupy 12.3.0`要求NumPy小于1.29。两条必须都存在于基础快照并都从候选消失；新增问题、其他问题消失、文本变化或顺序变化均失败并输出完整diff。该规则进入build plan、preflight证据与正反self-test，不使用通配符或可扩展允许列表。 | formal attempt 5的完整diff只有这两条删除，其他17条逐行一致；两条都是把NumPy 2.2.6换为冻结的1.26.4后必然被满足的依赖约束。D403的字节相等门把“修复目标已生效”误判为失败。把预期结果冻结为精确集合既允许兼容层完成目标，又继续拒绝任何无关依赖漂移。attempt 5保持FAIL且完整回滚，attempt 6仍须新HEAD、新preflight和新的明确一次性授权。 |
| D406 | 镜像内、制品提取和post-audit复用同一差分契约 | 冻结比较器除在Docker构建层执行外，还保存在镜像的兼容审计目录并复制到最终制品。零设备制品提取和成功post-audit都必须用该脚本重新验证基础/候选快照，不再使用逐字节`cmp`；self-test禁止这两个阶段残留`cmp`。比较器本身进入artifact清单及哈希。 | formal attempt 6已通过D405、Torch/NumPy互转、OpenCV、标准CLI并成功生成候选镜像，但随后的制品提取仍用D403旧`cmp`，在复制SBOM和包清单前误判失败。兼容逻辑不能只更新Dockerfile而遗漏下游审计；复用同一冻结脚本可防止三处验收语义分叉。attempt 6保持FAIL且完整回滚，attempt 7仍须新HEAD、新preflight和新的明确一次性授权。 |
| D407 | 接受零设备NumPy兼容层为真实Z100L诊断候选 | formal attempt 7技术结果进入`ready_for_review`：候选镜像`sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`在离线、零设备构建中通过D405三次差分、Torch/NumPy往返、OpenCV导入、标准CLI、294包SPDX SBOM、artifact清单与成功post-audit。保留候选镜像和受保护artifact，不运行失败态watchdog。下一步必须以该精确镜像重走无卡元数据、单DCU0 Torch/Triton、RMSNorm和Qwen vLLM四级真实诊断；不得继承旧基础镜像的DCU门结果，也不得直接进入Managed部署。 | attempt 7首次完成薄兼容层全部冻结成功条件：基础19条依赖问题精确变为候选17条，只消除两条NumPy 2.2.6旧冲突；运行时为NumPy 1.26.4、OpenCV 4.11.0.86、Torch 2.11.0、Triton 3.6.0和vLLM分发版0.1.3+dtk2604。正常cleanup只停止隔离daemon并保留成功产物，post-audit、主Docker恒等、零进程、零mount和运行目录消失均通过。零设备成功仍不能证明真实gfx906模型推理，因此晋级范围只到新的设备诊断候选。 |
| D408 | NumPy1候选复用隔离缓存重走四级真实DCU诊断 | 用户接受D407后，冻结镜像ID`sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`、标签`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1`和artifact清单SHA-256 `9993d83464f63f3a4f9f1311edf58057476d1995039d57326ec8080977226c0c`。诊断直接使用已验证的`dtk26.04-z100l-source-build`隔离Docker缓存，不再加载旧28.88 GB归档；启动独立daemon后必须同时按ID、标签、架构和展开大小验证候选。四级顺序仍为无卡元数据、仅DCU0 Torch/Triton、RMSNorm数值对照、Qwen健康/模型列表/三次推理；端口、容器标签、运行目录和stage全部换成NumPy1专用身份。DCU1保持不可见且空闲，任一级失败立即清理，结果只裁决该候选的真实设备诊断，不进入Managed部署。 | attempt 7已经把候选保存在同一受保护隔离缓存，重复流式导入旧基础归档既不能验证新薄层，又增加约29 GB读取和长时间窗口。新artifact清单、镜像inspect与缓存身份足以把运行对象绑定到已验收候选；沿用经过两次真实运行的探针和回滚结构则保持硬件比较方法不变。删除归档依赖属于输入物化方式优化，不改变四级验收标准。正式运行仍须最终HEAD的只读preflight和绑定`M8-ACC.5H-Z100L-numpy1-runner-diagnostic-window`的新一次性明确授权。 |
| D409 | Z100诊断显式关闭不适用的ROCm skinny GEMM | NumPy1候选的vLLM容器启动环境固定增加`VLLM_ROCM_USE_SKINNY_GEMM=0`，镜像、模型、四级探针、数值门和设备边界保持不变。该变量必须进入无副作用plan和self-test，正式容器命令在`exec vllm`前显式`export`。本轮不修改冻结vLLM源码、不构建新镜像，也不同时修复非致命的Triton gfx1250可选kernel警告或Python 3.10 usage线程警告；后两者若成为独立阻断再分别裁决。 | formal attempt 1的前三门全部通过，Qwen权重也完成加载；首次dummy forward在`rocm_unquantized_gemm_impl`求值默认开启的skinny分支时调用未绑定的`on_gfx950()`并以`NameError`退出。候选源码SHA-256 `b8b113e75a4ad575fcc217eb90be733150e37152cece9dd54229d282be2ae390`显示实际函数还会引用`on_gfx1x/on_gfx11`，而这些helper只在同文件另一个已结束的函数局部导入。gfx906不支持该skinny实现：即使helper正确绑定，`on_gfx950/on_gfx1x`也恒为false；显式关闭只短路不适用优化，保留已通过的gfx906 Triton、rocBLAS和自定义GEMV/RMSNorm路径，比为Z100改写通用源码更小且可回滚。新正式重试仍须新HEAD、新preflight和新的一次性授权。 |
| D410 | NumPy1候选四级真实Z100诊断技术结果进入审阅 | formal attempt 2技术结果为`ready_for_review`：精确候选镜像在仅DCU0、DCU1不可见、非privileged容器中通过无卡元数据、Torch/Triton、RMSNorm、vLLM health、模型列表和三次确定性completion；真实容器命令已证明在`exec vllm`前导出D409变量。正常cleanup和独立post-audit均PASS，主Docker无漂移，两张DCU恢复0%/Normal。该结果只证明显式Runner候选在Z100上的单设备文本vLLM可运行，不自动完成Rust Worker Managed生命周期、Runner自动选择或多设备能力；用户审阅后才能标记诊断`accepted`并进入下一门。 | attempt 2首次完成全部四级冻结门，三次输出逐字相同且SHA-256为`97f2c09872a5582521ea9faa6791506895909ab69b387af8513aa920d2b3e907`；运行期间DCU0显存51%、DCU1显存和利用率均0%。Triton缺少可选gfx1250 helper与Python 3.10 usage线程仍产生日志告警，但没有阻止模型就绪、模型枚举或推理，故按D409不在同一结果中扩张修复范围。成功结果必须与精确镜像、启动环境和证据manifest一起解释，不能推广为未测试的架构或控制面结论。 |
| D411 | 验收Z100显式Runner诊断并冻结镜像存储边界 | 用户审阅D410后确认没有问题，`z100l_numpy1_diagnostic`更新为`accepted`。镜像规范名称固定为`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1`，ID固定为`sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`，linux/amd64展开大小87,540,247,473字节。它只保存在海光节点隔离Docker data-root `/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build/docker-data`，当前隔离daemon已停止，主Docker明确不存在该标签，因此普通无`--host`的`docker image ls`看不到。审计artifact位于`/data/gpustack-rust-worker/z100l-numpy-compat/build`，只含约924 KiB的身份、依赖、SBOM和验证记录，不含候选镜像tar；不得把artifact目录误当成可导入镜像。 | 隔离data-root把约115 GiB基础层、源码构建缓存和候选层留在实验专用存储，避免污染或清理主Docker中的其他用户资源；成功post-audit又要求隔离daemon停止，所以当前没有可查询该cache的socket。候选层没有再次导出约29 GiB归档，是D402节省磁盘与时间的明确设计。后续Managed门若继续复用该节点，可在授权窗口启动同一隔离daemon并按socket执行`docker image ls/inspect`；若要迁移或交付到其他daemon，必须另设镜像导出、哈希、空间和导入验收门。 |

## 2026-12-10 M8-ACC.5H Z100L Rust Worker Managed接入

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D412 | 显式本地镜像ID与gfx906专属运行环境 | `ExplicitRunnerResolver`同时接受标准`name@sha256:<manifest>`与本地不可变`sha256:<image-id>`，继续拒绝普通tag和短ID。Hygon注入器只在实时设备`backend=dtk`且`compute_capability=gfx906`时加入`VLLM_ROCM_USE_SKINNY_GEMM=0`；其他DTK架构不继承该变量。Server不生成该硬件兼容变量，Model额外参数也不能覆盖它。 | 已验收候选只存在于隔离Docker cache，没有RepoDigest，但精确image ID、平台、标签和展开大小均可由Worker运行时门验证。D409变量属于gfx906运行时兼容事实，由拥有设备探测和容器构造的Worker注入更符合职责边界；限定到实时gfx906避免把Z100L修复推广到未测试设备。 |
| D413 | 复用隔离缓存的Managed门与授权边界 | 复用`rust/scripts/m8acc5h_106`生命周期工具和`dtk26.04-z100l-source-build`缓存；固定Worker `m8acc5h-z100l-worker-a1`、Cluster `m8acc5h-z100l-cluster-a1`、Model `m8acc5h-z100l-qwen25-05b-a1`、本地镜像ID、DCU0和`dtype=bfloat16`。preflight及正式入口禁止Registry访问、`docker pull`、主Docker导入和空缓存创建；缓存缺少精确镜像即失败。正式门仍要求完整状态链、两条推理路径、日志、幂等、cleanup与独立post-audit，并须绑定最终HEAD、preflight manifest和stage的新一次性明确授权。 | 该方案验证Rust Worker真实Managed生命周期，同时保持D411的镜像存储边界和结果可归因性。自动Runner选择、镜像导出/交付、多DCU及其他架构继续是独立阶段；只读preflight不会隐式授权启动隔离daemon、Worker、vLLM或DCU负载。 |
| D414 | Managed门切换到106 Rust Server端口9000 | 用户确认106 Rust Server已由18091迁移到9000。`m8acc5h_106`用单一`server_port=9000`同时生成106本机API URL和海光反向Unix Socket目标；远端Worker仍只访问回环代理28091，其他隔离与授权边界不变。旧18091签发或保存的Key不得复用，必须由9000服务新建平台管理Key。 | 最终HEAD首次preflight a1在构建和二进制身份门后访问旧18091的Cluster接口得到401；用户随后说明端口迁移，9000 health为200，而同一Key对9000的Cluster和Model接口也均为401，证明代码输入和凭据发行方都已漂移。a1在打开海光SSH master前失败，没有Docker、Server资源或DCU副作用；将端口集中为一个常量可避免API调用与反向转发再次分叉。 |
| D415 | 纠正Managed门目标为106 Rust Server端口18092 | 用户立即纠正目标URL为`http://10.213.80.106:18092`，本决策取代D414的9000目标但保留其错误判断记录。`server_port`、106本机API和海光反向Unix Socket统一改为18092；远端代理28091及全部隔离、镜像和授权边界不变。现有Key访问18092的`/v2/clusters`返回200，故无需再次签发；`/v1/models`的401不属于preflight管理面。 | 9000 health为200但管理Key完全无效，说明它是106上的其他服务；18092已用同一Key返回管理资源，符合用户给出的真实Rust Server URL。18092随后出现health和管理请求间歇性超时，属于运行环境稳定性问题，必须在新最终HEAD的只读preflight中失败关闭，不能通过放宽10秒健康门掩盖。 |
| D416 | 恢复Managed门正式目标为106 Rust Server端口18091 | 用户最终确认正常Rust Server仍为18091，18092只是另一测试Server且本项目不再访问；本决策取代D414-D415的活动目标。`server_port`、106本机API和海光反向Unix Socket统一恢复为18091，远端代理28091与其他冻结边界不变。18092的响应、连接和稳定性不再是本门输入或阻断。 | 18091从D361-D413起一直是本阶段正式控制面，首次a1的401由过期/错误发行方Key触发，并不证明端口错误。两次口头端口修订已经产生可追溯但不计分的诊断；以用户最终确认和既有协议连续性恢复18091，避免把无关测试Server纳入Rust Worker结论。18091仍需新签发有效平台管理Key，之后才可运行新最终HEAD的只读preflight。 |
| D417 | 修正M8-ACC.5H管理Key文件名 | 工具固定读取`/home/wujiaxing/.config/gpustack-rust/m8acc5h-management-api-key`，不再使用历史误拼的`m8acc3h-management-api-key`；self-test锁定文件名。旧文件不删除，但不再作为本门凭据输入。 | 新Key已按阶段名称安全保存，18091管理接口返回200并可见3个Cluster；工具仍读取2026-12-01的旧`m8acc3h`文件并得到401，造成端口误判和重复凭据操作。直接修正配置比复制新秘密到错误名称更安全、可理解，也消除未来维护歧义。 |
| D418 | 对齐Python Worker的HSA优先海光架构识别 | Rust海光Provider先从HSA GPU agent读取架构名称，并按BDF优先、稳定UUID兜底关联ROCm SMI设备；HSA库、枚举或匹配不可用时继续使用现有ROCm SMI graphics version。`gpustack-accelerator-smi`只封装所需的HSA初始化、GPU agent枚举、name、UUID和BDF安全子集。Managed门继续严格要求Z100L为`gfx906`，不接受`gfx916`，不修改Runner或Server；失败证据在比较前保存完整Worker响应并报告期望值和实际值。 | Managed formal attempt 1中Rust Server完整保存了Rust Worker上报的`compute_capability=gfx916`，说明字段没有被Server丢弃。现场只读验证显示同一Z100L的ROCm SMI返回数值`916`，HSA agent名称为`gfx906`，KFD `gfx_target_version`为`90106`；原`gpustack-runtime`也明确优先HSA、仅在缺失时回退ROCm SMI。Rust此前只实现了回退路径，既导致控制面身份错误，也会漏掉D412的skinny GEMM环境注入。恢复上游优先级比放宽门禁或按型号硬编码更准确，并保留其他海光环境的兼容回退。 |
| D419 | 将Z100L Managed正式资源名冻结为a3 | Cluster、Worker和Model分别固定为`m8acc5h-z100l-cluster-a3`、`m8acc5h-z100l-worker-a3`和`m8acc5h-z100l-qwen25-05b-a3`，取代D413中的a1活动名称。只修改Server资源身份；模型文件、Runner镜像、DCU0、端口、远端目录、状态链、cleanup和成功标准不变。不得为了复用a1而直接删除Server数据库中的软删除记录。 | formal attempt 2的首个写入被Server以409拒绝，明确说明软删除的a1 Cluster仍占用唯一名称；该次在Worker、Model、容器和DCU负载之前停止且三层回滚审计PASS。使用用户确认的新唯一后缀可遵守Server语义，同时保持被测实现和工作负载不变。 |
| D420 | 按双层契约校验Managed持久manifest | formal工具必须分别校验顶层`ManagedRuntimeManifest`的schema 1及其嵌套`WorkloadSpecV2`的schema 3；顶层继续绑定Instance和Worker身份，backend、DCU0和不可变Runner从嵌套`spec`读取。self-test必须接受正确双层结构并拒绝旧的扁平结构。Worker持久格式不改，容器、状态链、推理和成功标准不放宽。 | formal attempt 3已证明Worker 428上报两张`gfx906`、Instance 127完成五状态链并进入running，容器审计通过到manifest步骤。现场manifest与Rust `ManagedRuntimeManifest`类型及存储单测一致：顶层schema 1、嵌套spec schema 3；formal工具却要求顶层3并从顶层读取spec字段。该失败属于验证工具层级错误，不是Worker数据漂移。 |
| D421 | Rust Server软删除资源名按正式attempt单次使用 | 一旦某次formal成功创建Cluster，其Cluster、Worker和Model冻结名称均视为已消费，后续attempt不得复用，即使活动列表和cleanup均显示对象已删除。formal attempt 5固定使用全新a5后缀；历史a1/a3名称不删除、不恢复。每次名称轮换仍须进入最终HEAD、self-test、只读preflight和新授权。 | formal attempt 4的a5 preflight确认a3活动资源为0，但首个Cluster创建仍返回409，明确说明attempt 3软删除的a3 Cluster继续占用唯一名。活动API不能证明名称在软删除存储中可用；把已创建名称视为永久消费比修改数据库或反复碰撞更符合Server语义。 |
| D422 | Z100L Managed形式化通过与语义推理分离 | `validate_chat`必须要求响应正文去除首尾空白后精确等于固定标记`HYGON_OK`，不能只接受非空OpenAI响应。formal attempt 5的生命周期、双层manifest、容器边界、Server/Worker路由、日志、三次容器幂等和三层回滚证据均保留为PASS，但其乱码正文不能作为语义推理通过；M8-ACC.5H保持未最终接受。修正后必须进入新HEAD、self-test、只读preflight和新一次性授权。 | attempt 5的固定请求明确要求“Reply with exactly: HYGON_OK”，Server、Worker直连和三次重复调用均返回HTTP 200及完整OpenAI结构，但正文是稳定乱码。旧验证器只检查非空，导致工具状态与请求意图不一致。把精确标记作为验收门可在不扩大模型质量评价范围的前提下捕获计算、Runner或模型兼容错误。 |
| D423 | attempt 5消费a5资源名并使a8预检失效 | formal attempt 6的Cluster、Worker和Model统一轮换为从未创建过的a6后缀。最终HEAD`5f6a3300`上的preflight a8保留为环境与工具PASS证据，但其配置仍冻结a5名称，不得用于formal授权；名称修订必须进入新HEAD、self-test和全新preflight。 | D421已经规定成功创建过的正式资源名永久消费。attempt 5创建并软删除a5 Cluster、Worker和Model后，活动列表归零不代表唯一约束可复用；直接以a8授权必然重现409。主动轮换只改变Server资源身份，不改变Runner、模型、DCU0、状态链或语义门。 |
| D424 | 收窄D410-D411并先做BF16语义单变量诊断 | D410的四级结果只接受无卡元数据、Torch/Triton、RMSNorm、模型就绪、HTTP结构和确定性，不再作为语义推理通过；D411继续冻结镜像与存储边界。下一门复用同一镜像、模型、DCU0和启动参数，只增加`VLLM_DCU_BF16=1`，以三次精确`HYGON_OK` chat为成功门，并使用独立容器、端口、目录、stage、watchdog和post-audit；不创建Server资源。 | 封存的旧诊断completion正文同样是乱码，且其日志与Managed attempt 5具有相同BF16转FP16、Triton API和rocBLASLt告警，证明乱码在Server/Worker代理之外已经存在。Runner源码明确允许用`VLLM_DCU_BF16=1`保留仿真BF16路径，因此先改变这一个变量能以最小成本验证默认强制FP16是否为必要条件；若仍失败，再独立隔离Triton/BLAS，不能盲目重跑Managed。 |
| D425 | BF16语义单变量结果与下一诊断边界 | formal a1保持`FAIL/vllm`：容器命令已导出`VLLM_DCU_BF16=1`，引擎保持`torch.bfloat16`，BF16 RMSNorm数值通过且vLLM健康，但首个精确chat仍输出乱码。该结果排除默认BF16转FP16是乱码的充分根因，不接受把该变量注入Worker作为修复。下一候选是同镜像、同模型、零设备、network none的CPU/FP32 Transformers参考；该工具可以离线实现，但其协议和实际容器须用户另行确认，Triton/BLAS修改与Managed attempt 6继续禁止。 | BF16 formal manifest为`8f2307690db7fadb97fb389018c86e5d94569e2a80dc574e87e4ef2c3e35a2f0`；watchdog cleanup和post-audit均PASS。相同乱码在两种DCU dtype路径出现，而Triton API与rocBLASLt告警仍共同存在。先用CPU参考验证模型文件、tokenizer及chat模板，比同时修改Triton或BLAS更能保持单变量归因；CPU正确后才把问题收敛到DCU计算栈。 |
| D426 | CPU参考改用自然语义基线并增加三段差分 | 零设备CPU/FP32 formal a1保持`FAIL/cpu_reference`：同一模型和chat模板对固定提示生成`Polygon_OK`，没有精确复现任意标记`HYGON_OK`。该结果不把模型或CPU路径判为乱码；它证明原精确标记不能单独充当0.5B模型的语义oracle。下一诊断改用简单自然问题建立CPU/FP32文本和token基线，再依次比较直接Transformers BF16/DCU0与vLLM BF16/DCU0；每一级使用相同渲染输入、greedy解码和有界token数，前一级失败不得进入后一级。仍不创建Server资源，DCU阶段只映射DCU0并拒绝DCU1。 | CPU输出具有可读结构且与BF16 vLLM乱码共同以`Polygon`开头，说明tokenizer/chat模板能够形成一致首段，但后续DCU生成发生分歧；与此同时，小模型没有义务逐字复制未登录词`HYGON`，所以旧门禁混合了指令遵循能力与计算正确性。先冻结自然问题的CPU结果，再比较直接PyTorch和vLLM，可以分别定位模型/模板、DTK/PyTorch执行以及vLLM自定义kernel三层，而不必先修改Triton或rocBLASLt。 |
| D427 | 先用树内eager attention隔离vLLM乱码 | 自然问题差分formal a1保持`FAIL/vllm`：CPU/FP32与直接Transformers BF16/DCU0的文本和token ID完全一致，vLLM在两题上只保留正确首答案，随后生成混合乱码。下一诊断保持固定镜像、模型、BF16、DCU0、vLLM参数和自然问题不变，只增加`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`；该开关在同一`TritonAttentionImpl`内分别以树内eager参考替换prefill与decode unified-attention。不得同时切换`ROCM_ATTN`、修改Triton或重跑Managed。 | 该结果已排除模型、tokenizer、chat模板、基础Transformers BF16、DTK设备执行和DCU0硬件作为充分根因。固定源码为gfx906优先TRITON_ATTN，并把eager fallback明确标为验证其余栈的临时路径；它保持KV cache布局与其他vLLM组件不变，比切换ROCM_ATTN具有更强的单变量归因。只有该门通过后，才评估Triton unified-attention构建或补丁修复。 |
| D428 | 接受eager-attention单变量命中并停止盲目重跑Managed | 最终HEAD`e827b9873cbf33714f0bda6233ac8b0465267ff2`上的只读preflight和formal a1均PASS。同一镜像、模型、BF16、DCU0、提示、vLLM参数及HTTP路径只增加`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`后，两题精确返回`4`和`Paris`，不再追加乱码。该结果把gfx906 Triton unified-attention确定为当前冻结栈产生语义分歧的必要条件；但该环境变量仍是诊断旁路，不自动成为Rust Worker默认配置，也不等于已修复kernel或达到生产性能。下一阶段先设计unified-attention修复或受限fallback的正确性、长上下文、连续解码和性能验收，再重新执行独立Runner语义门及Managed attempt 6。 | formal证据manifest文件SHA-256为`7c6be99af17760dc9304e1a647319d2f83943f1365b82a0e9dd4d7e9f983c5a9`，独立post-audit manifest文件SHA-256为`8926588f380cefeaf103446985c8e5ee14a89d861365d1286161cdec05d63753`。授权已退休，容器、隔离daemon、进程、端口、mount和临时目录归零，DCU与主Docker恢复基线。单次短回答只能证明定位和基本正确性，不能证明吞吐、显存、长序列或并发可接受；因此继续重跑未带修复的Managed只会复现已知乱码。 |
| D429 | 在fallback产品化前执行真实Qwen attention形状的kernel差分 | 下一诊断继续固定NumPy1 Runner镜像、DTK/Triton/vLLM栈和DCU0，但不挂载模型、不访问Server、不创建GPUStack资源；直接比较v1 unified-attention与已验证树内eager参考。输入冻结为Qwen2.5-0.5B的14个Q head、2个KV head、head size 64、GQA 7和block size 16：prefill使用真实43-token长度，decode覆盖KV 44/128/512/2048，并分别运行默认split-KV segment策略与单segment隔离臂；BF16和FP16各执行，全部case重复3次。BF16以`atol=rtol=0.03`、FP16以`atol=rtol=0.001`分类，同时保留NaN/Inf、最大绝对/相对误差、首个错位、错位数和输出哈希。错值或kernel子进程失败是诊断结果，不自动等同于工具失败；矩阵缺失、隔离失效或清理失败才使实验无效。 | 当前gfx906专项测试主要覆盖宽head和GQA 1/2/4/6/8，没有覆盖真实`head_dim=64 + GQA7`的因果prefill/decode；现有Triton源码已经包含历史VEGA/CDNA与DPP修订，不能无证据重复套用旧补丁。该差分可区分2D prefill、3D decode、segment reduction和BF16特定lowering，再决定最小kernel修复。工具提交`dd3e1e75`已通过216项Worker单测、3项characterization、6项package contract、格式、Clippy、workspace check和两套M8 self-test；真实DCU执行仍须最终HEAD只读preflight和新一次性授权。Worker不得提前注入eager fallback，Managed attempt 6继续禁止。 |
| D430 | 修正decode分段工作区的物理步长，不把eager fallback产品化 | 接受formal a1的18项完整矩阵，并把最小修复限定在冻结vLLM源码的unified-attention writer：为`kernel_unified_attention_3d`和`kernel_unified_attention_3d_mq2`显式传入工作区物理`SEG_STRIDE`，所有`segm_output`、`segm_max`和`segm_expsum`写入偏移使用该步长；`NUM_SEGMENTS_PER_SEQ`只用于活动segment的网格和计算。`reduce_segments`继续按张量真实第三维读取。修复以受哈希保护的源码overlay进入离线Runner构建，不修改Rust Worker默认环境，不强制所有长度使用256个活动segment，也不把reducer改为读取紧密活动步长。 | formal a1中18/18项均完成、三次输出确定、无NaN/Inf；11项数值通过，7项不匹配。BF16 prefill通过，FP16 prefill仅1个元素轻微越界；KV 44/128/512的BF16和FP16默认多segment共6项大面积错值，而相同输入的单segment全部通过；KV 2048默认与单segment全部通过。源码审计进一步确认工作区容量固定为256，短KV活动segment为16：writer用活动segment数作物理stride，reducer却用工作区容量读取，首错稳定落在head 1；KV 2048时活动数恰等于容量256，所以问题消失。这一地址公式与矩阵逐项吻合，已形成直接根因。修复后仍须先跑model-free正反回归和新的18项正式差分，再重建不可变Runner并重跑语义门；Managed attempt 6保持禁止。 |
| D431 | 用后置、三哈希绑定的源码overlay交付segment stride修复 | 固定目标原文件SHA-256 `a0ab1ecf...5758a`、零上下文overlay SHA-256 `5b968f4c...109a5`和应用后文件SHA-256 `8e58fb53...dfe0`。构建上下文先在独立临时副本上以GNU patch `--fuzz=0`应用并核对三重身份，再只把应用后的目标Python文件复制到Docker context；Dockerfile在既有扩展、text-only shim和CLI层之后替换源文件并再次核对前后哈希，输出新标签`gpustack/z100l-vllm:gfx906-ea1623ed-segstride1`及overlay label。 | unified-attention是Python/Triton JIT源码，修复不改变已编译的vLLM C++扩展、Triton wheel或NumPy兼容层。后置薄层既保持单变量，又允许复用已经验收的重型缓存。零上下文diff避免固定上游源码的尾随空格使GNU patch误拒绝；完整原文件哈希和最终文件哈希仍使错版本、错位置或部分应用失败关闭。Hygon GNU patch 2.7.6已在临时副本零fuzz应用并得到精确最终哈希，原源码仓库保持clean；这只是离线工具实现通过，不是新Runner已经构建或DCU矩阵已经修复。 |
| D432 | Segment stride overlay必须位于NumPy1兼容链末尾 | D431的三哈希、零fuzz应用和只替换单一Python/Triton JIT文件的契约保持不变，但撤销其直接挂接原始源码Runner的输出方案。原始源码构建工具恢复为已验收的`gpustack/z100l-vllm:gfx906-ea1623ed`；Overlay改由NumPy1兼容构建链在完成NumPy 1.26.4、OpenCV 4.11.0.86、CuPy清理、元数据重生成和零设备ABI审计后应用，输出唯一新标签`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`。新阶段使用独立目录、容器标签、进程模式和授权stage，不覆盖`numpy1`历史产物；构建仍为`--network=none`、零设备映射，不重新编译Torch、Triton或vLLM扩展。 | 首次只读source-build preflight a1在旧全量构建的120 GB空间门停止；复核同时发现D431候选以原始源码镜像为父链，未包含已经验收且真实推理依赖的NumPy1/OpenCV兼容层。仅降低空间阈值会构建出重新引入NumPy ABI失败的错误候选，因此旧输出方案失效，a1保留为`STOP`证据且不得重试或用于授权。把Overlay移到NumPy1链末尾保持修复单变量，同时复用已接受的源码和兼容层缓存。 |
| D433 | 接受NumPy1 segment stride零设备候选进入真实DCU差分 | 用户审阅并接受formal build a1。候选镜像固定为`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`、`sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`、linux/amd64、展开大小87,540,465,213字节；artifact manifest SHA-256固定为`8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9`。接受范围仅为镜像构建、NumPy ABI、依赖差分、Overlay三哈希、零设备审计和完整清理，允许进入真实DCU0 kernel差分候选；不等于kernel修复、自然问题语义或Managed已通过。 | formal build绑定最终HEAD和只读preflight，通过NumPy/OpenCV/Torch/Triton/vLLM、Torch/NumPy往返、19到17项精确依赖差分、Overlay最终哈希、制品清单、主Docker恒等、零设备以及cleanup/post-audit。用户确认结果没有问题，因此可以晋级到D430冻结的下一门，但仍须用真实gfx906执行同一18项矩阵。 |
| D434 | 新候选复用同一18项矩阵而不改写历史工具身份 | 保留旧`AttentionKernelConfig`及旧NumPy1镜像的可复现入口；新增`AttentionKernelOverlayConfig`和独立Shell入口，只覆盖D433镜像、artifact、容器前缀、owner label、端口、远端路径和preflight/authorization/result stage。探针源码、18项case顺序、Q/KV head形状、head size、seed、dtype、容差、三次重复、DCU0设备映射、DCU1空闲门和结果解析全部复用；工具核心增加显式config dispatch，默认入口行为不变。正式执行前必须在新最终HEAD完成无设备self-test和只读preflight，DCU formal仍须单独授权。 | 直接修改旧配置会使已完成formal a1难以按原身份复现，复制整套探针又可能让新旧判定逻辑漂移。显式配置注入既把唯一自变量限制为Runner镜像，又给新尝试独立清理边界；先做只读preflight可验证新镜像确实存在于隔离缓存、artifact完整、两张DCU空闲且无目标残留。 |
| D435 | Unix socket路径失败不进入数值结论，并缩短隔离运行根 | Overlay formal a1在任何容器和kernel case启动前因containerd debug socket超过104字节而失败，固定为非评分基础设施失败。仅把该阶段`remote_run_root`缩短为`/run/gs-z1-ak-s1`；cleanup先验证socket后的daemon可响应，失效socket只记录而不阻止后续受保护目录收敛。测试必须显式约束嵌套containerd socket长度小于104字节和失效socket幂等清理。镜像、probe、18项矩阵、数值门和设备隔离均不变；旧preflight和授权不得复用，新最终HEAD必须重新preflight并取得新授权。 | formal manifest证明失败步骤为`start_docker`，没有生成矩阵；独立post-audit证明主Docker、两张DCU和远端环境完整恢复。把它解释为kernel结果会混淆基础设施与数值变量。短运行根消除Unix socket平台限制，而daemon健康探测使cleanup能够处理“进程已退出但socket inode仍在”的常见中间状态；路径规范、root所有权、精确进程和mount检查继续防止越界删除。 |
| D436 | 接受Segment-stride decode修复并拆分FP16 2D prefill精度问题 | 用户接受formal a2为本阶段验收通过。能力结论严格限定为：Overlay候选在BF16/FP16、KV 44/128/512/2048及默认/单segment下的16个decode case全部满足原容差，D430定位的3D writer/reducer物理stride错位已消除。`prefill-float16-2d`仍如实记录为单元素越过`0.001`门、最大绝对误差`0.001953125`，作为未修改2D路径的独立精度问题；不得宣称18/18或事后放宽容差。用户确认主Docker漂移对象由其下载并授权删除，精确无force清理后reconciled post-audit PASS，故该外部漂移不再阻止decode修复验收。下一阶段可进入新镜像自然问题语义复核，但真实DCU运行仍须新HEAD preflight和独立授权；Managed不自动解锁。 | 18项均完成、每项三次确定、无NaN/Inf和执行错误；修复目标内16个decode从旧矩阵的6项默认segment失败变为全部通过，单segment与KV2048对照继续通过，形成直接A/B证据。唯一剩余误差位于不使用本次3D segment writer的2D prefill，混入decode修复的成败会扩大修复范围。原post-audit FAIL和外部Docker事件继续保留，清理证据manifest `ffcf404d...b63272`及reconciled post-audit manifest `21f82a0a...6f9d0`证明最终恢复完整。 |
| D437 | 修复镜像自然语义门只复核vLLM且禁止eager attention回退 | 新门固定使用`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`及镜像ID`sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`，复用D426-D427冻结的Qwen2.5-0.5B、BF16、greedy解码、两项自然问题和精确答案`4`、`Paris`。只运行vLLM HTTP层，不重复已经通过的CPU/FP32与直接Transformers BF16基线；环境仅保留`VLLM_DCU_BF16=1`和`VLLM_ROCM_USE_SKINNY_GEMM=0`，明确禁止`VLLM_GFX906_ATTN_EAGER_FALLBACK`。工具使用独立容器、owner label、端口23268、远端目录、短运行根`/run/gs-z1-nat-s1`及stage；正式窗口只映射DCU0，不创建Server资源。 | D427已经证明同一模型和自然问题在CPU/FP32及直接Transformers BF16/DCU0上文本和token ID一致，当前唯一待验证变量是Segment-stride修复后的vLLM unified-attention。重复前两层既不能增加归因能力，也扩大设备窗口。复用已验收探针与vLLM执行函数可保持语义判定一致；独立身份和无eager回退环境则保证结果只归因于修复镜像。工具提交`187171ce`只完成无设备实现和自测，真实运行仍须最终HEAD只读preflight及新的单次授权，Managed attempt 6继续禁止。 |
| D438 | Segment-stride修复镜像自然语义formal进入审阅 | formal a1技术结果为`ready_for_review`：固定镜像在仅DCU0的vLLM HTTP路径上精确返回`4`和`Paris`，没有启用`VLLM_GFX906_ATTN_EAGER_FALLBACK`。真实容器命令同时导出`VLLM_DCU_BF16=1 VLLM_ROCM_USE_SKINNY_GEMM=0`；`--enforce-eager`只关闭vLLM图捕获，不是D428的attention回退。容器非privileged，只映射DCU0四个设备节点，模型、探针和hyhal均只读；运行期间DCU0显存51%，DCU1为0%。自动cleanup、授权退役和独立post-audit均PASS，主Docker无漂移。该结果须由用户审阅后才能标记自然语义门`accepted`，且不自动授权Managed attempt 6。 | preflight、formal和post-audit分别绑定manifest `2aa1563a...14d7d5`、`29f6bc00...fcca64e`和`557b1ed2...e939e1`；formal 54项及post-audit 7项清单均独立复算通过。两题响应、实际镜像ID、完整容器inspect、运行期间hy-smi、清理和最终环境都进入证据链，证明正确响应来自修复后的unified-attention路径而非计划推断或fallback。审阅边界避免把单设备显式Runner结果直接推广为Worker Managed生命周期、自动镜像选择或多DCU能力。 |
| D439 | 接受Z100L修复镜像自然语义门 | 用户审阅D438后确认结果没有问题，`z100l_segstride1_natural_semantic`更新为`accepted`。接受范围是固定Segment-stride镜像、Qwen2.5-0.5B、BF16、单DCU0和显式vLLM HTTP路径能在无attention eager fallback时精确回答两项冻结自然问题，并完成隔离与恢复审计。该接受只解锁下一阶段方案讨论；Managed attempt 6、Runner自动选择、多DCU、镜像分发和Server资源操作均须独立设计、最终HEAD preflight和新授权。 | 用户接受建立在formal与post-audit均PASS、DCU1全程空闲、主Docker无漂移及54+7项证据复算通过之上。把能力边界冻结在已实测范围，既允许从Runner单体语义诊断返回Rust Worker Managed链路，又避免把显式镜像候选误写成自动选择已经实现。 |
| D440 | Managed attempt 6先验证显式修复镜像并复用完整语义配方 | attempt 6继续使用未消费的a6 Cluster、Worker和Model名称，只通过`Model.image_name`显式固定Segment-stride镜像ID`sha256:6753bb55...0df0`，不在同一阶段实现或验证Runner自动选择。Hygon注入器对实时`DTK + gfx906`同时设置`VLLM_DCU_BF16=1`和`VLLM_ROCM_USE_SKINNY_GEMM=0`，并继续禁止`VLLM_GFX906_ATTN_EAGER_FALLBACK`；这取代D412中只有skinny GEMM变量的活动配方，但不把BF16变量解释为独立根因修复。Managed成功门把任意标记改为D437-D439已经验真的两项自然问题，Server路由和Worker直连均须精确返回`4`与`Paris`，随后经Server再重复三轮并证明容器ID不变、重启数为0。正式运行仍须最终治理HEAD的新只读preflight和一次性授权。 | D425已经证明BF16变量单独不能修复旧镜像乱码；D438-D439则证明Segment-stride镜像在BF16、关闭skinny GEMM且无attention fallback的组合配方下能够给出正确自然语义。Managed门应复现这套已验收运行输入，而不是重新引入旧镜像、旧`HYGON_OK` oracle或同时增加自动选择变量。实现提交`d06ba034`在106通过Hygon定向9项、Worker 216项、3项characterization、6项package contract、workspace check、全目标Clippy和完整工具self-test，且没有连接海光或启动DCU负载。 |
| D441 | Z100L修复镜像Managed attempt 6技术结果进入审阅 | 最终授权HEAD`bdfd913a1ce4f367251a837b1cf3cc3ecd7d5522`上的a2只读preflight、formal、主cleanup和独立post-audit均PASS。Rust Worker完成唯一a6 Cluster、Worker、Model和Instance的Managed生命周期；WebSocket事件精确覆盖`pending/scheduled/initializing/starting/running`，轮询链从scheduled采样到running。固定修复镜像的容器非privileged、只映射DCU0四个节点、包含BF16与关闭skinny GEMM变量且不含attention fallback。Server和Worker直连两题分别精确返回`4`和`Paris`，Server路径再重复三轮且容器ID不变、零重启。技术状态更新为`ready_for_review`；用户审阅前不标记M8-ACC.5H最终accepted，也不自动开始Runner catalog选择。 | 四份证据manifest分别为preflight `30d9a47f...00fff`、formal `593952a6...71829`、cleanup `7edbdd5d...e200b`和post-audit `2ffbaf87...7a8d6`，均独立复算通过。cleanup删除Cluster 13、Worker 430、Model 37及Instance 129相关对象；post-audit证明两张DCU恢复idle、实验进程/端口/目录/mount归零、主Docker逐项不变、固定Runner缓存保留。一次性授权已退役，watchdog补救清理未触发。该证据首次把D439的显式Runner语义能力提升到Rust Worker Managed完整链路，但仍未测试自动选择、镜像分发、多DCU或其他海光架构。 |

## 2026-12-12 M8-ACC.5H Managed结果接受与常驻联调节点

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D442 | 接受Z100L修复镜像Managed attempt 6 | 用户审阅D441后确认结果没有问题，`z100l_segstride1_managed_attempt6`更新为`accepted`。接受范围严格保持为固定Segment-stride镜像、Qwen2.5-0.5B、单DCU0、显式不可变镜像ID和Rust Worker Managed完整生命周期；Runner自动选择、镜像分发、多DCU、其他海光型号和FP16 2D prefill精度均未被接受。 | formal、cleanup和post-audit均PASS，四份manifest已独立复算，一次性资源和授权已经退役。把技术PASS与用户审阅分别记录，既闭合本门，又不提前解锁尚未实现的自动选择能力。 |
| D443 | 在Runner自动选择设计前建立非正式常驻海光联调节点 | 在106建立系统级`gpustack-z100l-tunnel.service`，以`wujiaxing`身份维持到海光的反向Unix Socket；海光建立隔离Docker、loopback代理和Rust Worker三个root systemd服务。长期Cluster为`hygon-z100l-cluster`（ID 14），Worker为`hygon-z100l-worker`（ID 431），注册地址`192.168.10.15:22150/22151`，服务端状态为`ready`。Worker继续使用受保护的隔离Docker缓存和显式镜像ID，不把常驻节点当作formal证据，也不自动启动模型容器。 | 用户需要在前端持续看到DCU节点并在Runner自动选择实现前进行显式镜像联调。106的用户systemd未启用linger，因此隧道必须由系统级unit托管；海光不能直连106的18091，故沿用已验收的Unix Socket加127.0.0.1:28091代理拓扑。最终跨机health/ready/metrics均为200，四个unit均enabled/active，隔离容器为0，两张DCU保持idle。 |

## 2026-12-21 M8-DL 远程模型来源与 Worker 架构

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D444 | 扩展 D008 的模型来源 | 保留 D318 的本地路径语义。Managed 增加公开 ModelScope 完整仓库，支持独立预下载和部署时自动下载。暂缓 Hugging Face、私有认证、模型库和单文件筛选。 | 先打通组内机器可访问的来源，预下载可独立验证网络和磁盘行为。 |
| D445 | 隔离文件准备与实例协调 | 新增纯 Rust 的 `gpustack-model-hub`，使用 reqwest、Tokio 和 SHA-256 处理仓库协议与传输。Worker 内的 `ModelFileManager` 统一管理本地解析和远程任务，订阅现有 `DesiredState`。沿用 `worker run` 与现有 Supervisor。 | 独立异步任务限制模型和文件两级并发，避免长下载阻塞实例协调。先用回归测试固定本地行为，再迁移职责，不增加 Watch 或启动模式。 |
| D446 | 缓存与恢复 | 下载前把版本解析为固定 commit，按来源、仓库、版本隔离缓存。临时数据与正式目录分开，支持流式传输、Range 续传、去重、取消和重启恢复。逐文件校验大小与 SHA-256，完整发布后才上报 ready。 | Server 决定任务是否有效，磁盘证据决定可复用字节。防止不同版本混用、半成品挂载和重复下载。 |
| D447 | Server 与 Worker 并行推进 | Worker 负责文件准备和运行时，Server 负责资源、实例关联与状态推进。独立预下载和自动部署分别验证，先分离两端开发依赖。 | 独立创建 ModelFile 缺少 HTTP 入口时仍可进行离线开发。接口细节、CLI 参数和验收阶段见[讨论稿](m8dl-modelscope-contract.md)，尚未冻结。 |

## 2026-12-21 M8-DL 接口边界与分阶段计划

| ID | 决策项 | 已接受方案 | 理由 |
|---|---|---|---|
| D448 | 对外命令与文件生命周期 | 保留本地入口。远程预下载和直接部署使用 `--source model_scope --model-id <组织/仓库>`。部署自动匹配有效文件，沿用 downloading、ready、error。默认只删元数据，物理清理须显式授权且排除本地来源。内部固定 commit，指定 revision 后续扩展。 | 同一 Worker 上预下载与部署共享有效快照，避免重复下载和隐式清盘。已关联 ready 的实例可以立即推进，冷启动仍须验证文件阶段。 |
| D449 | 六阶段实施与 Server 交付 | 依次开展本地回归与拆分、下载引擎、Worker 任务管理、独立预下载、自动部署、可靠性与回归。前 3 阶段离线进行。两条 Server 联调路径的前置条件分别核验。 | [Server 需求](m8dl-rust-server-requirements.md)明确两端职责、示例和验收。确认产品方案不代表 Server 已支持，条件写入、并发取消和后续扩展仍需双方协商。 |
