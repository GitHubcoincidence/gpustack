# Rust GPUStack 重写文档

本目录是 GPUStack Rust 重写项目的长期设计、治理、验证与交接记录。首个发布里程碑是实现一个与现有 Python Server 兼容的 Rust Worker。

项目先通过讨论冻结设计，再进入实现。聊天仍是主要协作渠道；这些文件用于持久保存决策和证据，使后续工作无需依赖聊天记录也能准确恢复。

## 文档索引

- [charter.md](charter.md)：目标、R1 范围、非目标、不变量与发布标准。
- [architecture.md](architecture.md)：组件边界、状态所有权、协调循环、运行时、配置与部署拓扑。
- [cli-design.md](cli-design.md)：CLI-first 产品契约，以及 Managed 和 Lab 两种命令界面。
- [worker-protocol.md](worker-protocol.md)：Server/Worker 兼容协议、Worker HTTP API、认证与模型生命周期。
- [server-contract-v2.2.3.md](server-contract-v2.2.3.md)：M3 固定的 Server endpoint、schema、认证、分页、watch 与错误契约。
- [worker-contract-v2.2.3.md](worker-contract-v2.2.3.md)：M4 固定的 Worker HTTP、认证、文件/日志/配置、资源 schema、metrics 与依赖版本契约。
- [implementation-plan.md](implementation-plan.md)：带门禁的里程碑、验证矩阵、证据要求与回滚约束。
- [m8dl-modelscope-contract.md](m8dl-modelscope-contract.md) 汇总 M8-DL 已确认的 Worker 架构、CLI 使用方式和六阶段验收计划。
- [m8dl-rust-server-requirements.md](m8dl-rust-server-requirements.md) 是可独立转发给 Rust Server 开发者的 ModelScope 对接需求，包含接口样例、职责、兼容边界与验收清单。
- [rust-server-inference-readiness-gap.md](rust-server-inference-readiness-gap.md) 记录实例 running 后首次推理 503 的复现、Worker 对照和复测建议。
- [environment-baseline.md](environment-baseline.md)：M1 验证过的 90 主机、GPU、Docker、部署、镜像、模型与网络身份。
- [decisions.md](decisions.md)：已接受的架构决策与被否决的替代方案。
- [execution-log.md](execution-log.md)：关键检查点、当前停止位置与下一项允许执行的工作。
- [m3d-integration-runbook.md](m3d-integration-runbook.md)：M3-D.2 真实控制面测试的分组命令、判定标准与安全边界。
- [m6a3-managed-file-runbook.md](m6a3-managed-file-runbook.md)：M6-A.3 只读预检、真实无 Docker 文件准备 smoke、证据与回滚边界。
- [m6b4-managed-runtime-preflight.md](m6b4-managed-runtime-preflight.md)：M6-B.4 只读预检、离线故障注入、证据与停止边界。
- [m6b5-managed-runtime-smoke.md](m6b5-managed-runtime-smoke.md)：M6-B.5 凭据准备、正式单 GPU Managed smoke、watchdog、验收与回滚边界。
- [m7d-readonly-preflight.md](m7d-readonly-preflight.md)：M7-D 真实输入、恢复材料、专用代理边界、只读证据与维护授权停止点。
- [m7e1-worker-crash-runbook.md](m7e1-worker-crash-runbook.md)：已接受的 M7-E.1 Rust Worker 精确 crash、同容器接管、watchdog、验收与回滚协议。
- [m7e2-vllm-crash-runbook.md](m7e2-vllm-crash-runbook.md)：已接受的 M7-E.2 vLLM 精确 crash、自动重建、日志代际、watchdog、验收与回滚协议。
- [m7e3-control-connection-recovery.md](m7e3-control-connection-recovery.md)：已冻结的 M7-E.3 Rust Worker专用 Server/Docker代理串行故障、运行时保留、恢复收敛和回滚协议。
- [m7f-dual-gpu-tp2.md](m7f-dual-gpu-tp2.md)：已冻结的 M7-F 本机双 GPU TP=2产品契约、离线实现门、正式验证和回滚方案。
- [m8emb6-python-server-compatibility.md](m8emb6-python-server-compatibility.md)：M8-EMB.6 Python Server embedding兼容门、GPU0维护隔离、watchdog与恢复边界。
- [m8emb7-rust-server-cookie-runtime.md](m8emb7-rust-server-cookie-runtime.md)：M8-EMB.7管理员session诊断链、106隔离维护窗口、评分与恢复边界。
- [rust-server-embedding-model-instance-creation-issue.md](rust-server-embedding-model-instance-creation-issue.md)：Rust Server创建、查询与watch使用不同租户归属而造成ModelInstance可见性假阴性的调查、修正建议和验收标准。
- [rust-server-admin-cluster-authorization-issue.md](rust-server-admin-cluster-authorization-issue.md)：租户修复后平台管理员API Key无法选择Default Cluster的403复现、归属证据、安全修复与验收标准。
- [rust-server-managed-state-transition-gap.md](rust-server-managed-state-transition-gap.md)：Rust Server真实Managed部署跳过`analyzing`和`downloading`的状态所有权、运行证据和回归要求。
- [rust-server-model-file-cleanup-issue.md](rust-server-model-file-cleanup-issue.md)：ModelFile列表忽略`worker_id`、缺少DELETE及Worker删除遗留孤儿元数据的复现、精确恢复和修复要求。

