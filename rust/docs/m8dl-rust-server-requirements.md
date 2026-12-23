# Rust Server 对接需求 · ModelScope 远程下载与部署

M8-DL · 版本 1.0 · 2026-12-21 · 适用对象为 Rust Server 开发与测试人员

## 01 交付范围与优先级

**目标是让用户用同一套 Server API 完成独立预下载和直接部署。** 两条路径应复用同一份 ModelFile。Server 管理资源、权限、调度、关联和状态。目标 Worker 负责从 ModelScope 下载、校验和发布文件，并在实例获准启动后运行 vLLM。

### 请先完成两条可独立验收的路径

| 路径 | Server 交付项 | 验收信号 |
|---|---|---|
| P0-A 独立预下载 | 增加文件创建入口，打通归属、查询、Watch、完整 PUT 和失败回读 | 单条 ModelFile 从 downloading 到 ready 或 error。无需分配 GPU，不新增模型和实例。 |
| P0-B 直接部署 | 接收远程 Model，保留来源，创建实例，调度并关联文件，驱动实例状态 | 冷启动等待下载。下载中加入同一任务。命中 ready 时立即继续。 |
| P0 共用能力 | 权限隔离、原子去重、状态写入约束、断线后对账，以及基于引用的删除保护 | 两条路径并发时仅有一条有效记录。错误可见，其他租户或 Worker 无法篡改。 |
| P1 后续联调 | 完善重试、取消的并发保护，协商版本、日志、自定义目录和物理清理 | 未协商的扩展不阻塞首次正常链路验证。危险操作默认拒绝。 |

两条路径共用内部文件服务。独立 POST 尚未开放时，控制器仍可直接调用该服务验证自动部署。请分别反馈两条路径的可联调状态。

### 边界与术语

- 首期面向公开 ModelScope 完整仓库、单 Worker、本地 Docker 和 vLLM。保留已有 `local_path` 行为。暂缓 Hugging Face、私有认证、单文件筛选、模型库和跨 Worker 推理。
- **Model** 是部署配置，**ModelInstance** 是调度后的运行副本，**ModelFile** 是目标 Worker 上的一份文件准备记录。三者分别有自己的数字 ID。仓库名存放在 `model_scope_model_id`。
- 文件 `ready` 表示完整目录已发布。实例 `running` 表示推理进程通过健康检查。预下载不触发容器启动。

> 本文的 P0 行为是 Worker 侧对接需求。标注为“建议”或“待协商”的方案供双方选定实现。示例 ID、时间、镜像和路径均为测试值，不对应线上操作。第 09 节可直接作为联调清单。

## 02 接口现状与调用权限

2026-12-21 在 106 的 18091 端口读取 Rust Server 的 `/openapi.json`，并核对 OPTIONS 响应中的 Allow。只观察路由和 schema，未创建、修改或删除业务资源。下表中的“需验证”表示还没有端到端证据。

### 文件接口

| 方法与路径 | 身份及目标 | 已观察到的差异或待验证项 |
|---|---|---|
| `POST /v2/model-files` | 运维主体独立预下载 | **缺失。** 集合 Allow 只有 GET、HEAD。请新增 POST。 |
| `GET /v2/model-files` | 运维主体或 Worker 列表、Watch | OpenAPI 仅声明 page、perPage、watch。请核验并声明 worker_id 精确过滤。 |
| `GET /v2/model-files/{id}` | 授权主体查单项 | 已有。需核验 Worker 范围与来源、错误和路径回读。 |
| `PUT /v2/model-files/{id}` | 被分配的 Worker 报告文件结果 | 已有。请求引用 ModelFilesCreate，未声明 state_message。请补齐更新契约。 |
| `POST /v2/model-files/{id}/reset` | 有重试权限的运维主体 | 已有。需验证重置前提、旧写入保护与更新事件。 |
| `DELETE /v2/model-files/{id}` | 有删除权限的运维主体 | 已有 cleanup 参数。需验证在用冲突和 cleanup=false 保留数据。 |

### 部署接口

| 方法与路径 | 必须满足的行为 |
|---|---|
| `POST /v2/models` | 返回单个 Model。OpenAPI 引用未定义的 ModelCreate，现有 ModelsCreate 含来源字段，成功响应却声明为 PaginatedModels。请核验实际响应并修正文档。 |
| `GET /v2/models` 和 `GET /v2/models/{id}` | 正确返回来源、集群、选择器、镜像、后端参数和类别。支持现有列表与 Watch。 |
| `GET /v2/model-instances` 和 `GET /v2/model-instances/{id}` | 按可见性和条件返回实例。列表已声明 model_id、worker_id 等参数，需做实际过滤测试。 |
| `PUT /v2/model-instances/{id}` | 兼容现有完整更新体，保留来源和受保护字段。核对 ModelInstancesCreate 对 state_message 的遗漏。 |

