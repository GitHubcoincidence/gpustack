# Rust Worker：架构与接口设计

## 职责与边界

Rust Worker 负责节点资源盘点、连接 Server、提供 Worker HTTP API、协调期望状态与实际状态、管理 Docker 工作负载生命周期、检查 vLLM 健康状态、提供日志以及故障恢复。它不负责模型业务状态、调度策略、网关路由、用户授权或 vLLM 本身的实现。

现有 Server 仍是 Managed 模型规格、调度位置和期望生命周期的权威来源。Runner 镜像继续承载 Python、vLLM 与厂商运行时。Rust runtime 只替换所需的 Docker、加速卡资源与系统功能。

## Workspace 边界

已接受的初始 workspace 为：

```text
rust/
  Cargo.toml
  Cargo.lock
  crates/
    gpustack-cli/
    gpustack-client/
    gpustack-worker/
    gpustack-runtime/
  docs/
```

四个 crate 是稳定的职责边界：

- `gpustack-cli`：命令解析、context、输出、退出码与命令路由。
- `gpustack-client`：类型化 Server REST、watch stream、Worker 注册与 OpenAI-compatible 推理客户端。
- `gpustack-worker`：supervisor、HTTP API、期望状态来源、reconciler、vLLM 规划、状态上报、本地状态与日志服务。
- `gpustack-runtime`：Docker Engine API、厂商加速卡适配、宿主机资源信息、工作负载状态与日志原语。

在出现明确且有证据支持的依赖边界前，不增加 `common` 或 `types` crate。

<a id="m8dl-hub"></a>
### M8-DL 文件准备与下载库

统一 `worker run` 的 Supervisor 分别管理 `managed_instances` 和 `managed_files`，
二者订阅同一份 DesiredState。Linux 下 [ModelFileManager](../crates/gpustack-worker/src/managed/file_manager.rs)
并行处理 local_path 和 model_scope。两条处理路径沿用同一控制面与关停信号。远程文件准备使用
[gpustack-model-hub](../crates/gpustack-model-hub/src/lib.rs)，库不接收 GPUStack 资源 ID、业务凭据或 GPU 选择参数。
DL.3 处理已分配的 ModelFile，DL.5 接入远程实例初始化和 Runner 挂载。

#### 快照下载库

1. 调用方提供按授权范围隔离的、属于当前用户的私有缓存根目录（0700）。`ModelScope::resolve`
   先取 master 的 40 位提交号，再用该提交号递归查询文件，逐项检查路径、字节数和 SHA-256。
   元数据上限 16 MiB。若清单提示仍有后续页或缺少必要字段，拒绝发布。
2. 缓存目录名来自来源、仓库与提交号。清单与空的 partial 目录一起安装，完整清单位于模型目录外。
   调用方应在传输前持久化返回的 Pin（仓库、提交、清单摘要）。重启时复核任务归属并用原 Pin 恢复。
   新任务允许重新解析 master。同一提交对应不同清单时返回错误。
3. `ModelScope::download` 互斥处理同一快照。文件并发可配置为 1–16。瞬时传输错误与
   HTTP 408、429、5xx 最多额外重试两次。续传仅在 206 区间与剩余字节完全匹配时追加，
   合法的 200 让临时文件从头写入。进度回调报告单文件绝对偏移和仓库总字节，重写时偏移会回落。
4. 发布与复用均核对整个目录、文件大小和摘要。使用相对目录描述符逐级打开文件，拒绝链接和越界。
   通过校验后用 Linux 的 RENAME_NOREPLACE 将 partial 原子改名为 model，保留已有发布目标。
   返回 Published 后才允许调用方按 Server 契约再核验归属并上报 ready。已发布目录损坏时保留原内容并报错。

#### Worker 下载任务

1. [任务协调](../crates/gpustack-worker/src/managed/file_manager/remote.rs)只接收分配给本机、
   归属明确、状态为 downloading 的公开 ModelScope 整仓任务。重复事件按文件 ID 合并。
   Worker 在接单、订阅传输及写回前重新读取资源，核对创建时间、Worker、归属、仓库、状态和进度，
   并比对 Server 提供的集群与任务代次。删除、改派、换源和关停会中止对应的订阅。
2. [任务记录](../crates/gpustack-worker/src/managed/file_manager/storage.rs)存放在
   `<data_dir>/managed/model-scope/<scope>/task-<identity>.json`。scope 对 Server 地址、Worker UUID、
   Worker ID、归属主体和可用的集群 ID 做摘要。identity 还包含文件 ID、创建时间和仓库。
   私有目录用 0700，任务记录用 0600。首次传输前原子保存 Pin，重启按 Server 仍授权的记录恢复。
   Pin 损坏、进度大于零却找不到 Pin、传输结束时 Pin 丢失或不一致均拒绝上报 ready。
   进度为零且无 Pin 时按新任务解析，无法区分首次下载和本地记录已丢失的零进度任务。
3. [传输池](../crates/gpustack-worker/src/managed/file_manager/transfer.rs)按 scope 目录、仓库、
   commit 与清单摘要共享传输。最后一个订阅退出时停止该传输，保留断点和发布目录。
   新传输取得名额后先向 Server 复查任务，避免漏收改派事件时继续访问仓库。版本解析、
   固定版本落盘和传输共用同一名额。已固定到相同快照的任务可以直接加入现有传输，
   仍需单独复查任务。建立传输时在锁内再查一次，避免并发建立重复传输。
   最多同时占用 2 个名额，每份快照最多并发传输 4 个文件。锁定快照后按剩余字节准入，
   扣除进程内其他预留及 64 MiB 余量。已发布快照只需复核。其他进程仍可消耗磁盘空间。