## 文档语言

- `rust/docs/` 中的内部治理和实验文档以中文为权威版本。
- 命令、API 路径、类型名、配置键、状态名与代码标识符保留英文。
- 代码注释遵循仓库约定使用英文。
- 若内容以后进入顶层 MkDocs `docs/`，应另行编写英文发布版本；不并行维护一套中英文内部治理文档，以免发生内容漂移。

## 当前状态

- 设计状态：M6-A 全部方法和 D107–D151 已冻结并完成验收；D152–D159 已冻结 M6-B 的
  `--managed-runtime`、状态所有权、共享 runtime、单 GPU workload、Worker 推理代理、日志/CLI、
  readiness/清理边界和六段门禁。完整 R1 架构继续按门禁推进。
- 已接受实现：M1～M5 全部阶段、M6-A.0、M6-A.1、M6-A.2、M6-A.2.1、M6-A.2.2 和
  M6-A.2.3。当前 Rust CLI 已具备 Context、Model、Worker 查询/maintenance 和安全 ModelFile
  元数据清理能力，`worker run --managed-file-only` 已接入离线验证的 Managed 文件准备
  协调器；只读 `worker get` 与按 Worker 的 `model file list` 已完成离线验收。
- 当前证据边界：M5 已真实证明宿主机进程形态的单 GPU Lab Qwen2.5/vLLM 全流程；M6-A
  已真实证明 operator Context、当前 Worker ID 5 的持久身份和 M6-A.3.0 全部只读门禁。
  M6-A.3.1 attempt 1 和 attempt 2 都在维护窗口之前因执行器字段读取错误而 fail-closed：
  attempt 1 把 `worker_id` 错读为 `id`，attempt 2 又把 `worker_name` 错读为 `name`。两次均
  未停止 Python Worker、切换 maintenance、创建模型、启动 Rust Worker、创建 Docker/GPU
  workload 或推理。attempt 3 首次进入维护窗口并启动了真实 `--managed-file-only`，但
  readiness 轮询第一次 `curl` 连接拒绝被 `set -e` 提前解释为失败；attempt 4 修复重试语义后
  发现 Rust Worker 只监听冻结的 `10.213.80.90`，而执行器仍探测 `127.0.0.1`，最终按超时门失败；
  attempt 5 修正地址后又发现启动门错误要求 `state=ready`，而 maintenance 开启时 Server 的合法
  状态是 `state=maintenance`；attempt 6 首次通过启动门并解除 maintenance，但 Rust CLI 的
  `ModelCreate` 未携带手工 GPU 选择所需的目标 Worker `cluster_id`，Server 以 HTTP 400 拒绝。
  attempt 7 已证明 D141 修复能创建正确集群的 Model/Instance，但目标 Worker 的健康上报仍携带
  非空受限模式消息，Server 将其保留为 `not_ready`。attempt 8 进一步证明 D143 已使 Worker
  通过 READY 门，但调度器随后因 Rust 上报 `system_reserved=null` 在访问 `.vram` 时失败，实例
  仍停在 `pending`。attempt 9 已把实例调度到 Worker ID 5，但 Rust 把 Server 的默认
  `subordinate_workers=null` 占位对象误判为跨 Worker推理，实例停在 `scheduled`。attempt 10
  已真实证明完整 Managed ModelInstance/ModelFile 状态链可到达 `starting`，且通过 60 秒无
  runtime/Docker/GPU 隔离门；但验收脚本错误拒绝 Server 合法的 `cleanup_on_delete=null`，正式
  cleanup 失败，因此本阶段仍未正式通过，也未进入 M6-B。
