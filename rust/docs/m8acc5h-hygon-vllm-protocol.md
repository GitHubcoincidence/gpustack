# M8-ACC.5H 海光单 DCU Managed vLLM 协议

## 目标与结论边界

本门验证 Rust Worker 在海光 DTK 26.04 上完成单设备 Managed vLLM 的注册、调度、容器启动、
模型加载、推理、日志、停止和清理。只有完整通过后，海光能力才能从 `schedulable + container
injection verified` 提升为 `runnable`。本结果不证明昇腾、海光多卡、跨 Worker 推理、Worker
容器化或 Runner 自动 catalog 选择已经完成。

## 冻结输入

- 控制面：106 Rust Server本机`http://127.0.0.1:18091/`；正式SSH master只在海光创建
  `/run/gpustack-m8acc5h-server-forward.sock`反向Unix Socket。正式Worker通过海光本机受控代理的
  `http://127.0.0.1:28091/`访问，局域网不得出现28091监听。
- Worker 主机：`openeuler-dcu` / `192.168.10.15` / `enp1s0` / x86_64。
- 加速卡：只使用 DCU0，backend=`dtk`，稳定身份 `GPU-6f0cb08eb50618c1`；DCU1 禁止注入。
- Worker：`m8acc5h-dtk-worker-a3`，端口 `22150/22151`。
- Cluster：`m8acc5h-dtk-cluster-a4`；Model：`m8acc5h-qwen25-05b-a2`。
- 模型：`/data/models/gpupilot-qwen25-05b`，10个文件、999,602,609字节，逐文件哈希由
  `rust/fixtures/m8acc5h/qwen25-05b.sha256`冻结。
- Runner：`quay.io/gpustack/runner@sha256:e0901159d230171a3091531e35ac7918462ed9c86a895425bf1f92ce50bdd2d4`。
- Docker：不得写主daemon；唯一实验daemon使用持久且独占的
  `/data/gpustack-rust-worker/image-cache/dtk26.04-vllm0.18.1-e0901159/docker-data`与临时
  `/run/gpustack-rust-m8acc5h/docker.sock`。缓存只允许保存上述固定Runner digest和Docker元数据，
  不得包含残留容器。

## 分段门禁

1. 离线工具自测：只检查语法、fixture、授权绑定和禁止操作。
2. 只读preflight：固定源码、Server资源、凭据元数据、SSH、模型哈希、Runner manifest、端口、
   保留目录、Docker基线和两张DCU空闲状态；通过Unix Socket读取Server health并证明28091没有TCP
   监听。preflight只持有临时SSH Socket并在106写受保护证据目录，不创建正式代理或业务资源。
3. 正式授权：授权文件必须为0600单链接文件，绑定最终HEAD、preflight manifest SHA-256、固定
   stage和非空nonce。preflight通过不自动授权真实运行。
4. 正式执行：106通过物理网络建立唯一SSH master和反向Unix Socket，创建唯一隔离Cluster、获取
   registration token、启动隔离daemon；若持久缓存已有固定digest则直接复用，否则才拉取Runner。
   随后启动哈希固定、只监听
   `127.0.0.1:28091`的本机代理和最新Rust Worker，创建唯一Model并观察完整Worker拥有状态链。
5. 运行验收：容器inspect必须只含DCU0节点和只读HYHAL，不含DCU1，不使用privileged；vLLM
   health、Server推理、Worker直连推理、日志和幂等查询均通过。
6. 清理与独立审计：先保存有界Worker、serve和容器日志，再停止Worker、唯一实验容器、隔离daemon
   与代理，随后删除Model及关联资源、Worker、Cluster和临时实验目录。固定Runner缓存保留供后续复用，
   但不得保留容器或运行进程；主daemon的镜像、容器和数据保持逐项不变。post-audit重新核对Server、
   端口、进程、临时目录和DCU零活动残留，并验证缓存身份和权限。若隔离Docker在固定
   `docker-exec/netns/default`留下唯一`nsfs`挂载，cleanup必须先核验该挂载是root所有、普通文件、
   `net:[...]`根和`nsfs`类型，再仅使用普通`umount`解除；任何其他或歧义挂载都失败关闭，禁止
   force/lazy unmount。