4. 按各文件绝对偏移汇总字节，进度只增不减。首次约 250 ms 后采样，随后每秒检查一次变化，
   无进展时约每 5 秒复核任务。发布前最多 99%。校验与发布成功后写入 ready、100%、总字节和
   单个绝对目录。下载失败写入脱敏错误并清空输出路径。通信失败或缓存忙时等待后续协调。
   对 PUT 响应重新校验整仓来源和任务身份，并逐项比对完整的 ModelFileUpdate，包括目录、
   清理策略和重试次数。仅当提交 error 且 Server 将 state_message 统一为
   `ModelScope download failed` 时，允许这一个字段与本地脱敏诊断不同，Worker 日志保留本地原因。
   其余不一致均使本轮协调失败，等待重新同步。Worker 无法据此撤销已提交的写入，
   最后一次 GET 与 PUT 之间的改派和重置仍需 Server 在写入时原子校验。

#### 远程实例与运行时校验

1. scheduled 实例经两次权威读取确认来源、归属、分配和端口输入未变化，Worker 分配端口并完整
   PUT initializing。仓库标识保持不变，local_path 为空。Server 关联文件、同步进度和错误、
   填入 resolved_path 并推进 starting。未取得有效目录的下载错误不启动 vLLM 重试。
2. [运行时协调器](../crates/gpustack-worker/src/managed/reconciler.rs)在创建、启动、健康后上报、
   接管及重启的各次规划中重新获取 Model 和 ModelInstance。远程路径还要求 Worker 身份获取的
   ModelFile 列表完整。按 Worker、正数主体和集群、整仓来源、仓库和默认目录匹配唯一记录，
   若实例返回 model_file_id 则额外核对。重名冲突、错误归属、路径或进度不一致时拒绝挂载。
   该匹配依赖 Server 在授权范围内保证唯一性。它无法证明数据库中的关联关系或防止并发更新。
3. [文件校验](../crates/gpustack-worker/src/managed/file_manager/admission.rs)只读打开既有任务记录，
   按 Pin 限定发布目录，核对清单、字节数和文件路径。首次校验逐文件计算 SHA-256，随后仍逐层
   遍历目录并核对文件身份。仅同一 Pin、目录与文件的设备号、inode、长度、mtime、ctime
   均未变化时复用内存校验结果。移除实例时回收记录，进程重启后重新完整校验。
4. WorkloadSpecV2 仅接收通过验证的发布目录，按相同绝对路径只读挂载。远程路径不会进入
   本地模型解析器。校验不解析 master，不提升 partial，不请求权重或删除文件。健康检查通过并
   再次核验后才上报 running。已接管实例确认文件关联或内容失效时撤回本地路由，保留容器。
   临时读取失败不改写 Server 业务状态。
5. 已发布推理路由后，Watch 仍可能重放 starting 快照。协调器先读取最新实例，核对分配、
   重启次数、端口和服务模型名。若同一实例已 running，则走运行中的容器、文件和健康检查，
   避免先撤回路由再重新接管。重新分配或确认文件失效时撤回路由。临时读取失败保留上次确认的路由。
   生产 /readyz 的运行时条件是已完成协调，单个实例的路由仍须独立核对。

真实联调还须检查缓存路径在 Worker 与 Runner 中的可见性和读取权限。

## 运行模式

### Managed 模式

```text
CLI 或 Web UI
  -> GPUStack Server
  -> scheduler 和 ModelInstance 期望状态
  -> Rust Worker watch/full-sync client
  -> reconciler
  -> Docker Engine
  -> gpustack/runner vLLM container
  -> direct inference endpoint
```

Managed 模式由 `gpustack-rs worker run` 启动。模型命令调用 Server，绝不直接创建生产容器。

### Lab 模式

```text
gpustack-rs worker lab ...
  -> Lab desired-state adapter
  -> 同一个 reconciler 和 WorkloadSpec
  -> 同一个 Docker runtime 和 health checker
  -> 隔离的 Lab container 和本地状态存储
```

Lab 模式不向 Server 注册，不创建 Server 数据库记录，不使用 Worker token，也不创建 gateway route。Lab 证据只属于诊断或冒烟证据，不能代替 Managed 验收证据。

Lab 使用独立的本地部署状态，不复用或伪造 Server 的 `ModelInstance` 状态：

```text
CREATED -> PREPARING -> STARTING -> RUNNING
              |            |           |
              +----------> FAILED <----+

RUNNING -> STOPPED
```

这些状态只描述一次本地实验部署。Lab 可以直接解析本地模型路径并继续启动容器，但必须复用 Managed 路径将使用的模型路径校验、分片解析、Docker planner、runtime 和健康检查；它不创建 `ModelFile`，也不向 Server 上报任何模型生命周期状态。

### M3-D control-plane-only 验证模式

`gpustack-rs worker run --control-plane-only` 是完整 Managed 模式之前的受限启动配置，不是第二套生产模式。它只运行最小 `/healthz`、Server 版本检查、Worker 注册/恢复、heartbeat/status 和三资源 list/watch/full-sync。注册请求固定携带 `maintenance.enabled=true`，状态固定上报空 GPU；进程不构造 runtime、GPU inventory、ModelFile manager 或 ModelInstance reconciler，因此不能接受或执行模型任务。

该模式用于把真实 Server 协议证据与 Docker/GPU/runtime 证据分离。M4 以后逐步启用的能力不能在 M3-D 中被隐式探测或自动开启；完整 Managed 启动路径仍以下述生命周期为目标。

### M4 resource-api-only 验证模式