- 已接受修复：代码检查点 `208ac76dfd78beca4c697afd05235e0c974bdd8d` 让 deploy 先唯一
  解析目标 Worker、要求其具有集群归属，并将 `cluster_id` 写入 `ModelCreate`；CLI 参数和
  调度范围不变。90 上 `cargo test --locked --offline --workspace` 的 150 个测试全部通过，相关
  crate 的全 target Clippy 以 `-D warnings` 通过。
- 当前停止位置：attempt 7 为 `failed_during_window`，证据目录的 `manifest.sha256` 文件
  SHA-256 为 `81e34f127d853eaf8bd5e326e071156a3fd539f958c08ab82371aecc48d0a43e`；清理与恢复
  审计通过，没有 ModelFile、端口、Docker/GPU workload 或推理残留。
- 已接受修复：代码检查点 `85d6b8f478de2b096e35d0c22ddaa8ab1768fa39` 让
  `managed-file-only` 的健康报告清空显式 NOT_READY 消息，同时保持 `resource-api-only` 不可
  调度和注册 maintenance 门。90 上 150 个 workspace 测试、全 workspace/all-targets Clippy
  和格式门全部通过。
- attempt 8 的只读预检与预窗口故障注入已通过，清单文件 SHA-256 分别为
  `2acf1400baea3948a5e823ea91100c8728431d500794cd7822053f104b5ff777` 和
  `e94f833beceb96bf3ba881cc4619803d31ba9cf42dc35650f07b8679fa732262`；现有服务与资源未改变。
- attempt 8 已作为有效 `failed_during_window` 封存：Model 11/Instance 26 未被分配 Worker，
  没有 ModelFile、端口、容器、GPU workload 或推理；`cleanup_ok=1`，全部运行状态恢复。证据在
  安全脱敏后重新封存，清单文件 SHA-256 为
  `efdf1c89566cf9936bdb8bf066b66c262367e04065e2246b9eb487ea4a7bb735`。
- 已接受修复：代码检查点 `8b06832440f222600721171f8d1ede7e9bab4004` 新增强类型
  `SystemReserved`，让注册和周期状态都明确上报 `{ram: 0, vram: 0}`。90 上 153 个 all-target
  测试、all-features/all-targets Clippy、rustfmt 和 workspace build 全部通过。
- attempt 9 的只读预检和预窗口故障注入已通过，清单文件 SHA-256 分别为
  `c1e7fcbdea35d2a142c8259a5abc724e8a35e414fcfaf0ac8907d270d6d2fb1d` 和
  `1cdb433cf52ba63d681b79ed39cffabd371511eefbb6deb79d1095fa86bf4743`；`Config.Env` 未进入
  故障注入证据，现有服务与资源未改变。
- attempt 9 已作为有效 `failed_during_window` 封存：Model 12/Instance 27 在 Worker ID 5 上
  达到 `scheduled`，但没有 ModelFile、端口、容器、GPU workload 或推理；`cleanup_ok=1` 且独立
  恢复审计通过。正式/Watchdog 清单文件 SHA-256 分别为
  `b582cea03604a926b480e6714c400564345feb13ed86e8aafd9152929683f5de` 和
  `1de3bd24e1cada13fbf2978c21cdb43b230cb3a7f32b6f2972a1a10652eb06a0`。
- 已接受修复：代码检查点 `50bc840b5b00cdedbde4cd3e32676054f1cc91e6` 只在
  `subordinate_workers` 非空时判定跨 Worker推理，默认 null/空列表仍按单 Worker处理，畸形结构
  保守拒绝。90 上 156 个 all-target 测试、all-features/all-targets Clippy、rustfmt 和 workspace
  build 全部通过。
- attempt 10 的只读预检与预窗口故障注入已通过，清单文件 SHA-256 分别为
  `9cd18a8398d0e4b940456df7b2b4405a11020149d1c8a065ce6840f3015bfde7` 和
  `cc7403475b5646bf09f30b01ce0647df09559a4f5c85434f13bb61ad26f89086`；`Config.Env` 未进入
  注入证据，现有服务与资源未改变。