## 立即停止条件

- 最终HEAD、preflight manifest、Runner digest、模型哈希或设备稳定身份不一致；
- DCU0或DCU1出现未授权计算进程，目标端口/目录/名称被占用；
- 主Docker基线发生变化，或隔离daemon无法使用独立socket/data-root；
- Server省略Worker拥有的核心状态、把DTK改写成CUDA，或容器注入DCU1/privileged；
- cleanup不能证明资源精确归属，或watchdog无法完整恢复零残留状态。
- SSH Socket身份不符、preflight期间出现28091 TCP监听，或正式代理不是唯一IPv4 loopback监听。

任何停止条件都不得通过删除未知容器、清理主Docker、改用privileged、占用DCU1或放宽身份门来绕过。

## 工具入口与授权格式

106上的入口固定为`rust/scripts/m8acc5h_106/`：`self-test.sh`只做离线工具门，`preflight.py`
只读外部环境并构建/冻结release Worker二进制，`watchdog.sh`包裹唯一正式执行，`cleanup.sh`只能根据正式
状态做幂等精确清理，`post-audit.sh`独立复核零残留。preflight证据、formal证据、cleanup证据和
post-audit证据必须使用四个此前不存在的0700目录，失败目录永久保留且不得复用。

SSH master必须使用`ExitOnForwardFailure`和`StreamLocalBindUnlink=no`建立
`DCU /run/gpustack-m8acc5h-server-forward.sock -> 106 127.0.0.1:18091`。建立前只允许删除
root/0600/单链接且不在`/proc/net/unix`活跃的同名残留Socket；其他对象失败关闭。preflight和稳定窗
直接经Socket访问Server且要求28091零监听。正式代理脚本与release Worker都通过同一master压缩传到
隐藏临时文件并核对SHA-256后原子发布；代理硬编码绑定IPv4 loopback，Worker的`server_url`固定为
`http://127.0.0.1:28091/`。Worker仍以真实`192.168.10.15:22150/22151`注册，106必须能直连两个
端口。Worker二进制传输最长等待600秒；失败或超时不得发布部分文件、不得重试业务写入。cleanup
必须在删除Server Model前保存诊断并按精确PID停止Worker、隔离daemon和代理，之后安全unlink Socket、
关闭master并删除临时实验目录；固定Docker namespace残留只允许在上述身份检查通过后普通解除，
不得递归跨挂载删除。独立Runner缓存不属于临时目录，只有显式缓存维护操作才可删除。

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

## attempt 7裁决与后续边界

formal attempt 7已经证明固定Runner能命中持久缓存、启动唯一DCU0容器并加载完整模型权重，但在
KV-cache内存分析的dummy forward中执行`torch.ops.vllm.hcu_rmsnorm_forward_autograd`时报
`HIP error: invalid device function`。该结果固定为`FAIL/wait_instance`，只能归因为当前Runner内
`vllm_hcu`自定义RMSNorm算子与本机Z100L执行环境不兼容；不得归因为Rust Worker调度、设备注入或
模型文件失败，也不得仅根据镜像环境变量推断实际算子已经包含正确设备代码。

因此D355冻结的Runner只保留为失败证据，不再是下一次formal的有效候选。下一步必须先取得并在隔离
诊断中验证厂商支持的Z100L Runner，或构建包含正确HCU算子的可审计镜像；任何digest、vLLM/HCU版本
或启动参数变化都属于冻结输入修订，必须重新评审、提交、preflight并取得新的formal授权。attempt 7
授权已经消费和退役，不能直接启动attempt 8。