`gpustack-rs worker run --resource-api-only` 是 M4 的显式受限启动配置。它复用已持久化的 Server Worker 身份和 per-Worker token，继续注册或恢复为 maintenance；启用 NVML/系统资源盘点、完整 M4 Worker HTTP API 和独立 metrics listener，但不构造 Docker client、ModelFile manager、ModelInstance reconciler 或 vLLM runtime，也不发送任何模型状态更新。

M3～M7历史验证配置及M8统一入口的能力边界如下。前四行只描述冻结证据，不是当前CLI：

| 启动配置 | 资源上报 | Worker API | metrics | Docker/vLLM | 调度状态 |
|---|---|---|---|---|---|
| `--control-plane-only` | 空 GPU | 仅 `/healthz` | 无 | 禁用 | maintenance |
| `--resource-api-only` | 真实系统/NVML | M4 完整只读 API | `20151` | 禁用 | maintenance |
| `--managed-file-only` | 真实系统/NVML | M4 完整只读 API | `20151` | 禁用 | 运维显式控制 |
| `--managed-runtime` | 真实系统/NVML | 完整 R1 API 与推理代理 | `20151` | 单 GPU vLLM | 运维显式控制 |
| M8普通 `worker run` | 真实系统/NVML | 完整 R1 API | 启用 | 启用 | 首次收敛后按 Managed 状态 |

resource-api-only 使用 Worker API `10.213.80.90:20150`、metrics `10.213.80.90:20151` 和模型根目录 `/home/wujiaxing2/flowscale-system-validation/models`。`/healthz` 只证明 listener 存活；该模式缺少 Docker 和协调器，因此 `/readyz` 固定返回 503。完整 Managed 的 readiness 仍遵循下述生命周期。M4 不能修改 control-plane-only 的空 GPU、无 metrics 和最小 API 语义。

### M6-A managed-file-only 验证模式

`gpustack-rs worker run --managed-file-only` 复用 resource-api-only 的真实资源、Worker API、
metrics、持久身份和三资源控制面，并增加 Managed 端口分配、ModelInstance 初始化与
ModelFile 本地路径准备协调器。进程启动时要求 Rust Worker 仍处于 maintenance；是否解除
maintenance 只能由运维 Context 的显式 CLI 决定，Worker 不得自行改变该状态。

该模式不构造 Docker client、WorkloadSpec 或 vLLM runtime。观察到 Server 权威
`STARTING` 后只记录状态，不创建或接管容器，也不把实例推进为 `RUNNING`。它是 M6-A
真实协议验证的有界安全模式，不是最终生产运行模式。

### M6-B managed-runtime 验证模式

`gpustack-rs worker run --managed-runtime` 是 M6-B 唯一启用 Managed Docker/vLLM 的显式
模式。它继承 `managed-file-only` 的资源、Worker API、metrics、持久身份、文件准备和
maintenance 启动门，再增加 runtime reconciler、动态 readiness、当前 session 日志和
Worker 推理代理。它与前三种受限模式互斥，不改变它们已经接受的行为。

`managed-runtime` 的 `/readyz` 只有在资源采集、Docker 先决条件和首次权威 runtime 收敛
完成后返回 200；单个模型未部署或进入 ERROR 不等同于 Worker 未就绪。运维人员仍须通过
CLI 显式解除 maintenance，Worker不能为了获取任务自行切换该字段。

### M8 生产启动收敛

M3～M7 的四个显式模式是逐阶段隔离真实副作用的验证门，不是 R1 对外支持的四种 Worker。
M8-A.1～A.5已验收，并在构建容器镜像前把生产入口收敛为唯一的 `gpustack-rs worker run`；当前CLI已删除
`--control-plane-only`、`--resource-api-only`、`--managed-file-only` 和 `--managed-runtime`。
只读诊断继续由 `worker doctor`、`worker validate-config`、`worker gpu list`、
`worker runtime info` 和 `worker config get` 提供，完整 Worker不能因局部先决条件失败而静默
降级为阶段模式。

生产入口固定组装身份、资源采集、Worker API、metrics、控制面、Managed 文件协调和 runtime
协调。启动编排从领域实现中分离为 bootstrap、supervisor、统一事件/摘要和 readiness 状态；
supervisor 负责关键任务意外退出、统一取消、优雅停止和有界 shutdown。Worker进程退出继续
保留健康的 owned Runner，只有 Server 权威删除和完整 ownership tuple 才能授权 workload清理。

readiness 只有在 NVML/系统资源、Docker 先决条件、API/metrics listener、Worker身份、首次
权威 full sync 和首次 runtime 协调全部成功后才为 true。单个模型状态不决定 Worker readiness；
不可恢复的本地先决条件失败必须 fail closed，持续控制连接失败按既定恢复策略使 readiness
降级但不把 liveness 伪装成失败。

正常入口同时支持使用 Cluster registration token 的首次注册、完整持久身份恢复，以及 identity
record 存在但 per-Worker token缺失时的原身份恢复；任何歧义都必须 fail closed，不能创建重复
Worker。阶段实现中强制已有身份、强制启动时 maintenance 和写入 `mode`/`stage` label 的约束不
进入最终产品。Worker尊重 Server 权威 maintenance，不为获取任务自行修改它；初始化期间依靠
readiness/state message阻止过早调度。

迁移已经按新增统一入口、保留旧入口作离线对照、切换 CLI、最后删除旧编排的顺序完成。期间没有重写
已经接受的 Server协议、WorkloadSpec/spec hash、Docker ownership、GPU/TP planner、Managed
reconciler、恢复/backoff、推理代理或 Lab状态机。

