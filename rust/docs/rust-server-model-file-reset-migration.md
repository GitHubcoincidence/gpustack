# 106 Rust Server 的 ModelScope 预下载重试返回 HTTP 409

## 需要 Server 侧处理的事项

2026-12-24 在 106 上，首次预下载、重复提交和进度写回正常。文件下载失败后，调用
`POST /v2/model-files/{id}/reset` 收到以下结果。

```text
HTTP 409 Conflict
Install download_attempt migration before retry
```

请核对**运行中的 Server 实际连接的数据库**、迁移版本和下载重试功能的启用条件。
如果迁移未执行，请用该 Server 版本配套的迁移流程补齐并验证。如果数据库已迁移，请检查
应用如何检测字段、连接的 schema 是否一致，以及进程是否缓存了旧的检测结果。
本报告根据 HTTP 和 OpenAPI 作出判断，没有检查数据库，也没有执行 DDL。
正常 GET 返回 `download_attempt=0`，仅凭这个默认值不能判断列已存在。

## 现场证据

| 项目 | 实测值 |
|---|---|
| Server | 106 环回地址 18091，Rust v2.2.3，build 0.1.0，自报 cadc745 |
| 时间 | 2026-12-24 14:09:19 UTC+8 |
| 请求方 | 有效运维 API Key，CLI 提交空请求体，不使用 Worker 凭据重置 |
| 目标 | 临时维护节点 433，Cluster 1，owner_principal_id 1 |
| 来源 | model_scope，BAAI/bge-small-zh-v1.5，整仓，默认目录 |
| 文件 40 | error，进度 0%，size 为 null，resolved_paths 为空，download_attempt 为 0 |
| 命令 | `gpustack-rs model file retry 40 --output json`，CLI 0766426d，退出码 30 |
| 重置后 | 文件 ID、状态、次数、路径和 updated_at 均不变。未观察到新的下载 |
| 对照组 | 同一 Worker 的文件 39、41 两次独立冷下载均到达 ready，分别完成 14 个文件的 SHA-256 校验 |

这次 409 的 reason 是 Conflict。重复创建已有文件时返回的 409 AlreadyExists 属于另一条路径，
CLI 在后者会查回原有文件。测试 Worker 和文件 39、40、41 已清理，复测请使用新 ID。

## 最小复测步骤

1. 准备独立的维护节点和空缓存，确认没有分配实例。先用运维身份和目标 Worker 身份分别订阅
   `GET /v2/model-files?watch=true&worker_id=<worker_id>`。
2. 在测试专用目录制造可恢复的写入错误。例如只在该节点的全新 data 目录内用空文件占住
   `managed/model-scope` 目录位置。不要改动已有缓存。通过以下命令提交，记下新文件 ID。

   ```bash
   gpustack-rs model file download --worker "$WORKER" \
     --source model_scope --model-id BAAI/bge-small-zh-v1.5 --output json
   ```

3. 等文件进入 error 并确认无已发布目录。移除上述测试空文件，恢复可写目录条件。
   由运维身份读取失败记录，再提交一次无请求体的 reset，等价命令如下。

   ```bash
   gpustack-rs model file status "$FILE_ID" --output json
   gpustack-rs model file retry "$FILE_ID" --wait --timeout 180 --output json
   ```

4. 复核列表、单项 GET、两路 Watch 和实际缓存。如果故障仍在，请保留脱敏的 Server 日志、
   应用数据库迁移版本和字段检测结果。无需提供密码、Key 或连接串。

## 验收标准

- 同一文件由 error 进入 downloading，次数由 0 增到 1，进度归零，旧错误和路径已清除。
  保留 ID、创建时间、归属、Worker 与仓库。两路 Watch 均收到状态变化。
- Worker 按新次数提交进度和 ready，最终 100%、192,250,194 字节、单目录。
  字节数对应本次快照 `02ed473a14d4a4b3b9a61399080c77ccb485820b`，上游版本变化时重新核对清单。
- 隔离环境验证旧次数的迟到 PUT 被原子拒绝，且不会覆盖新进度或结果。
  首次下载与旧版客户端的兼容行为保持不变，不触发 Model、实例或容器创建。

Worker 提交 `0766426d` 已识别和回传 download_attempt，并对旧任务、等待中换代和重置次数做离线测试。
现场 reset 被拒，次数大于 0 的真实写入仍需在迁移可用后复测。
