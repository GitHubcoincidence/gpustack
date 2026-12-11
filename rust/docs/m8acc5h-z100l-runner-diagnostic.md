# M8-ACC.5H Z100L Runner 兼容性诊断协议

## 1. 结论与边界

GPUStack 当前 Runner catalog 中没有可直接判定为支持 Z100L 的镜像。已经失败的
`dtk26.04-vllm0.18.1` 不能继续作为候选：它能完成单卡注入和模型权重加载，但在
`hcu_rmsnorm_forward_autograd` 上返回 `HIP error: invalid device function`。

本阶段不是从零编写 vLLM 镜像，也不把社区补丁直接视为产品支持。首个诊断候选由以下三层组成：

1. 海光机主 Docker 中已有的 DTK 26.04、vLLM 0.21.0 基础镜像；
2. 哈希固定的 gfx906 Triton wheel；
3. 哈希固定的 `sitecustomize.py` 兼容补丁。

只有该组合依次通过算子、数值、模型和隔离门，才允许把相同输入烘焙成可审计的派生 Runner。
派生 Runner 仍须经过 Rust Worker 的 Managed 正式门，才能把 Z100L 标记为 `runnable`。

## 2. 输入身份

| 输入 | 冻结身份 | 说明 |
| --- | --- | --- |
| 基础镜像 | `harbor.sourcefind.cn:5443/hcu/admin/base/vllm:0.21.0-ubuntu22.04-dtk2604-py3.10` | 海光机已有，不从网络重新拉取 |
| 镜像 ID | `sha256:46e8dc8f78ef6378b499cd31d4ca72992b45ba12e21cbbe0fb06a50187db0dc0` | 正式执行只接受该内容身份 |
| RepoDigest | `sha256:42450e69ac1b74c48b10f1990b762b2823a85cb36590a96b27cdc6387c0bc212` | 防止同名 tag 漂移 |
| Triton wheel | `triton-3.5.0+git34747741-cp310-cp310-linux_x86_64.whl` | 来源为现有 gfx906 社区分支，不等同于厂商支持 |
| wheel SHA-256 | `0b8d62adcb5e8513befa0a0381effebc13fd98e340009ea524f7ee9c77909de0` | 任何变化都重新评审 |
| Python 补丁 SHA-256 | `8742a84469e4baa55e43e8aed5686170b186f1a8cb65b987ed66ebb949904014` | 只在候选阶段通过 `PYTHONPATH` 启用 |
| 模型 | Qwen2.5-0.5B-Instruct，999,602,609 字节 | 继续复用已逐文件冻结的模型清单 |
| 加速卡 | `dtk:0` / `GPU-6f0cb08eb50618c1` | 只允许 DCU0，DCU1 必须不可见且空闲 |

官方 HYGON-AI 当前公开的 vLLM 镜像表列出 BW1100、BW1000、K100_AI 等适用硬件，未把
Z100L 列为已验证目标；其 `vllm-plugin-das` 也明确要求 DTK、PyTorch、vLLM 和算子 ABI 精确
匹配。因此“相同 DTK 大版本”不足以证明 Z100L 算子可执行。参考：

- <https://github.com/HYGON-AI/inference-cookbook-das/blob/main/docs/model-deployment/docker_images.md>
- <https://github.com/HYGON-AI/vllm-plugin-das>

## 3. 分级诊断

### 3.1 无 DCU 元数据门

容器不注入 `/dev/kfd`、`/dev/mkfd` 或 DRM 节点，也不加载社区补丁。记录基础镜像中的
Torch、Triton、vLLM、vLLM-HCU 包版本和平台信息。该门用于回答“基础镜像本来是什么”，不能
证明 GPU 可执行。

### 3.2 单卡 Torch/Triton 门

只注入 DCU0 的四个节点：

- `/dev/kfd`
- `/dev/mkfd`
- `/dev/dri/card1`
- `/dev/dri/renderD128`

容器内必须看不到 `/dev/dri/card2` 和 `/dev/dri/renderD129`，且
`torch.cuda.device_count()` 必须等于 1。随后运行确定性 Torch 张量计算和 Triton vector-add，
逐元素等于 Torch 参考结果才通过。

### 3.3 RMSNorm 数值门