M8-A.6把该唯一入口封装为独立多阶段Worker镜像。构建层固定Rust 1.99.1 slim-bookworm索引摘要，
运行层固定Debian 12 slim的linux/amd64 manifest摘要；构建必须提供完整源码commit并使用
`Cargo.lock`执行release构建。运行层只复制`gpustack-rs`和CA证书，以非root用户为默认身份，
entrypoint固定为二进制，默认命令固定为普通`worker run`，不包含Python、CUDA、vLLM、Runner或
模型。

受保护运行定义在创建容器前校验完整image ID、源码revision、组件标签、entrypoint/CMD、私密
配置/token权限、持久目录所有权、预期模型路径的容器挂载和Docker socket。容器使用host network、
`unless-stopped`、NVIDIA runtime、宿主UID/GID与socket supplementary GID、只读根文件系统、
最小capability和相同绝对路径mount。Worker容器标签不携带Managed Runner ownership tuple；
停止定义只有在名称、image ID、revision和Worker标签全部匹配且Runner标签全部缺失时才允许
优雅停止和非强制删除。以上是离线契约；基础镜像拉取、真实构建、NVML/socket可达性和非root
运行仍必须在M8-B单独验证。

## Worker API 自动文档与公开契约

Rust Worker以OpenAPI 3.1作为HTTP接口的机器可读契约。`gpustack-worker`使用`utoipa`从Rust
请求/响应类型和handler契约生成schema，并通过`utoipa-axum`把实际路由注册与OpenAPI收集绑定，
避免维护一份独立手写YAML。运行中的Worker在API listener上公开`GET /openapi.json`和
`GET /docs`；前者是正式机器契约，后者只是Swagger UI交互视图。Swagger静态资源必须随二进制
vendored，运行时不能依赖外部CDN。

OpenAPI必须描述公开probe、Worker认证资源接口和Managed推理代理，包括query/path/header、
Content-Type、成功与错误状态、Worker/Managed认证方案以及流式响应边界。原始代理body、SSE、
日志流和运行时分支不能仅依赖类型推断，必须显式声明。规范和UI不得包含任何真实token、密码、
Authorization值或本地敏感路径；受保护业务接口继续执行原认证中间件，文档端点本身只公开契约。

Prometheus `GET /metrics`运行在独立metrics listener，不伪装为Worker API同端口路径；它由人工
使用指南描述。项目同时保存从同一Rust定义生成的版本化OpenAPI JSON，供离线审阅、客户端生成
和兼容性diff。自动化门必须验证规范可解析、实际路由与文档操作无遗漏、认证/错误契约正确、
静态artifact与运行时生成结果一致，并确保接口变更会形成可审阅的规范diff。

OpenAPI只负责“如何调用”。Worker/Server状态所有权、启动与恢复语义、运行端口、认证主体、
当前未实现范围和调用示例继续由人工API指南维护；该指南不能复制一份会与生成schema漂移的字段
清单。M8-API作为M8-A与M8-B之间的横切门禁，不重开已接受的M8-A；M8-B必须从包含该契约的
新源码HEAD构建候选镜像。

## Rust Server兼容联调边界

第一次真实容器构建前，宿主机版Rust Worker必须先与独立Rust Server完成M8-RS联调，避免把
Server协议缺口、Worker缺口和容器权限问题混为同一个变量。兼容权威依次为固定v2.2.3源码、
90同版本Python Server真实行为、已接受fixture和原Python Worker wire；Rust Server OpenAPI及
双方“能够通信”都不能单独改变标准。若Worker序列化偏离则修Worker，若Server响应、过滤、事件或
状态机偏离则修Server；文档单独偏离只修文档。任何扩展都需另行冻结，不能静默宽容错误协议。

Rust Server联调使用完全独立的Server URL、Context、registration token、Worker token、短期
management/inference API Key、Worker名称、端口和持久目录。先由不联网的契约工具审计OpenAPI，
再按无凭据只读、隔离注册、空载完整Worker、资源/watch和GPU0端到端逐门推进。只有GPU0正式门
可以在单独维护授权下停止90 Python Worker；GPU1、未知资源和其他用户任务始终不在控制范围。
每个差异必须记录原始预期、双方实际wire、归属、修复提交和回归证据，不能靠客户端特判掩盖。

## 状态所有权

| 状态 | 权威来源 |
|---|---|
| 模型规格、副本数、放置位置、Worker/GPU 分配 | Server |
| Worker 身份与系统凭据 | Server |
| `PENDING`、`ANALYZING`、`SCHEDULED` 和不可达解释 | Server/Scheduler |
| `ModelFile` 创建、关联以及据此推进 `DOWNLOADING`、`STARTING` | Server Controller |
| 分配任务的初始化事实、`ModelFile` 准备结果和 vLLM 健康事实 | Rust Worker |
| 容器是否存在、运行状态、退出码与镜像摘要 | Docker Engine |
| GPU 身份与实时利用率 | NVML，并与 Docker 信息关联 |
| 端口预留、重启次数、日志与本地操作元数据 | Rust Worker |
| 模型是否就绪 | Rust Worker 对 vLLM 健康端点的解释 |

本地 manifest 只用于辅助恢复，不是权威来源。必须能根据 Server 的权威快照和 Docker 所有权标签重建它们。

## 完整 Managed 启动生命周期

1. 解析配置，并获取数据目录的排他进程锁。
2. 启动 HTTP listener；liveness 可用，但 readiness 为 false。
3. 验证 Docker、NVML、持久目录与服务端口范围。
4. 验证与已冻结 Server 基线的兼容性。
5. 注册 Worker，并原子保存返回的身份与凭据。
6. 发布初始系统与 GPU 状态。
7. 获取不分页的权威 Model、ModelInstance 与分配给当前 Worker 的 ModelFile 快照。
8. 枚举带有 Rust 所有权标签的 Docker 容器。
9. 执行第一次全量协调，并接管匹配且健康的容器。
10. 启动 heartbeat、状态上报、watch stream、健康检查与定期 full sync 循环。
11. 只有在第一次权威收敛完成后，readiness 才变为 true。

