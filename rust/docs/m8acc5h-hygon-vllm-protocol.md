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
- Worker：`m8acc5h-z100l-worker-a6`，端口 `22150/22151`。
- Cluster：`m8acc5h-z100l-cluster-a6`；Model：`m8acc5h-z100l-qwen25-05b-a6`。
- 模型：`/data/models/gpupilot-qwen25-05b`，10个文件、999,602,609字节，逐文件哈希由
  `rust/fixtures/m8acc5h/qwen25-05b.sha256`冻结。
- Runner：本地不可变镜像ID
  `sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`，标签
  `gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`，展开大小87,540,465,213字节；artifact位于
  `/data/gpustack-rust-worker/z100l-numpy1-attention-overlay/build`，清单SHA-256为
  `8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9`。
- Docker：不得写主daemon；唯一实验daemon使用持久且独占的
  `/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build/docker-data`与临时
  `/run/gs-z1-mgd-a6/docker.sock`。缓存可保留构建基础层和缓存，但必须
  包含上述精确镜像配置，且不得包含残留容器、活动daemon或mount。

## 分段门禁

1. 离线工具自测：只检查语法、fixture、授权绑定和禁止操作。
2. 只读preflight：固定源码、Server资源、凭据元数据、SSH、模型哈希、Runner artifact与本地镜像ID、端口、
   保留目录、Docker基线和两张DCU空闲状态；通过Unix Socket读取Server health并证明28091没有TCP
   监听。preflight只持有临时SSH Socket并在106写受保护证据目录，不创建正式代理或业务资源。
3. 正式授权：授权文件必须为0600单链接文件，绑定最终HEAD、preflight manifest SHA-256、固定
   stage和非空nonce。preflight通过不自动授权真实运行。
4. 正式执行：106通过物理网络建立唯一SSH master和反向Unix Socket，创建唯一隔离Cluster、获取
   registration token、启动隔离daemon；持久缓存缺少精确本地镜像ID时立即失败，禁止联网拉取或替代Runner。
   随后启动哈希固定、只监听
   `127.0.0.1:28091`的本机代理和最新Rust Worker，创建唯一Model并观察完整Worker拥有状态链。
5. 运行验收：容器inspect必须只含DCU0节点和只读HYHAL，不含DCU1，不使用privileged；vLLM
   health、Server推理、Worker直连推理、日志和幂等查询均通过；`DTK + gfx906`容器必须同时含
   `VLLM_DCU_BF16=1`和`VLLM_ROCM_USE_SKINNY_GEMM=0`，且不得含
   `VLLM_GFX906_ATTN_EAGER_FALLBACK`。Server和Worker直连均须对冻结的算术题及法国首都题精确返回
   `4`和`Paris`；Server路径再重复三轮并保持同一容器ID、零重启。
6. 清理与独立审计：先保存有界Worker、serve和容器日志，再停止Worker、唯一实验容器、隔离daemon
   与代理，随后删除Model及关联资源、Worker、Cluster和临时实验目录。固定Runner缓存保留供后续复用，
   但不得保留容器或运行进程；主daemon的镜像、容器和数据保持逐项不变。post-audit重新核对Server、
   端口、进程、临时目录和DCU零活动残留，并验证缓存身份和权限。若隔离Docker在固定
   `docker-exec/netns/default`留下唯一`nsfs`挂载，cleanup必须先核验该挂载是root所有、普通文件、
   `net:[...]`根和`nsfs`类型，再仅使用普通`umount`解除；任何其他或歧义挂载都失败关闭，禁止
   force/lazy unmount。

## 立即停止条件

- 最终HEAD、preflight manifest、Runner本地镜像ID、artifact清单、模型哈希或设备稳定身份不一致；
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
  "stage": "M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-window",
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

## NumPy1 Managed门修订

D410-D411已经用相同Z100L和DCU0完成NumPy1候选的四级真实设备诊断，因此attempt 7的旧Runner继续
只作为失败证据，不再是本协议当前运行输入。新的Managed门只复用已验收候选所在的受保护隔离缓存，
不访问Registry、不把镜像导入主Docker，也不实现自动Runner选择或镜像交付。