通过 vLLM 公共 `RMSNorm` 层触发真实算子选择路径；层初始化和执行位于该版本要求的
`set_current_vllm_config(VllmConfig())`上下文中。使用固定随机种子和BF16输入执行，再与
FP32 Torch参考实现比较。最大误差必须满足`atol=0.03`、`rtol=0.03`。任何
`invalid device function`、算子缺失、静默 CPU 回退或数值越界都直接判为候选失败，不能通过禁用
自定义算子把结果改判为通过。

### 3.4 模型端到端门

只有前三门通过才启动 Qwen2.5-0.5B：

- `GET /health` 返回 200；
- `GET /v1/models` 包含冻结的 served model name；
- `POST /v1/chat/completions` 使用固定提示 `Reply with exactly: HYGON_OK`，在
  `temperature=0`、固定 seed 下连续三次都必须去除首尾空白后精确返回 `HYGON_OK`；
- vLLM 进程只看到一张卡，DCU1 在负载期间仍为空闲；
- 容器完整 inspect 和日志进入证据链。

这一门通过只说明“候选组合能在 Z100L 上执行该模型”，还不是 GPUStack Managed 验收。

## 4. 隔离与恢复

- 主 Docker 只执行 `image inspect`；不在主 daemon 创建容器、镜像 tag、网络或导出临时层。
- 候选镜像按冻结 RepoDigest 直接拉入独立 dockerd，其 `data-root`、`exec-root`、Socket 和 PID 文件均使用
  D368 专用路径；preflight和窗口前门都要求该digest可访问，拉取后再次核验image ID。
- 独立 daemon 禁用 bridge、iptables、IP forwarding 和 IP masquerade。
- 所有容器使用唯一 owner label、非 privileged、`no-new-privileges` 和精确设备映射。
- vLLM 只绑定海光宿主回环地址 `127.0.0.1:23150`。
- finally 与外层 watchdog 都只按精确标签、PID cmdline 和固定规范路径恢复。
- Docker 遗留 netns 只允许对唯一固定 `nsfs` 执行普通 `umount`；拒绝 force、lazy、歧义或其他挂载。
- 普通清理删除运行根和临时输入，保留 root 所有、0710 的独立镜像缓存，避免重复导入 32 GB 镜像。
- 独立 post-audit 要求两张 DCU 空闲、端口/进程/临时目录归零，且主 Docker 的容器 ID 与镜像 ID
  集合和 preflight 完全一致。

## 5. 授权与证据链

只读 preflight 冻结最终 Git HEAD、probe 哈希、基础镜像、社区输入、模型清单、主 Docker 身份、
设备节点、空间和两张 DCU 空闲状态。真实执行需要 0600 单链接授权文件，逐值绑定：

- stage：`M8-ACC.5H-Z100L-runner-diagnostic-window`
- 最终 Git HEAD
- preflight manifest SHA-256
- 唯一 nonce

执行器验证授权后才进入窗口，并在结束时不可逆删除授权文件。preflight 通过、工具提交或本文档
接受都不自动授权真实容器或 DCU 操作。

## 6. 通过后的下一步

若四级诊断通过：

1. 从精确基础镜像 digest、wheel、补丁和安装步骤生成 Dockerfile；
2. 构建派生 Runner，记录镜像 ID、digest、SBOM、包清单和输入哈希；
3. 评审社区补丁许可、源码提交和可维护性；
4. 把新 Runner digest 作为新的冻结输入，重新运行 Rust Worker Managed preflight；
5. 经独立授权执行完整 Worker 注册、调度、状态链、推理、日志、幂等和恢复门；
6. Managed 门通过后再设计 Runner catalog 的 Z100L 选择规则。

若任一门失败，则保留失败层级和完整日志，停止在 `runner_candidate_rejected`，不得跳过该层继续
模型部署，也不得把环境变量规避当成硬件支持。

## 7. 语义复核与BF16单变量诊断

2026-12-10的封存证据确认，D410所称“三次确定性completion”实际文本为稳定乱码
` Bleveland'\\Forgot羚 f egg defStyle`。该证据只证明请求结构、硬件执行和确定性，不证明模型语义
正确；D411保留镜像身份与存储边界，但不再把该镜像标记为语义可运行。