## 协调模型

事件只用于加速，而不是唯一事实来源。按 ModelInstance key 去重的工作队列保证每个实例的协调过程串行执行。启动时、watch 重连后以及可配置的周期到达时，都必须触发权威 full sync。

```text
desired Model + ModelInstance + ModelFile + actual Docker workload + local recovery record
  -> normalize WorkloadSpec
  -> compare identity and spec hash
  -> create, adopt, replace, stop, or report
  -> persist local record
  -> report observed state
```

只有收到明确且权威的删除/取消分配事件，或者成功取得 Server 全量快照后，才允许执行删除。绝不能把空 watch cache 或失败的 API 请求解释为删除许可。

Managed 容器至少携带以下标签：

```text
io.gpustack.implementation=rust
io.gpustack.mode=managed
io.gpustack.worker-uuid=<uuid>
io.gpustack.model-instance-id=<id>
io.gpustack.spec-hash=<hash>
io.gpustack.component=vllm
```

Lab 容器携带 `io.gpustack.mode=lab` 与一个 Lab 标识。每次变更容器前都要验证完整所有权 tuple。

## Managed 模型生命周期

R1 与固定 GPUStack v2.2.3 的完整 `ModelInstance` 状态链保持一致：

```text
PENDING -> ANALYZING -> SCHEDULED -> INITIALIZING
                                      |
                                      v
                                DOWNLOADING -> STARTING -> RUNNING
                                      |            |           |
                                      +----------> ERROR <------+

UNREACHABLE 由 Server 在 Worker 失联时解释。
```

状态迁移按以下所有权执行：

- Server 和 Scheduler 负责 `PENDING`、`ANALYZING`、调度结果与 `SCHEDULED`。
- Worker 只接受分配给自身的 `SCHEDULED` 实例；验证 assignment 和准备参数，从
  `40000-40063` 分配或复用服务端口并执行真实 bind 检查后，把 `port`、`ports` 与
  `INITIALIZING` 一起完整写回。端口不是 Server 预先分配的。
- Server Controller 为 `INITIALIZING` 实例创建或关联 `ModelFile`。当文件处于准备中时，Server 把实例推进为 `DOWNLOADING`。
- Worker 的 ModelFile manager 只处理分配给自身的文件。`local_path` 必须是 Worker 进程可见的绝对路径；Worker canonicalize symlink、验证目标存在且类型正确、解析完整分片并计算大小，再把 `resolved_paths`、progress 和 `READY` 或 `ERROR` 写回完整 `ModelFileUpdate`。本地路径不发生网络下载，但不能绕过 ModelFile 控制链。
- Server Controller 聚合关联文件；全部 `READY` 后写入解析结果，并把实例推进为 `STARTING`。Worker 不得自行跳过到该状态。
- Worker 只在观察到 `STARTING` 后创建或接管 vLLM 工作负载。Docker 容器处于 running 不是模型就绪证据；vLLM 健康探针成功后才能把实例更新为 `RUNNING`。
- 文件准备、启动、健康或运行时故障进入 `ERROR`；具体写入者由发生故障的层和固定 Server 协议决定，状态消息必须简洁、可执行且脱敏。

启用 `restart_on_error` 后，重试延迟依次为 0、10、20、40、80 秒等，最大 300 秒。保留重启次数以及当前和上一次日志。Worker 退出时不移除健康的 Managed 容器。

M6-B 只实现同一 Worker 进程内的重复事件幂等和精确单容器接管。零个完整匹配容器时创建，
恰好一个完整 tuple/spec 匹配时接管；多个匹配、标签缺失或 spec 冲突都 fail closed。Worker
crash/restart 后的完整恢复、restart-on-error、current/previous 日志轮转属于 M7，不能由
M6-B 的接管原语推断已经支持。

## Managed 推理与日志链路

固定 v2.2.3 的推理链路为：

```text
CLI/user -> Server /v1/chat/completions、/v1/completions 或 /v1/embeddings
         -> Server 鉴权和 Model route
         -> Worker 20150 + X-GPUStack-Model-Instance + Cluster registration token
         -> Rust Worker 健康 route table
         -> 本机 vLLM 40000-40063
```

Worker只代理明确支持的 OpenAI 路径。它用严格 parser 从网关 destination
`model-<model_id>-<instance_id>[-<alias>].<registry_type>` 解析 ModelInstance ID，并从内部健康
route table 查找端口；上述三条 Managed inference 路径只接受 per-Worker 或 Cluster registration token，
其他 Worker 路由不放宽。请求不能指定任意 upstream。转发前删除 Worker
`X-GPUStack-Model-Instance`、`Authorization`、`X-API-Key` 和 hop-by-hop headers，
非流式 buffered 响应与 chat/completion SSE streaming 都不得把系统凭据传给 vLLM。实例退出健康集合或开始清理时，
先从 route table 删除再停止 runtime。

runtime stdout/stderr 保存为 `<log_dir>/serve/<instance-id>.<restart-count>.log`，文件权限
0600；M6-B 的 restart count 固定为 0。Server 的 model-instance log API继续代理既有 Worker
`/serveLogOptions/{id}` 与 `/serveLogs/{id}`，因此用户日志 CLI 不直接读取 Docker socket。

### M8-EMB embedding 横切能力