**鉴权要求。** 运维 CLI 使用获授权的 Bearer API Key。Worker 使用注册后获得的 SYSTEM 身份。集群注册凭据不用于业务操作。不能只用管理员 Cookie 通过测试。OpenAPI 未声明字段只证明文档有缺口，路由存在也不能证明写入和事件已生效。

## 03 独立预下载与原子去重

### 创建一条文件记录

运维 CLI 将 Worker 精确名称解析为 ID 后，请求 `POST /v2/model-files`，媒体类型为 `application/json`。无需 Model、镜像或 GPU 信息。

```json
{
  "worker_id": 42,
  "source": "model_scope",
  "model_scope_model_id": "Qwen/Qwen2.5-0.5B-Instruct"
}
```

校验 Worker 存在且调用者可管理该 Worker。仓库名接受非空的 `组织/仓库`，保留大小写，拒绝 URL、绝对路径、空段、越界片段、反斜杠和控制字符。整仓请求的 `model_scope_file_path`、`local_path` 和其他来源字段应省略或为 null，冲突输入返回 4xx。

**期望返回 HTTP 200 和单个文件对象。** 下面是可用于创建响应的样例。时间字段用带时区的字符串，ID 为整数，路径列表始终为数组。

```json
{
  "id": 51, "worker_id": 42, "cluster_id": 7, "owner_principal_id": 9,
  "source": "model_scope",
  "model_scope_model_id": "Qwen/Qwen2.5-0.5B-Instruct",
  "model_scope_file_path": null, "local_path": null,
  "state": "downloading", "download_progress": 0,
  "size": null, "resolved_paths": [], "state_message": null,
  "cleanup_on_delete": false, "local_dir": null,
  "is_lora": false, "created_at": "2026-12-21T02:00:00Z",
  "updated_at": "2026-12-21T02:00:00Z"
}
```

### 两个入口共享一次查找或创建

1. Server 从目标 Worker、集群和授权上下文派生归属。防止客户端伪造租户、索引、进度、ready 或已解析路径。提交后才通知可见的观察者。
2. 以授权范围、目标 Worker、来源索引和规范化保存位置约束有效记录。首期仅默认目录。并发时以数据库唯一约束、事务或等效机制保证唯一，处理默认目录为 null 时的重复行。相同仓库在不同 Worker 上允许分别准备。
3. 独立 POST 重复时建议对齐 Python 返回 `409 AlreadyExists`，CLI 只在授权集合中精确查回唯一记录。控制器遇到同一冲突要重新读取并关联。重复请求不重置既有进度。

**索引测试向量。** 参照 v2.2.3，将非 null 的来源、仓库 ID、文件路径用斜杠连接，对 UTF-8 字节取 SHA-256。示例输入为 `model_scope/Qwen/Qwen2.5-0.5B-Instruct`，无尾斜杠。索引不含 commit，不能单独作为全局唯一键。

```text
86e0b63180afecb37411adb8cbcf108460eb7aa39856b36106241185437896fa
```

## 04 Worker 如何写回文件状态

Worker 先用自身凭据 GET 最新的 ModelFile，复核 worker_id、来源、仓库和可执行状态，再发送 `PUT /v2/model-files/51`。完整 PUT 需接受兼容字段的 null 或 false。响应为更新后的单个文件对象，随后 GET、列表、Watch 和控制器应一致可见。

### 可直接用于测试的 ready 请求体

```json
{
  "source": "model_scope",
  "model_scope_model_id": "Qwen/Qwen2.5-0.5B-Instruct",
  "model_scope_file_path": null,
  "huggingface_repo_id": null, "huggingface_filename": null,
  "local_path": null, "local_dir": null,
  "worker_id": 42, "cleanup_on_delete": false,
  "is_lora": false, "base_model": null,
  "size": 999604128,
  "download_progress": 100,
  "resolved_paths": ["/srv/test-cache/qwen/snapshot-a"],
  "state": "ready",
  "state_message": null
}
```

### 写入规则