- attempt 10 的核心 smoke 通过但正式结果为 FAIL：正式/Watchdog 清单文件 SHA-256 分别为
  `fb4c1a8412498e9dbd31484f542d64605293101c2f52b6a92aa7404a091c9c76` 和
  `44671e99ac99883e8b8489d52a89be2f0f92a6b20ed75b1213a5512c2e912ad8`。独立恢复审计清单
  SHA-256 为 `f8b95648a83601d3b34dee451e8e752f5c5b9b40a8df3cd966bb6fb71e190466`，证明唯一残留
  ModelFile 已精确删除且服务、资源、Docker、端口和 GPU 均恢复基线。
- attempt 11 的只读预检与预窗口故障注入已通过，清单文件 SHA-256 分别为
  `ec5cb0c271285f79e243bc8b8ac699d149dd86f1e50d7f667bb936925b24b1d7` 和
  `c4d7841b520c4823bf056c56085b0496a2d9d080cb9355d66b489874a182a2f2`；现有服务、资源、
  maintenance、端口与 GPU 未改变。
- attempt 11 已正式通过并由独立审计确认恢复：Model 14/Instance 29/ModelFile 8 完成
  `starting` + ready 复合状态门和 60 秒无 runtime 隔离，`smoke_passed=1`、`cleanup_ok=1`。
  正式、Watchdog 和独立审计清单文件 SHA-256 分别为
  `737d35976a595cadc3f21fdff8e67e603656e43ef5bd95cb6d5ab046f2e64a3a`、
  `768cd133fbf7d026c7d684f36c5dfd3ae165e4c826f05ca96ab9472eebebaa0b` 和
  `2dffa63f45943d0b630d5f4e1d41a5fcc8988d5a9b7ddcccdaf7c39aae930613`。测试资源、Docker ID、
  maintenance、Python Worker、端口和 GPU 全部恢复基线，M6-A.3.1 更新为 `accepted`。
- 当前停止位置：M6-B.3 推理代理、动态 readiness、`model logs` 与
  `inference models/chat/completion` 已在产品提交
  `c78cfc5652808ee5c16b40b11df411dadc7d6b6d` 完成。90 服务器精确 HEAD 已通过格式、
  all-targets/all-features Clippy、181 项 locked/offline 测试、doc-tests 和 workspace build。
  本阶段没有连接真实 Docker/Server、创建 workload、停止 Python Worker、切换 maintenance、
  占用 GPU 或执行真实推理；用户已接受详细实现报告，当前为 `accepted`。下一项允许执行
  M6-B.4 只读预检与离线故障注入，但不得停止 Python Worker、写 Server、改变容器、申请
  GPU 或执行真实推理；M6-B.4 通过不自动授权 M6-B.5。
- M6-B.4 attempt 1 因证据清单生成后仍追加 `console.log` 被独立复核判为 `invalidated`；
  attempt 2 已在治理 HEAD `a4e2aa2620efab7bb09667fa3640c8b358a374ad` 通过全部只读门、
  locked/offline build、六项 fake/mock 故障注入、前后不变性、秘密扫描和独立证据清单复核。
  用户已接受详细验证报告，当前为 `accepted`。下一项只允许讨论和冻结 M6-B.5 的短期最小
  权限 operator Context、资源 identity、watchdog、维护窗口及回滚；尚未授权任何凭据创建、
  服务变更或真实 workload。
  M6-A.3.1 专用 API Key、`lab90` Context 和 token 文件已按 D108 删除，退役证据清单文件
  SHA-256 为 `a30b8840776ea7b7bbd16c4e894208de81f900a4f096813341dce377ade8f605`；
  M6-B 若需要管理权限必须建立新的阶段专用凭据。
