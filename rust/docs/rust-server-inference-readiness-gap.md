# Rust Server 联调问题 · 实例 running 后短时无法进行向量推理

**结论**　2026-12-29 在 106 的 Rust Server 上，两次独立部署均在收到实例
`running` 后立即调用 `POST /v1/embeddings` 得到 HTTP 503。同一时刻
`GET /v1/models` 返回 200 但列表不含新模型。热复用时，直接请求对应 Worker
首次即成功。其后通过 Server 请求同一部署也成功，无需重启或重新下载。

请优先检查 **Server 如何将已运行实例纳入推理候选集并对外发布**。目前可以确认
实例运行状态和推理可用性之间存在短暂时间差。没有 Server 内部请求追踪，
暂时无法定位具体控制器、缓存或事务。请不要将以下时间差直接视作某项内部处理耗时。

## 1. 用户影响与复现条件

部署脚本执行 `model deploy --wait` 并在退出码为 0 后直接推理，仍可能遇到 503。
本次首次请求由独立 Watch 触发，早于 CLI 返回。热复用轮另有两次明确晚于 CLI 成功退出的
请求仍返回 503。用户可能将其误判为模型下载失败、容器不健康或 API Key 无效。

| 项目 | 现场 |
|---|---|
| Server | 106 本机环回 HTTP 18091，Rust v2.2.3、build 0.1.0、自报 cadc745，进程 4151955。自报值无法唯一标识实际二进制 |
| Worker 和 CLI | 同一源码 `f31fd94b7e6c0201ccb1ea727c2216a6f94654ba`，Worker 在 90 使用统一的 `worker run`，CLI 在 106 |
| 调度 | Cluster 1、Worker 441，单副本，90 的 A100 GPU1，TP 1。Worker API 24150，容器服务端口 40000 |
| 输入 | ModelScope `BAAI/bge-small-zh-v1.5`，commit `02ed473a14d4a4b3b9a61399080c77ccb485820b`，文件 159 |
| 运行时 | vLLM 0.25.1，embedding、pooling、max-model-len 512、dtype auto、显存比例 0.1、eager |
| 镜像 | `quay.io/gpustack/runner@sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af` |

## 2. 时间线

时间为 UTC+8，Server 侧相对时间从 **106 独立订阅收到第一个实例 running 事件** 起算。
下表以客户端开始请求的时刻标注响应结果。两轮实际模型及临时 Worker 已清理。

| 观测点 | 冷启动 | 缓存复用 |
|---|---|---|
| 模型名 | `dl6-bge-cold-90-1229a` | `dl6-bge-warm-90-1229a` |
| Model / ModelInstance | 55 / 155 | 56 / 156 |
| 收到 running | 22:13:41.962438 | 22:18:13.966929 |
| 首次 POST，经 Server | +1.05 ms，503 | +0.74 ms，503 |
| 首次 GET /v1/models | +0.83 ms，200，未列出 | +1.06 ms，200，未列出 |
| CLI 退出 0 | +0.180 s | +0.260 s |
| 收到 Model 的 ready_replicas=1 | +4.004 s | +2.156 s |
| 后续推理 | 稍后 CLI float、Base64 均成功，未连续测量最早可用时刻 | +2.459 s 发出的请求返回 200、512 维 |

热复用轮在 106 对单条文本补充连续采样。下表每个时间点均来自单独的 HTTP 请求。

| 经 Server 请求的开始时间 | embeddings | 模型列表采样时刻与可见性 |
|---|---|---|
| +0.129 s | 503 | +0.130 s，不可见 |
| +0.973 s | 503 | +1.130 s，不可见 |
| +1.746 s | 503 | +1.909 s，不可见 |
| +2.459 s | 200 | +2.689 s，可见 |

三次补充采样均返回 `ServiceUnavailable` 和 `No healthy deployment target`。
最早两轮的首次 POST 只记录了 503 状态，未留存其错误正文。
这里的 +2.459 s 是首次采样成功的请求开始时间，精确切换时刻未知。

## 3. 分层对照