下一次诊断复用同一镜像、模型、DCU0映射、显存参数、eager模式和skinny GEMM开关，只增加
`VLLM_DCU_BF16=1`，并使用3.4的精确chat标记。容器、端口、目录、owner label和授权stage使用独立
BF16语义诊断身份，不创建Server Cluster、Worker或Model。该结果只区分“默认BF16转FP16”是否为乱码
必要条件；通过后仍须把相同环境纳入Rust Worker Managed门，失败则继续隔离Triton和BLAS路径。

该单变量诊断已经以正式FAIL封存：vLLM明确保持`torch.bfloat16`，BF16 RMSNorm数值门通过，但首个chat
仍返回乱码。因此默认BF16转FP16不是乱码的充分根因，不能通过把`VLLM_DCU_BF16=1`注入Worker来宣称
修复。Triton目标API不匹配和rocBLASLt缺少gfx906 code object继续作为候选，但在改动计算栈前应先用
同一镜像和模型执行零设备CPU/FP32参考，排除模型文件及chat模板问题。

CPU参考草案使用独立容器、owner label、端口保留位、运行目录和授权stage；容器网络为`none`，不得映射
任何KFD、MKFD或DRM节点，只读挂载同一模型并用Transformers 5.19.0加载FP32权重。固定提示仍须精确生成
`HYGON_OK`。该工具的实现与只读验证不授权启动容器；实际运行必须在方案获用户确认后重新绑定最终HEAD、
preflight清单和一次性授权。

CPU参考formal a1成功加载同一模型，但greedy输出为`Polygon_OK`，因此按上述冻结门禁记录为FAIL。该文本不是
随机乱码，也不能证明CPU或模型文件损坏；更准确的结论是0.5B模型没有逐字复制任意标记`HYGON_OK`，所以该
标记不能作为独立语义oracle。CPU结果与BF16 vLLM乱码都以`Polygon`开头，表明两条路径至少共享了相同的
chat模板和首段生成倾向，而DCU路径在后续token发生明显分歧。

下一诊断使用简单自然问题，并按以下三段顺序执行：

1. 零设备CPU/FP32 Transformers运行相同chat模板和greedy解码，冻结实际文本、输出token ID和输入token数；
2. 只映射DCU0的Transformers BF16直接运行相同输入，比较文本、token ID及首个分歧位置；
3. 只有直接DCU路径通过后，才用vLLM BF16/DCU0执行相同自然问题，判断差异是否来自vLLM自定义kernel。

自然问题必须具有单一、短小且不依赖未登录专有字符串的答案；工具自测应同时拒绝空响应、附加解释和错误答案。
三段使用独立身份、证据目录和授权stage，不创建Server资源，不访问DCU1，也不得把CPU实际输出动态改写成无条件
通过的期望值。

实现使用两项冻结自然问题：`2 + 2`只允许回答`4`，法国首都只允许回答`Paris`。CPU和直接DCU阶段都记录
完整输入token数、输出token ID、原始去空白文本、dtype和可见设备数；直接DCU不仅要分别通过自然答案门，还须
逐项匹配CPU文本和token ID。vLLM阶段使用相同提示、temperature 0、固定seed和16 token上限，并须匹配CPU
文本。工具按CPU、直接DCU、vLLM顺序失败关闭，任何前置差异都会阻止进入下一层。

formal a1证明前两段完全一致：两条路径的输出分别为`4`和`Paris`，token ID分别为`[19, 151645]`和
`[59604, 151645]`。第三段vLLM返回以正确答案开头、随后继续混合乱码的文本，因此失败发生在vLLM层而不是
DCU上的基础Transformers计算。

固定源码的`TritonAttentionImpl.forward`为gfx906提供`VLLM_GFX906_ATTN_EAGER_FALLBACK`：开启后，prefill
调用`_unified_attention_eager`，decode调用`_unified_attention_decode_eager`，随后立即返回相同output；模型
加载、KV cache、其余vLLM算子和HTTP路径保持不变。下一诊断仅增加该变量并复用两项自然问题。如果通过，说明
Triton unified-attention路径是差异的必要条件；如果仍失败，再检查sampling/logits或其他vLLM算子。直接切换
`ROCM_ATTN`会改变KV cache布局，保留为后续独立诊断而不是本轮变量。