- M6-B.5.1 preflight attempt 3 已通过，随后获授权的 M6-B.5.2 attempt 1 因 Worker READY
  竞态、删除收敛滞后和退出阻塞判为 `failed_during_window`。独立事后审计清单文件 SHA-256
  `4d7c71a269cc6d965ff6d649afaf9d38de646ff4da3fbc095ec8b20d435e28a8` 证明 Python
  Worker、maintenance、Server 资源、Docker、GPU、端口、本地状态和模型文件全部恢复，但
  不改变失败判定。D167-D170 的离线修复已通过 188 项测试、格式、Clippy、build 和 doc-tests。
  preflight attempt 4 随后因仍固定旧产品提交而在第一组源码门安全停止，未检查凭据、服务、
  Docker 或 GPU。D171 已把 retry 产品检查点滚动到 `e66634c523ca37c2e08d50a7656710cb6b16480b`；
  preflight attempt 5 又因 90 的本地 GitHub 远端跟踪引用未同步而在同一门安全停止，精确
  fetch 已完成同步。preflight attempt 6 随后通过全部九组只读/离线准备门和独立证据复核，
  清单文件 SHA-256 为 `bb394acc499cf03169ea74547554a76f44d77e7cd414b7001e7b762abe26dab2`；
  当前为 `ready_for_maintenance_authorization`，正式 retry 2 仍需新的独立维护授权。
- M6-B.5.2 attempt 2 完成稳定 READY 和完整七状态链，但现有后置 `outcome=running` 日志比
  Server RUNNING watch 晚约 20 ms，无法证明健康先于写回，因此在推理前 fail-closed。
  cleanup/watchdog/独立事后审计证明全部运行状态恢复，attempt 2 仍为正式 FAIL。D174-D175
  已在产品提交 `799351f1068adabfded57ab2a6cd2a56749352e6` 增加写回前健康纳秒证据；189 项
  离线测试及全部质量门通过。preflight attempt 7 及无写注入随后通过全部清单、权限、秘密
  扫描和外部不变式复核，当前为 `ready_for_maintenance_authorization`；正式 attempt 3 仍需
  新的独立授权。
- M6-B.5.2 attempt 3 的七状态链和 `inference models` 通过，但 buffered chat 因 Cluster
  registration token 被 Rust Worker拒绝而返回 401；限定到 Managed chat/completion 的双 token
  修复已通过全量质量门。attempt 4 随后暴露 executor 未传必需 `--token-file`，未创建模型或
  workload 即完成恢复。修正准备门后，attempt 5 成功完成 Rust Worker、真实 vLLM、完整状态链、
  健康时序和模型路由，但 Server发送的 `model-18-33.static` 复合路由头被纯数字解析器以 400
  拒绝。该次 cleanup/watchdog/post-audit 均证明完整恢复，仍保持正式 FAIL。
- 产品提交 `c725436bb2e117228866441f59715c332bfa042a` 已按原 GPUStack/Python Worker格式解析
  `X-GPUStack-Model-Instance`，并通过 Worker 131 项、workspace 190 项测试及全部离线质量门。
  preflight/injection attempt 10 随后通过 57/9 个清单条目、秘密扫描和全部外部不变式复核。
  当前为 `ready_for_maintenance_authorization`；正式 attempt 6 仍须新的独立维护窗口授权。
- formal attempt 6 已证明复合路由头和完整状态链，但 buffered chat 暴露代理固定访问 loopback、
  vLLM 实际监听 Worker IP 的地址不一致；cleanup/watchdog/post-audit 完整恢复，正式结果仍为
  FAIL。产品提交 `d4920e71b89d6507f8e82fb2aff7dfbb24490103` 现使用
  `worker_ip + assigned_port`，并通过 Worker 131 项、workspace 190 项测试及全部离线质量门。
  preflight/injection attempt 11 随后通过 57/9 个清单条目、秘密扫描和全部外部不变式复核。
  当前为 `ready_for_maintenance_authorization`；formal attempt 7 仍需独立维护窗口授权。
- formal attempt 7 已通过完整七状态链、Server-only buffered/streaming chat、completion、
  logs、错误模型拒绝、三轮同进程幂等和精确 cleanup；watchdog 与 22 项独立事后审计确认原
  Python Worker、maintenance、Server 资源、Docker、GPU、端口和源码全部恢复。三套清单文件
  SHA-256 为 `c81af217bf80a4ca568de8c45e5a602c624fe87507967c6ce1f6f4dbe9fc9eb3`、
  `cabb29165c85b5a8b68cbe1023b8863ab2d12bc1d4385eed1eb271899c947fa7` 和
  `8d60613d2086ec708261368a126079f896bd49f96bba067ffac931ee3a6482da`。当前为
  `ready_for_review`；用户接受报告后先退役阶段凭据，尚未进入 M7。
