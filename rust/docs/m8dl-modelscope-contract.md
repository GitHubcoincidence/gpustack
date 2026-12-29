# M8-DL · ModelScope 下载与部署方案

2026-12-21 · D444–D449 确认架构、CLI 使用方式、自动复用、三态文件、默认保留磁盘、
内部固定版本及六阶段计划。示例名称、编号均为占位值。

2026-12-25 · 106 已支持[独立预下载](cli-design.md#m8dl-cli)，见[BGE 实测](execution-log.md#m8dl4-106-bge)。
[直接部署](cli-design.md#m8dl-deploy)已分别验证[生成推理](execution-log.md#m8dl5-90-qwen)
和[向量推理与文件复用](execution-log.md#m8dl5-243-bge)。
[DL.6 离线回归](execution-log.md#m8dl6-offline-reliability)涵盖排队改派、续传和失败隔离。

2026-12-28 · [106 真实联调](execution-log.md#m8dl6-106-recovery)验证了同 ID 重试、旧次数写入拒绝、
并发预下载去重及 Worker 重启续传。[隔离集群联调](execution-log.md#m8dl6-reference-protection)验证了
共享进度、在用删除保护及删除与新引用的两种先后顺序。跨租户隔离仍待验证，条件取消暂未开放。
2026-12-29 · [90 GPU1 冷启动与复用](execution-log.md#m8dl6-gpu1-bge)覆盖真实 BGE 下载与向量推理。
两轮实例 running 后首次经 Server 请求均返回 503，见[推理就绪时间差](rust-server-inference-readiness-gap.md)。

对接时请使用[给 Rust Server 开发者的完整需求](m8dl-rust-server-requirements.md)。

## 1. 已确认的设计边界

依据 [D444–D447](decisions.md)，保留本地绝对路径，新增公开 ModelScope 完整仓库。
模型库、Hugging Face、私有认证和按文件筛选暂缓。独立预下载和直接部署共用同一套文件准备逻辑。

| 组件 | 职责 |
|---|---|
| CLI | 通过当前运维 Context 请求 Server，展示资源、进度和结果。模型数据留在目标 Worker。 |
| Server | 权限与资源归属、调度、创建或关联 ModelFile、根据文件状态推进实例。 |
| Worker | 统一使用 `worker run`。控制面维护 list/watch/full-sync 和 `DesiredState`，实例协调器处理分配与初始化。 |
| ModelFileManager | 消费同一快照，检查归属，选择本地解析或远程下载，限制并发、管理缓存和恢复、向 Server 上报文件结果。 |
| gpustack-model-hub | 纯 Rust 库，解析仓库版本和清单，支持流式传输、断点续传、重试与校验。库不依赖 GPUStack 资源 ID、Docker 或 GPU。 |
| 运行时 | 复用 Docker 和 vLLM。实例获得已验证的本地路径后才能挂载和启动，健康检查通过后上报运行状态。 |

## 2. 兼容基线和 106 的初始观察

Python 参照固定为 GPUStack [v2.2.3](https://github.com/gpustack/gpustack/tree/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack)。

- [文件路由](https://github.com/gpustack/gpustack/blob/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack/routes/model_files.py)
  创建时检查 Worker、来源索引和目标目录，重复请求可能返回 AlreadyExists。删除时拒绝仍有关联实例的文件。
- [模型来源](https://github.com/gpustack/gpustack/blob/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack/schemas/models.py)
  的 `model_source_index` 对 ModelScope 使用来源、仓库 ID 和可选文件路径。该索引不含仓库 commit。
- [控制器](https://github.com/gpustack/gpustack/blob/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack/server/controllers.py)
  在实例进入 `initializing` 后调用 `ensure_instance_model_file`，按来源和目标 Worker 查找文件。
  创建、失败文件重置、实例关联在同一事务中提交，随后调用 `sync_instance_files_state`。
  已有 ready 文件可以立即推进实例，即使之后没有新文件事件。

在 106 的 18091 端口读取 `/openapi.json` 并检查路由允许的方法。未发送业务写请求。
Worker 源码基线为 `b91adbca`，该提交不能标识独立运行的 Rust Server 版本。

| 路径 | 只读观察 | 对接影响 |
|---|---|---|
| `/v2/model-files` | Allow 仅 GET、HEAD，OpenAPI 的 GET 声明 page、perPage、watch | 缺 POST 阻塞独立创建。需要验证 worker_id 对列表、Watch 同时生效。 |
| `/v2/model-files/{id}` | 存在 GET、PUT、DELETE。DELETE 声明 cleanup。PUT 引用 ModelFilesCreate，未声明 state_message | 需要验证错误信息写入、回读、可见范围和引用冲突。 |
| `/v2/model-files/{id}/reset` | 存在 POST | 需验证状态重置、旧请求竞态和事件投递。 |
| `/v2/models` | 存在 POST。请求引用 ModelCreate，文档中只有 ModelsCreate 含远程字段 | 建议修正引用。控制器能否内部创建或复用 ModelFile 尚未实测。 |

文件读写 schema 未声明 `local_dir`、`cleanup_on_delete` 或 `revision`。字段缺失仅为文档观察。
历史[过滤与删除问题](rust-server-model-file-cleanup-issue.md)用于选择回归用例，当前方法表已有变化。

以上描述保留设计基线。当前实现及分项联调结果见[实施计划](implementation-plan.md)和
[下载中部署与复用记录](execution-log.md#m8dl5-243-bge)。

| 位置 | 当前实现 |
|---|---|
| [CLI](../crates/gpustack-cli/src/managed.rs) 和 [Client](../crates/gpustack-client/src/types.rs) | 支持独立预下载和远程部署，实例更新保留来源字段。 |
| [实例协调器](../crates/gpustack-worker/src/managed/coordinator.rs) | 校验来源和调度输入，分配端口并推进到 initializing，由 Server 负责关联和同步文件状态。 |
| [运行时规划器](../crates/gpustack-worker/src/managed/runtime.rs) | 对远程来源核对 Model 与实例的仓库标识，要求通过唯一文件、固定版本和目录归属校验。 |

## 3. 两个 CLI 入口

以下示例中的 `$WORKER` 是目标 Worker 精确名称，`$IMAGE` 是已验证的不可变 Runner 镜像引用。
现有 `model deploy --local-path` 保持原样。新参数 `--model-id` 表示 ModelScope 仓库名，
与 Server 的数字 Model ID 和 ModelFile ID 分开。远程参数与 `--local-path` 互斥。

### 3.1 只准备文件

```bash
gpustack-rs model file download --worker "$WORKER" \
  --source model_scope --model-id Qwen/Qwen2.5-0.5B-Instruct --wait
```

CLI 先通过 Server 唯一解析 Worker，再请求 `POST /v2/model-files`。建议最小请求体如下。

```json
{
  "worker_id": 42,
  "source": "model_scope",
  "model_scope_model_id": "Qwen/Qwen2.5-0.5B-Instruct"
}
```

Server 校验调用者对目标 Worker 的权限，按 Worker 和集群派生归属，计算来源索引，返回带 ID 的资源。
无须提供 GPU 或镜像，不产生 Model、ModelInstance 或 Runner 容器。`--wait` 等待文件 ready 或 error。

### 3.2 直接部署，也适用于预下载之后

```bash
gpustack-rs model deploy qwen-demo --worker "$WORKER" \
  --source model_scope --model-id Qwen/Qwen2.5-0.5B-Instruct \
  --gpu 0 --image "$IMAGE" --wait
```

CLI 仅提交一次 `POST /v2/models`。在已有部署请求中保留集群、Worker 与 GPU 选择器、镜像、
后端参数和路由设置，使用 `source=model_scope` 和 `model_scope_model_id`，省略 `local_path`
及 `model_scope_file_path`。保留现有 `--category embedding` 入口。Server 将来源传给实例，
由控制器创建或关联文件。不要让 CLI 先创建文件，也不要把远程来源改写成本地路径。

| 场景 | 应有行为 |
|---|---|
| 首次部署 | 实例进入 initializing 后关联 downloading 文件。Server 同步进度，文件 ready 后回填 resolved_path 并进入 starting。 |
| 正在预下载 | 关联同一任务，立即同步当前进度。两个调用方观察同一份传输。 |
| 已预下载 | 关联后立即同步 ready 和路径，允许 initializing 直接进入 starting。Worker 启动前复核文件来源、完整性及路径。 |
| 文件失败 | 将脱敏失败原因同步到关联实例。新部署遇到既有 error 文件时，建议沿用 Python 的一次受控重置，禁止每轮协调无限重置。 |

部署的 `--wait` 观察 ModelInstance，直到 running 或 error。推理路由另做请求验证。
命令提交成功后先告知资源 ID，超时或 Ctrl+C 结束本次等待，保留服务端资源以供查询。

## 4. Server 最小联调契约

1. **一致的归属和可见性。** 对独立创建与控制器创建执行一致的授权和归属规则。两条路径都要让授权
   操作者和目标 Worker 看到对应文件。列表和 Watch 组合租户可见性与 `worker_id`，`page=-1`
   只取消分页。禁止越权读写、重置、删除或通过冲突响应暴露其他租户信息。
2. **唯一关联。** 在同一授权范围、Worker、来源、仓库及默认目录内保证原子查找或创建。
   并发预下载和部署最终只有一条有效文件记录、一次物理传输。重复 POST 如返回冲突，
   CLI 只能在授权范围内精确查回唯一匹配记录。关联提交后立即对账，重连后能靠完整快照收敛。
3. **进度和错误。** Worker 用最新 GET 结果核对归属和来源，再按兼容契约构造完整 PUT。
   保留身份和来源字段，Server 拒绝篡改。进度按字节汇总，发布前最多 99%。全部文件校验并发布后，
   同次写入 `state=ready`、`download_progress=100`、总字节数 `size` 和仅含模型目录的
   `resolved_paths`。错误使用 `state=error` 和脱敏 `state_message`，无可挂载路径。
4. **状态归属。** Server 汇总文件状态、控制实例 downloading / starting，并将文件错误反映给相关实例。
   Worker 保留实例初始化和运行健康上报。独立预下载成功不会触发实例启动。
5. **过期更新。** 106 声明首次 `download_attempt=0`。Server 提供该计数时，Worker 把它纳入任务身份，
   刷新时比对、写回时原样携带、响应中再次核对。重试应递增次数，保留同一任务的快照。
   旧 Server 缺少此字段时省略，本地来源沿用原 PUT。若提供 `generation`，仍独立比对。
   先 GET 后 PUT 无法消除竞态，Server 必须在写入时原子检查归属和次数。
   [106 重置复测](rust-server-model-file-reset-migration.md)中，次数 1 的 downloading 和 ready
   均拒绝次数 0 的写入。重置前后分次提交，尚未验证并发事务的所有交错顺序。

## 5. 版本、取消和磁盘边界

- 新任务首次解析 `master`，在传输前持久化固定 commit 和文件清单。已关联任务、重启和重试沿用
  同一快照。上游分支推进不应替换仍在使用的目录。若已固定的版本无法确认，停止复用并报告原因。
  用户指定 `--revision` 前需定义请求版本、已解析 commit、唯一键和回读方式。
  例如预下载固定到 A 后，若上游更新到 B，同一条有效记录仍部署 A。新建且无关联的任务才重新解析。
- Server 的文件 ID 标识资源，来源索引用于匹配，Worker 的缓存命中还要核验归属、仓库、commit、
  清单与磁盘内容。commit 标识快照，逐文件 SHA-256 校验内容。只在受控目录内写入，
  拒绝越界、符号链接逃逸和覆盖无归属内容。临时与正式目录放在同一文件系统，完整后原子发布。
- `model file list --worker ...` 和 `get <id>` 用于查询。`status <id>` 展示进度，支持 `--wait`。
  `retry <id>` 对 error 文件调用 reset，依赖 [Server 迁移](rust-server-model-file-reset-migration.md)。
  文件重试不负责重启已经进入 error 的实例。
- `cancel <id>` 暂未开放。设计上仅用于无引用的预下载，删除元数据时显式 `cleanup=false`。Server 原子检查
  状态与引用，仍有关联实例时返回冲突。取消后原 ID 不再用于重试。共享下载只有在最后一个有效
  消费者退出后才能停。保留 downloading、ready、error 三种文件状态。
- `model file delete` 当前只允许删除本地文件元数据，保留磁盘内容。`local_path` 不允许物理清理。现有 Worker 的
  [删除事件处理](../crates/gpustack-worker/src/control.rs)仅移除 ID。快照中缺少记录不能证明
  已获清盘授权。远程物理清理需定义可追溯的删除意图、引用检查、所有权验证与完成回执。
  在此之前禁止凭记录消失删盘。自定义 `--local-dir` 和独立下载日志查询也需单独确认。

## 6. 分阶段验收

| 阶段 | 可验证产物 | 验收关键点 |
|---|---|---|
| DL.1 本地行为基线与拆分 | 先补特征测试，再单独迁移 ModelFileManager | 本地路径、分片、权限、归属变化、完整 PUT 和错误路径保持原行为，只有一个文件结果写入者。 |
| DL.2 Hub 与缓存 | 独立库、模拟 HTTP 响应、临时目录测试 | 固定版本、嵌套文件、大小和摘要校验、受限重试。续传校验 206 和 Content-Range，200 从头写，错误区间不得追加。 |
| DL.3 Worker 异步任务 | 模拟 Server 快照、重连与重启测试 | 去重、并发上限、取消、过期结果、磁盘不足和崩溃恢复。不阻塞心跳，不把未完成目录交给运行时。 |
| DL.4 独立预下载 | Server 创建、查询和进度链，真实小仓库另行验证 | 建议先用 BAAI/bge-small-zh-v1.5 验证嵌套目录。全量清单通过，无实例、容器或 GPU 分配。 |
| DL.5 自动部署 | 冷启动、下载中关联、预下载复用 | 建议用 Qwen/Qwen2.5-0.5B-Instruct 验证生成，用 BGE 验证 embedding。记录 ID、路径、传输字节和推理响应。热命中不重新下载权重。 |
| DL.6 故障与回归 | 并发冲突、跨租户隔离、恢复和清理证据 | 本地模型与既有实例不受影响。未获授权不删盘。断网、重启、重置竞态、引用冲突逐项验证。 |

DL.1–3 用离线替身推进。两条联调路径分别检查 Server 前提，缺少独立 POST 时可单独验证自动部署。
真实模型、设备和维护窗口另行安排。每次保留版本、脱敏请求、关联 ID、状态序列、字节与摘要、
资源变化和恢复结果。身份不明、越权、校验失败或现场资源冲突时停止对应操作，保留可追溯证据。