M8-EMB 在第一次真实 Worker 容器构建前，把文本 embedding 接入已经统一的生产链路。它不是新的
Worker 运行模式，也不增加 daemon、supervisor 或 readiness 分支；普通 `worker run` 继续一次性
组装 Worker API、控制面、文件准备和 workload runtime。源码中的 `managed` 仅表示 Server 托管
工作负载领域，不能重新解释为公开启动选项。

冻结的数据面链路为：

```text
CLI inference embeddings -> Server /v1/embeddings
                         -> Worker /v1/embeddings + X-GPUStack-Model-Instance
                         -> 同一健康 runtime route table
                         -> 本机 vLLM pooling workload
```

Worker只负责认证、实例路由、敏感与hop-by-hop header清理及HTTP响应透传，不计算、归一化或重排
向量。`/v1/embeddings`复用chat/completion的请求体上限、目标端口约束和错误边界；它不形成新的
全局readiness门。单个embedding workload是否可用继续由ModelInstance状态和健康route决定。

模型控制面使用`categories=["embedding"]`表达用途。Rust client以可向前兼容的字符串列表保存
categories；未知category不能导致整个Model反序列化失败。embedding模型所需的
CLI把vLLM runner与category分开表达：`--runner auto`为默认值且不下发runner参数，
`--runner pooling`才显式生成`--runner=pooling`。该参数通过D320已经验收的安全vLLM
`extra_argv`层保序进入WorkloadSpec、spec hash、manifest和最终命令，并继续受Worker控制参数
保护列表约束；不为它恢复逐参数allowlist或创建第二套VllmOptions字段。只有真实Runner证明还需要
其他参数时，才按独立证据修订契约。

首版只支持vLLM文本embedding、字符串或字符串数组输入及OpenAI兼容响应。rerank、pooling私有
接口、多模态或稀疏向量、跨Worker分布式推理、embedding专用Lab命令和其他后端均不属于本阶段。
CLI始终调用Server，不直接连接Worker或实例端口。

## 故障行为

- Server 不可用：保留健康工作负载、停止破坏性协调、重试连接；超过配置阈值后将 readiness 设为 false，并在恢复后执行 full sync。
- Watch stream 不可用：保持心跳与工作负载运行，退避重连，随后执行 full sync。
- Docker 暂时不可用：报告 Worker 健康降级，经过宽限期后重新枚举工作负载；不得立刻把全部实例标记为失败。
- vLLM 启动失败：保存已脱敏诊断信息，设置 `ERROR`，并执行配置的重启策略。
- 未知容器：可以报告，但绝不修改。

## R1 vLLM WorkloadSpec

规范化内部计划包含：

```text
instance identity
model path
image reference and resolved digest
GPU UUIDs and runtime indexes
service port
tensor parallel size
vLLM arguments
environment
mounts and shared-memory settings
health deadline
ownership labels
spec hash
```

镜像选择与固定 GPUStack v2.2.3 Python Worker 对齐，优先级依次为：模型显式 `image_name`、推理后端指定版本镜像、Worker 自动查询 Runner catalog、无兼容项时硬失败。Rust 不导入或执行 Python `gpustack-runner`，而是读取与 `gpustack-runner==0.1.27.post4` 对应的版本化 catalog 数据，并原生实现相同匹配规则。

自动查询输入固定包含设备后端、设备变体、宿主运行时版本、推理服务、可选服务版本和系统平台。首批映射为 `cuda`、`dtk` 与 `cann`；昇腾还使用 `910b` 变体，平台至少区分 `linux/amd64` 与 `linux/arm64`。用户显式镜像始终具有最高优先级。最终选择发生在 Worker，因为只有 Worker 拥有实时的设备、运行时与平台事实；Server 保存模型配置、显式覆盖和调度约束，但不替各 Worker 推导最终镜像。

catalog 可以返回标签。Worker 按配置应用 registry override，在镜像缺失时执行受控拉取，inspect 后把实际引用固定为 `repository@sha256:<digest>`，再写入 WorkloadSpec、spec hash 和本地 manifest。全局 `Model.image_name` 不回写某台 Worker 的解析 digest，避免同一模型跨不同加速卡类型部署时相互覆盖。后端服务版本按 Python Worker 语义回写 Model/ModelInstance；无候选项、平台不匹配、拉取失败或镜像身份不一致均 fail closed。

结构化选项包括 tensor parallel size、maximum model length、GPU memory utilization、dtype、served model name、trust remote code 与 eager execution。允许重复传入受控的原始 vLLM 参数，但这些参数不能覆盖由 Worker 管理的模型路径、服务端口、GPU 分配、容器身份或 mount。

### M5 WorkloadSpecV2 精确契约

M5 把语义计划和 Docker 实现分开。`gpustack-worker` 生成版本化的
`WorkloadSpecV2`，`gpustack-runtime` 只把该计划转换成 Docker Engine API 操作。
Lab 与 Managed 使用同一结构；两者只有期望状态来源和状态回写目标不同。

规范化结构至少包含：

```text
schema_version
mode and owner identity
deployment identity
canonical model path and served model name
requested image and resolved immutable digest
ordered GPU UUIDs and host indexes
bind address and service port
tensor parallel size
container numeric UID:GID
structured and controlled raw vLLM arguments
sorted environment and mounts
shared-memory and network settings
health path, interval and deadline
ownership labels
spec hash
```

M5 只允许单 GPU 和 tensor parallel size 1，但 GPU 字段保持有序数组，为后续双卡
扩展保留稳定接口。用户 raw arguments 不能覆盖模型路径、监听地址、端口、GPU、容器
名称、所有权标签、network 或 mount。