- 用户已接受报告，API Key ID 21、`m6b5-operator` Context 和 operator token 文件完成退役，
  旧 token 返回 401，Cluster registration token 保持不变。退役证据清单文件 SHA-256 为
  `87e34cef088ee9506a8ced0157d2bd1eadb5f55f99292d5469089c473a04e6a0`。M6-B.5 当前为
  `accepted`；下一步只允许讨论和冻结 M7，不自动授权真实执行。
- M7-A、M7-B 和 M7-C 已完成离线实现、完整质量门和用户验收。M7-D attempt 3 在治理 HEAD
  `d6bba026d818370cae3ed0b46e6958ec3af693b0` 通过 locked/offline 构建、Server/Worker/Runner/
  模型/双 A100/端口/凭据准备/代理边界及 13 组前后不变式；证据清单文件 SHA-256 为
  `6a2fcd779b51f20c0e31fc62c8c00c22d227912cadcfd57e521c7a8e323957c2`。当前为
  `ready_for_maintenance_authorization`；未授权停止 Python Worker、启动代理、创建 workload、
  使用 GPU 或执行 M7-E，M7-E 的三个窗口和 M7-F 仍须分别明确授权。
- M7-E.1 formal attempt 1 已固定为 `failed_during_window`：完整状态链、推理、精确 PID
  `SIGKILL` 和 Worker缺席期间同一 vLLM 连续性通过，但重启 Worker因 maintenance=false 被
  启动安全不变量拒绝，未触达接管判据。精确手工补救与独立恢复审计已恢复同一 Python Worker、
  maintenance、Server资源、Docker、端口和两卡基线。retry 2 工具链会在 crash 前重新 enable
  maintenance，并支持完整 identity 匹配的 stopped 容器清理；当前为
  `retry_2_validation_pending`，formal attempt 2 仍须新的明确授权。
- M7-E.1 formal attempt 3 已通过：精确 SIGKILL 后，Worker缺席期间和新 Worker接管后是同一
  健康 vLLM 容器，runtime/Server资源/端口/restart/log identity无变化，Docker生命周期事件为
  零，直连与 Server推理及三轮幂等通过。formal、watchdog、独立 post-audit和完整 cleanup均为
  PASS，同一 Python Worker及双卡基线已恢复。用户已接受报告，API Key ID 23、
  `m7e1-operator` Context和 operator token文件完成退役，旧 token返回 401，Cluster registration
  token保持不变；退役 manifest文件 SHA-256 为
  `1b92ded9aa88df05390345e3b8827259c266ffe879a28983a60391700dfa3614`。M7-E.1 当前为
  `accepted`，尚未授权 M7-E.2、M7-E.3 或 M7-F。
- M7-E.2 vLLM crash协议已接受：GPU0固定 TP=1 workload健康后，只精确 KILL完整 ownership/spec
  匹配的唯一 vLLM容器；Rust Worker、Server和 Docker daemon保持运行。正式门要求
  `RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`、restart count
  `0 -> 1`、首次 0 秒退避、同一 ready ModelFile/端口/spec/GPU0、新容器、generation 0/1日志、
  Server-only推理和三轮幂等。完整 10～300 秒退避阶梯不在本次真实窗口复合注入，继续由
  M7-B/C离线矩阵证明。五份正式脚本已在提交
  `b6ec4eac6c506e6d7a3ad96011c5b8b58d35f24d` 通过静态/离线质量门。formal attempt 1完成精确
  SIGKILL/137、Rust Worker存活和 `ERROR -> SCHEDULED`，但 Server的空
  `mounted_loras: []`被误判为超出 R1范围，没有创建 replacement，结果固定为 FAIL；完整 cleanup、
  watchdog恢复和 post-audit通过。提交 `d2f7044dc89db74466be96fc2fda3c3a72eb9ec9`已修复空集合
  兼容并通过155项 Worker测试和 Clippy。formal attempt 2随后成功建立 replacement并观察到完整
  六状态链，但 executor把 Server省略后缀的 UTC scheduled时间按 CST解析，在后置推理、日志和
  幂等门前判为 `FAIL/last_restart_time_outside_recovery_window`；完整 cleanup、watchdog recovery
  和 post-audit恢复基线。工具现以严格共享函数统一解析 Server时间，90 Bash语法和无后缀/`Z`/
  offset正反自测通过。formal attempt 3随后通过自动 replacement、完整六状态链、恢复窗口、Docker
  生命周期及恢复后直连/Server推理；current/previous日志非空且不同，但 direct
  `serveLogOptions`误用 Cluster token而返回401，三轮幂等未执行，结果固定为 FAIL。工具现用
  persisted Worker token完成 Worker API取证，并把三种 token纳入精确秘密扫描。当前为
  `retry_preflight_pending`；下一项只运行 preflight/injection attempt 5，formal attempt 4、
  M7-E.3和 M7-F仍未授权。