Rust Worker的显式Runner解析允许标准`name@sha256:<manifest>`和本地`sha256:<image-id>`两种不可变
身份；普通tag仍被拒绝。本门使用后一种形式，并由Docker inspect同时核对实际ID、标签、平台和展开
大小。海光注入器只在实时设备`backend=dtk`且`compute_capability=gfx906`时加入D409变量；其他DTK
架构不继承该兼容开关。正式Model参数固定为单卡TP=1、max model len 2048、显存利用率0.5、
`dtype=bfloat16`和enforce eager。

formal attempt 5已经通过生命周期、容器和路由门，但旧NumPy1镜像没有通过真实语义门。D430-D439随后
完成Segment-stride修复、目标decode矩阵验收和独立自然语义验收；因此attempt 6改用上述修复镜像，并把
`HYGON_OK`替换为已验证的两项自然问题。BF16变量在这里是完整已验收运行配方的一部分，不是对D425单变量
失败结论的改写；attention eager fallback继续禁止。

Runner自动catalog选择不进入attempt 6。当前只允许完成离线工具验证、治理提交、同步106和最终HEAD的全新
只读preflight。preflight PASS不授权启动隔离daemon、Worker、vLLM或DCU负载；正式Managed attempt 6必须
绑定新的最终HEAD、manifest和上述segment-stride stage取得新的一次性明确授权。

## Segment-stride Managed attempt 6结果

最终HEAD`bdfd913a1ce4f367251a837b1cf3cc3ecd7d5522`的a2 preflight及用户授权formal均通过。Cluster 13、
Worker 430、Model 37和Instance 129完成唯一Managed链路；WebSocket状态为完整五状态，轮询最终到running。
容器只注入DCU0四个设备节点、非privileged、使用固定修复镜像和冻结环境，未设置attention eager fallback。

Server与Worker直连均对两项自然问题精确返回`4`和`Paris`，Server重复三轮结果一致且容器未重启。正式
cleanup与独立post-audit均PASS：Server资源、实验运行时、端口、mount和目录归零，两张DCU恢复idle，主
Docker无漂移，固定Runner缓存保留；授权文件已退役，watchdog补救未触发。

证据manifest SHA-256如下：

- preflight：`30d9a47fd5101af42e6425ab433313572a0d585af0bc4927712fce9338900fff`；
- formal：`593952a686bd2fbf9ad40955b1485159ffc9d099506287d420d08ba71bc71829`；
- cleanup：`7edbdd5d2c107f39cc1adf7211d9960b2035157d36852d9d91450dc2c5fe200b`；
- post-audit：`2ffbaf8729a6dbaae32e95c0f62d930da2e0798e32a92fdc0e8cd5cc1c37a8d6`。

技术状态为`ready_for_review`。本协议没有把结果扩张到Runner自动catalog选择、多DCU、镜像分发或其他
型号；这些能力仍须独立设计和验收。

## 常驻联调节点（非正式验收）

用户接受上述Managed结果后，为后续Runner自动选择开发建立一个长期联调节点。106系统级
`gpustack-z100l-tunnel.service`以`wujiaxing`身份维持
`海光 /run/gpustack-rust-z100l/server-forward.sock -> 106 127.0.0.1:18091`；海光的
`gpustack-z100l-server-proxy.service`只把该Socket暴露到127.0.0.1:28091。该拓扑不会改变106的Server监听，
也不会影响其他Worker注册。

海光`gpustack-z100l-docker.service`使用
`/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build/docker-data`作为独立data-root，socket为
`/run/gpustack-rust-z100l/docker.sock`；主Docker不参与。`gpustack-z100l-worker.service`运行统一
`worker run`，稳定目录分别为`/opt/gpustack-rust-z100l`、`/etc/gpustack-rust-z100l`、
`/var/lib/gpustack-rust-z100l`和`/var/log/gpustack-rust-z100l`。Cluster token只存在0600 root文件中。

当前Cluster 14与Worker 431均为长期资源，Worker状态为ready，两个Z100L设备已上报；建立节点后隔离Docker
容器数为0且两张DCU保持idle。该节点用于前端观察和显式镜像联调，不产生新的formal结论。在Runner自动选择
实现前，Model必须显式携带已验收镜像ID；镜像拉取、分发、多DCU和其他海光型号仍不在本节能力范围内。