| 状态 | 进度与路径 | Server 行为 |
|---|---|---|
| downloading | 数值 0 到 99，路径为空数组 | 同次尝试进度不得回退。允许跳过中间百分比，最终值以事务提交为准。 |
| ready | 恰为 100，size 为总字节数，整仓恰有一个已发布的绝对目录 | 同次写入状态、大小、进度和目录。缺失或矛盾时拒绝推进。 |
| error | 小于 100，路径为空数组 | 保存脱敏 state_message，通知相关等待实例。不得留下旧的可启动路径。 |

`size` 使用 64 位非负整数字节，未知时为 null。Worker 按清单统计总字节，校验并原子发布后才报告 100。Server 校验数据形状和权限，磁盘校验由目标 Worker 完成。上述单目录规则仅用于远程整仓，保留本地分片的多路径结果。

测试时可用同样的完整请求体替换结果字段。先上报 `downloading`、37、空路径数组。失败分支改为 `error`，保留 37 和空数组，设置 `state_message="checksum mismatch"`。成功分支改用上面的 ready 请求。两个终态分开测试。

**防止越权。** 不能通过完整 PUT 变更归属、Worker、仓库、来源、清理意图或控制器关系。保留 Server 生成的 id、创建时间、索引和租户字段。对相同终态重复提交可幂等处理。迟到的进度不能把 ready 改回 downloading。

## 05 一次请求完成远程部署

运维端只发一次 `POST /v2/models`。Server 创建模型和实例，待调度确定目标 Worker 后关联文件。预下载是可选操作，CLI 无须先创建文件，也无须读取 Worker 私有缓存路径。

### 生成模型请求示例

```json
{
  "name": "qwen-demo",
  "cluster_id": 7,
  "source": "model_scope",
  "model_scope_model_id": "Qwen/Qwen2.5-0.5B-Instruct",
  "replicas": 1,
  "backend": "vLLM",
  "image_name": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "worker_selector": {"worker-name": "worker-demo"},
  "gpu_selector": {
    "gpu_ids": ["worker-demo:cuda:0"],
    "gpus_per_replica": 1
  },
  "backend_parameters": ["--tensor-parallel-size=1"],
  "distributed_inference_across_workers": false,
  "enable_model_route": true
}
```

示例中 worker-demo 对应 Worker 42，镜像 ID 为测试值。真实部署使用已验证的镜像和目标 Worker 上报的设备类型。Server 校验集群、Worker、选择器、资源和权限，远程请求无需 `local_path`。若评估需要远端元数据，应设超时并明确报错，不依赖 Server 宿主机已有模型目录。

### 成功响应的核心字段示例

```json
{
  "id": 73, "name": "qwen-demo", "cluster_id": 7, "owner_principal_id": 9,
  "source": "model_scope", "model_scope_model_id": "Qwen/Qwen2.5-0.5B-Instruct",
  "backend": "vLLM", "local_path": null, "replicas": 1
}
```

- 返回 HTTP 200 和单个 Model 对象，如 ID 73。保留 `source`、`model_scope_model_id`、选择器、镜像、类别、后端参数和路由配置。CLI 用数字 ID 跟踪实例，分页包装只用于列表。
- 创建实例时复制 Model 的来源、仓库、模型 ID、名称、集群与租户归属。调度后填入目标 Worker 身份、网络和 GPU 分配。保持 `local_path=null`，实际使用路径通过 `resolved_path` 传递。
- 对 embedding 示例，将名称和仓库换为 `bge-demo`、`BAAI/bge-small-zh-v1.5`，设置 `categories=["embedding"]`。本用例在后端参数中显式增加 `--runner=pooling`。Server 应保留类别和参数，避免全局强加该参数。
- 模型配置允许路由不代表已有健康目标。实例通过健康检查并上报 running 后才启用相应推理目标，分别验证 `/v1/chat/completions` 和 `/v1/embeddings`。

> 现有 Worker 分支的客户端仍限制本地来源。Worker 团队负责扩展请求类型、远程来源校验和运行时校验。Server 可以先用模拟 Worker 的合法更新验证控制链。

## 06 实例控制器与文件关联

### 冷启动的状态归属

