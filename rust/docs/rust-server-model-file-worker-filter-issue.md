# Rust Server 缺陷报告 · ModelFile 列表和 Watch 初始回放忽略 worker_id

## 摘要

在 106 上指定 `worker_id=17` 查询文件，原始 HTTP 响应包含 22 条记录。3 条属于 Worker 17，
其余 19 条的 worker_id 为其他非空值。管理身份与 Worker 17 自身的认证身份均复现。
分页统计和 Watch 初始回放也包含这 19 条。建议 Rust Server 优先修复查询范围和事件分发。

| 项目 | 现场信息 |
|---|---|
| 复现时间 | 2026-12-23 09:47–09:49，UTC+8 |
| Server | `10.213.80.106:18091`，`/version` 自报 Rust v2.2.3、build 0.1.0、cadc745 |
| 目标 | Worker 17，cluster 1。用该 Worker 身份 GET /v2/workers?me=true 返回 200 和唯一的 ID 17 |
| 请求路径 | 106 主机环回直连 127.0.0.1:18091，普通 HTTP GET 和流式 GET |
| 影响 | 明确违反指定 Worker 的过滤契约。其他 Worker 的文件信息已在服务端响应中出现 |
| 验证边界 | 只读。没有对其他 Worker 发起单项读取、写入、重置或删除，也没有跨租户写入测试 |

## 复现与实际结果

分别在两个授权上下文中执行下列请求。认证头由各自受保护的本地凭据提供，保持凭据分离。
在已有的多 Worker 数据上复现即可，无需创建新模型。记录计数即可，避免记录原始目录和完整事件。

```http
GET /v2/model-files?page=-1&worker_id=17
Accept: application/json
```

```http
GET /v2/model-files?page=1&perPage=100&worker_id=17
Accept: application/json
```

```http
GET /v2/model-files?watch=true&worker_id=17
Accept: text/event-stream
```

| 请求 | 身份 | HTTP | 本节点 | 其他节点 | 合计 |
|---|---|---|---:|---:|---:|
| page=-1 | Worker 17 | 200 | 3 | 19 | 22 |
| page=-1 | 运维管理 | 200 | 3 | 19 | 22 |
| page=1，perPage=100 | Worker 17 | 200 | 3 | 19 | 22 |
| page=1，perPage=100 | 运维管理 | 200 | 3 | 19 | 22 |
| Watch 初始 type=1 | Worker 17 | 200 | 3 | 19 | 22 |
| Watch 初始 type=1 | 运维管理 | 200 | 3 | 19 | 22 |

两种列表查询的 pagination.total 均为 22。按 items 中的 worker_id 分组统计。
Watch 返回 text/event-stream，按非空 JSON 行的 data.worker_id 计数，初始回放中目标文件的 ID
集合与列表的目标子集相同。未触发新增、修改、改派或删除事件，不能由这次观察推断增量是否同样有误。

预期在上述数据快照和权限不变时，两种列表都仅返回 3 条，total 为 3，初始回放也只有 3 条。
一般情况下，返回集合必须是授权可见范围与指定 Worker 条件的交集，其他节点的计数恒为 0。
page=-1 仅影响分页。普通分页路径也复现了同样的差异。

## 归因与影响

1. 两种身份均直连 Server，在 Worker 本地解析之前即可观察差异。
   OpenAPI 的集合 GET 参数只有 page、perPage、watch，缺少 worker_id。请检查查询结构、
   条件构造、分页计数和回放数据源。确切漏点需由 Server 源码或日志确认。
2. Rust Client 的 [list 和 watch 请求](../crates/gpustack-client/src/client.rs)都包含 worker_id。
   [Worker 全量同步与事件应用](../crates/gpustack-worker/src/control.rs)会再核对目标 ID。
   [运维 CLI](../crates/gpustack-cli/src/managed/files.rs)也会过滤，现场
   `gpustack-rs model file list --worker 17` 仅显示 3 条，单看 CLI 会漏掉该缺陷。
3. [运行时挂载校验](../crates/gpustack-worker/src/managed/file_manager/admission.rs)
   还要求 Worker、集群、归属、来源、仓库与任务记录一致。客户端拒绝错误挂载无法消除
   服务端已经返回其他节点数据的风险。此次只证明指定 Worker 范围失效，未判定跨租户越权、
   数据库关联失败或控制器不能自动创建文件。冷启动另有 GPU 占用阻塞。
4. [历史问题](rust-server-model-file-cleanup-issue.md)也记录过管理员列表漏过滤。
   本次补充 Worker 凭据、分页和 Watch 回放的证据。历史 DELETE 行为需独立复核。

## 建议修复与回归

- 集合 GET 声明并校验 worker_id。先根据认证身份构造可见范围，再与参数取交集。
  Worker 身份不能靠请求参数扩大可见范围。数据、总数、分页和初始回放共用相同条件。
- 增量事件按接收者与对象的授权关系过滤。改派时旧节点撤销缓存，新节点仅接收授权数据。
  删除按删除前的归属投递。保持现有 JSON 行事件协议。
- 用两个节点、两个主体及空结果的隔离夹具覆盖列表、分页、回放、增量、改派、删除和断线重连。
  校验跨节点、跨租户的单项访问与写入权限，避免通过 ID 枚举暴露对象。
- 复测时记录 Server 版本、查询条件、各身份的目标和非目标条数、total 及事件类型。
  验收依据见 [M8-DL Server 需求第 07 节](m8dl-rust-server-requirements.md)。
  独立预下载缺少集合 POST 另行跟踪。

## 2026-12-24 复查

106 在线服务仍自报 cadc745，但接口行为已变化。OpenAPI 已声明
`GET /v2/model-files` 的 worker_id 参数和集合 POST。以 Worker 17 自身及运维身份分别请求
`worker_id=17&page=-1` 并打开同条件 Watch，HTTP 均为 200。Worker 看到 1 条，
运维看到 3 条，两者各自的初始回放 ID 与列表完全相同，其他节点或空 worker_id 均为 0。
本次未复现跨节点混入。不同身份之间的可见数量不同，不能用一方的总数代替另一方的授权范围。

[真实部署](execution-log.md#m8dl5-90-qwen)还观察到临时 Worker 432 的文件进度与 ready 增量。
没有并行注入外部节点事件，尚未证明增量跨节点隔离、全部租户规则或独立文件 POST 的语义。

## 2026-12-29 隔离复测

在 106 使用非默认 Cluster 16，两个维护中的模拟节点属于同一主体。运维和节点身份均通过
原始 HTTP 直接检查，另用 CLI 按名称、ID 复核。测试结束后已清理全部临时对象。

| 目标节点 | 文件数 | 每页 100 条，含越界页 | 每页 37 条，含越界页 | Watch 回放、更新、删除 |
|---|---:|---|---|---|
| 439 | 101 | 100、1、0 | 37、37、27、0 | 101、2、1 |
| 440 | 1 | 1、0 | 1、0 | 1、1、1 |

两组 Watch 均未混入另一节点的事件。以 440 身份指定 439 查列表，响应为 200 空集合，
total 为 0。GET 和 PUT 节点 439 的测试文件 57 均为 404，文件保持不变。
同一请求体由 439 上报成功，运维回读一致。

本次没有复现 2026-12-23 的过滤问题。结论限于该次在线进程和同主体下的两个测试节点。
Server 自报版本仍为 cadc745，不能据此定位修复提交。跨租户访问、改派、断线重连和
重置、删除授权仍需单独验证。详见[逐项证据和清理记录](execution-log.md#m8dl6-file-pages)。