formal a1已经完成上述单变量验证：同一镜像、模型、BF16、DCU0、提示和vLLM参数只增加该变量后，两项回答
分别精确为`4`和`Paris`，没有后续乱码。由此接受“gfx906 Triton unified-attention是当前冻结栈语义分歧的
必要条件”，但不把eager参考路径直接标为生产修复。该路径还必须验证长prompt、长decode、多轮连续请求、并发、
显存和吞吐；若最终作为gfx906受限fallback，还应保持其他架构不受影响，并以新的不可变Runner身份重跑语义与
Managed门。formal与post-audit manifest文件SHA-256分别为
`7c6be99af17760dc9304e1a647319d2f83943f1365b82a0e9dd4d7e9f983c5a9`和
`8926588f380cefeaf103446985c8e5ee14a89d861365d1286161cdec05d63753`。

## 8. 真实Qwen形状的attention kernel差分

eager fallback的自然问题通过只证明unified-attention是当前语义分歧的必要条件，不能说明应当把慢速参考路径
产品化。下一门直接比较kernel与同一源码树内的eager参考，不加载模型权重，也不创建Server资源。

冻结矩阵如下：

- query heads 14、KV heads 2、head size 64、GQA 7、KV block size 16；
- prefill query/KV长度均为43，明确走2D kernel；
- decode query长度1，KV长度为44、128、512、2048；
- 每个decode长度分别使用平台默认segment容量和单segment，后者用于区分3D主kernel与segment reduction；
- BF16与FP16分别运行，每个case在相同输入上重复3次；
- BF16分类阈值为`atol=0.03, rtol=0.03`，FP16为`atol=0.001, rtol=0.001`。

每个case记录NaN、Inf、最大绝对误差、最大相对误差、首个超过阈值的位置、错位元素数和三次输出SHA-256。
阈值只用于定位和分类，不会把kernel错值改写成工具失败；子进程错误或超时同样进入完整结果。只有case身份或数量
漂移、容器隔离失效、证据不完整、DCU1被使用或恢复失败，才把该次formal判为无效。

执行容器使用固定NumPy1镜像ID、`network none`、只映射DCU0四个设备节点和只读HYHAL，不挂载模型目录。
DCU1必须始终不可见并在审计中保持空闲；主Docker、固定镜像缓存和Server都不得修改。若prefill单独失败，优先
检查2D路径；若decode单独失败，优先检查3D/reduce；若单segment通过而默认segment失败，优先检查分段或reduce；
若只有BF16失败，优先检查BF16 lowering。formal运行前仍须最终HEAD preflight和一次性授权。

HEAD`195b08d15ec199a916ecf9d5b0ee9efd7888dc43`上的只读preflight a1已PASS，manifest文件SHA-256为
`eaa99c6ba3294011c5a293dd97de2bac11c572d50d478a5a79a30cfb8c3ed7bd`。该运行没有启动Docker、
容器或kernel。由于记录本检查点会产生新HEAD，a1只证明当时环境满足门禁，不作为formal授权输入；新最终HEAD
必须重新运行只读preflight。

最终HEAD`9b90822698bb299144e4bd3174cc7fc3e232d161`上的preflight a2和获授权formal a1均已完成。
formal矩阵18/18项完整、每项三次输出确定、无NaN/Inf，工作流、cleanup和post-audit均PASS；数值分类为
11项通过、7项不匹配。BF16 prefill通过，FP16 prefill仅1个元素轻微超过阈值。decode的决定性模式如下：

- KV 44、128、512：BF16/FP16默认segment均失败，首错统一为`[0,1,0]`；
- 相同KV、dtype和输入改为单segment后全部通过；
- KV 2048：默认与单segment在BF16/FP16下全部通过。

这不是随机kernel不稳定，也不是BF16专属问题。固定源码中segment工作区的第三维容量为256；短KV调度使用16个
活动segment。3D writer用活动`NUM_SEGMENTS_PER_SEQ`作为`segm_output`、`segm_max`和`segm_expsum`的
物理stride，reducer却按工作区真实第三维256读取。head 0的地址仍重合，head 1开始错位，与首错位置完全一致；
KV 2048时活动数恰为256，因此默认路径恢复正确。单segment隔离臂同时把活动数和容量变为1，所以也通过。