| 阶段 | 写入方 | 触发条件和必须保存的结果 |
|---|---|---|
| pending → analyzing → scheduled | Server / 调度器 | 生成副本，评估资源，确定 Worker 和设备。不能要求预先存在 ready 文件。 |
| scheduled → initializing | Worker | 核对分配结果，完整 PUT 实例，带上 port 和 ports。Server 持久化并触发文件协调。 |
| initializing → downloading | Server | 关联仍在下载的文件，将当前进度同步给实例。允许从中间百分比开始。 |
| downloading → starting | Server | 所需文件全部 ready，主文件目录合法。一次提交实例路径、100% 进度和 starting。 |
| starting → running | Worker | 复核来源与目录，通过 Docker 启动或接管 vLLM，完成健康检查。 |
| 文件失败 → error | Server | 同步失败原因给仍在等待该文件的实例。保留其他健康实例，停止向启动阶段推进。 |

### 初始化时的处理分支

Server 收到实例 initializing 后，按实例的实际分配查找文件。建议在同一事务内完成查找或创建、必要的受控重试和关联。提交后发布事件，立即读取最新状态执行一次同步。关联和消费事件都须可重复执行。

| 当前文件 | 需要执行的动作 |
|---|---|
| 未找到 | 创建 downloading 记录并关联。新文件进度从 0 开始。 |
| downloading | 关联已有 ID 和当前进度，保留已传输数据。多实例共享一个文件。 |
| ready | 关联后立即同步，允许 initializing 直接进入 starting。不得等待下一条文件事件或制造虚假下载。 |
| error | 对新部署可按 Python 语义执行一次受控重置。按实例和关联去重，不能每次巡检都重试。无法安全重置时返回明确错误。 |

**字段映射。** 对单一主模型，将 `resolved_paths[0]` 写入实例的 `resolved_path`，同步 `download_progress=100` 并清空旧错误。保留 `model_scope_model_id` 和 `source=model_scope`。没有有效目录时阻止启动。实例完整 PUT 不得覆盖 Server 已推进的状态或改变资源归属。

**恢复与并发。** 文件完成可能早于关联提交。对关联后的当前值、文件事件和 Server 重启后的未完成实例执行相同的协调逻辑。更新前重新检查实例仍存在、分配和关联未变、状态允许推进。旧事件不能复活已删除实例、覆盖新分配或回退 running。

## 07 列表、Watch 与租户隔离

2026-12-23 在 106 上复现了 [ModelFile 列表与 Watch 初始回放的 worker_id 过滤问题](rust-server-model-file-worker-filter-issue.md)。
两种身份指定 Worker 17 时均收到 3 条目标记录及 19 条其他节点记录，分页 total 同样过宽。
增量和跨租户写入权限尚未实测。下文契约保持不变。

### 同一权限上下文覆盖完整链路

运维 API Key 必须有权选择目标集群。模型和实例继承同一有效组织，文件从目标 Worker 和集群派生归属。在资源关联前验证双方兼容。不得用 API Key 个人主体替代已授权的集群归属，也不得用关闭租户过滤解决可见性问题。

| 请求 | 要求 |
|---|---|
| `GET /v2/model-files?page=-1&worker_id=42` | 仅返回授权范围内 Worker 42 的所有文件。分页统计也按过滤后集合计算。 |
| `GET /v2/model-files?watch=true&worker_id=42` | 初始回放、增量、删除按相同范围过滤，不能先推送全部再让客户端筛选。 |
| `GET /v2/model-instances?page=-1&model_id=73` | 仅返回该模型的可见实例。与单项 GET 和 Watch 一致。 |
| `GET /v2/model-instances?watch=true` | CLI 可在提交部署前订阅并按模型 ID 跟踪。已有的 Worker 集群范围订阅继续工作。 |
| `GET /v2/models?watch=true` | 创建、变更、删除与授权范围内的列表保持一致。 |

单项 GET、PUT、reset 和 DELETE 同样鉴权。Worker 写入时以认证身份与实际分配为准，不信任请求体里的 worker_id。删除事件按删除前的授权范围投递。跨租户响应不得暴露资源 ID、目录、关联名称或存在性。

### 分页与事件格式

`page=-1` 仅取消分页限制。下例为空集合。非空时 items 包含完整对象，保留现有分页字段名和类型。

```json
{"items":[],"pagination":{"page":-1,"perPage":100,"total":0,"totalPage":0}}
```

现有 Worker 使用 HTTP Watch。响应为 `text/event-stream`，每个非空行直接输出一个 JSON 对象并换行，事件之间可以有空行。请勿添加 `data:` 前缀。建议每 15 秒发送空行保活，客户端连续 45 秒无数据将重连。