- M7-E.2 formal attempt 4已通过：唯一旧 vLLM容器精确 SIGKILL/137后，存活 Rust Worker自动
  创建唯一 replacement，完整六状态链、restart count 1、首次0秒退避、同一 ModelFile/端口/
  Runner/GPU0/spec/ownership、current/previous双代日志、恢复后直连与 Server-only推理及三轮
  幂等全部通过。正常 cleanup、watchdog和独立 post-audit恢复同一 Python Worker及双卡基线；
  formal/watchdog/post-audit manifest文件 SHA-256分别为
  `73668123892189d0ef2ec0b90f28db1e561bd3792e01afc9192d2325ecb8f26e`、
  `1540d66e8cbd7e5972f6a021567a3f81fbe29e7690ccf0a122c665e180b8468e`和
  `f83247ca03c22a02efbfb71e87c02fdf354e3f7da8fbaa4401293676d0bcadf8`。当前为
  `ready_for_review`；用户接受报告后才退役阶段 API Key、Context和 operator token并把 M7-E.2
  标记为 `accepted`。M7-E.3和 M7-F仍未授权。
- 用户已接受 M7-E.2 attempt 4报告。API Key ID 24删除返回200，旧 token返回401；
  `m7e2-operator` Context和 operator token文件已删除，其他 Context、Cluster registration token
  和 persisted Worker token保持不变。最终退役证据含29个0600文件、0 symlink，manifest文件
  SHA-256为 `78660c810f862ac9b10bdfe809831e621dbb4cdba828e331ce48dc7275e80a9b`；独立复核确认服务、
  Python Worker、容器、进程、端口和双 GPU基线不变。M7-E.2当前为 `accepted`；下一项只允许讨论
  和冻结 M7-E.3，M7-E.3和 M7-F仍未授权执行。
- 用户已接受 M7-E.3协议：一个维护窗口内严格串行终止Rust Worker专用Server代理和Docker代理，
  中间设置完整恢复屏障，不允许两个故障重叠。Server故障至少70秒并要求heartbeat/status/watch
  失败及full sync/watch恢复；Docker故障至少20秒并要求本地ready降级、runtime本地失败和同容器
  重新枚举。全程同一vLLM容器、`RUNNING`、restart count 0、generation 0日志和推理保持，Docker
  生命周期事件为零。五份正式工具已在提交`3a01873f050f9c7aefee8d4d6bc9c45cdda758f3`完成，
  ShellCheck、90 Bash语法、八项定向回归、workspace locked/offline build、代理identity自测和只读
  现场复核通过。当前为`tooling_ready / credential_pending`；下一步仍须单独授权阶段凭据和只读
  preflight/错误HEAD无写注入，不授权维护窗口、代理启动、GPU、真实故障或M7-F。
- 用户随后授权并完成M7-E.3阶段凭据与只读preflight attempt 1：API Key ID 25为最长7天的
  `management,inference`双scope凭据，active Context为`m7e3-operator`；八组门、错误HEAD无写
  注入、三套证据清单和外部不变式通过。文档检查点会推进治理HEAD，下一步只允许在新HEAD运行
  attempt 2；正式维护窗口仍须新的明确授权。
- formal attempt 1在停止Python Worker后因`setsid`到`socat1`的exec身份采集竞态固定失败，未启动
  Rust Worker、创建workload或使用GPU。首次post-audit发现未归因的18080代理残留；完整identity
  精确补救和supplemental recovery audit attempt 2证明现场恢复。工具现等待最终`socat1`identity
  后再发布，并让watchdog拒绝无匹配identity的可达代理；Server/Docker各20次真实循环通过。当前
  为`retry_preflight_pending`，formal retry须重新授权。