最小修复是在3D writer及mq2 writer中新增真实`SEG_STRIDE`并只用它计算三类临时张量的物理偏移；活动segment
数继续控制网格和算法。不得通过全局强制256个活动segment掩盖问题，也不得把reducer改为紧密活动布局，因为
实际缓冲区是容量固定的持久张量，其他producer仍需按真实tensor stride审计。修复须作为带目标基线哈希、补丁
哈希和应用后哈希的Runner源码overlay进入离线构建；先完成离线地址回归，再以新授权重跑相同18项矩阵。

preflight、formal和post-audit manifest文件SHA-256依次为
`a5dfce98a546733b1f21c0bb092bd57fd34f33bb3747920d49b70076cc365b28`、
`e80a10ab11b0df621c4790f23188e68ccf64cb9bfbf35f205cce061416f39a0e`和
`2f8d32bbea7b510438c5ecb211c5f9824b2463bce1cfcd8d5797483de5ac3f2d`。当前停止点为
`z100l_attention_segment_stride_fix_implementation_pending`；Managed attempt 6继续禁止运行。

## 9. Segment stride修复的源码交付

最小修复只改变两个Triton writer及其launch参数：writer把工作区物理第三维作为`SEG_STRIDE`，活动
`NUM_SEGMENTS_PER_SEQ`不再参与跨token/head的物理步长。`reduce_segments`继续使用真实tensor第三维，
segment数量策略、eager fallback和Rust Worker均不变。

源码交付采用三哈希绑定：

- 固定源码目标文件：`a0ab1ecf6128b9091f6c1c7cf650758093bc6ed597bf6238d760f4a16bf5758a`；
- 零上下文overlay：`5b968f4cc3caf025a4d6b1656f9d6fe17fbb74357c7dd9c2c21ba71048c109a5`；
- 应用后目标文件：`8e58fb53faecc16716c13d73f8982337304eb07fffecd113cec2ce438374dfe0`。

零上下文仅消除上游尾随空格对GNU patch上下文匹配的干扰，不放宽目标身份：应用前必须完整匹配原文件哈希，
应用时必须`--fuzz=0`，应用后必须完整匹配结果哈希。Hygon的GNU patch 2.7.6已在临时副本验证该链条，原始
源码工作树未被修改。

构建计划在既有扩展、text-only shim和CLI层之后复制应用后的目标文件，因此不重新编译C++扩展或Triton wheel；
候选镜像名为`gpustack/z100l-vllm:gfx906-ea1623ed-segstride1`，并携带overlay SHA label。该实现目前只达到
`tooling_ready`，尚未构建镜像、运行DCU或证明18项矩阵通过。下一步先在最终治理HEAD执行只读preflight；
任何零设备构建、DCU正式差分或Managed运行仍须各自独立授权。

### 9.1 父链纠正

首次只读预检证明上述`gfx906-ea1623ed-segstride1`方案接错了父链：它从原始源码Runner构建，未继承
已经验收的NumPy 1.26.4、OpenCV 4.11.0.86和CuPy清理。该标签只代表失效的设计目标，从未构建，不能作为
诊断候选。预检同时因旧全量构建120 GB空间门而`STOP`，且没有Docker、DCU或Server副作用。

D432保留三哈希与最小源码修改，但把Overlay移动到NumPy1兼容构建的最后一步。有效候选标签改为
`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`：先完成并审计NumPy1兼容层，再替换单一
Python/Triton JIT文件；Torch、Triton wheel和vLLM扩展不重新编译。新工具使用独立路径和授权stage，历史
`numpy1`镜像及artifact保持不变。当前仍是`tooling_ready`，下一步为最终HEAD的只读compat preflight；
任何构建和设备测试仍未获授权。

### 9.2 零设备构建结果

最终HEAD的只读preflight和获授权构建均通过。新镜像为
`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`，精确ID为
`sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`，linux/amd64展开大小
87,540,465,213字节。运行包审计保留NumPy 1.26.4、OpenCV 4.11.0.86、Torch 2.11.0、Triton 3.6.0和
vLLM 0.1.3+dtk2604；Overlay目标文件哈希为`8e58fb53...dfe0`，与冻结结果完全一致。