- 数字 type 为 1 创建、2 更新、3 删除、4 未知、5 心跳。外层含整数 id、type 和 data。创建和更新的 data 必须是可反序列化的完整资源，不能只给差异字段。
- 建连时以创建事件回放现有可见资源，之后交付已提交的增量。断流后支持重新订阅并全量查询。下例为允许仅含 ID 的删除事件。

```json
{"type":3,"id":51,"data":{"id":51},"changed_fields":{}}
```

## 08 重试、取消与安全边界

### 保留三种文件状态

| 操作 | Server 契约 |
|---|---|
| CLI 超时或 Ctrl+C | 结束本次等待，后台任务和关联保持不变。 |
| 重试失败文件 | `POST /v2/model-files/51/reset`，无需请求体。对 error 原子重置为 downloading，进度归零，清空错误和结果路径，返回同一 ID 的新状态并发送更新事件。 |
| 取消独立预下载 | 仅无引用的 downloading 可取消。目标语义是移除元数据并保留磁盘数据，取消后不能对原 ID 执行 reset。 |
| 删除元数据 | `DELETE /v2/model-files/51?cleanup=false`。省略 cleanup 也默认保留文件。拒绝仍被引用的记录，成功返回 2xx，单项不可见并发出删除事件。 |
| 删除部署 | 先解除实例引用。另一部署仍在等待或使用时保留共享文件与任务。删除部署不授权清盘。 |

在同一事务内检查状态、引用与条件并执行操作。取消和完成并发时，普通 DELETE 仅有 cleanup 参数无法表达“仅当仍在下载”。**建议**协商条件删除或专门的取消操作。未具备原子条件时，不把无条件 DELETE 包装成安全取消。文件重试不会自动重启已进入 error 的实例。

### 错误响应与迟到写入

```json
{"code":409,"reason":"Conflict","message":"Model file is still in use."}
```

输入冲突返回 400 或 422，认证无效返回 401，无权操作返回 403 或按隐藏策略返回 404，不存在返回 404，重复创建返回 409 AlreadyExists，在用或状态冲突返回 409 Conflict。保留数字 code 和字符串 reason、message。请求体、错误与日志均不暴露凭据、签名 URL 或完整上游响应。

**需要双方选定并发方案。** 建议使用任务代次与条件更新，或使用 ETag 和 If-Match。重置、删除、重新分配后拒绝旧任务的进度、ready 和 error，避免先 GET 后 PUT 的竞态。条件不满足可以返回 412 或双方约定的 409，客户端重新读取，不盲目重放。不要让旧版本的本地 Worker 被迫发送新增字段。

**物理清理单独交付。** `local_path` 永不清盘。远程 `cleanup=true` 需显式授权、可靠传递清理意图、核验缓存归属和零引用，并有完成回执。此前应拒绝不支持的请求，禁止凭 ID 消失、断流或空列表删除文件。元数据删除成功不等于磁盘已清空。

## 09 验收清单

建议建立两个组织、同组织的两台 Worker 和一台跨组织 Worker，分别使用获授权运维 Key、受限 Key 及各 Worker 身份。以下编号可直接用于反馈结果。前十项可用隔离测试数据和模拟 Worker 消息完成，无需下载权重或申请 GPU。

| 编号 | 操作 | 通过条件 |
|---|---|---|
| A01 | 用第 03 节请求预下载并重复提交 | 第一条返回文件 ID，第二条能识别已存在。只有一条记录，无 Model、实例和 GPU 分配。 |
| A02 | Worker 上报 37%、ready，再独立 GET | 单项、列表、Watch 与持久化一致。总大小、100% 和单目录同时可见。测试大于 4 GiB 的字节数。 |
| A03 | 提交冲突来源、越权归属、空目录的 ready 或非 100% 的 ready | 拒绝无效更新。原记录、关联和实例状态保持正确。 |
| A04 | 直接部署未缓存的模型 | 一次 Model POST 产生实例。初始化触发文件创建，完整冷启动状态按第 06 节推进。 |
| A05 | 文件下载到 37% 时创建部署 | 同一文件 ID，实例立即显示已有进度。完成后关联实例均得到路径。 |
| A06 | 先预下载到 ready，再部署，期间不发送新文件事件 | 实例仍能到 starting，路径匹配。没有第二个文件任务。 |
| A07 | 独立 POST 和部署并发，同仓库再指定其他 Worker | 同一范围内同一 Worker 只一条有效记录，另一 Worker 独立准备。不同租户互不可见。 |
| A08 | 上传文件 error，尝试重试、在用删除和未引用删除 | 错误可回读且同步实例。在用删除冲突，未引用删除仅清元数据。重试保留 ID，不触发无限循环。 |
| A09 | 同一 Key 创建后做 GET、列表、Watch，换受限 Key、其他 Worker 再测 | 合法对象可见，越权不可见且不可写。分页超过 100 条仍精确过滤。 |
| A10 | 断流、重连、Server 重启，重复投递更新 | 从最新已提交状态收敛，不重复关联、不跳过已就绪文件、不复活已删除实例。 |
| A11 | 取消与完成、重置与旧 ready、删除与新引用同时发生 | 每组冲突只有合法操作获胜。未实现防护时标记未通过，禁止开放相关并发操作。 |
| A12 | 联调真实生成、embedding 和本地模型 | 冷启动推理成功。热命中无权重重传，下载失败不启容器，原有本地部署和已运行实例不受影响。 |

