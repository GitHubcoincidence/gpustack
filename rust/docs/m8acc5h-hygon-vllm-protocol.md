# M8-ACC.5H 海光单 DCU Managed vLLM 协议

## 目标与结论边界

本门验证 Rust Worker 在海光 DTK 26.04 上完成单设备 Managed vLLM 的注册、调度、容器启动、
模型加载、推理、日志、停止和清理。只有完整通过后，海光能力才能从 `schedulable + container
injection verified` 提升为 `runnable`。本结果不证明昇腾、海光多卡、跨 Worker 推理、Worker
容器化或 Runner 自动 catalog 选择已经完成。

## 冻结输入

- 控制面：106 Rust Server本机`http://127.0.0.1:18091/`；海光只通过正式SSH master上的
  `127.0.0.1:28091`反向转发访问。
- Worker 主机：`openeuler-dcu` / `192.168.10.15` / `enp1s0` / x86_64。
- 加速卡：只使用 DCU0，backend=`dtk`，稳定身份 `GPU-6f0cb08eb50618c1`；DCU1 禁止注入。
- Worker：`m8acc5h-dtk-worker-a1`，端口 `22150/22151`。
- Cluster：`m8acc5h-dtk-cluster-a1`；Model：`m8acc5h-qwen25-05b-a1`。
- 模型：`/data/models/gpupilot-qwen25-05b`，10个文件、999,602,609字节，逐文件哈希由
  `rust/fixtures/m8acc5h/qwen25-05b.sha256`冻结。
- Runner：`quay.io/gpustack/runner@sha256:e0901159d230171a3091531e35ac7918462ed9c86a895425bf1f92ce50bdd2d4`。
- Docker：不得写主daemon；唯一实验daemon使用`/data/gpustack-rust-worker/m8acc5h/docker-data`
  与`/run/gpustack-rust-m8acc5h/docker.sock`。

## 分段门禁

1. 离线工具自测：只检查语法、fixture、授权绑定和禁止操作。
2. 只读preflight：固定源码、Server资源、凭据元数据、SSH、模型哈希、Runner manifest、端口、
   保留目录、Docker基线和两张DCU空闲状态。preflight只在106写受保护证据目录。
3. 正式授权：授权文件必须为0600单链接文件，绑定最终HEAD、preflight manifest SHA-256、固定
   stage和非空nonce。preflight通过不自动授权真实运行。
4. 正式执行：106通过物理网络建立唯一SSH master和loopback反向Server转发，创建唯一隔离Cluster、
   获取registration token、启动隔离daemon、按digest拉取
   Runner、启动最新Rust Worker、创建唯一Model，并观察完整Worker拥有状态链。
5. 运行验收：容器inspect必须只含DCU0节点和只读HYHAL，不含DCU1，不使用privileged；vLLM
   health、Server推理、Worker直连推理、日志和幂等查询均通过。
6. 清理与独立审计：删除Model及关联资源、停止Worker、删除Worker/Cluster、停止隔离daemon；只
   删除冻结的实验目录，主daemon的镜像、容器和数据保持逐项不变。post-audit重新核对Server、端口、
   进程、容器、目录和DCU零残留。

## 立即停止条件

- 最终HEAD、preflight manifest、Runner digest、模型哈希或设备稳定身份不一致；
- DCU0或DCU1出现未授权计算进程，目标端口/目录/名称被占用；
- 主Docker基线发生变化，或隔离daemon无法使用独立socket/data-root；
- Server省略Worker拥有的核心状态、把DTK改写成CUDA，或容器注入DCU1/privileged；
- cleanup不能证明资源精确归属，或watchdog无法完整恢复零残留状态。

任何停止条件都不得通过删除未知容器、清理主Docker、改用privileged、占用DCU1或放宽身份门来绕过。

## 工具入口与授权格式

106上的入口固定为`rust/scripts/m8acc5h_106/`：`self-test.sh`只做离线工具门，`preflight.py`
只读外部环境并构建/冻结release Worker二进制，`watchdog.sh`包裹唯一正式执行，`cleanup.sh`只能根据正式
状态做幂等精确清理，`post-audit.sh`独立复核零残留。preflight证据、formal证据、cleanup证据和
post-audit证据必须使用四个此前不存在的0700目录，失败目录永久保留且不得复用。

SSH master必须使用`ExitOnForwardFailure`建立
`DCU 127.0.0.1:28091 -> 106 127.0.0.1:18091`，Worker的`server_url`固定使用该DCU loopback
入口；Worker仍以真实`192.168.10.15:22150/22151`注册，106必须能直连两个端口。冻结二进制通过
同一SSH master启用压缩传到隐藏临时文件，最长等待600秒。只有临时文件SHA-256
与preflight记录完全一致时，才赋予执行权限并原子改名为正式Worker路径。传输失败或超时不得发布
部分文件、不得重试业务写入；随后由精确cleanup删除整个保留实验目录。

正式授权文件必须是调用用户拥有的0600普通单链接JSON文件，且只含以下结构：

```json
{
  "stage": "M8-ACC.5H-hygon-managed-vllm-window",
  "approved": true,
  "expected_head": "最终40位Git提交",
  "preflight_manifest_sha256": "最终preflight manifest SHA-256",
  "nonce": "本次唯一非空随机值"
}
```

授权不允许省略或通配任何字段，不允许使用旧HEAD或旧preflight，也不包含API Key、Cluster token、
SSH私钥或其哈希。执行器读取后不修改授权文件；registration token只存在于内存和海光实验目录的
0600文件中，不进入argv、聊天、Git或证据。正式执行完成后仍必须单独运行post-audit；executor退出
0只表示主流程与cleanup通过，不替代独立审计。