- 修复提交`777506c53c66aa75ee41fe9c5c8a0054dc3240b6`上的preflight/injection attempt 3随后通过，
  新增代理等待和watchdog身份门、八项测试、双scope、固定输入、错误HEAD无写与外部不变式成立。
  最终文档HEAD还须运行attempt 4；formal retry仍须新的明确授权。
- M7-E.3 formal attempt 5在GPU0创建唯一workload时暴露Docker成功start后的状态滞后竞态：下一轮
  协调把同容器自己的GPU进程误判为外部占用，故在连接故障前固定为FAIL；watchdog和独立
  post-audit已恢复完整基线，GPU1外部任务未受影响。产品提交
  `e842c01ffbe011cda45c6b0e4447e5bea95288ac`持久化成功start授权并新增回归，workspace 216项测试、
  格式和Clippy通过。当前为`retry_preflight_pending`；下一步只运行全新attempt 12，formal attempt 6
  仍须新的明确授权，M7-F未授权。
- 治理HEAD`cd24ac93e218c09de9bb2fe70d2cfff4e21647fa`上的preflight/injection attempt 12通过后，
  用户授权formal attempt 6。GPU0唯一Qwen2.5-0.5B workload在同一实例、容器和端口上完整通过
  70秒Server代理故障、恢复屏障、20秒Docker代理故障、恢复屏障及三轮幂等；直连和Server-only
  推理连续，restart count为0，Docker生命周期事件为零。formal、watchdog和独立post-audit均为
  PASS，同一Python Worker及三个端点恢复，本实验资源和GPU0归零，GPU1外部任务未受影响。当前为
  `ready_for_review`；用户接受后才退役阶段凭据并把M7-E.3标记为`accepted`，M7-F未授权。
- 用户随后接受attempt 6报告。API Key ID 25删除返回200，原token返回401；`m7e3-operator`
  Context和operator token文件已删除，Cluster/persisted Worker token和其他Context保持不变。
  退役证据含32个0600文件、0 symlink，manifest文件SHA-256为
  `22e1d453bc4d1a0dd1b43c129ef7b4af450cd92b2f4b8b11d6bd43ff0a2e5161`。M7-E.3现为
  `accepted`；下一项只允许讨论和冻结M7-F，尚未授权其真实执行。
- 用户已接受M7-F.1/2离线阶段并授权M7-F.3。API Key ID 26与Context已就绪；外部恢复Docker
  `nvidia` runtime后，本项目精确启动同一Python Worker，治理HEAD`525de611fd3bfecf4cc42cad45508931dd64b039`
  上的preflight/injection attempt 2通过。记录该结果会产生新治理HEAD，因此下一步在新HEAD重跑
  attempt 3；M7-F.4服务停止、maintenance、真实模型/容器和双GPU窗口仍未授权。
- M7-F formal attempt 1已通过双GPU TP=2完整状态链、双卡可归因活动、Server-only推理/日志、
  三轮幂等和精确cleanup；watchdog与独立post-audit确认同一Python Worker、三端点、资源、容器、
  进程、端口和双GPU恢复基线。当前为`ready_for_review`；用户接受报告并退役API Key ID 26、
  `m7f-operator` Context和阶段token、验证旧token返回401后，才能标记`accepted`，且不自动进入M8。
- 用户已接受M7-F报告。API Key ID 26、`m7f-operator` Context和阶段token完成精确退役，旧token
  返回401，三类保留凭据和其他Context保持不变；退役证据manifest文件SHA-256为
  `75602c50d11aa578c6d7888654ec869f73996bafeac6b73295b406a0c96b7653`。M7-F现为
  `accepted`；下一步只允许讨论和冻结M8容器化Worker方案，不自动授权真实部署或GPU操作。
- 2026-11-24已接受D318模型路径兼容修订：当前Rust Worker不再接收`--model-root`、YAML
  `model_roots`或`GPUSTACK_RS_MODEL_ROOTS`，Managed、Worker API和Lab统一使用进程可见的现存
  绝对路径并保留canonicalization、文件类型/分片/大小、配置白名单和vLLM只读mount。旧的允许
  根目录内容只作为历史实验记录保留；当前执行状态与验证证据见`execution-log.md`末尾。

环境基线见 `environment-baseline.md`，实时停止位置与准确 commit/证据 identity 以
`execution-log.md` 为准。