**证据要求。** 分别记录 HTTP 状态、脱敏响应、关联 ID、Watch 顺序和最终 GET。测试状态迁移时先建立 Watch。单次采样不足以判定事件缺失。A12 另核对 Worker 的传输字节、实际挂载目录、容器数和推理结果。

## 10 对接确认与交付清单

### 请 Server 团队确认的协议选择

| 事项 | 建议与依赖 |
|---|---|
| 重复创建 | 首选 409 AlreadyExists。若采用幂等返回 200，请说明返回旧 ID 的条件。两种方案都不能产生重复任务。 |
| 状态和重试 | 确认错误文件被新部署关联时的重试策略、重置前提和错误实例恢复方式。建议一次受控重试，禁止循环自动重置。 |
| 并发保护 | 说明采用的版本字段或条件头、冲突响应、取消入口及旧客户端兼容策略。重试和取消的并发验收依赖该项。 |
| 版本固定 | Worker 首次解析 master 后在本地固定 commit，复用、重启和重试沿用原快照。上游变更不覆盖已关联目录。用户显式 revision、Server 回读和多版本唯一键后续协商。 |
| 其他扩展 | 自定义 local_dir、下载速率和文件计数、独立日志查询、物理清理回执分别评估。P0 仅依赖进度、大小、状态、错误和结果路径。 |

**升级注意。** 检查旧表是否只对 source_index 全局唯一，以及默认目录为 null 时唯一性是否有效。若需迁移，先报告冲突与历史空归属，明确回填依据及回滚方式。禁止自动合并租户、覆盖已有记录或随迁移删除宿主机文件。现有本地来源、现有客户端和本地分片路径回归必须通过。

### 建议交付顺序和回信格式

先交共用读写、权限和事件，再分别提交预下载和控制器链路。同步更新 OpenAPI，包括请求、单对象成功响应、列表和过滤参数、错误、null 规则与 Watch 格式。请按以下格式反馈，便于双方判断何时开始联调。

```text
Server 版本或构建标识 / OpenAPI 版本
P0-A 独立预下载     已支持 / 待实现 / 待验证
P0-B 自动部署       已支持 / 待实现 / 待验证
共用能力及 P1       已支持项、限制和建议协议
测试结果            A01-A12 逐项结果及未通过原因
迁移与兼容          是否变更表结构、升级与回滚说明
```

### 对照实现

- GPUStack Python v2.2.3，固定提交 `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`。参考[文件路由](https://github.com/gpustack/gpustack/blob/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack/routes/model_files.py)、[来源索引](https://github.com/gpustack/gpustack/blob/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack/schemas/models.py)、[实例控制器](https://github.com/gpustack/gpustack/blob/1cfcbbff02aacdb51f0a390378dd7bcddd9bf365/gpustack/server/controllers.py)中的 `ensure_instance_model_file` 和 `sync_instance_files_state`。
- Rust Worker 对照提交 `1159e51d`。参见[请求类型](https://github.com/GitHubcoincidence/gpustack/blob/1159e51db74dfd3ab3558ef2ddbedcdd43c63261/rust/crates/gpustack-client/src/types.rs)、[事件解码](https://github.com/GitHubcoincidence/gpustack/blob/1159e51db74dfd3ab3558ef2ddbedcdd43c63261/rust/crates/gpustack-client/src/watch.rs)和[本地协议样例](https://github.com/GitHubcoincidence/gpustack/tree/1159e51db74dfd3ab3558ef2ddbedcdd43c63261/rust/fixtures/server-v2.2.3)。该提交不代表 106 上运行的 Rust Server 版本。