`spec_hash` 是规范化 JSON 的 SHA-256。结构字段顺序固定；语义无序的 map 和集合在
计算前排序，GPU 和 vLLM 参数等语义有序字段保留顺序。resolved image digest、模型
路径、GPU UUID、端口、容器 UID:GID、参数、环境、mount、network 和安全设置参与计算；时间戳、
container ID、实时状态、错误文本以及 `spec-hash` 标签本身不参与计算。

### Docker runtime 边界

M5 的 `gpustack-runtime` 通过 `/var/run/docker.sock` 直接调用 Docker Engine API，
不执行 `docker` CLI，也不依赖 Python `gpustack-runtime`、subprocess 或 PyO3。M8-ACC 允许厂商 Provider 在隔离适配层中动态加载管理 SDK；`unsafe`/FFI 不得扩散到资源、调度、协调或容器生命周期模块，命令行文本解析只作为诊断和早期对照，不作为稳定生产契约。
其 R1 子集包括 daemon/version 探测、image inspect/resolve、按标签枚举、container
create/start/inspect/stop/remove、stdout/stderr log stream，以及把 Docker 状态转换为
稳定内部类型。镜像拉取策略支持 `never`、`if-missing` 和 `always`，正式 M5 smoke
固定为 `never` 并要求冻结 digest 已存在；M8-ACC 自动解析路径使用受控 `if-missing`，拉取后仍必须转换并固定不可变 digest。

Python Worker 和已安装的第三方 `gpustack-runtime` 只作为行为 oracle。M5 不复制其
Kubernetes、Podman、pause container、多组件 workload、CDI 抽象或不健康辅助容器；
单个 vLLM 容器由 Rust reconciler 负责健康判断和生命周期。

### M5 容器契约与所有权

所有 Rust 容器都携带：

```text
io.gpustack.implementation=rust
io.gpustack.schema-version=2
io.gpustack.mode=lab|managed
io.gpustack.owner-id=<local-owner-id>
io.gpustack.component=vllm
io.gpustack.spec-hash=<sha256>
```

Lab 增加 `io.gpustack.lab-id=<uuid>`；Managed 增加既有的
`io.gpustack.worker-uuid` 和 `io.gpustack.model-instance-id`。Lab 的 owner ID 在数据
根目录首次初始化时生成并以 `0600` 原子持久化，不依赖 Server Worker identity 或
任何 token。

stop、remove、replace 和 cleanup 在每次变更前必须重新 inspect，并同时匹配
implementation、schema version、mode、owner ID、deployment ID 和 spec hash。缺失、
冲突或属于 Python/未知 scope 的资源只能报告，不能修改。容器名称由 mode 和不可变
deployment ID 派生；用户显示名称保存在 manifest，不作为唯一所有权依据。

Runner 容器固定使用 host network、10 GiB shared memory、Docker restart policy
`no`、NVIDIA DeviceRequest 和只读模型 mount。默认不启用 privileged，并设置
`no-new-privileges`；只有获批 smoke 证明固定 Runner 必须增加权限时，才能先讨论再
修订。容器使用启动 Rust Worker 的有效数字 `UID:GID`；Worker 固定容器内的
`USER`、`LOGNAME`、`HOME` 和 cache 环境，避免镜像中没有宿主 UID 的 passwd 项时身份
解析失败。模型之外的编译和运行缓存写入每个 deployment 的独立可写 cache 目录，且由
宿主 Worker 用户直接拥有和清理。

Lab 默认只监听 `127.0.0.1`，自动端口范围为 `42000-42063`；它只服务宿主机上的
`worker lab infer`，不创建 gateway route。Managed 监听配置的 Worker IP，由 Worker
从 `40000-40063` 分配端口并写回 Server。端口分配在数据目录排他锁下完成，排除权威
ModelInstance 已记录端口，分配时和 container start 前都进行真实 bind 检查；发现占用
时失败，不能终止占用者。已有实例端口在重试和恢复时保持不变。

本地 ModelFile resolver 接受 Worker 进程可见的现存绝对路径。所有输入先解析
symlink；目录和普通文件返回 canonical path，分片文件要求
同一目录中的编号从 1 到声明总数完整、无重复且总数一致，再按编号稳定排序。resolver
递归计算实际字节数；不存在、不可读、类型不符、大小溢出或不完整分片均在 Docker 之前失败。

GPU 的用户输入可以是宿主机 index，但 planner 必须先解析并记录稳定 UUID，Docker
DeviceRequest 也使用 UUID。M5 拒绝多于一张 GPU、活跃 compute process、已被 Rust
记录占用或无法可靠确认空闲的目标 GPU，并且不提供强制抢占选项。

### M5 vLLM、健康与日志契约

固定 Runner 的 entrypoint 为 `tini --`，M5 生成的 command 形如：

```text
vllm serve <canonical-model-path>
  --host 127.0.0.1
  --port <allocated-port>
  --served-model-name <name>
  --tensor-parallel-size 1
```

maximum model length、GPU memory utilization、dtype、trust remote code 和 eager
execution 通过结构化选项加入。模型路径以宿主机和容器内相同的绝对路径只读挂载。

container running 只表示进程存在。Lab 必须在 deadline 内轮询 `/v1/models`，只有
HTTP 200 且响应包含期望 served model name 时才能进入 `RUNNING`。容器提前退出时
进入 `FAILED`，保存 exit code、脱敏错误和有限日志尾部；超时同样进入 `FAILED`，且
默认保留容器供诊断。`worker lab logs` 直接读取 Docker stdout/stderr，并支持 tail、
since 和 follow；M5 不把整份容器日志复制进 manifest。

### Lab 本地状态与幂等性