构建和审计全程没有设备映射：正式审计容器为非privileged、`network=none`、设备列表空。成功cleanup与
post-audit已经停止隔离daemon并清除容器、进程、mount和临时目录，主Docker保持不变。该结果只证明镜像
构建、NumPy ABI与Overlay交付正确，状态为`ready_for_review`；没有运行真实DCU attention kernel，也不能
替代新的18项矩阵。

### 9.3 新镜像的18项矩阵入口

用户已接受上述零设备候选进入真实DCU差分。新入口不修改历史矩阵工具，而是以独立配置绑定新镜像ID、
artifact、容器标签、路径和stage；探针源码和数值规则完全复用。矩阵仍包含：

- BF16和FP16的43-token prefill；
- BF16和FP16下KV 44、128、512、2048的默认segment与单segment decode；
- 每项三次重复、固定seed 20261211和原容差，共18项。

计划不挂载模型、不创建Server资源、`network=none`。正式运行只映射DCU0四个设备节点，DCU1必须保持
空闲；新配置使用独立远端目录和owner label，不会清理旧实验或已验收镜像。当前仅完成无设备工具自测，
下一步是最终HEAD的只读preflight，尚未获得DCU执行授权。

### 9.4 首次formal的基础设施退出与修复

HEAD`35d94d66ed57308b498b91488f242547bc5310b2`上的只读preflight通过并获用户授权，但formal在
`start_docker`停止：长运行根使containerd的`containerd-debug.sock`完整路径超过Linux Unix-domain socket
104字节限制。此时尚未创建容器，也没有运行18项中的任何case，因此该attempt不能用于判断Segment stride
修复的数值正确性。

失败后的自动cleanup因失效Docker socket返回连接错误而自身标记FAIL；只读审计确认没有容器、daemon、进程
或mount，仅存在两个精确实验目录。精确收敛后独立post-audit通过，两张DCU、主Docker和Server均未改变。

D435将Overlay阶段运行根缩短为`/run/gs-z1-ak-s1`，并要求测试验证嵌套containerd debug socket少于104字节。
cleanup仍只处理精确owner和固定规范路径，但会先探测daemon；socket存在而daemon不可响应时记录该状态并继续
安全收敛目录。该变化不触及镜像、kernel源码、探针、矩阵或数值阈值。下一次formal必须先在新的最终HEAD运行
全新只读preflight，并取得新的用户授权。

### 9.5 修复后矩阵结果与外部审计漂移

修复后formal a2完成18/18项，每项3次输出确定，无NaN、Inf或子进程错误。结果为17项满足冻结容差、1项
不满足：所有16个decode case全部通过，包括此前在KV 44、128、512下稳定失败的BF16/FP16默认segment；
KV 2048及全部单segment对照也继续通过。这直接支持`SEG_STRIDE`修复消除了decode writer/reducer物理布局
错位。

唯一不匹配是`prefill-float16-2d`，与修复前观察一致：只有一个元素越过`atol=rtol=0.001`，最大绝对误差
`0.001953125`，首错索引`[2,6,13]`。该2D路径不使用本次修改的3D segment writer，不能通过放宽容差把
18/18补齐；应作为独立数值精度问题评审。

formal自动cleanup成功，实验专用运行根、容器、daemon、进程和mount归零，两张DCU恢复空闲。独立post-audit
仍因主Docker集合漂移返回FAIL：formal期间另一个操作创建并启动官方v2.2.3的`gpustack-worker`，同时增加两个
GPUStack镜像。实验隔离daemon没有写入主Docker，本项目不删除这些外部对象。故矩阵JSON可作为数值证据，
但整个formal在冻结的恢复门下仍是`ready_for_review`而不是`accepted`。

### 9.6 用户裁决与恢复复核

用户确认主Docker新增对象由其主动下载，允许按精确ID删除，并接受Segment-stride阶段验收通过。删除前验证
容器已退出、无设备映射且是两个镜像的唯一相关引用；删除未使用force。清理后主Docker快照恢复到preflight
基线，新的reconciled post-audit同时确认实验运行时归零、两张DCU空闲和候选隔离缓存完整。