- 90 上的独立 Worker 身份 Watch 收到实例 156 的 running 后，立即向本机 Worker API
  发送一条文本的请求，目标头为 `x-gpustack-model-instance: model-56-156.static`。
  该次请求在 22:18:13.990 发出，22:18:14.074 返回 200，向量为 512 个有限值。
  同机容器日志在 22:18:14.072 记录该路径 200。两台主机的时钟没有做亚毫秒级校准，
  因此只比较各自主机上的先后顺序。此探测刻意使用独立凭据和不同文本，不能当作逐字节重放。
- Worker 运行时在 [report_running](../crates/gpustack-worker/src/managed/reconciler.rs)
  中先发布本地路由，再写回 running。两轮均记录健康检查通过与写回成功。
  冷启动没有即时直连探测。两轮容器日志均未见对应的 503。
- [CLI 等待逻辑](../crates/gpustack-cli/src/managed.rs)要求列表和事件流观察到 running，
  不检查 Server 的推理候选集。现有契约把推理验证单列。
- 两轮分别下载和复用同一权重，文件逐项校验通过。复用轮文件事件为零，
  Worker 在该轮没有从 443 连接读取数据。后续经同一 Server 和运维身份的推理均成功。
- 实例 156 删除期间的单项 404 发生在模型清理阶段，晚于这里的 503。
  早期其他部署出现的 404 也不能用本次 503 直接解释。

## 4. 建议复现步骤

1. 准备允许部署和推理的隔离 Context。选择空闲且已获授权的设备，固定上述镜像、模型和参数。
   使用全新部署名。首次部署选未缓存该模型的测试 Worker。
2. 在部署前分别订阅 `GET /v2/models?watch=true`、`GET /v2/model-instances?watch=true`
   和 `GET /v2/model-files?watch=true&worker_id=<测试节点ID>`。按目标名称和 ID 过滤事件并记录接收时间。
3. 使用下列命令。预先设置 `WORKER`、`GPU`、`NAME` 和 `IMAGE`。只执行一次部署请求。

```bash
gpustack-rs model deploy "$NAME" --worker "$WORKER" \
  --source model_scope --model-id BAAI/bge-small-zh-v1.5 \
  --category embedding --runner pooling --image "$IMAGE" \
  --gpu "$GPU" --tensor-parallel-size 1 --max-model-len 512 \
  --gpu-memory-utilization 0.1 --dtype auto --enforce-eager \
  --wait --timeout 480 --output json
```

4. 第一次收到该实例 running 时并发请求 Server 的模型列表和推理接口，不先等副本数更新。
   使用同一运维身份，单独记录首个 HTTP 结果。以下为 POST 的 JSON 模板，替换模型名。

```json
{
  "model": "<测试部署名>",
  "input": ["Where is a quiet coffee shop?", "Tomorrow the weather will be rainy."],
  "encoding_format": "float"
}
```

5. 独立采样列表和单条文本推理，记录每次起止时间、状态、模型 ID、实例 ID 和请求关联 ID。
   同时检查 Worker 的实际路由、容器访问日志和 Server 收到 ready_replicas 更新的时间。
   保留首个失败，重试只用于诊断。删除测试部署并确认容器退出，保留 ready 文件，
   用新名称再部署一次。只清理本次创建的资源。

## 5. 请 Server 团队核查

1. 追踪实例状态事务提交、Watch 发布、副本计数更新、健康目标筛选、路由或缓存刷新。
   对 Model 55、56 核对上述时间范围的 Server 日志，尤其是 22:18:14 至 22:18:17。
2. 对比 `/v1/models` 和 `/v1/embeddings` 在同一授权上下文下使用的目标集合。
   记录排除目标的具体原因，并检查候选集是否依赖稍后才更新的 ready_replicas。
3. 若设计允许最终一致，请明确哪一个可观测信号能保证该调用者可推理，再协商
   CLI 是否需要额外的等待选项。不要通过固定休眠、绕开租户权限或提前发布未健康目标解决。
4. 建议回归冷启动、热复用、故障恢复、下线，以及未授权身份的不可见性。分别记录首次请求和
   稳态结果。当前的“running 后立即推理”验收仍未通过。

原始数据分别保存在 106 和 90 的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-gpu-1229a/`。
106 对照三路 jsonl、两轮 first.json、visible.json、timing.log、部署日志与推理结果。
90 对照 route.log、worker.log、两轮容器 HTTP 摘要、transfer.json 和文件校验记录。
请按主机和资源 ID 关联。参见[实验记录](execution-log.md#m8dl6-gpu1-bge)。