Lab 数据根目录为 `0700`，owner、deployment manifest 和锁文件为 `0600`，通过临时
文件、fsync 和原子 rename 更新。目录结构为：

```text
lab/
  owner.json
  deployments/<lab-id>.json
  cache/<lab-id>/
  lab.lock
```

manifest 保存 normalized spec、spec hash、container ID、resolved image digest、GPU
UUID、port、状态、脱敏错误和时间戳。manifest 是恢复辅助；Docker 标签仍是实际工作
负载所有权证据。`status` 每次重新 inspect Docker 并执行健康检查，不能只回显记录。

同名且相同 spec 的 deploy 是幂等操作：运行中的 workload 直接返回当前状态，已停止
的 owned workload 可以重新启动，container 丢失时可以按相同 spec 重建。同名但
spec 不同必须报告冲突并要求先 stop/remove，不能自动替换。stop 使用 30 秒优雅期限
并保留容器；remove 只接受 STOPPED 或 FAILED 的完整 owned tuple。cleanup 默认
dry-run，只列出当前 owner 的 Lab 容器、记录和 cache；执行清理必须显式确认，且不能
触及 Managed、Python 或未知资源。

## 路径契约

宿主机进程形态的 Worker 可以使用其用户有权读取的任意现存绝对模型路径。Worker 对路径执行
canonicalization，拒绝相对路径、`..`、不存在目标和错误类型，但不维护模型根目录 allowlist。
Worker API 的配置文件读取仍受固定 basename 白名单和 16 MiB 上限约束，模型权重统计仍受固定
文件布局、扩展名和 `u64` 溢出检查约束；传给 vLLM 的模型 bind mount 始终只读。

Docker bind source 由宿主机 Docker daemon 解释，而不是由 Worker 容器解释。Worker 容器化后，
部署者必须把计划使用的宿主机模型路径映射到 Worker 容器内相同的绝对路径，例如：

```text
host /data/models -> Worker /data/models -> vLLM /data/models
```

这是一项容器部署可见性要求，不是 `gpustack-rs worker` 的启动参数。Worker 不会自动挂载宿主机
根目录，也不会因为删除应用层 allowlist 而获得额外文件权限；实际可见范围仍由宿主机用户权限和
Worker 容器 bind mounts 决定。

## 配置与敏感信息

配置优先级为：

```text
CLI > environment > YAML file > defaults
```

预期 Linux 路径为：

```text
/etc/gpustack-rust/config.yaml
/var/lib/gpustack-rust-worker/managed/
/var/lib/gpustack-rust-worker/lab/
/var/log/gpustack-rust-worker/
```

准确运行时路径在 M1 期间验证。配置中记录 secret 文件引用，而不是 secret 值。Worker 系统凭据、运维 API 凭据与 Git 凭据彼此分离。未来只有少量非敏感运行配置白名单可以支持热更新；身份、Docker endpoint 与数据目录的变更都要求重启。`--model-root`、YAML `model_roots` 和 `GPUSTACK_RS_MODEL_ROOTS` 不属于当前配置契约。

## R1 容器化拓扑

正式 R1 拓扑为：Rust Worker 运行在独立容器中，通过宿主机 Docker Engine 管理同级
Runner 容器。Worker 镜像不包含 Python、CUDA、vLLM 或模型；固定 Runner 镜像继续承载
Python/CUDA/vLLM。Worker 镜像使用固定 Rust 工具链与 `Cargo.lock` 多阶段构建，运行层只保留
`gpustack-rs`、CA 证书及其动态链接运行库，并用 OCI label 记录源码 revision 和版本身份。
现有 Python/Server `pack/Dockerfile` 不作为 Rust Worker 运行镜像的基础。

容器运行契约固定为 host network、宿主机 Docker socket、NVIDIA runtime/NVML、
`unless-stopped` 重启策略以及持久化 Worker 状态和日志。候选容器首先以宿主机开发用户的
UID/GID 和 Docker socket 的 supplementary GID 非特权运行；Docker socket 仍按等价宿主机
高权限控制面处理，非 root 只收紧文件所有权而不被解释成安全隔离。若非特权 NVML 访问失败，
必须先停止并审阅准确的设备/权限缺口，不能静默退回 `--privileged`。

Worker 状态和日志目录以读写方式挂载，Cluster 注册 token 以只读方式挂载；计划使用的模型路径
按部署需要映射给 Worker，并在 vLLM workload 中只读挂载。所有模型 bind source 在宿主机和 Worker 容器中保持相同绝对路径，因为同级 Runner 的
bind source 最终由宿主机 Docker daemon 解释。Worker 容器自身使用与 Managed workload 不同的
固定名称和标签，不能被 workload 枚举或清理逻辑识别为 Runner。

在 M7 结束前允许把 Worker 作为宿主机进程运行。M8 必须先验证容器中的 CPU、内存、文件系统
与 GPU 上报语义，再依次重跑单 GPU Managed、Worker 容器重启接管、Runner 故障恢复、控制连接
中断恢复和双 GPU TP=2。Worker 崩溃证据必须来自候选容器的精确重启，而不是再次运行宿主机
进程；所有正式窗口继续由容器外 watchdog 恢复精确 Python Worker。

## 可观测性与恢复记录

Worker 输出结构化且脱敏的日志，并提供 Prometheus 指标，覆盖 readiness、Server 连通性、watch 重连、协调过程、Docker 调用、工作负载状态、健康检查失败和 GPU 资源信息。每个实例使用原子写入的 manifest 记录 container ID、spec hash、image digest、GPU UUID、port、restart count 与 last observed state。即使 manifest 丢失，也不能阻止恢复。