接受结论不篡改矩阵：它是“16/16目标decode通过，Segment stride修复成立”，不是“18/18全部通过”。
FP16 2D prefill的单元素误差保留为独立问题。下一阶段用同一Qwen2.5-0.5B、BF16、DCU0、vLLM参数和两项
自然问题验证新镜像在不开启eager fallback时能否恢复`4`和`Paris`；该执行需要新的preflight和授权。

### 9.7 自然语义复核入口

自然语义门不重新运行已经通过的CPU/FP32与直接Transformers BF16/DCU0基线，只复核修复镜像的vLLM
HTTP路径。新配置固定精确镜像ID、artifact、模型清单、BF16参数、DCU0设备边界和既有两项自然问题；运行
环境明确不含`VLLM_GFX906_ATTN_EAGER_FALLBACK`，因此不能借助D428的树内eager参考掩盖Triton路径问题。

新入口使用独立容器、标签、端口23268、远端目录、stage和14400秒watchdog。短运行根
`/run/gs-z1-nat-s1`避免重复D435的Unix socket长度问题。计划只读挂载模型并只映射DCU0四个设备节点，
不访问Rust Server或创建GPUStack控制面资源；成功或失败后都必须自动cleanup并运行独立post-audit。

工具提交`187171ce`已通过本机静态门和106完整5/5 self-test，当前只达到
`tooling_ready_final_preflight_pending`，没有启动任何模型或DCU负载。真实执行前必须以包含本记录的最终HEAD
生成全新只读preflight；preflight通过后仍须新的单次明确授权。

### 9.8 自然语义formal结果

最终HEAD的只读preflight、用户授权formal和独立post-audit均通过。修复镜像的vLLM模型列表身份正确，算术题
响应精确为`4`，法国首都题响应精确为`Paris`。容器真实启动命令导出BF16和关闭skinny GEMM变量，没有设置
attention eager fallback；`--enforce-eager`仅让vLLM不使用图捕获，不会替换unified-attention kernel。

容器非privileged，只映射DCU0四个设备节点，DCU1没有映射且运行期间保持0%。模型、探针和hyhal都是只读
挂载。DCU0加载模型时显存为51%。自动cleanup、一次性授权退役和独立post-audit均成功，两张DCU最终恢复
0%，实验daemon、容器、进程、端口、mount和临时目录归零，主Docker无变化。

该技术结果证明修复镜像在单Z100L显式vLLM路径上恢复了D427冻结的自然语义，当前状态为
`ready_for_review`。它尚不等同于Rust Worker Managed生命周期或自动Runner选择通过，需用户审阅接受后再
为下一阶段制定独立范围和授权。

### 9.9 用户接受与后续边界

用户已接受自然语义formal结果，状态更新为`accepted`。可复用结论仅是固定修复镜像在单DCU0显式vLLM路径
上的正确语义与安全恢复；不得把它解释为Rust Worker已经能够自动选择镜像，或Server托管部署已经验证通过。

后续应先把Managed attempt 6和Runner选择拆成可归因的阶段：明确是先用不可变镜像ID验证Worker完整生命周期，
还是同时引入自动选择规则。无论采用哪种顺序，都需要新的设计记录、测试、最终HEAD preflight和一次性授权；
D439不包含运行权限。

### 9.10 向Managed attempt 6交接

用户选择先用不可变镜像ID验证完整Managed生命周期，Runner自动选择留作后续独立阶段。该顺序保留本协议
已经验收的镜像、BF16、关闭skinny GEMM、无attention fallback、单DCU0和两项自然问题，只增加Server下发
Model Instance、Worker协调器、Managed持久manifest、容器生命周期、双路由及幂等恢复这些产品链路变量。

实现提交`d06ba034`已经把上述配方接入`m8acc5h_106` formal工具和Hygon注入器，并通过106完整离线质量门。
这只是`tooling_ready_final_preflight_pending`，不属于新的DCU结果。后续证据和裁决记录在Managed协议及执行
日志中；本Runner诊断协议继续保留D439的单体能力结论，不提前宣称Managed或自动选择完成。

Managed attempt 6随后在最终授权HEAD完成完整五状态、容器、双路由自然语义、三轮幂等、cleanup和独立
post-audit，技术结果为`ready_for_review`。这说明本诊断协议验收的修复镜像已被Rust Worker真实Managed链路
成功驱动；用户正式接受前仍不改写为最终accepted，Runner自动选择继续不在本协议结论内。
