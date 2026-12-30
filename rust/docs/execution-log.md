# GPUStack Rust 重写：执行与交接记录

## 文档职责

本文记录已接受决策、关键执行证据、当前状态与下一项允许执行的工作。聊天仍是主要交互渠道。大段命令输出与运行时 artifact 只记录其 identity 和路径，不直接嵌入本文。

## 已冻结决策

- 2026-10-17：接受 R1 范围、非目标、CLI-first 原则、Managed/Lab 边界、Worker 协议界面、协调模型、Git 策略、部署拓扑、验证门禁与回滚方法。
- 2026-10-17：Worker 容器化被纳入 R1 发布门禁；宿主机进程运行仍保留为开发阶段。
- 2026-10-17：最终公开 CLI 统一为 `gpustack`，迁移期二进制为 `gpustack-rs`。更早提出的最终独立 `gpustack-worker` 公开命令已被取代。
- 2026-10-17：用户选择让 90 主机使用账号级 GitHub SSH 权限，而不是仓库级 deploy key。
- 2026-10-17：用户选择以中文维护 `rust/docs/` 内部治理与实验文档；技术标识保留英文。顶层 MkDocs `docs/` 若发布相关内容，单独编写英文版。
- 2026-10-19：用户把代码注释设为硬门禁，并要求每个实现阶段在请求验收前直接在聊天中交付详细实现报告；两项要求追溯应用于尚未接受的 M3-B。
- 2026-10-19：用户澄清代码门禁要求的是关键必要注释而非逐项公开文档；取消 `missing_docs = "deny"`，并把注释过量同样列为门禁失败。阶段直接汇报要求不变。
- 2026-10-20：纠正 Managed 状态机设计：本地模型也保留 ModelFile 控制链和 `DOWNLOADING`，Lab 使用独立本地状态；M3-D 前新增 M3-C.2 ModelFile 离线协议阶段。
- 2026-10-20：冻结 M3-D control-plane-only、maintenance 加空 GPU 双重隔离、独立 health 端口、两段式执行门禁与身份保留方案；方案接受不授权真实 Server 写入。
- 2026-10-21：冻结 M3-D.2 操作手册；用户亲自分段执行，助手只提供命令、解释并审阅非敏感输出。证据保存在 Git 外 `0700` 目录，token 永不进入聊天或证据；首次注册一旦尝试，无论结果都删除本地 Cluster token 副本。
- 2026-10-23：冻结 M6-A 状态边界、Worker Managed 端口责任、本地 ModelFile resolver、
  写前刷新、CLI 前移、maintenance 运维命令和四段门禁；接受只解锁离线 M6-A.1。
- 2026-10-24：发现正式 `worker run` 尚未接入 M6-A.1 协调器；冻结 D092–D094，在
  M6-A.2 与真实 smoke 之间增设 M6-A.2.1 离线生产入口接线门禁。
- 2026-10-24：M6-A.2.2 ModelFile 清理 CLI 已接受；随后冻结 D098–D102，把 M6-A.3
  拆为须分别授权的 M6-A.3.0 只读预检和 M6-A.3.1 真实无 Docker 维护窗口，并固定
  `STARTING` 终点、零 runtime、精确清理、Python Worker 恢复与证据边界。

## 当前状态

- 状态：`accepted`
- 当前阶段：M1～M5、M6-A 和 M6-B.1～M6-B.4 已完成既定验收。M6-B.5.2 formal
  attempt 7 已通过冻结的完整状态链、Server-only 推理与日志、同进程三轮幂等、精确清理、
  watchdog 和独立事后审计。用户已接受详细报告，阶段专用凭据也已退役，M6-B.5 正式完成；
  该接受不自动授权执行 M7。
- 最新产品检查点：`d4920e71b89d6507f8e82fb2aff7dfbb24490103`。Managed 推理代理现使用
  已验证的 `worker_ip + assigned_port`，与 runtime 健康检查及 Python Worker代理语义一致；
  复合 destination、认证、内部路由表和敏感头剥离边界不变。本地、GitHub 与 90 已同步。
- 检查点前已存在且与本项目无关的工作树状态：未跟踪目录 `output/`；本项目不修改它。
- 90 主机身份：`wujiaxing2@r760xa`；仓库路径：
  `/home/wujiaxing2/workspaces/gpustack`；账号级 SSH 已认证 fork。
- attempt 7 正式、watchdog 和独立事后审计清单文件 SHA-256 分别为
  `c81af217bf80a4ca568de8c45e5a602c624fe87507967c6ce1f6f4dbe9fc9eb3`、
  `cabb29165c85b5a8b68cbe1023b8863ab2d12bc1d4385eed1eb271899c947fa7` 和
  `8d60613d2086ec708261368a126079f896bd49f96bba067ffac931ee3a6482da`。三套清单共
  87/5/22 个条目全部通过，秘密扫描无发现；最终现场复核再次证明 Python Worker、maintenance、
  Server 资源、Docker、GPU、端口、模型文件和仓库状态恢复基线。
- formal attempt 7 使用 Model 20、Instance 35、ModelFile 14、端口 40000 和唯一 owned
  container `c63e726ffb484825f6a25fa731f610f2b3d1b225fcd08904e68e4d9e0930c106`；全部已按
  精确 identity 删除。用户接受报告后，阶段专用 API Key ID 21、`m6b5-operator` Context 和
  operator token 文件已按 D161 退役，旧 token 返回 401；Cluster registration token 保持不变。
  退役证据含 15 个清单条目，清单文件 SHA-256 为
  `87e34cef088ee9506a8ced0157d2bd1eadb5f55f99292d5469089c473a04e6a0`。

## 里程碑

### 2026-10-17：M0 设计冻结并归档

- 目的：在实现前，把已接受讨论整理成可审计、可恢复的项目契约。
- 结果：已记录 charter、架构、CLI、Worker 协议、实现计划、决策与交接状态。Git 检查点后状态为 `ready`，可以进入 M1 只读基线盘点。
- 证据：`rust/docs/`；本地 base commit `76dc841916ff8fed4068a1ab99d178d2e27a4a06`；初始设计 commit `74ef8977`。
- 解释：架构与验收规则已经冻结。这不证明任何远程环境事实或实现能力。
- 无效或非正式 artifact：此前聊天中的示例和未验证命令草案只用于解释；当前没有 Lab 或 Managed 运行结果。
- 新停止位置：没有远程修改，也没有 Rust 实现。
- 下一项允许执行的工作：M1 只读检查和 Git 认证设置；创建 runtime 代码前必须先记录验证过的身份信息。

### 2026-10-17：治理文档切换为中文

- 目的：使长期内部治理与实验记录更适合当前协作语言，同时保持技术接口含义稳定。
- 结果：`rust/docs/` 的八份文档转换为中文，命令、API、类型、状态和代码标识符保留英文；状态为 `ready`。
- 证据：`rust/docs/`；翻译 commit `78d46176`。
- 解释：这是文档表达方式变更，不改变已冻结的 R1 scope、架构、CLI 契约、协议或验收标准。若以后发布到顶层 MkDocs `docs/`，另行编写英文版本。
- 无效或非正式 artifact：被翻译取代的英文工作副本不再是内部权威版本；初始 Git commit 仍用于审计历史。
- 当前停止位置：M0 已完成，Rust 实现与远程部署均未开始。
- 下一项允许执行的工作：建立可写 fork 和 90 主机 Git 连通性，然后执行 M1 只读盘点；任何部署变更仍需等到明确维护窗口。

### 2026-10-18：90 主机 Git 工作树建立

- 目的：在主要开发主机上建立可恢复、可推送且与冻结基线一致的源码工作树，为 M1 只读盘点提供可信起点。
- 结果：90 主机已使用账号级 SSH 密钥认证 fork；工作树位于 `/home/wujiaxing2/workspaces/gpustack`，`origin` 指向 `GitHubcoincidence/gpustack`，`upstream` 指向上游 GPUStack 仓库。分支、HEAD、基线祖先关系、fetch 与 push dry-run 均通过验证。
- 传输证据：bootstrap bundle 大小为 `220242551` 字节，SHA-256 为 `f700d34a01a817d23067ce848bb7d55e8b6cf050d88ef986a6eb24a4e0cc22ff`；Windows 与 90 主机哈希一致。`git bundle verify` 确认它包含完整历史，唯一分支头为 `d3623bfbc927c3ca0be677a6667600494d3821c6 refs/heads/codex/rust-worker`。
- Git 证据：90 主机 `HEAD` 为 `d3623bfbc927c3ca0be677a6667600494d3821c6`；`76dc841916ff8fed4068a1ab99d178d2e27a4a06` 存在且是其祖先；`git fetch origin codex/rust-worker` 成功；`git push --dry-run origin HEAD:refs/heads/codex/rust-worker` 返回 `Everything up-to-date`。
- 身份证据：90 主机为 `wujiaxing2@r760xa`；专用公钥指纹为 `SHA256:cK0QnBbtpAsV+HUOcY3kAjQgOI8+UNiNgxWYvAT9XiU`。记录只包含公钥指纹，不包含私钥或口令。
- 无效或诊断尝试：90 主机直接通过 GitHub SSH clone，以及经本机 VPN 反向隧道进行的 SSH/HTTPS clone，吞吐均不足以作为初始大仓库传输路径；未完成的目标目录在 bundle clone 前已不存在。这些尝试只说明大流量链路性能不足，不说明 Git 身份或仓库内容异常，也不作为功能验收证据。
- 解释：初始大仓库传输改用本地生成、哈希校验后复制到 90 主机的 Git bundle；日常小规模 fetch/push 仍使用 GitHub。该选择只改变源码引导方式，不改变架构、分支策略或发布流程。
- 当前停止位置：可信 Git 工作树已经就绪；Rust 实现、系统盘点和部署变更均未开始。
- 下一项允许执行的工作：分批执行 M1 只读盘点，首先采集 OS、CPU、内存、磁盘、GPU、driver、Docker 与 NVIDIA Container Toolkit 身份。

### 2026-10-18：M1 环境基线接受

- 目的：以不修改现有部署的方式固定 Rust Worker 实现依赖的实际 Server、主机、GPU、Docker、网络、Runner 和模型身份。
- 结果：M1 状态为 `accepted`，允许进入不使用 GPU 的 M2。完整基线见 `rust/docs/environment-baseline.md`。
- 兼容证据：部署版本为 GPUStack `v2.2.3 (1cfcbbf)`，image digest 为 `sha256:55ecc762950a32641b6a4d96195c0662ef72998eaeeda31bba0e8e218d41afef`；上游 tag 与 image revision 均解析到 `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`。
- 硬件证据：两张 NVIDIA A100 80GB PCIe，driver `580.178.04`，拓扑 `NV12`；采集时两卡均无进程和显存占用。
- runtime 证据：Docker `29.1.3`、NVIDIA Container Toolkit `1.20.0`；`gpustack` 和 `gpustack-worker` 已运行三天且 restart count 为 0。Worker 使用 host network、NVIDIA runtime、privileged、共享数据 volume 和 Docker socket。
- 网络证据：Server、Worker `/healthz` 与 Worker metrics 均返回 200；Server 容器访问宿主机 Worker API 返回 200，因此 direct-network 方向成立。
- Runner 与模型证据：固定本地 Runner digest 为 `sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`；首选模型为当前用户拥有的完整 Qwen-7B 目录，identity hash 已归档。
- 工具链证据：90 主机尚未安装 `rustc`、`cargo` 或 `rustup`；这是 M2 的第一个显式动作，不是隐含依赖。
- 无效或诊断尝试：90 主机直接 fetch `v2.2.3` tag 因 GitHub 大对象链路过慢被主动中止。随后使用只含一个增量 commit 的 2217-byte bundle 导入，双端 SHA-256 一致并通过 `git bundle verify`。历史 vLLM 容器和旧 v0.2.2 smoke 只作为诊断信息，不作为固定 Runner 兼容证据。
- 安全边界：没有读取 token 值，没有输出完整 container env，没有运行原始 `docker inspect`，也没有启动、停止、重启或删除容器。
- 当前停止位置：M1 已接受，Rust workspace 尚未创建，现有 Python Server/Worker 未改变。
- 下一项允许执行的工作：M2 安装 pinned Rust toolchain 并建立 CLI/workspace 骨架；实际 GPU smoke 仍需后续明确维护窗口。

### 2026-10-18：M2-A Rust 工具链门禁接受

- 目的：在创建 Rust workspace 前，为 90 主机建立可复现且可验证的编译、格式化与 lint 工具链，同时确认安装过程不影响现有 GPUStack。
- 结果：状态为 `accepted`。rustup `1.29.1` 已安装，默认 toolchain 为 `1.99.1-x86_64-unknown-linux-gnu`；`cargo`、`rustfmt` 与 Clippy 均可用。M2 整体仍为 `running`，因为 workspace 和 CLI 骨架尚未创建。
- 完整性证据：官方 rustup-init SHA-256 `dda7234360b7f578ca8b0ddcb80145646fa61a67c1720a5abc7051b35c9fcb71` 与下载文件一致；rustc 为 `1.99.1 (58cf8f9c3 2026-10-13)`，commit `58cf8f9c35b355199727627d07ae34a4e2846d67`，LLVM `23.1.1`；Cargo 为 `1.99.1 (5f94df478 2026-08-27)`。
- 组件证据：minimal profile 已安装 `cargo`、`clippy`、`rust-std`、`rustc` 与 `rustfmt`；`rustfmt --version` 返回 `1.10.0-stable`，`cargo clippy --version` 返回 `0.1.99`。
- 传输证据：临时 SSH 反向隧道把 90 主机 `127.0.0.1:17897` 转发至开发机本地代理 `127.0.0.1:7897`。1 MiB probe 返回 HTTP 206，平均 `1096104 B/s`；剩余 19.1 MiB 断点续传平均约 `5664 KiB/s`。安装后隧道已关闭，远端 `17897` 无监听。
- 隔离证据：安装后 Git 仍位于 `1df210c1997e536fd4c1d610de3bd3c9cd7e3d03` 且工作树干净；Server `/healthz`、Worker `/healthz` 和 Worker metrics 均返回 200；`gpustack` 与 `gpustack-worker` 容器继续保持运行。
- 解释：工具链门禁已经解锁 M2 的仓库实现部分，但不证明任何 Rust Worker、CLI、Docker runtime、vLLM 或 Managed 能力。工具链下载链路只是环境准备证据，不是产品性能证据。
- 非正式或无效尝试：90 主机直接下载 rustup-init 仅约 20 KiB/s，被主动中止并保留部分文件；随后经已验证代理断点续传。rustup-init 被重复执行一次，但安装器幂等，未改变固定版本或验收结果。
- 当前停止位置：工具链可用，仓库仍无 Rust workspace，现有 Python Server/Worker 未改变。
- 下一项允许执行的工作：M2-B 添加仓库级 `rust-toolchain.toml` 和四 crate workspace，先实现可编译的 `gpustack-rs` CLI 骨架；不得启动 vLLM 或占用 GPU。

### 2026-10-18：M2 Rust workspace 与 CLI 骨架接受

- 目的：建立可重复构建的四 crate Rust workspace 和 CLI-first 基础契约，为后续 Server、Worker 与 runtime 功能提供配置、输出、错误、signal 和测试边界。
- 结果：M2 状态为 `accepted`。实现提交为 `c5bbd01e7ab5e113d90b88c46afcf074d57d52a2`（`feat(worker): add rust workspace and cli foundation`）。workspace 包含 `gpustack-cli`、`gpustack-client`、`gpustack-worker` 与 `gpustack-runtime`，迁移期二进制为 `gpustack-rs`。
- 工具链与依赖证据：`rust/rust-toolchain.toml` 固定 Rust `1.99.1`、Clippy 与 rustfmt；`Cargo.lock` SHA-256 为 `e423a7a819f2f16abb20e968c0d40439f9ce1824c9fb3911322f2b5eed4bf1aa`。YAML 使用维护中的 `serde-saphyr 2.0.0`；首次解析发现 `serde_yaml 0.9.34` 已标记 deprecated 后，在提交前移除，锁文件不再包含它。
- 配置与安全证据：实现 `CLI > environment > YAML > defaults` 合并顺序；只接受 token file 引用，不提供内联 token 字段；配置错误不回显被拒绝的 secret；Server URL 拒绝 user info、query 与 fragment。相关单元测试均通过。
- CLI 证据：`gpustack-rs version` 支持 table/JSON，并在干净提交构建中报告 `git_commit: c5bbd01e7ab5`、target `x86_64-unknown-linux-gnu` 和 toolchain `1.99.1`；`worker validate-config` 验证默认配置；无效 `file://` Server URL 返回稳定配置退出码 10。
- Doctor 证据：只读 smoke 使用 Docker socket、隔离开发目录与首选 Qwen-7B 模型路径，JSON 报告 `healthy: true`；不存在的数据/日志目录及尚未配置的 token file 明确标记为 warning。该命令只检查元数据，没有调用 Docker Engine、访问 GPU、启动容器或连接 Server。
- 自动化门禁：`cargo fmt --all -- --check`、`cargo test --workspace --all-targets --locked --offline`、`cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings` 与 `cargo build --workspace --locked --offline` 均通过；共 6 个单元测试通过，0 失败。
- 隔离证据：依赖首次获取临时复用 `127.0.0.1:17897` 反向代理，完成后已关闭且端口无监听。Server `/healthz`、Worker `/healthz` 与 Worker metrics 在实现验证后仍返回 HTTP 200，现有容器未停止或修改。
- 解释：M2 只证明 workspace、CLI 基础和本地只读诊断可用，不证明 Server 协议兼容、Worker 注册、GPU 盘点、Docker runtime、vLLM、Lab 或 Managed 流程。
- 当前停止位置：M2 已完成并接受，Rust Worker 尚未连接真实 Server，现有 Python Worker 保持运行。
- 下一项允许执行的工作：M3-A 从已冻结 GPUStack v2.2.3 源码与只读响应中建立版本、注册、heartbeat、状态、watch/full-sync 和 probe fixture；fixture 经审阅接受后才开始 M3 写路径实现。

### 2026-10-19：M3-A Server 控制面契约待审阅

- 目的：在实现 Rust HTTP client 和任何真实写路径前，固定已部署 GPUStack v2.2.3 的 endpoint、认证、schema、分页、watch framing、事件、错误和兼容身份。
- 状态：`ready_for_review`，尚未标记 `accepted`。契约见 `rust/docs/server-contract-v2.2.3.md`，样本与来源说明见 `rust/fixtures/server-v2.2.3/`。
- 实现检查点：`cff7c1fca8272d02600f32333f6bd0b6aa7c5408`（`test(client): freeze v2.2.3 server contract fixtures`）。
- 源码证据：tag `v2.2.3` 和部署 revision 都解析到 `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`。检查了 routes、schemas、Python Worker manager/client、pagination、event bus 与 streaming 实现；未 checkout 或修改固定源码。
- 真实只读证据：公开 `GET /version` 返回 `{"version":"v2.2.3","git_commit":"1cfcbbf"}`；未认证 `GET /v2/workers` 返回 401 与标准 `ErrorResponse`。部署 OpenAPI 为 `546580` 字节，SHA-256 为 `acb247255add4a162bb4d886a1bd659b38d265f8f03c827e16076cd417f3314a`。
- synthetic 证据：在现有 v2.2.3 Server 容器内只实例化 Pydantic model 并使用 FastAPI encoder，生成 registration、status、identity、model/model-instance full sync、ModelInstance update 与 watch event 样本。样本只含保留测试 identity 和 `<redacted-worker-token>`，没有数据库查询、认证请求或真实 secret。
- 关键契约：prefix 为 `/v2`；register 成功返回 `WorkerRegistrationPublic`；heartbeat/status 成功为 204；`page=-1` 是不分页权威列表；watch 非空行是 JSON event，事件 type 为数字，建连回放 CREATED，15 秒空白 keepalive，DELETED 允许 ID-only data；ModelInstance PUT 是完整对象而不是 patch。
- OpenAPI 偏差：`worker-status` 和 `worker-heartbeat` 被显式排除；`POST /v2/workers` 的重复 router 挂载导致成功响应在 OpenAPI 显示空 schema。注册响应以 route 装饰器和 Python client 类型为准。
- 安全与隔离：没有读取 registration/Worker token 文件，没有发送 POST/PUT/PATCH/DELETE，没有停止或重启容器，没有访问 GPU，也没有启动 vLLM。Server、Python Worker 与 metrics 健康检查在开始时仍为 200。
- 漂移审计：R1 仍为 vLLM、本地 Docker、本地模型目录、单 Worker 单/双 A100、复用 Runner、CLI-first；未引入 K8s、跨 Worker 分布式、Python bridge 或额外推理后端。M3-A 只增加协议证据和离线测试，没有改变架构边界。
- 当前停止位置：fixture 等待共同审阅；它们固定 schema 形状但不冒充真实认证成功流量。
- 下一项允许执行的工作：接受 M3-A 后，在 mock transport 上实现 M3-B Rust Server client。第一次真实注册必须另行使用隔离 Worker identity，并将真实响应与 synthetic fixture 比较。

### 2026-10-19：M3-A Server 控制面契约接受

- 目的：把已共同审阅的 v2.2.3 协议事实升级为 M3-B 的正式实现输入，并明确真实写路径仍受后续门禁约束。
- 结果：用户接受 M3-A，状态由 `ready_for_review` 更新为 `accepted`。本次接受不改变 R1 scope、架构、Server 基线或安全边界。
- 证据：契约文档 `rust/docs/server-contract-v2.2.3.md`；fixture 目录 `rust/fixtures/server-v2.2.3/`；实现检查点 `cff7c1fca8272d02600f32333f6bd0b6aa7c5408`；治理检查点 `760de1df5758b8301cb3c881826ab2c6426edaf1`。契约测试 4 项、workspace 总计 10 项测试以及 fmt、Clippy、离线 locked build 均已通过。
- 解释：M3-B 可以把固定 schema、认证边界、分页和 watch framing 实现为 Rust 类型与客户端行为。synthetic 注册成功样本仍不是实际认证流量，不能作为真实集成通过证据。
- 安全边界：M3-B 首先只使用静态 fixture 和 mock transport；不得读取现有 token、向运行中的 Server 发送写请求、占用 GPU、启动 vLLM 或修改 Python Worker。
- 当前停止位置：M3-A 已接受，M3-B 尚未开始。
- 下一项允许执行的工作：实现 M3-B 类型、错误模型、Bearer 注入与脱敏、endpoint 请求、全量分页和 watch 解析，并以无网络测试验证；第一次真实注册必须另立隔离身份集成门禁。

### 2026-10-19：M3-B Rust Server client 待审阅

- 目的：把已接受的 v2.2.3 wire contract 实现为可替换传输层的类型化 Rust client，在连接真实 Server 前验证序列化、认证边界、错误处理和 watch framing。
- 状态：`ready_for_review`，尚未标记 `accepted`。实现检查点为 `fed728afc82c4f4f5d5f5d21e0800a73a61c3ea3`（`feat(client): add v2.2.3 control plane client`）。
- 实现范围：严格 request、容忍未知响应字段的 response、固定 Server version/commit 门禁、不可在 `Debug`/`Display` 输出明文的 `SecretToken`、Bearer 注入、标准错误映射与 1024 字符未知响应上限、30 秒普通请求 timeout、45 秒 watch idle timeout、32 MiB buffered response 上限、`page=-1` full sync、ID-only delete 和 assignment 自检。
- endpoint 范围：`version`、`register`、`me`、`heartbeat`、`worker-status`、model/model-instance full sync 与 watch、完整 ModelInstance update 均已实现；watch 断开后的 backoff/full-sync 协调和 token 文件生命周期属于 M3-C。
- 依赖证据：新增直接依赖 `reqwest 0.13.5`（关闭 default features，启用 `rustls`、`json`、`stream`）和 `futures-util 0.3.34`；更新后的 `Cargo.lock` SHA-256 为 `b1708691bb817145f3dc5742865b22fc081feb252134de21263e4eaf9ba3b3d8`。这是待本阶段审阅的依赖选择，不改变 Server、Runner 或部署基线。
- 自动化证据：`gpustack-client` 共 12 项测试通过，workspace 共 17 项测试通过；`cargo fmt --all -- --check`、workspace Clippy `-D warnings`、离线 locked build、`git diff --check` 和 staged secret scan 均通过。
- 隔离证据：测试只使用静态 fixture 和 mock transport；没有读取现有 token，没有向 Server 发送真实写请求，没有访问 GPU、启动 vLLM、修改 Docker 工作负载或更改 Python Worker。完成后 Server `/healthz`、Worker `/healthz` 与 Worker metrics 均为 HTTP 200。
- 诊断或非验收 artifact：90 主机直接更新 crates.io 索引长时间无进度后被中止；确认并终止遗留的旧 Cargo 进程后，经临时反向代理完成依赖获取。隧道已关闭，远端 `127.0.0.1:17897` 无监听；下载链路不属于产品性能证据。
- 漂移审计：实现仍只面向 v2.2.3、vLLM、本地 Docker、本地模型目录与单 Worker；未加入 K8s、跨 Worker 分布式推理、Python bridge 或额外后端。真实写入门禁未被放宽。
- 当前停止位置：M3-B 已实现并推送，等待共同审阅；M3-C 与真实集成都未开始。
- 下一项允许执行的工作：接受 M3-B 后实现 M3-C 原子 token 持久化、注册状态机、heartbeat/status/watch/full-sync 控制循环与 mock 重连；第一次真实注册仍需另行批准隔离身份。

### 2026-10-19：代码注释与阶段直接汇报门禁生效

- 目的：把“代码需要注释”和“用户需要知道每阶段具体实现”从协作偏好升级为可审计、可阻止验收的项目规则。
- 状态：`ready_for_review`。该变更由用户明确提出并接受，不属于未授权 scope 漂移；代码与文档构建门禁已经完成，M3-B 的直接实现报告随本次聊天交接提供，M3-B 本身仍等待用户共同审阅。
- 代码门禁：workspace 使用 `missing_docs = "deny"`，crate、module、公开 type/trait/function/method/constant/field 缺少英文 Rustdoc 时编译失败；安全边界、状态转移、协议偏差、恢复和非直观算法还需英文行内注释解释目的与原因。逐行复述、失真、过期或修改历史式注释不合格。
- 验证门禁：阶段检查加入 `cargo doc --workspace --no-deps --locked --offline`，并继续执行 fmt、Clippy `-D warnings`、workspace test、离线 locked build；人工审阅关键私有逻辑注释。功能测试通过不能覆盖注释门禁失败。
- 汇报门禁：每个阶段在请求验收前，必须直接在聊天中报告目标、功能、实现机制、数据流、模块、依赖取舍、证据、安全边界、限制、未实现项和下一步。长期文档只保存恢复所需摘要，不能代替直接报告。
- 漂移审计：R1 后端、Docker runtime、本地模型、单 Worker 单/双 GPU、Server v2.2.3、Runner、Managed/Lab 与容器化发布门禁均未改变；本次只收紧代码质量与验收顺序。
- 验证证据：`cargo fmt --all -- --check`、workspace Clippy `-D warnings`、17 项 workspace test、离线 locked build 和 `cargo doc --workspace --no-deps --locked --offline` 全部通过。公开 API 漏写 Rustdoc 现在会在编译阶段失败。
- 当前停止位置：注释与文档构建门禁已补齐；等待本次聊天交付 M3-B 详细实现报告后由用户共同审阅，M3-C 尚未开始。
- 下一项允许执行的工作：交付 M3-B 详细实现报告并等待审阅；未收到接受结论前不得把 M3-B 标记为 `accepted` 或开始 M3-C。

### 2026-10-19：注释门禁密度校正

- 目的：纠正把“关键必要注释”扩大为“每个公开项都写 Rustdoc”的过度实现，恢复代码本身作为主要表达媒介。
- 决策：D034 修订 D032。取消 workspace 的 `missing_docs = "deny"`；保留模块职责以及安全、协议、状态、所有权、恢复和非直观逻辑的说明，删除简单字段、枚举值、CLI 参数和显然方法上的模板化注释。
- 验收方式：注释门禁改为人工双向审阅——关键位置缺少原因说明不通过，注释数量过多、逐行复述、过期或遮挡代码同样不通过。fmt、Clippy、test 和 locked offline build 自动门禁保持不变。
- 影响：只改变注释密度与门禁实现方式，不改变 M3-B 功能、Server v2.2.3 契约、依赖、测试 fixture、R1 范围或安全边界。D033 阶段直接实现报告继续有效。
- 验证证据：精简后 `cargo fmt --all -- --check`、workspace Clippy `-D warnings`、17 项 workspace test、离线 locked build 和按需 `cargo doc` 均通过；功能代码和 `Cargo.lock` 未改变。
- 当前停止位置：注释密度校正已完成，等待提交推送后继续进行 M3-B 审阅。
- 下一项允许执行的工作：继续等待 M3-B 审阅；不得开始 M3-C 或真实 Server 写路径。

### 2026-10-19：M3-B Rust Server client 接受

- 目的：在进入 Worker 身份和控制循环前，正式确认类型化 v2.2.3 client 的协议覆盖、安全边界、依赖选择、离线证据和注释质量。
- 结果：用户在收到 M3-B 详细实现报告及注释密度校正结果后确认无问题，M3-B 状态由 `ready_for_review` 更新为 `accepted`。
- 实现证据：client 实现检查点 `fed728afc82c4f4f5d5f5d21e0800a73a61c3ea3`；注释与治理校正检查点 `8287ceb0af461d291c1e4faf780715acd862d7d9`；`Cargo.lock` SHA-256 为 `b1708691bb817145f3dc5742865b22fc081feb252134de21263e4eaf9ba3b3d8`。
- 验证证据：`gpustack-client` 12 项、workspace 17 项测试全部通过；fmt、Clippy `-D warnings`、locked offline build、按需 Rustdoc、diff 检查和 secret scan 均通过。Server、Python Worker 和 metrics 健康检查均为 HTTP 200。
- 解释：接受结果只证明固定 fixture/mock transport 下的 v2.2.3 client 行为，不证明 token 文件生命周期、Worker 控制循环、真实认证写流量、Docker、GPU 或 vLLM 能力。
- 安全边界：没有读取现有 token，没有向 Server 发送写请求，没有修改 Docker 工作负载、GPU 状态或 Python Worker。第一次真实注册仍需隔离 Worker identity 和单独批准。
- 漂移审计：M3-B 与 R1 的 vLLM、本地 Docker、本地模型、单 Worker、Server v2.2.3 和 CLI-first 范围一致；D034 只校正注释密度，不改变实现行为或证据解释。
- 当前停止位置：M3-B 已接受，M3-C 尚未开始。
- 下一项允许执行的工作：实现 M3-C 离线身份持久化与控制循环，并以 mock 验证原子写入、恢复、重连、backoff 和 full sync；不得连接真实写路径。

### 2026-10-19：M3-C 身份持久化与控制循环待审阅

- 目的：在不连接真实 Server 的前提下，实现 Worker 注册/恢复身份和长期控制面循环，使下一阶段真实集成不再依赖临时代码。
- 状态：`ready_for_review`，尚未标记 `accepted`。代码检查点为 `5c7c69cc31774cbc1aa0dac8d600ec8971d938b3`（`feat(worker): add identity and control loops`）。
- 身份范围：注册凭据与 Server 签发的 Worker 系统凭据分离；后者固定在 `<data_dir>/managed/worker-token`，使用私有目录、`0600` 文件、同目录临时文件、`fsync` 和 hard-link no-replace 发布。启动时优先恢复持久身份并调用 `me` 验证；已存在凭据无效时失败关闭，不自动重新注册。
- 控制循环范围：heartbeat 与状态上报独立运行；期望状态由启动/重连/周期 full sync 与 model/model-instance watch 共同维护。仅保留当前 Worker 的 ModelInstance；断流、未知事件或请求失败时保留最后一次权威状态，以指数 backoff 重连并在重新 watch 前 full sync。
- 依赖证据：Worker 新增 workspace 内 `gpustack-client` 依赖；Unix 目标直接声明已在锁文件中的 `libc` 以使用 `O_NOFOLLOW`；Tokio 启用 `sync`；`serde_json` 仅用于测试。`Cargo.lock` SHA-256 为 `af566acb9215d5601dd8bec1282eb93c133b521c4b946870e6762b88409d5019`。
- 自动化证据：workspace 共 25 项测试通过，其中 Worker 11 项；fmt、all-features Clippy `-D warnings`、locked/offline test、locked/offline build、Rustdoc `-D warnings`、diff check 和 staged secret scan 均通过。新增测试覆盖原子凭据往返、权限与覆盖拒绝、身份恢复、首次注册、持久凭据失败关闭、慢状态请求不阻塞 heartbeat、断线 full-sync 恢复和 assignment 移出。
- 隔离证据：全部测试使用临时目录、静态 fixture 和 mock API；没有读取现有 token，没有真实注册、heartbeat 或状态写入，没有操作 Docker、GPU、vLLM 或 Python Worker。
- 环境核验：完成后 Server `/healthz`、Python Worker `/healthz` 与 metrics 均为 HTTP 200，`gpustack` 和 `gpustack-worker` 容器保持运行；此前未归因的远端 `17897` 监听此时已不存在，本阶段没有停止或修改它。
- 漂移审计：实现继续固定 Server v2.2.3，未加入 K8s、跨 Worker 分布式推理、其他推理后端、Python bridge 或 runtime 容器操作。注释仅保留在凭据暴露边界、协议偏差和失败恢复等关键位置。
- 当前停止位置：M3-C 代码和治理摘要已完成，等待聊天中的详细实现报告与用户共同审阅。
- 下一项允许执行的工作：M3-C 接受后讨论并审批隔离 identity 的真实 Server 集成；在获得单独批准前不得发送真实写请求。

### 2026-10-19：M3-C 身份持久化与控制循环接受

- 目的：在进入真实 Server 写路径前，正式确认 M3-C 的身份生命周期、控制循环、安全不变量、依赖选择和离线验证证据。
- 结果：用户在收到逐项实现报告后确认无问题，M3-C 状态由 `ready_for_review` 更新为 `accepted`。
- 实现证据：代码检查点 `5c7c69cc31774cbc1aa0dac8d600ec8971d938b3`；待审阅治理检查点 `0b0689b6f7e21f2d60113e37a693857223803c8c`；`Cargo.lock` SHA-256 为 `af566acb9215d5601dd8bec1282eb93c133b521c4b946870e6762b88409d5019`。
- 验证证据：workspace 25 项测试全部通过，其中 Worker 11 项；fmt、all-features Clippy `-D warnings`、locked/offline test、locked/offline build、Rustdoc `-D warnings`、diff check 和 secret scan 均通过。完成后的 Server、Python Worker 与 metrics 健康检查均为 HTTP 200。
- 解释：本次接受确认的是临时文件、静态 fixture 和 mock API 下的身份及控制状态机，不证明真实注册、真实 heartbeat/status、GPU 状态采集、Worker API、Docker、vLLM 或 Managed 模型流程。
- 安全边界：没有读取现有 token，没有向真实 Server 发送写请求，没有操作 Docker、GPU、vLLM 或 Python Worker。M3-C 接受不会自动授权 M3-D 的外部写操作。
- 当前停止位置：M3-C 已接受，M3-D 尚未开始。
- 下一项允许执行的工作：先共同确定隔离 Worker name/UUID、端口、数据目录、注册凭据来源、Server 可见性、清理和回滚步骤，再单独决定是否进入真实 Server 集成。

### 2026-10-20：M3-C.1 Server 权威身份纠偏启动

- 触发事实：复核固定 GPUStack v2.2.3 的 `gpustack/routes/workers.py` 后确认，新 Worker 注册会排除请求中的 `worker_uuid`、先以空值创建，再由 Server 生成唯一 UUID；`WorkerRegistrationPublic` 返回 Server UUID，而 `WorkerPublic`/`me` 不包含 UUID。Python Worker 在注册后保存响应中的 name 和 UUID。
- 漂移结论：M3-A synthetic 注册 fixture 直接序列化模型，未经过真实路由，因此错误地让请求与响应 UUID 相同；M3-C 随后把该等值关系当作安全断言，并在 token 恢复时使用本地请求 UUID。真实首次注册会安全失败，若移除断言又会在重启时恢复错误 UUID。
- 历史处理：M3-A 的 UUID 等值 fixture 语义和 M3-C 的对应身份断言标记为 `invalidated`；其余协议形状、M3-B client、M3-C heartbeat/status/full-sync/watch/reconnect 结论不受影响。此前接受记录保留，不静默改写历史。
- 已接受修正：新增权限受限的 `worker-identity.json`，持久化 Server 返回的 `id`、`name`、`worker_uuid`；先写身份元数据再写 token。元数据存在但 token 缺失时，用已保存的 Server UUID 重注册同一 Worker；token 存在但元数据缺失时 fail closed；二者都存在时以 `me` 核验 ID/name，并从元数据恢复 UUID。
- 门禁：先修正 synthetic fixture 和离线状态机，覆盖首次注册、正常重启、元数据先写后的恢复、token-only 拒绝、元数据损坏和身份不匹配；不执行真实注册，不读取现有 token，不操作 Docker、GPU、vLLM 或 Python Worker。
- 用户结论：用户已接受 M3-C.1 纠偏方案并授权离线实现；该授权不包含 M3-D 真实 Server 写路径。
- 当前停止位置：M3-C.1 状态为 `running`，M3-D 暂停。
- 下一项允许执行的工作：提交本纠偏检查点后实现 M3-C.1，并在聊天中交付详细实现报告供重新验收。

### 2026-10-20：M3-C.1 Server 权威身份修正待审阅

- 结果：代码检查点 `e04fda6562c1065491b7eb7478bb617f33d9d4f7` 已实现并推送。首次注册接受并持久化 Server 返回的 `id`、`name`、`worker_uuid`；正常重启用 token 调用 `me` 核验 ID/name；身份元数据存在但 token 缺失时，以保存的 Server name/UUID 重注册；token 存在但身份元数据缺失时在任何网络 I/O 前 fail closed。
- 磁盘语义：新增 `<data_dir>/managed/worker-identity.json`，格式版本为 1；身份元数据与 `worker-token` 共用拒绝符号链接、拒绝宽权限、16 KiB 上限、0600 文件、0700 目录、临时文件 fsync、hard-link no-replace 发布与目录 fsync。首次注册固定先发布身份元数据再发布 token，使两次写入之间的崩溃可恢复。
- 契约修正：注册 request fixture UUID 为 `...0001`，response 的 Server UUID 为 `...0002`，后续 status fixture 使用 `...0002`；client 和契约测试明确断言请求/响应 UUID 不同以及 status 采用响应 UUID。
- 自动化证据：Rust 1.99.1 下 `cargo fmt --all -- --check`、Clippy 全 workspace/all targets/all features `-D warnings`、全 workspace 30 个测试、离线 build 和 `RUSTDOCFLAGS='-D warnings' cargo doc` 全部通过。Worker 测试从 11 个增加到 16 个。`Cargo.lock` SHA-256 仍为 `af566acb9215d5601dd8bec1282eb93c133b521c4b946870e6762b88409d5019`。
- 依赖与注释审阅：`serde_json` 从该 crate 的 dev dependency 移至已有 workspace production dependency，没有新增第三方 crate 或 lockfile 变化。关键注释只覆盖 token-only 安全原因、两文件写入顺序和 atomic no-replace 发布，没有加入逐字段或逐行模板化注释。
- 环境证据：提交前 Server `/healthz`、Python Worker `/healthz` 和 metrics 均为 200；`gpustack` 与 `gpustack-worker` 容器继续为 Up 5 days。staged diff secret scan 与 `git diff --check` 通过。
- 安全边界：全部测试使用临时目录、静态 fixture 和 mock transport；没有读取真实 token，没有注册真实 Worker，没有发送 heartbeat/status 或其他真实写请求，没有操作 Docker 容器、GPU、vLLM 或 Python Worker。
- 当前停止位置：M3-C.1 状态为 `ready_for_review`，等待直接实现报告和用户共同验收；M3-D 继续暂停。
- 下一项允许执行的工作：完成详细报告与审阅；若用户接受，再提交验收治理检查点并恢复 M3-D 的独立审批流程。

### 2026-10-20：M3-C.1 Server 权威身份修正接受

- 目的：在恢复真实 Server 集成讨论前，正式确认纠偏后的身份权威、两文件状态机、安全不变量、fixture 语义和离线证据。
- 结果：用户在收到逐项实现报告后确认无问题，M3-C.1 状态由 `ready_for_review` 更新为 `accepted`。
- 接受范围：Server 返回的 Worker ID/name/UUID 为权威；身份元数据先于 token 持久化；正常重启核验、metadata-only 恢复、token-only fail closed、持久 token 被拒绝时不重新注册，以及相应离线回归测试。
- 保留的失效记录：M3-A 注册请求/响应 UUID 等值 fixture 语义与 M3-C 对应断言继续标记为 `invalidated`，不得重新作为兼容性证据；M3-C 控制循环和其他已验证契约不受影响。
- 安全边界：本次接受只确认离线实现，不授权真实 Worker 注册、heartbeat/status、Docker、GPU、vLLM 或 Python Worker 操作。
- 当前停止位置：M3-C.1 已接受，M3-D 尚未开始。
- 下一项允许执行的工作：恢复 M3-D 执行前门禁讨论；第一次真实 Server 写请求必须再次获得用户明确批准。

### 2026-10-20：Managed 状态机与 Lab 边界纠偏接受

- 目的：在 M3-D 前核对当前设计是否完整遵循固定 GPUStack v2.2.3 的 ModelInstance 生命周期，并明确 Lab 是否需要进入相同状态链。
- 触发事实：现有 `architecture.md` 和 `worker-protocol.md` 明确写成 `SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`，并声称本地模型不进入 `DOWNLOADING`；当前 Rust desired state 也只包含 Model 和 ModelInstance，没有 ModelFile。
- 固定源码证据：在 commit `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365` 核对了 `gpustack/schemas/models.py`、`gpustack/scheduler/scheduler.py`、`gpustack/worker/serve_manager.py`、`gpustack/worker/backends/base.py`、`gpustack/server/controllers.py`、`gpustack/schemas/model_files.py`、`gpustack/routes/model_files.py`、`gpustack/worker/model_file_manager.py` 和 `gpustack/worker/downloaders.py`。
- 协议结论：完整链路为 `PENDING -> ANALYZING -> SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING -> RUNNING`。Worker 接受自身 `SCHEDULED` 后写 `INITIALIZING`；Server Controller 根据 ModelFile 写 `DOWNLOADING/STARTING`；Worker 只在 `STARTING` 后启动 vLLM，并在健康检查成功后写 `RUNNING`。
- 本地路径结论：`local_path` 不执行网络下载，但仍由 ModelFile manager 验证路径、解析分片并写回 `resolved_paths`、progress 与 `ready/error`；因此不能绕过 ModelFile 控制链。
- Lab 结论：Lab 不创建 ModelInstance/ModelFile，也不写 Server 状态；使用隔离的本地 `CREATED/PREPARING/STARTING/RUNNING/FAILED/STOPPED`，同时与 Managed 复用模型路径解析、Docker planner/runtime、日志和健康检查。Lab 结果继续只属于诊断或冒烟证据。
- 漂移结论：这是已发现并经用户确认修正的设计偏差。偏差尚未进入 Docker workload、ModelFile manager 或 Managed reconciler，因此没有错误运行时、GPU 或集成 artifact 需要作废；M3-C 已接受的身份、heartbeat/status、Model/ModelInstance watch/full-sync 证据继续有效。
- 已接受修订：新增 D036–D039；M3-D 前插入 M3-C.2，离线实现 ModelFile fixture/schema/client、按 Worker list/watch、完整 update、desired state 和 full-sync 恢复；M6 拆为文件准备协调与 `STARTING` 后 runtime。
- 安全边界：本次只检查固定 Git 对象并修改治理文档；没有读取 token、连接真实 Server 写路径、操作 Docker/GPU/vLLM，也没有修改 Python Worker。
- 当前停止位置：M3-C.2 设计已冻结、实现未开始；M3-D 继续暂停。
- 下一项允许执行的工作：在聊天中交付 M3-C.2 的文件级实现计划、数据流、测试矩阵和验收边界，得到确认后才开始离线代码实现。

### 2026-10-20：M3-C.2 ModelFile 控制协议实现启动

- 目的：在第一次真实 Server 集成前，把固定 v2.2.3 的 ModelFile list/get/watch/update 契约加入 Rust client 和 Worker 权威控制缓存，但不执行文件准备或运行时动作。
- 用户确认：用户已审阅并接受文件级实现方案、数据流、测试矩阵和验收边界，并明确同意把 `GET /v2/model-files/{id}` 纳入本阶段。
- 单项刷新理由：ModelFile update 是完整 PUT；固定 Python Worker 每次更新前先获取最新 public 对象。Rust 保留该顺序，避免用可能过期的 watch cache 主动覆盖已知字段。该读取不改变固定协议缺少 ETag/条件更新的事实。
- 实现边界：新增 synthetic ModelFile fixture、public/update 类型、list/get/watch/update client、三资源 full sync/watch 和离线回归测试；不实现 ModelFile manager、本地路径访问、分片解析、实际状态写入、ModelInstance 推进、Docker、GPU 或 vLLM。
- 证据等级：本阶段 fixture 和 mock 结果属于离线协议证据，不冒充真实认证流量或 Managed 部署结果。
- 当前停止位置：M3-C.2 状态为 `running`，M3-D 继续暂停。
- 下一项允许执行的工作：提交本启动检查点后进行离线实现，完成门禁与详细报告前不得请求验收。

### 2026-10-20：M3-C.2 ModelFile 控制协议待审阅

- 结果：代码检查点 `b8a9b126770dc963518c839557d348d62eca03cd` 已实现并推送，M3-C.2 状态为 `ready_for_review`，尚未标记 `accepted`。
- client 范围：新增 tolerant `ModelFilePublic`、完整 `ModelFileUpdate`、`downloading/ready/error` 写入状态校验，以及按 Worker 的 list/watch、按 ID 刷新和完整 PUT。写请求在传输前拒绝错误 Worker、非 `local_path`、空路径和未知状态；调用方必须先 GET 最新 public 对象再构造完整 update。
- Worker 范围：desired state、full sync 和 watch session 已扩展为 Model、ModelInstance、ModelFile 三资源；服务端过滤后再次按当前 Worker 防御性过滤。任一 watch 断开、报错或收到未知事件都会保留最后权威快照并重连、full sync；ModelFile delete 只移除控制缓存，不触碰文件系统。
- fixture 证据：新增 full-sync、完整 update 和 CREATED/UPDATED/ID-only DELETED synthetic fixture，均由固定 Server commit `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365` 的 schema、route、Python Worker 顺序与事件协议离线构造；未冒充真实 Server 或 Pydantic 运行结果。
- 自动化证据：Rust 1.99.1 下 workspace 共 35 项测试通过，其中 `gpustack-client` 13 项、`gpustack-worker` 20 项、CLI 2 项；`cargo fmt --check`、全 workspace/all targets/all features Clippy `-D warnings`、locked/offline test、locked/offline build、Rustdoc `-D warnings`、diff check 和 secret scan 全部通过。
- 依赖证据：没有修改 `Cargo.toml` 或 `Cargo.lock`，锁文件 SHA-256 仍为 `af566acb9215d5601dd8bec1282eb93c133b521c4b946870e6762b88409d5019`。
- 环境证据：提交前 Server `/healthz`、Python Worker `/healthz` 与 metrics 均为 HTTP 200；`gpustack` 和 `gpustack-worker` 容器继续为 Up 5 days。
- 安全与漂移审计：实现只使用 static fixture、mock transport 和内存状态；没有读取真实 token，没有向真实 Server 发送写请求，没有访问模型路径，也没有操作 Docker、GPU、vLLM 或 Python Worker。实现与已接受的 Managed 状态所有权、Lab 隔离和 M3-C.2 边界一致。
- 解释：本阶段只证明固定 v2.2.3 下 ModelFile wire contract、控制缓存和断线恢复的离线兼容性，不证明真实认证、并发 PUT 保护、文件准备、ModelInstance 状态推进或模型运行能力。
- 当前停止位置：M3-C.2 等待聊天中的详细实现报告和用户共同验收；M3-D 继续暂停。
- 下一项允许执行的工作：完成详细报告与审阅；若用户接受，再提交验收治理检查点。任何真实注册或写路径仍需另行明确批准。

### 2026-10-20：M3-C.2 ModelFile 控制协议接受

- 结果：用户在收到详细实现报告，并确认“支持完整状态协议与控制缓存”不等于“已经执行完整调度流程”后表示无问题；M3-C.2 状态由 `ready_for_review` 更新为 `accepted`。
- 接受范围：固定 v2.2.3 的 ModelFile tolerant response、完整 update、list/get/watch client，Model/ModelInstance/ModelFile 三资源 desired state、full sync、watch 重连，以及所有权、字段保留、状态值和 ID-only delete 离线回归证据。
- 明确非结论：本次接受不代表 Rust Worker 已执行 `SCHEDULED -> INITIALIZING`、ModelFile 准备与状态写回、Server Controller 推进或 `STARTING -> RUNNING`；这些能力仍分别属于 M6-A、Server 和 M6-B。
- 证据：代码检查点 `b8a9b126770dc963518c839557d348d62eca03cd`；待审阅治理检查点 `5633e15f98047ee74454edf146ec0567cb54ead9`；workspace 35 项测试及格式、Clippy、build、Rustdoc、diff 和 secret 门禁均通过。
- 安全边界：验收不授权读取现有 token、注册真实 Worker、发送 heartbeat/status/ModelFile/ModelInstance 写请求，或操作 Docker、GPU、vLLM 与 Python Worker。
- 当前停止位置：M3-C.2 已接受，M3-D 尚未开始。
- 下一项允许执行的工作：共同冻结 M3-D 的隔离身份和真实集成运行手册；只有用户随后明确批准真实写路径，才能执行 M3-D。

### 2026-10-20：M3-D 隔离真实控制面设计冻结

- 目的：在第一次真实 Server 注册前固定 Rust Worker 的运行范围、不可调度保护、身份、端口、凭据处理、运行时长、证据和清理边界。
- 用户确认：用户接受 `control-plane-only` 设计，并同意提前实现最小 `/healthz`、优先使用专用注册 token 且保留安全复用现有 token 的备选路径、验收后保留 maintenance identity 供 M4 使用。
- 隔离身份：Worker 名称 `rust-m3d-r760xa`，IP `10.213.80.90`，网卡 `eno8403`，health 端口 `20150`，无 metrics 端口；数据目录 `/home/wujiaxing2/.local/state/gpustack-rust-worker/m3d`，注册令牌文件 `/home/wujiaxing2/.config/gpustack-rust/m3d-registration-token`。
- 调度保护：注册固定 `maintenance.enabled=true`，状态上报固定空 GPU；M3-D 不初始化 NVML、Docker、vLLM、ModelFile manager 或 ModelInstance reconciler，也不发送 ModelFile/ModelInstance update。
- 分阶段门禁：M3-D.1 只实现代码并用 fixture/mock 验证，完成后必须直接交付详细实现报告；M3-D.2 才能在再次明确批准后读取凭据并对真实 Server 写入。
- 真实运行计划：首次连续运行至少 6 分钟，正常停止后以相同数据目录再次运行约 2 分钟；证明 heartbeat/status、三资源 watch/full-sync、Server health 探测和同一身份恢复，同时验证无新容器、无 GPU 进程、无模型状态写入且 Python Server/Worker 健康。
- 清理与延续：每次运行后停止 Rust 进程并确认 `20150` 关闭；正常验收保留 maintenance Worker row 和本地状态供 M4 复用。删除精确 Worker identity 需要单独破坏性审批。
- 证据等级：当前仅冻结设计，不是实际注册、认证成功、调度兼容或模型运行证据；支持完整状态协议仍不等于已经执行完整调度状态链。
- 安全边界：本次只修改治理文档，不读取 token，不连接真实 Server 写路径，不操作 Docker、GPU、vLLM 或 Python Worker。
- 当前停止位置：M3-D 设计已冻结，M3-D.1 尚未开始。
- 下一项允许执行的工作：提交本治理检查点后，等待用户授权 M3-D.1 离线实现；M3-D.2 仍未授权。

### 2026-10-20：M3-D.1 control-plane-only 离线实现启动

- 目的：把已冻结的隔离控制面设计实现为正式 CLI 和 Worker supervisor，在任何真实凭据或 Server 写入前验证完整启动、身份、控制循环和关闭路径。
- 用户确认：用户已授权开始 M3-D.1；该授权只包含代码、静态 fixture、mock transport、临时目录和离线构建测试，不包含 M3-D.2。
- 实现切面：类型化 maintenance；hostname/ifname/port 配置；`worker run --control-plane-only`；最小 `/healthz`；registration/status 安全 profile；身份 bootstrap、三资源控制循环和 shutdown 编排；脱敏事件与退出摘要。
- 依赖边界：不新增 HTTP framework 或其他第三方 crate；只启用工作区现有 Tokio 的 network/I/O feature。最小 health listener 属于 M3-D liveness 子集，M4 再扩展完整 Worker API。
- 安全边界：测试不得读取 `/home/wujiaxing2/.config/gpustack-rust/m3d-registration-token` 或现有 Python Worker 环境，不得运行新的 `worker run` 连接真实 Server，不得操作 Docker、GPU、vLLM 或 Python Worker。
- 当前停止位置：M3-D.1 状态为 `running`，代码尚未修改。
- 下一项允许执行的工作：完成离线实现、自动化门禁、注释审阅和环境无副作用核验，然后提交代码检查点并在聊天中交付详细实现报告。

### 2026-10-20：M3-D.1 control-plane-only 离线实现待审阅

- 结果：代码检查点 `49235477b7d436343fded38c5c72bc16d31e0823` 已实现并推送，M3-D.1 状态为 `ready_for_review`，尚未标记 `accepted`。
- CLI 与配置：新增显式 `gpustack-rs worker run --control-plane-only`，未提供该安全开关时以配置退出码 10 拒绝运行；补齐 hostname、ifname 和 Worker port 的 YAML、环境变量、CLI 与默认值合并。最终摘要支持 table/JSON，过程事件只输出非敏感身份和控制状态。
- supervisor 与安全 profile：启动顺序固定为先绑定 health、再安全读取注册凭据、建立或恢复 Server 权威身份、重新读取 `me` 确认 `maintenance.enabled=true`，最后启动 heartbeat/status 和三资源 full-sync/watch。注册与状态固定为空 GPU、无 metrics，不初始化 NVML、Docker、vLLM、ModelFile manager 或 ModelInstance reconciler，也不发送 ModelFile/ModelInstance update。
- health 与关闭：Tokio 最小监听器只对 `GET /healthz` 返回 200，限制 8 KiB 请求和 2 秒读取时间；端口冲突会在任何凭据或 Server 操作前失败。SIGINT/SIGTERM 会通知 health 和控制循环停止，并输出包含身份来源、desired revision、各健康位和重连计数的摘要。
- 身份与契约证据：首次 mock 运行保存 Server 返回的 ID/name/UUID 和 Worker token；同一临时数据目录第二次运行恢复同一身份且不重复注册。新增 maintenance Worker synthetic fixture，并将其纳入固定 v2.2.3 契约解析与脱敏检查。
- 自动化证据：Rust 1.99.1 下 workspace 共 40 项测试通过，其中 CLI 3 项、client 13 项、Worker 24 项；`cargo fmt --check`、全 workspace/all targets/all features Clippy `-D warnings`、locked/offline test、locked/offline build、Rustdoc `-D warnings`、diff check 和 secret scan 全部通过。
- 依赖证据：没有新增第三方 crate 或版本；Tokio 只启用已有依赖的 `net`/`io-util` feature，CLI 直接声明已有 Tokio，Worker 测试直接声明锁文件中已有 `futures-util`。`Cargo.lock` SHA-256 为 `b6c0de0cbc158818868a749558fe9ca1aa4ca633c2eb3ef367929fe9d34b0eae`。
- CLI 离线证据：`worker run --help` 展示 safety flag 和完整 identity 参数；固定 M3-D 参数的 `validate-config` 返回 `valid: true`；不带 flag 的 `worker run` 返回 10、stdout 为空，并明确提示必须指定 `--control-plane-only`。没有执行带 flag 的真实 run。
- 环境与隔离证据：完成后 Server、Python Worker 和 metrics 均为 HTTP 200；`gpustack` 与 `gpustack-worker` 容器继续运行；20150 端口空闲、没有 `gpustack-rs` 进程，两张 A100 仍可见。本阶段没有读取真实 token、注册真实 Worker、发送真实 heartbeat/status 或操作 Docker、GPU、vLLM 与 Python Worker。
- 漂移审计：实现继续固定 Server v2.2.3、maintenance 加空 GPU 双重隔离、单 Worker、本地 Docker 和 vLLM-only R1 边界；没有提前实现 M4 Worker API、M6 状态写回或 runtime。关键注释只解释端口先绑定、Server UUID 权威和探针错误隔离等非直观不变量。
- 当前停止位置：M3-D.1 等待聊天中的详细实现报告和用户共同验收，M3-D.2 仍未授权。
- 下一项允许执行的工作：完成报告与审阅；若用户接受，再记录 M3-D.1 接受检查点并单独讨论是否授权 M3-D.2 真实集成运行手册。

### 2026-10-20：M3-D.1 control-plane-only 离线实现接受

- 结果：用户在收到目标、功能、启动顺序、安全 profile、模块、依赖、测试、隔离证据和限制的详细报告后确认无问题；M3-D.1 状态由 `ready_for_review` 更新为 `accepted`。
- 接受范围：显式 `worker run --control-plane-only`、缺少安全开关时拒绝运行、maintenance 加空 GPU 双重隔离、最小 `/healthz`、Server 权威身份注册或恢复、maintenance 二次确认、heartbeat/status、三资源 full-sync/watch、优雅停止和脱敏摘要。
- 证据：代码检查点 `49235477b7d436343fded38c5c72bc16d31e0823`；待审阅治理检查点 `8d7f2ebeb7278065452e39854fa8b316d30be107`；workspace 40 项测试及 fmt、Clippy、locked/offline build、Rustdoc、diff 和 secret 门禁均通过。
- 明确非结论：接受结果只证明 fixture/mock/临时目录下的离线实现，不证明真实注册、真实 heartbeat/status、Server 探针、持续运行、重启恢复、模型状态推进、Docker、GPU 或 vLLM 能力。
- 安全边界：本次接受不授权读取真实 token、注册真实 Worker、向 Server 写入、启动 `gpustack-rs worker run --control-plane-only`，也不授权操作 Docker、GPU、vLLM 或 Python Worker。
- 当前停止位置：M3-D.1 已接受，M3-D.2 运行手册进入讨论状态。
- 下一项允许执行的工作：共同冻结 M3-D.2 的凭据、预检、首次运行、第二次恢复、观测、失败处置和证据要求；执行仍需用户再次明确批准。

### 2026-10-21：M3-D.1.1 凭据生命周期加固启动

- 触发事实：固定 v2.2.3 只有 Cluster 级 bootstrap registration token；Server 在注册成功后才返回 per-Worker token。当前 supervisor 在每次启动时强制读取 Cluster token，虽然身份状态机已支持完整 identity 加 Worker token 独立恢复。
- 用户决定：首次注册使用现有默认 Cluster token，由用户通过隐藏输入写入 M3-D 专用 `0600` 文件；不使用 admin API key、不读取 Python Worker 环境、不创建新 Cluster。首次运行确认两份 Worker 身份文件后删除本地 Cluster token 副本，第二次只靠 Worker token 恢复。
- 修订范围：supervisor 改用可选 registration token；完整 identity 加 Worker token 可以恢复，首次注册或 metadata-only 恢复缺少 Cluster token 时继续 fail closed。CLI 参数、身份格式、Server v2.2.3、maintenance/空 GPU、控制循环和 M3-D.2 验收标准不变。
- 实现门禁：只使用 fixture、mock transport 和临时目录，验证首次缺凭据拒绝、完整身份无 Cluster token 恢复、metadata-only 无 Cluster token 拒绝、不会重复注册以及秘密脱敏；运行全部 Rust 自动化和隔离检查。
- 安全边界：本阶段不读取真实 token，不启动真实 Rust Worker，不注册或写入 Server，不操作 Docker、GPU、vLLM 或 Python Worker。M3-D.2 仍需完成详细报告和再次明确批准。
- 当前停止位置：M3-D.1.1 状态为 `running`。
- 下一项允许执行的工作：提交本治理检查点后进行离线代码实现、门禁和详细报告。

### 2026-10-21：M3-D.1.1 凭据生命周期加固待审阅

- 结果：代码检查点 `99e9fdb9038f65c480371005fb62fe1c1d6b1c72` 已实现并推送，M3-D.1.1 状态为 `ready_for_review`，尚未标记 `accepted`。
- supervisor 行为：Cluster registration token 从强制读取改为可选读取，并以 `Option<SecretToken>` 传入既有身份状态机。完整 identity 加 per-Worker token 不需要 Cluster token；首次注册和 metadata-only 恢复缺少 Cluster token 时返回 `RegistrationTokenRequired`，不会发送 `POST /v2/workers`。
- 恢复证据：原有首次注册加第二次恢复测试现在在第二次会话显式不提供 Cluster token，仍恢复相同 Worker ID/UUID，身份来源为 `persisted`，且没有重复注册或任何 PUT 请求。新增两项 supervisor 测试分别覆盖空状态和 metadata-only 状态缺少 Cluster token 的 fail-closed 行为，并确认 liveness 正常收尾。
- 自动化证据：Rust 1.99.1 下 workspace 共 42 项测试通过，其中 CLI 3 项、client 13 项、Worker 26 项；`cargo fmt --check`、全 workspace/all targets/all features Clippy `-D warnings`、locked/offline test、locked/offline build、Rustdoc `-D warnings`、diff check 和 staged secret scan 全部通过。
- 依赖与注释：没有修改 `Cargo.toml` 或 `Cargo.lock`，锁文件 SHA-256 仍为 `b6c0de0cbc158818868a749558fe9ca1aa4ca633c2eb3ef367929fe9d34b0eae`。只新增一处关键注释，说明完整身份恢复不应保留 Cluster 级 bootstrap secret。
- CLI 与隔离证据：`worker run --help` 仍展示 control-plane-only、token file 和 data dir 参数；不带 safety flag 的 run 仍以 10 退出且 stdout 为空。Server、Python Worker 和 metrics 均为 HTTP 200；20150 端口空闲、精确进程名检查无 `gpustack-rs`、两个 GPUStack 容器持续运行、两张 A100 可见。
- 安全边界：所有新测试只使用临时目录、静态 fixture 和 mock transport；没有读取或生成真实 token，没有注册真实 Worker、发送真实 Server 写请求、启动真实 Rust Worker，也没有操作 Docker、GPU、vLLM 或 Python Worker。
- 漂移审计：未改变固定 Server v2.2.3、CLI 参数、身份文件格式、maintenance 加空 GPU、三资源控制循环或 R1 范围；只收紧 D047–D048 已接受的凭据驻留边界。
- 当前停止位置：M3-D.1.1 等待聊天中的详细实现报告和用户共同验收，M3-D.2 仍未授权。
- 下一项允许执行的工作：完成报告与审阅；若用户接受，再记录 M3-D.1.1 接受检查点并继续冻结 M3-D.2 的精确命令，真实执行仍需单独明确批准。

### 2026-10-21：M3-D.1.1 凭据生命周期加固接受

- 结果：用户在收到 supervisor 行为、身份状态组合、测试、依赖、隔离证据和限制的详细报告后确认无问题；M3-D.1.1 状态由 `ready_for_review` 更新为 `accepted`。
- 接受范围：registration token 可选读取和传递；完整 identity 加 per-Worker token 可在没有 Cluster token 时恢复；首次注册和 metadata-only 恢复缺少 Cluster token 时 fail closed，且不发送 `POST /v2/workers`；Cluster token 文件的删除保留为首次真实运行确认身份完整后的显式受控步骤。
- 证据：设计检查点 `eb5a9c2d80d1e191f9030808e1dcc80e7a217445`；代码检查点 `99e9fdb9038f65c480371005fb62fe1c1d6b1c72`；待审阅治理检查点 `19ae17d9461e9db8f09c9bfa7a121379b5f8c680`；workspace 42 项测试及 fmt、Clippy、locked/offline build、Rustdoc、diff 和 secret 门禁均通过。
- 明确非结论：本次接受只证明 fixture、mock transport 和临时目录下的凭据生命周期；不证明真实 Cluster token、真实注册、真实 heartbeat/status、Server 探针、持续运行、重启恢复、Docker、GPU 或 vLLM 能力。
- 安全边界：接受结果不授权读取真实 token、注册真实 Worker、向 Server 写入或启动 `gpustack-rs worker run --control-plane-only`，也不授权操作 Docker、GPU、vLLM 或 Python Worker。
- 当前停止位置：M3-D.1.1 已接受，M3-D.2 运行手册进入讨论状态。
- 下一项允许执行的工作：共同冻结 M3-D.2 的凭据写入、预检、首次运行、身份确认、Cluster token 副本删除、第二次恢复、观测、停止和失败处置命令；真实执行仍需用户在完整命令审阅后再次明确批准。

### 2026-10-21：M3-D.2 真实集成运行手册冻结

- 目的：在任何真实凭据读取或 Server 写入前，固定操作者、分段门禁、参数、证据位置、运行时序和失败处置，使首次真实控制面集成可以停止、审计和恢复。
- 用户确认：用户接受运行手册，并选择亲自在 90 主机执行全部命令；助手逐段提供详细命令与目的说明，只审阅返回的非敏感输出。任何 token 都不得发送到聊天。
- 固定身份与路径：Worker `rust-m3d-r760xa`，Server `http://127.0.0.1`，hostname `r760xa`，IP `10.213.80.90`，网卡 `eno8403`，health `20150`；token/data 继续使用 D043 路径；证据目录为 Git 外 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m3d2-formal`，权限 `0700`。
- 运行与观测：从冻结后干净 HEAD 重建 binary 并记录 commit/SHA-256；首次运行 370 秒并在约 60 秒和 330 秒观测，第二次在 token file 缺失的情况下运行 130 秒；用一次 Server 容器内只读 HTTP probe 证明 `10.213.80.90:20150/healthz` 可达。
- 凭据处置：首次注册一旦尝试，无论成功失败，都删除精确路径上的本地 Cluster token 副本；重试需要用户重新隐藏输入。失败不自动删除身份文件、Server Worker row 或其他状态。
- 保留与非目标：正常结果保留 maintenance Worker 和本地身份供 M4；Python Worker 保持运行。本阶段不停止或修改容器，不使用 GPU，不启动 vLLM，不执行 ModelInstance/ModelFile 状态写入。
- 证据等级：当前只证明运行手册和责任边界已经冻结，不证明真实 token、注册、heartbeat/status、health 可达、持续运行或身份恢复。
- 当前停止位置：尚未执行第 0 段预检，尚未创建证据目录、构建正式 binary、读取 token 或连接真实写路径。
- 下一项允许执行的工作：用户只执行第 0 段只读预检并返回完整非敏感输出；通过审阅前不得进入后续段。

### 2026-10-21：M3-D.2 真实控制面集成接受

- 结果：M3-D.2 状态为 `accepted`。正式二进制来自干净提交 `e30e7bd40d0d0b12746b9d1cdd5c3a4e9a62af6d`，SHA-256 为 `4272530f2dde55f4679c955544bb64104c8cbff16ee7cc8ca8e32d0b875ca713`，固定 Server 为 v2.2.3 / `1cfcbbf`。
- 操作者修订：用户在门禁通过后明确要求助手代为执行，形成 D053；只改变 D049 的操作者，不改变正式参数、运行时长、秘密边界、验收口径或非目标。
- 无效尝试：`m3d2-formal/first-run/` 中的调用把 `--server-url` 等 Worker 参数放在顶层解析器，CLI 在网络和身份初始化前以退出码 2 拒绝。Cluster token 按 D051 删除，数据目录未创建、Server 无同名 Worker；证据保留并标记 `invalidated`。
- 修正与重试：CLI 帮助和 `validate-config` 确认正确层级为 `gpustack-rs [global options] worker [worker options] run --control-plane-only`。通过官方 `/auth/login` 重新获取默认 Cluster token，二次认证和等值校验后以 `0600` 原子安装；登录 cookie、响应和比较文件均在退出时删除。
- 首次正式运行：`m3d2-formal/first-run-retry-1/` 持续 370 秒，60 秒和 330 秒观测均只有一个 `rust-m3d-r760xa`，maintenance 开启、GPU 列表为空、metrics 端口为空；heartbeat 从 `2026-10-21T04:14:54Z` 推进到 `04:19:24Z`，宿主机和 Server 容器访问 `10.213.80.90:20150/healthz` 均为 200。
- 首次摘要：优雅 `interrupt` 退出，`identity_source=registered`；heartbeat、status、full sync、watch 全部为 true，重连次数为 0。Server 分配 Worker ID 2，名称 `rust-m3d-r760xa`，UUID `f38b7c2c-90f7-4a76-a2c5-dfe1ff63fea0`，与本地 `worker-identity.json` 三方一致。
- 凭据生命周期：首次正式运行结束后 Cluster registration token 固定副本已删除；`managed/` 为 `0700`，`worker-identity.json` 和 per-Worker `worker-token` 均为 `0600`。per-Worker token 可独立查询 `GET /v2/workers?me=true`，证据目录秘密扫描通过。
- 第二次恢复：`m3d2-formal/second-run/` 在 Cluster token 文件缺失时持续 130 秒，60 秒和 110 秒仍为 Worker ID 2，heartbeat 从 `04:22:34Z` 推进到 `04:23:34Z`；最终摘要为 `identity_source=persisted`，ID、UUID 和名称与首次运行及本地身份完全一致，各控制健康位为 true，重连次数为 0。
- 管理员独立复核：全局按名称查询只有一个 Worker ID 2；该 Worker 关联 ModelInstance 和 ModelFile 数量均为 0。Worker 保持 maintenance、空 GPU、无 metrics 端口，没有重复注册或模型状态写入。
- 隔离结果：两次运行后 Server、Python Worker 和 Python metrics 均为 HTTP 200；Rust 进程数和 `20150` 监听均为 0；`gpustack`、`gpustack-worker` 和原有 `open-webui` 容器继续运行；两张 A100 显存使用和利用率均为 0。未启动 Docker workload、vLLM 或 GPU 任务，也未停止或修改 Python Worker。
- 证据：正式根目录 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m3d2-formal` 为 `0700`；有效运行目录与文件为 `0600`，包含 timing、脱敏观测、health、events、summary、token cleanup 和管理员复核。任何 token 与 Authorization header 均未写入 Git 或正式证据。
- 解释：真实 Server 已验证 Rust control-plane-only Worker 的首次注册、Server 权威身份持久化、持续 heartbeat/status、三资源 full-sync/watch、Server 到 Worker health 可达、安全停止，以及不依赖 Cluster token 的同一身份恢复。该结论不证明完整 Worker API、Docker runtime、GPU、vLLM、模型准备或推理能力。
- 当前停止位置：M3-D.2 已接受；Rust Worker 已停止，但 maintenance Worker ID 2 和本地 per-Worker 身份按 D046 保留，Cluster token 本地副本保持不存在。
- 下一项允许执行的工作：讨论并冻结 M4 Worker HTTP API 的范围、端口、认证、离线测试和真实验证门禁。任何 Docker、GPU、vLLM 或 Python Worker 维护操作仍需单独授权并安排维护窗口。

### 2026-10-21：M3-D.2 测试手册整理

- 目的：在进入 M4 讨论前，把已接受的真实集成测试整理为可人工复用的分组命令、通过标准和停止条件，避免后续只能从聊天或长命令块恢复测试方法。
- 分级：A 级只读复核现有证据；B 级使用 Worker ID 2 的完整 per-Worker identity 做 130 秒恢复复测；C 级使用全新隔离身份做首次注册复现。B 级是日常回归首选，C 级仍需单独真实写入批准。
- 安全边界：B 级会更新真实 Server 的 heartbeat/status，但不使用 Cluster token、不创建 Worker、不启动 Docker、GPU 或 vLLM；C 级禁止清空或复用现有 Worker ID 2、名称和数据目录，也不自动删除新建 Server row。
- 命令纠偏：手册固定顶层选项 → `worker` → Worker 配置选项 → `run --control-plane-only` 的层级，明确禁止再次把 `--server-url` 等参数放在 `worker` 之前。
- 核验：正式 run 命令已通过 CLI parser 的只读 `--help` 检查；per-Worker token 经标准输入传给 curl 的 `me=true` 查询已返回唯一 maintenance Worker，token 未进入命令参数或输出；没有启动 Rust Worker 或执行新的 Server 写入。
- 结果：新增 `m3d-integration-runbook.md` 并加入文档索引。该手册整理既不新增 M3-D.2 证据，也不扩大 M4、Docker、GPU、vLLM 或 Python Worker 的授权范围。
- 当前停止位置：M3-D.2 保持 `accepted`，M4 尚未开始。
- 下一项允许执行的工作：共同讨论并冻结 M4 Worker HTTP API 的范围和门禁。

### 2026-10-21：M4 资源盘点与 Worker API 设计冻结

- 结果：用户接受 M4 的模式、端口、认证、安全边界和 M4-A～M4-D 分段门禁；本检查点只冻结设计，没有修改 Rust 实现、读取 Worker token、启动 Rust Worker、更新 Server 或操作现有服务。
- 运行模式：新增显式 `worker run --resource-api-only` 设计；复用保留的 Worker ID 2 和 per-Worker token，启用系统/NVML、完整 M4 Worker API 与 metrics，继续 maintenance，并严格禁止 Docker、ModelFile/ModelInstance reconciler、vLLM 和模型状态写入。M3-D `--control-plane-only` 继续为空 GPU、无 metrics、仅最小 `/healthz`。
- 固定拓扑：Rust Worker API `10.213.80.90:20150`，metrics `10.213.80.90:20151`，模型根目录 `/home/wujiaxing2/flowscale-system-validation/models`；现有 Python Worker 继续使用 `10150/10151`。此前只读检查确认 `20150`～`20159` 无监听。
- API 范围：公开 health/readiness/version；per-Worker token 保护 token-auth、文件检查、模型配置、权重大小、日志选项/流与只读 config；`20151/metrics` 无认证。PUT config、GGUF、benchmark/cache/debug、inference/cluster proxy 和动态写配置明确延后。
- 安全与兼容差异：不接受 Cluster registration token；constant-time 比较、通用 401、绝对路径、canonicalization、symlink 和允许根目录 containment、配置/日志白名单为硬门禁。resource-api-only 的 `/readyz` 固定 503，而固定 Python v2.2.3 为常量 200；这是防止把无 Docker/reconciler 的 M4 误报为完整 Worker 的有意增强，Server reachability 仍使用 `/healthz`。
- 资源契约：类型化上报 CPU、memory/swap、filesystem、OS/kernel/uptime/machine ID，以及两张 GPU 的 index/UUID/name/vendor/type、driver/CUDA/compute capability、core/memory/temperature，并提交 `metrics_port=20151`。NVML 失败时 fail closed，不伪造空 GPU。
- 依赖方向：M4-A 审计 `axum`、`nvml-wrapper`、`sysinfo`、`prometheus-client` 和 `subtle`；准确版本只有在 Cargo cache、Rust 1.99.1/MSRV 与 locked/offline build 通过后冻结。
- 分段门禁：M4-A 只做契约/fixture/依赖审计；M4-B 才做 mock/fake 驱动的离线实现和详细报告；M4-C 只用资源 CLI 与 `nvidia-smi` 做宿主机只读 GPU smoke；M4-D 才在另获授权的维护窗口停止 Python Worker、运行 resource-api-only、验证 Server/API/metrics，并恢复 Python Worker。
- 验收边界：M4-C 是 diagnostic/smoke，不能代替正式验收；只有 M4-D 同时证明 Server 精确可见两张 A100、maintenance、metrics、API、安全路径、无 Docker/vLLM/GPU 任务以及 Python Worker 回滚，M4 才能标记为 accepted。
- 当前停止位置：M4 设计为 `frozen`，实现尚未开始；Rust 进程和 `20150/20151` 必须保持停止，Python Server/Worker 保持原状。
- 下一项允许执行的工作：只进入 M4-A 的固定 v2.2.3 源码/响应契约、静态 fixture 和依赖版本审计；M4-B、M4-C、M4-D 分别需要完成前一门禁和相应授权。

### 2026-10-21：M4-A Worker 资源/API 契约与依赖审计待审阅

- 结果：M4-A 状态为 `ready_for_review`。新增固定 v2.2.3 的 Worker 精确契约、Worker API/错误/metrics fixture 和类型化双 A100 status request；没有修改 Rust 源码、crate manifest 或 workspace `Cargo.lock`。
- 固定源码与现场只读证据：兼容源码仍为 `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`；现场 Python Worker 的 health/ready/version/通用 401 已捕获，Worker OpenAPI SHA-256 为 `a02743d483120ccd52179cdfb329fbc47d05503be6f2b455b341aeb31f5aa455`，metrics SHA-256 为 `bb5f0bb0271f2969d8ceda5904ac30b64735d30a10fe692886e25767ae02f4d4`。
- HTTP 与认证：精确固定 public probe、per-Worker token 保护 route、Bearer 与 `X-API-Key` 传输、Bearer 优先、无 Cluster token/Server fallback、通用 401、`application/octet-stream` 日志、read-only config 和延后 route 的 404/405/501 行为。
- 文件与日志安全：模型根目录固定为 `/home/wujiaxing2/flowscale-system-validation/models`；绝对路径、canonicalization、未存在目标祖先检查、symlink containment、八个配置文件 basename、16 MiB 上限、四种权重扩展、普通 LLM 与 diffusion 组件目录规则，以及 serve log 文件名/restart/tail/follow/previous 语义均已冻结。
- 资源与 metrics：status fixture 覆盖 96 逻辑 CPU、memory/swap、`/home` 文件系统、OS/kernel/uptime、双 A100 UUID/name/80 GiB/core/driver/CUDA/compute capability，并固定 `metrics_port=20151`。资源 metric 名称/label 对齐 Python Worker，新增 Rust mode/readiness/control-loop 指标；rate 使用百分比。
- 依赖审计：scratch crate 固定 `axum 0.8.9`、`nvml-wrapper 0.13.0`、`sysinfo 0.39.6`、`prometheus-client 0.25.1`、`subtle 2.6.1`，解析 89 个 package；Rust 1.99.1 下 online `cargo check --locked` 和关闭临时代理后的 `CARGO_NET_OFFLINE=true cargo check --locked --offline` 均通过。scratch lock SHA-256 为 `957d7f5b36b82a086c327c26f8ace641201578fd1f1fed7fa12839c8c9715d67`，workspace lock 保持 `b6c0de0cbc158818868a749558fe9ca1aa4ca633c2eb3ef367929fe9d34b0eae`。
- 网络与隔离：仅为依赖下载临时建立 `127.0.0.1:17897` 反向代理，完成后已关闭并确认无监听。没有读取 per-Worker token、启动 Rust Worker、发送 Server 写请求、停止或修改 Python Worker，也没有创建 Docker workload、vLLM 或 GPU 任务。
- 漂移审计：实现范围仍是 resource-api-only；M3-D control-plane-only、maintenance Worker ID 2、状态所有权、M4-C/M4-D 门禁和 R1 范围均未改变。对 Python v2.2.3 的差异仅为已经接受的严格路径 containment、per-Worker-only auth 和 readiness 503。
- 解释：本阶段证明契约可追溯、fixture 可用于离线实现且候选依赖可在固定工具链上离线构建；不证明 Rust API、资源采集、NVML、metrics、真实 status 或 Server 可见双 A100 已实现。
- 当前停止位置：M4-A 等待聊天中的详细报告和用户共同验收；M4-B 尚未授权。
- 下一项允许执行的工作：完成详细报告与审阅；若用户接受，再把 D061–D063 和 M4-A 标记为 `accepted` 并进入 M4-B mock/fake 驱动离线实现。M4-C、M4-D、服务维护、Docker、vLLM 和 GPU 工作负载仍不允许。

### 2026-10-21：M4-A Worker 资源/API 契约与依赖审计接受

- 结果：用户在收到 HTTP/auth、文件和日志安全、类型化资源、Prometheus、依赖版本、验证结果和安全边界的详细报告后确认无问题；M4-A 与 D061–D063 由 `ready_for_review` 更新为 `accepted`。
- 接受范围：固定 v2.2.3 Worker route/query/response/error、per-Worker-only auth、严格路径 containment、日志和配置白名单、双 A100 status schema、Python-compatible 资源 metric 和五项准确依赖版本。
- 证据：M4-A 契约与 fixture 提交 `e5362c573c1f004cb3aab50f8f026fdff95c09bb`；类型化 status fixture 通过固定 v2.2.3 Pydantic schema，Prometheus fixture 可解析且 Python 资源 metric 名称集合一致，Rust workspace 42 项测试以及 fmt、Clippy、locked/offline build 通过。
- 已知门禁限制：顶层 `make lint` 因 90 主机缺少 `uv` 在启动 Python pre-commit 前退出；这不是 lint 失败。M4-B 仍须运行 Rust 全门禁和适用于新增 fixture/文档的检查。
- 明确非结论：接受 M4-A 只证明契约、fixture 和候选依赖可用，不证明 Rust Worker API、资源采集、NVML、metrics 或真实 Server 双 A100 上报已经实现。
- 安全边界：接受结果只授权 M4-B 的离线代码与 mock/fake 测试；M4-C 真实 NVML、M4-D 服务切换、真实 Worker token、Server 写入、Docker、vLLM 和 GPU 工作负载仍未授权。
- 当前停止位置：M4-A 已接受，M4-B 尚未产生代码。
- 下一项允许执行的工作：实现 M4-B，并在提交代码和详细实现报告后停在 `ready_for_review`；用户再次接受前不得进入 M4-C。

### 2026-10-21：M4-B resource-api-only 离线实现待审阅

- 结果：M4-B 状态为 `ready_for_review`。代码检查点
  `994b820cba795b0bbfa25d23a8d55e2e2f470915` 已实现资源采集、Worker API、
  metrics、显式 resource-api-only supervisor 和两项只读 CLI；尚未标记为
  `accepted`。
- 资源采集：新增可替换的 system/GPU probe 和固定 v2.2.3 类型。生产 probe
  使用 `sysinfo` 两次 CPU 采样与单例 NVML 句柄，输出 bytes 和百分比；M4
  supervisor 对 machine ID、至少两张 GPU、关键 GPU identity 和模型根目录 mount
  coverage 执行 fail-closed 校验。
- HTTP 与认证：`axum` router 实现 public health/ready/version、per-Worker token
  保护的 token-auth/files/logs/config，以及独立 metrics router。Bearer 优先于
  `X-API-Key`，使用 `subtle` constant-time 比较；错误体、503 readiness、501
  container log 和 405 config PUT 对齐已接受 fixture。
- 文件、日志和配置：路径解析要求绝对路径，并以 canonical root、最近存在祖先和
  symlink containment 阻止越界；配置文件限制八个 basename 和 16 MiB；权重统计区分
  LLM 直接文件与 diffusion 组件目录；日志支持 restart/current/previous/tail/follow，
  只读取受控 serve 文件名；配置输出固定为非敏感白名单。
- metrics 与控制面：使用 `prometheus-client` 输出 19 个 Python-compatible 资源指标和
  7 类 Rust mode/readiness/control 指标；resource-api-only readiness 始终为 0。
  supervisor 只恢复已经持久化的 Worker identity，验证 Server maintenance，提交类型化
  status，并运行既有 heartbeat/status 与三资源 full-sync/watch；没有 workload 或模型
  状态写入路径。
- CLI：新增 `worker gpu list`、`worker config get` 和互斥的
  `worker run --resource-api-only`。GPU CLI 与 status 共用 NVML 类型；config CLI 与
  HTTP 使用同一白名单。实际执行只验证了无副作用的 `worker config get` 和帮助输出，
  没有运行真实 GPU list 或 resource-api-only。
- 依赖与锁文件：实际 workspace 写入 D062 的五项准确依赖和 feature，更新后的
  `Cargo.lock` SHA-256 为
  `ad5fabd70e55fcbee197c3a644b8acf530ba943ca385c9344e7e6cfb06cb19c3`；全部构建与测试
  使用固定 Rust 1.99.1 和 `--locked --offline`。
- 自动化证据：workspace 62 项测试通过，其中 CLI 5 项、client 13 项、Worker 44
  项；`cargo fmt --check`、locked/offline check、test、build、全 workspace/all targets
  Clippy `-D warnings`、diff check 和 secret scan 均通过。新增测试覆盖 typed 双 GPU、
  auth header 优先级、错误 fixture、路径 traversal/symlink、未存在路径、16 MiB 边界、
  LLM/diffusion 权重、restart/previous/tail/follow、container 501、配置脱敏和 metrics。
- 现场无副作用核验：Server、Python Worker health 和 Python metrics 均为 HTTP 200；
  `gpustack` 与 `gpustack-worker` 容器保持 Up 5 days；没有 `gpustack-rs` 进程，
  `20150/20151` 无监听。本阶段没有读取真实 Worker token、访问真实 NVML、启动 Rust
  Worker、更新 Server、停止 Python Worker 或执行 Docker/vLLM/GPU 工作负载。
- 漂移审计：实现保持固定 v2.2.3、maintenance、单 Worker、本地 Docker/vLLM-only
  R1 和完整 Managed 状态所有权；M3-D control-plane-only 未扩展。实际实现只到 M4-B
  离线边界，没有提前执行 M4-C 或 M4-D。
- 当前停止位置：M4-B 等待聊天中的详细实现报告和用户共同验收；代码与治理检查点
  均已提交并推送。M4-C 真实 NVML smoke、M4-D 维护窗口和任何服务/GPU 操作仍未
  授权。
- 下一项允许执行的工作：直接交付 M4-B 详细实现报告；若用户接受，再记录 M4-B
  `accepted` 并单独讨论 M4-C 的只读 GPU 命令。用户接受前不得运行 `worker gpu list`
  或 `--resource-api-only`。

### 2026-10-21：M4-B resource-api-only 离线实现接受

- 结果：用户审阅资源采集、类型化状态、Worker API、路径安全、日志、metrics、
  resource-api-only supervisor、CLI、自动化门禁和环境隔离的详细实现报告后确认无问题；
  M4-B 由 `ready_for_review` 更新为 `accepted`。
- 接受证据：代码检查点
  `994b820cba795b0bbfa25d23a8d55e2e2f470915`；workspace `Cargo.lock`
  SHA-256 为
  `ad5fabd70e55fcbee197c3a644b8acf530ba943ca385c9344e7e6cfb06cb19c3`；
  62 项 workspace 测试、fmt、locked/offline check/build/test 和全 target Clippy
  `-D warnings` 均通过。
- 接受边界：该结果接受离线实现及 mock/fake 证据，不证明真实 NVML、Server 资源上报、
  在线 Worker API/metrics、Docker 或 vLLM。用户的接受只解锁 M4-C 宿主机只读 GPU
  冒烟，不授权 M4-D、停止 Python Worker 或启动 resource-api-only。
- 当前停止位置：M4-B 已接受，M4-C 可按冻结门禁读取真实 NVML 并与
  `nvidia-smi` 对比。
- 下一项允许执行的工作：只运行 `worker gpu list --output json` 和
  `nvidia-smi`，记录 diagnostic/smoke 证据；Python Worker 必须保持运行。

### 2026-10-21：M4-C 宿主机只读 GPU 冒烟待审阅

- 结果：M4-C 状态为 `ready_for_review`。有效重试精确枚举两张
  `NVIDIA A100 80GB PCIe`；Rust 与 `nvidia-smi` 的 index、UUID、名称、显存总量和
  driver version 规范化结果逐行一致，空 diff 与附加固定 A100 断言均通过。
- 构建身份：从干净 HEAD `c76fa3903b3ba81010b22cf17cd272a053dde2cb`
  离线重建 `gpustack-cli`；二进制 SHA-256 为
  `fa645ae457c656039e2a75fbf28cce96888e7503de15d4007946a7fde09b3ece`，
  内嵌 commit 为 `c76fa3903b3b`，Rust 为 1.99.1；`Cargo.lock` 保持冻结 SHA-256
  `ad5fabd70e55fcbee197c3a644b8acf530ba943ca385c9344e7e6cfb06cb19c3`。
- GPU 0：index `0`，UUID
  `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3`，名称
  `NVIDIA A100 80GB PCIe`，Rust total `85899345920` bytes，对应
  `nvidia-smi` 的 `81920` MiB，driver `580.178.04`。
- GPU 1：index `1`，UUID
  `GPU-b1f89e65-e9c4-26f5-a306-8a520df07708`，名称
  `NVIDIA A100 80GB PCIe`，Rust total `85899345920` bytes，对应
  `nvidia-smi` 的 `81920` MiB，driver `580.178.04`。
- 附加观测：Rust 对两卡报告 NVIDIA/CUDA、Ampere、runtime `13.0`、compute
  capability `8.0`、6912 cores、0 bytes used 和 0% utilization；温度分别为
  33°C 与 32°C。这些字段是 smoke 观测，不扩展本阶段的通过门槛。
- 有效证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4c-gpu-smoke-c76fa390-retry-1`
  为 `0700`，文件为 `0600`。`rust-gpu-list.json` SHA-256 为
  `9e6a8779bf63e29fcf5f7f01ae6ada5fd822b1f5568cdf360427bd8d5f1dfeb5`，
  `nvidia-smi.csv` 为
  `5aa3c26084d35fdfe2c27854afae9c9cea87e8d9af4e2f8ad5b3b4d81aecd1a5`，
  `comparison.txt` 为
  `207f500d72880c5fa336bfdff7677438d162707fe99347f824fbc5d6e748b22c`，
  规范化 diff 为空文件。
- 无效和非计分证据：预检发现旧 binary 内嵌 `d602c1baaf21-dirty`，仅运行
  `version` 后即拒绝使用。随后一条跨 PowerShell/Bash 的长命令发生变量提前展开，
  把后续单词错误传给 `tee`，截断生成 binary、污染 `Cargo.lock` 并创建 8 个零字节
  根目录文件；第一次脚本因此只得到有效 `nvidia-smi` 与空 Rust 输出，目录
  `m4c-gpu-smoke-c76fa390/` 已写入 `INVALIDATED.txt`，不得作为 GPU collector 证据。
  精确恢复冻结 lock、删除本次误建文件、清理 CLI 构建产物并离线重建后，工作树重新
  干净。比较脚本首次附加 jq 断言作用域错误也不计分；规范化 diff 当时已一致，修正
  jq 后只复用已捕获文件，没有再次读取 GPU。
- 隔离结果：有效比较后 Server、Python Worker health 与 Python metrics 均为 HTTP
  200；`gpustack-rs` 精确进程数为 0，`20150/20151` 无监听；`gpustack` 和
  `gpustack-worker` 容器继续 Up 6 days。没有读取 Worker token、注册或更新 Server、
  启动 Rust Worker、停止 Python Worker、创建 Docker/vLLM workload 或运行 GPU 任务。
- 解释：本阶段证明生产 NVML collector 能在 90 宿主机准确读取两张 A100 的关键身份
  和容量字段；它只属于 diagnostic/smoke，不证明 resource-api-only 的真实 Server
  status、Worker HTTP API、metrics 或维护窗口回滚，也不能使整个 M4 标记为接受。
- 当前停止位置：M4-C 等待聊天中的详细结果报告和用户共同验收；Rust Worker 保持
  停止，Python Server/Worker 保持原状。
- 下一项允许执行的工作：交付并审阅 M4-C 报告。若用户接受，只能开始讨论 M4-D
  精确维护窗口、预检、stop/start 和回滚命令；未获得单独明确授权前不得停止 Python
  Worker 或运行 `--resource-api-only`。

### 2026-10-21：M4-C 宿主机只读 GPU 冒烟接受

- 结果：用户审阅双 A100 逐字段对比、构建与证据身份、无效尝试恢复链、服务隔离结果
  和 M4-C 非正式集成边界后确认无问题；M4-C 由 `ready_for_review` 更新为
  `accepted`。
- 接受范围：生产 NVML collector 能在 90 宿主机准确读取两张 A100 的 index、UUID、
  名称、显存和 driver，并与同一时点的 `nvidia-smi` 一致；无效证据继续保持
  `invalidated`，不提升为结论。
- 明确非结论：M4-C 不证明 resource-api-only 已与真实 Server 集成，也不证明在线
  Worker API、metrics、maintenance 保持、服务切换或回滚；整个 M4 仍须通过 M4-D
  才能接受。
- 当前停止位置：Rust Worker 已停止，`20150/20151` 无监听，Python Server/Worker
  保持健康；M4-D 尚未获得执行授权。
- 下一项允许执行的工作：只讨论并冻结 M4-D 的精确维护窗口、预检、Python Worker
  stop/start、resource-api-only 启停、验证与回滚步骤。讨论通过后仍须由用户单独明确
  授权实际维护操作。

### 2026-10-21：M4-D.0 只读预检通过

- 结果：M4-D.0 状态为 `passed`。本阶段只验证正式维护集成的前置条件，没有停止或
  启动任何服务，也没有向 Server 写入状态；M4-D 本身仍为未执行、未授权。
- 源码与锁文件：分支 `codex/rust-worker` 的 HEAD 与 origin 均为
  `fb6412611c5ebd371e7848baea8f8fdccec9fae0`，工作树干净；`Cargo.lock`
  SHA-256 保持
  `ad5fabd70e55fcbee197c3a644b8acf530ba943ca385c9344e7e6cfb06cb19c3`。
- Server 与身份：真实 Server 为 v2.2.3、commit `1cfcbbf`；本地持久化 Worker
  identity 为 ID 2、UUID `f38b7c2c-90f7-4a76-a2c5-dfe1ff63fea0`、名称
  `rust-m3d-r760xa`。Cluster registration token 文件保持不存在；per-Worker token
  文件权限为 `0600`，只在内存中用于认证只读 GET，没有打印、复制到证据或写入 Git。
- 控制面：认证 `GET /v2/workers?me=true` 只返回目标 Worker，maintenance 为 true，
  当前 Server 记录仍是 M3-D control-plane-only 的 `gpu_count=0` 和空
  `metrics_port`。目标 Worker 的 ModelInstance 与 ModelFile 数量均为 0。
- 服务隔离：Server、Python Worker health 和 Python metrics 均为 HTTP 200；
  `gpustack` 与 `gpustack-worker` 容器继续运行。精确 `gpustack-rs` 进程数为 0，
  `20150/20151` 监听数均为 0。
- GPU 与主机：两张 `NVIDIA A100 80GB PCIe` 的 UUID 分别为
  `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3` 和
  `GPU-b1f89e65-e9c4-26f5-a306-8a520df07708`；两卡显存占用和利用率均为 0，
  没有 compute process。模型根目录
  `/home/wujiaxing2/flowscale-system-validation/models` 可 canonicalize；接口
  `eno8403` 为 UP，地址为 `10.213.80.90/20`。
- 有效证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d0-preflight-fb641261-retry-2`
  为 `0700`，文件为 `0600`。`gates.txt` SHA-256 为
  `021d4821f08736ab9cc264c897128aad5652252633f95aece416f771e21c7142`，
  `result.txt` 为
  `a59452548d4f0f6bfb001780082a5786c30c2077cd68cd2e4a9d6854a3ca5738`，
  `gpu-baseline.csv` 为
  `36d92ef6cf851b1ec44b755a4c78298e6b8f6ea6e333954fc5edeee122049c4e`，
  `worker-me-summary.json` 为
  `5b1b3f42135961c849b52cbf5a916def6c9fa0f64fadcd1356c9709f0e8b4e8a`，
  `container-baseline.txt` 为
  `d89be5d2a7c98162562d899f41a4a826fff443d953fd774af54b130b379d05a7`。
- 安全检查：证据中未发现真实 token 值或 Authorization header，临时认证配置已删除；
  预检仅执行 health、version、Worker/ModelInstance/ModelFile 查询和宿主机只读命令。
- 无效尝试：`m4d0-preflight-fb641261/` 使用了错误的 `/v2/version` 路径，在收到
  404 后即停止；`m4d0-preflight-fb641261-retry-1/` 将 `pgrep` 的正常“零进程”退出码
  与 `pipefail` 组合误判为失败。两目录均写入 `INVALIDATED.txt`，不得作为通过证据；
  两次尝试都没有改变 Server、Worker、容器、端口或 GPU 状态。
- 二进制边界：当前构建产物 SHA-256 为
  `fa645ae457c656039e2a75fbf28cce96888e7503de15d4007946a7fde09b3ece`，
  内嵌 M4-C commit `c76fa3903b3b`，不是当前文档 HEAD。正式 M4-D 必须在最终干净
  HEAD 上重新离线构建并重新记录 binary identity，随后进行即时复检，不能把本次已有
  binary 当作正式维护集成产物。
- 当前停止位置：Python Server/Worker 保持运行，Rust Worker 保持停止，
  `20150/20151` 空闲。M4-D 没有因预检通过而自动获得授权。
- 下一项允许执行的工作：讨论并冻结最终构建、即时复检、精确
  `gpustack-worker` stop/start、resource-api-only 启停、在线 API/metrics、Server 双
  A100 上报、失败恢复和结束复核命令。实际执行须由用户另行明确批准。

### 2026-10-21：M4-D 正式集成尝试 1 失败并完成恢复

- 结果：状态为 `failed`，不是 `invalidated`。用户明确授权维护后，脚本通过最终预检，
  只停止 `gpustack-worker`，并以保留的 Worker ID 2 成功启动 resource-api-only；
  Rust 绑定 `20150/20151`、恢复持久化身份、枚举两张 GPU，heartbeat、status、
  full sync 和三资源 watch 均成功。在线 API 的 `/version` 身份门禁随后发现
  `git_commit="unknown"`，因此在进入 190 秒观察前停止。
- 失败原因：`GPUSTACK_GIT_COMMIT` 和 `GPUSTACK_BUILD_TARGET` 只由
  `gpustack-cli/build.rs` 注入 CLI package。Cargo build-script 环境变量不会传递给
  依赖 package，`gpustack-worker` 中的 `option_env!` 因而退回 `unknown`。CLI
  `version` 正确报告 `a80922abd0ed`，但 Worker HTTP `/version` 没有获得同一身份。
- 恢复结果：退出 trap 向 Rust 发送 SIGINT，Rust 摘要报告 Worker ID 2、同一 UUID、
  两张 GPU、四个控制面健康位为 true、重连次数 0 和 `shutdown_signal=interrupt`；
  随后恢复原 `gpustack-worker`。复核 Server、Python Worker health 和 Python metrics
  均为 HTTP 200，Rust 进程为 0，`20150/20151` 无监听。独立 480 秒 watchdog 观察到
  主流程已完成，没有触发第二次恢复。
- 失败证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d-formal-a80922ab`
  为 `0700`，文件为 `0600`。`FAILED.txt` SHA-256 为
  `f1c1ea6fc72edf73d40e9cd5fffdd4f72351d8a333b9afbc4f9190b44ef0b443`，
  `run-summary.json` 为
  `4cf99582bfa9f5a7821a5d818e03e819aad5258cddf4064c40fffc8f6c67766b`，
  `cleanup-result.txt` 为
  `281d5755036ccfa2e330ebc1b389ce5026be6ae3f6949e75659286fef8c513cf`。
- 修复：为 `gpustack-worker` 增加自身 build script，并在 Worker API 中使用强制存在的
  package build identity；新增测试验证 HTTP version 使用 Worker package 的 commit、
  target 和固定 Server baseline。关键注释说明 build-script 变量的 package 作用域，
  没有增加逐行或历史叙述注释。
- 修复验证：Rust 1.99.1 下 fmt、全 workspace/all targets/all features Clippy
  `-D warnings`、全部 63 项测试、locked/offline build 和 diff check 均通过；其中
  `gpustack-worker` 从 44 项增加到 45 项。修复尚未获得第二次真实维护集成证据，
  不能据此把 M4-D 标记为通过。
- 当前停止位置：Python Server/Worker 已恢复，Rust Worker 已停止，修复待提交；
  M4-D 仍为未接受。
- 下一项允许执行的工作：提交并推送修复，从新的干净 HEAD 生成新二进制和证据目录；
  再次停止 Python Worker 前确认维护授权仍适用于重试。

### 2026-10-21：M4-D 正式集成重试通过并待审阅

- 结果：状态为 `ready_for_review`。用户单独授权第二次维护后，修复后的
  resource-api-only 在真实 v2.2.3 Server 上持续运行 231 秒，全部冻结门禁和独立结束
  复核通过；M4-D 和整个 M4 尚待聊天中的详细报告与用户共同验收，暂不标记
  `accepted`。
- 输入身份：源码与 origin 均为
  `a3283b665a63f7cd46e1f0c5d270cbd42f05be95`，工作树干净；CLI/Worker 二进制
  SHA-256 为
  `b8695eab4aecd38e98c1dc99e292a5e688738fd2a067667376361e4c533a7468`，
  内嵌 commit `a3283b665a63`；`Cargo.lock` SHA-256 为
  `ad5fabd70e55fcbee197c3a644b8acf530ba943ca385c9344e7e6cfb06cb19c3`。
- 服务切换：最终预检通过后只停止容器 `gpustack-worker`，Server 始终为 HTTP 200，
  Python `10150/10151` 停止后才启动 Rust。独立 480 秒 watchdog 与退出 trap 同时
  生效；正式流程完成后 watchdog 未触发兜底恢复。
- Worker API：宿主机和 Server 容器到 Rust `/healthz` 均为 200；`/readyz` 按设计为
  503；修复后的 `/version` 返回 `a3283b665a63` 和固定 Server baseline。无凭据
  `/token-auth` 为 401，per-Worker token 为 200；模型目录 exists、`config.json` 和
  权重大小接口均为 200，Qwen-7B 固定权重结果为 `15442677288` bytes；含 `..` 的路径
  为 400，根目录外路径为 403。日志 options 为 200、缺失 serve log 为 404；只读配置
  为 200 且无 secret/Docker socket，PUT 为 405。
- 资源与 metrics：Server 三次快照均保持 Worker ID 2、name/UUID 不变、maintenance
  true、`metrics_port=20151`、两张 A100 的固定 UUID、名称、`85899345920` bytes 显存、
  compute capability 8.0 和 6912 cores。heartbeat 依次为
  `13:00:47Z`、`13:01:48Z`、`13:03:48Z`。最终 metrics 同时证明 mode、ready=0、
  Server connected、heartbeat/status success 和三资源 watch connected。
- 隔离与状态：运行前、运行中和恢复后两张 GPU 的显存占用与利用率均为 0，没有
  compute process；目标 Worker 的 ModelInstance 和 ModelFile 始终为 0；容器 ID/name/
  image 的前中后 diff 均为空，没有创建 Docker/vLLM workload。Rust SIGINT 摘要报告
  heartbeat、status、full sync、watch 均成功，重连次数为 0。
- 恢复：Rust 优雅停止后 `gpustack-rs` 进程为 0，`20150/20151` 无监听；原
  `gpustack-worker` 以相同 container ID、image 和 `unless-stopped` policy 恢复运行。
  Server、Python Worker health 和 Python metrics 均为 200；恢复后两张 GPU 仍为空闲。
- 证据安全：证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d-formal-a3283b66-retry-1`
  为 `0700`，全部文件为 `0600`，完整 manifest 校验通过；真实 per-Worker token 和
  Authorization/X-API-Key header 扫描均未命中。
- 关键证据哈希：`integration-result.txt` 为
  `6a5356cb01688b4e91cda78d13b6b45ae96cd1616a9c328250e0bac389fbb137`，
  `run-summary.json` 为
  `4cf99582bfa9f5a7821a5d818e03e819aad5258cddf4064c40fffc8f6c67766b`，
  `worker-final.json` 为
  `9ecbde4bc4cedcb23c8e45f69efc7607fc84669c284a26822f22eed4e279aed0`，
  `metrics-final.prom` 为
  `83a5857cd0d476d4dfb56bd4dc1ae1510ea646a882f240ab9799732da6d01371`，
  `final-isolation.txt` 为
  `aab26c52c0cc7f9ff1051ec0b33134d60935b61b266b26f45d477354ca341a69`。
- 当前停止位置：Python Server/Worker 已恢复，Rust Worker 已停止，`20150/20151`
  空闲；M4-D 等待详细报告和用户审阅。
- 下一项允许执行的工作：直接交付 M4-D 详细实现与验证报告。用户接受后记录
  M4-D/M4 `accepted`，再讨论下一里程碑；不得把本结果解释为 Docker/vLLM 或模型推理
  能力已经实现。

### 2026-10-21：M4-D.1 文件系统空间语义修正待审阅

- 触发原因：M4-D 审阅时，Web 节点列表中 Rust Worker 的磁盘为 5%，Python Worker
  为 56%。UI 代码固定查找 `mount_point == "/"` 并显示 `used / total` 的四舍五入
  百分比。M4-D 保存的 Rust 根挂载快照为 `4.891248%`，Python Worker 当前根挂载
  metrics 为 `55.7049%`，两者与页面精确对应。
- 解释边界：Rust 作为宿主机进程时，`/` 是 15 TB 的系统逻辑卷；Python Worker
  容器中的 `/` 是位于 `/dev/sda1` 上的 Docker overlay。该差异来自第一阶段冻结的
  部署方式和 Linux mount namespace，不把宿主机 `/var` 或数据盘伪装成 `/`。未来
  Rust Worker 容器化后再按相同容器挂载验证展示一致性。
- 发现的兼容缺陷：Rust 原实现把 sysinfo 的 `available_space` 同时填入 `free` 和
  `available`，并用 `total - available` 计算 `used`；这会把 ext4 为特权用户保留的
  空间计为已用，与 Python/Fastfetch 的 `free`、`available` 和 `used` 语义不一致。
  因此旧 M4-D 文件系统数值不能作为字段兼容性通过证据。
- 修正：Unix 平台通过安全的 `rustix::fs::statvfs` 分别读取 `f_bfree` 和
  `f_bavail`，按 `used = total - free` 生成四个容量字段；零 block size 或无法查询的
  异常挂载点保留 sysinfo 回退，避免单个失效 overlay 路径阻断整次资源采集。`rustix`
  已存在于冻结锁文件中，本次仅将同一版本提升为 Worker 的直接 `fs` 依赖，没有升级
  或下载依赖。
- 回归验证：新增预留块语义和失败回退两项测试；`gpustack-worker` 47 项、全 workspace
  65 项测试全部通过，fmt、全 workspace/all targets/all features Clippy
  `-D warnings`、locked/offline build 和 diff check 均通过。
- 实现身份：代码提交为
  `ad4ebfa39234de22690f8a28ee79b273eb3acc7d`；更新后的 `Cargo.lock` SHA-256 为
  `09d6abfb78214378deeb274ba6dc0f1e0b71e994759f6c13e2bfc7f30308849e`。
- 隔离：本次只修改、编译和测试 90 主工作树，没有启动 Rust Worker、停止容器、调用
  Server 写接口或使用 GPU。现有 Python Server/Worker 不属于本次变更对象。
- 结果：M4-D.1 状态为 `ready_for_review`。原 M4-D 的身份、API、GPU、控制面、隔离和
  恢复证据继续有效，但文件系统字段门禁被本次发现阻止；在新二进制完成一次在线资源
  快照复核前，M4-D 和整个 M4 都不得标记 `accepted`。
- 当前停止位置：实现和离线验证完成，等待详细报告与用户审阅；Rust Worker 保持停止。
- 下一项允许执行的工作：提交并推送该修正。用户接受离线实现后，单独讨论最小维护
  复核；再次停止 `gpustack-worker` 或启动 Rust Worker 仍须新的明确维护授权。

### 2026-10-21：M4-D.2 文件系统在线复核只读预检通过

- 结果：只读预检状态为 `passed`，M4-D.2 在线运行尚未执行。源码、HEAD 与 origin
  均为治理检查点 `91cf21df79225e4d7b11dacf60c72c20fd5bd387`，工作树干净；从该
  HEAD locked/offline 重建的 binary 内嵌 commit 为 `91cf21df7922`，SHA-256 为
  `27604b4f9e47bd274a2356bde32368c0f835aae34ef5507829167b018f9a47c0`。
- 身份与任务隔离：per-Worker 身份仍唯一映射到 Worker ID 2
  `rust-m3d-r760xa`，maintenance 为 true；目标 Worker 的 ModelInstance 和
  ModelFile 数量均为 0。token 文件保持普通文件、单硬链接和 `0600`，只通过 curl
  标准输入构造内存配置，未进入参数、输出或证据。
- 服务与设备：Server、Python Worker health 和 Python metrics 均为 HTTP 200；Rust
  进程为 0，`20150/20151` 无监听；`gpustack` 与 `gpustack-worker` 容器继续运行。
  两张 A100 的显存占用和利用率均为 0，没有 compute process。
- 文件系统基线：同一时点宿主机 `/` 的 total、used、free、available 分别为
  `15590638252032`、`127894986752`、`15462743265280`、`14828061691904`
  bytes；新口径利用率为 `0.820331950%`，UI 四舍五入预期为 `1%`。
- 有效证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d2-filesystem-preflight-91cf21df`
  为 `0700`，文件为 `0600`；`result.txt` SHA-256 为
  `11f9af98a6bd8dc7d7ee17c3abdcb1b4a4e6123f3b1cf1a88a9dfde66e557e23`，
  `build-identity.txt` 为
  `3a0aa8ffadfbdee5dd7fa59d8d6533e16dcd8e4ab4172407e3232f14ac3c01aa`，
  `root-statvfs.txt` 为
  `b34c2921940bc69d2cadcb6b2efebf4e14bb741e0af6e78a58a757bc360f26b6`；
  header/secret marker 扫描为 0。
- 安全边界：本次只重建二进制并执行只读查询，没有启动 Rust Worker、停止或重启
  Python Worker、调用 Server 写接口、创建容器或使用 GPU。
- 当前停止位置：M4-D.2 已通过启动前门禁，Rust Worker 仍停止；M4-D/M4 仍未接受。
- 下一项允许执行的工作：用户明确授权后，短时启动 maintenance
  `resource-api-only`，捕获 Server 根挂载快照与 Rust metrics，并与同一时点
  `statvfs/df` 比较后优雅停止。未经授权不得启动 Rust Worker；若选择再次停止
  `gpustack-worker`，还须明确包含该操作的维护授权。

### 2026-10-21：M4-D.2 文件系统语义在线复核通过并待审阅

- 结果：状态为 `ready_for_review`。在 Python Worker 保持运行的前提下，短时启动
  maintenance `resource-api-only`，成功捕获 Server Worker 快照、Rust metrics 与同一
  时点宿主机 `df/statvfs` 结果，随后优雅停止 Rust Worker。M4-D.1、M4-D 和整个 M4
  仍等待聊天中的详细报告与用户共同验收，暂不标记 `accepted`。
- 输入身份：正式运行源码与 origin 均为
  `f6faa63e9c03dba91f25b14f10fa1a4eeb53a52c`，工作树干净；locked/offline 重建
  binary 内嵌 commit `f6faa63e9c03`，SHA-256 为
  `00de77e7943a0a1a6396ec4ab98d91f4394e291c23e11b38212083bbdaa37a15`；
  `Cargo.lock` SHA-256 为
  `09d6abfb78214378deeb274ba6dc0f1e0b71e994759f6c13e2bfc7f30308849e`。
  文件系统语义修正对应代码提交
  `ad4ebfa39234de22690f8a28ee79b273eb3acc7d`。
- 在线资源结果：Server 根挂载的 total、used、free、available 分别为
  `15590638252032`、`127895011328`、`15462743240704`、
  `14828061667328` bytes，满足 `total = used + free`；利用率为
  `0.820332107%`，Web UI 按现有显示逻辑四舍五入为 `1%`。同一时点宿主机值仅有
  `12288` bytes 的采样期间写入差，Rust metrics 的 total 与 used 也与宿主机采样一致。
- 差异结论：Rust Worker 的根挂载继续表示宿主机 15 TB 逻辑卷，因此修正后的页面值
  应为约 `1%`；Python Worker 容器的 `/` 是 Docker overlay，页面约 `56%`。本次修正
  对齐的是 `free`、`available`、`used` 字段语义，不跨 mount namespace 伪造相同容量。
- 控制面：Worker ID 2、名称 `rust-m3d-r760xa` 和既有 UUID 均从持久化身份恢复；两张
  A100 被正常枚举，heartbeat、status、full sync 和 watch 均成功，重连次数为 0。
  运行期间目标 Worker 的 ModelInstance 与 ModelFile 数量均为 0，没有调度或模型工作负载。
- 共存与隔离：本次没有停止或重启 Python Worker；Rust 运行期间 Server、Python Worker
  health 和 Python metrics 均为 HTTP 200。容器 ID/name/image 前后 diff 为空，没有创建
  Docker/vLLM 容器；两张 A100 前后均为 0 MiB、0%，没有 compute process。
- 结束状态：Rust 收到 SIGINT 后优雅停止，`gpustack-rs` 进程为 0，`20150/20151`
  无监听；Server、Python Worker health 和 Python metrics 继续为 HTTP 200。
- 凭据边界：注册 bootstrap token 文件当前不存在；正式运行使用
  `data_dir/managed/worker-token` 中权限为 `0600` 的持久化 per-Worker 凭据，运行事件
  报告 `identity_source=persisted`。真实 token 值和 Authorization/X-API-Key header
  对正式证据目录的扫描均为 0 命中。
- 有效证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d2-filesystem-online-f6faa63e-retry-2`
  为 `0700`，全部文件为 `0600`，完整 `SHA256SUMS` 校验通过。`result.txt` SHA-256 为
  `52c149afda586f1530405dc770fd68c88d58c72acc228b0f9a53f7e9d893d2d9`，
  `filesystem-comparison.txt` 为
  `f5d84ef2fcc937333148536b9b8c654feaa553eb43a9f492ca8ecbde9a722697`，
  `worker-online.json` 为
  `8f4600bff21159956040f192b0a047b9e1eee331bcc1de7743652c33a45b4f0e`，
  `rust-metrics.prom` 为
  `ab051f29fc028679879936ed0338b85b2f9c84f9985a96353046f2413c2ee01f`，
  `final-isolation.txt` 为
  `7fa837729a8fbc05865092f526f5d494f3502b1d3bbddd7231f716ad778d58f7`。
- 无效尝试：首次脚本错误轮询 `127.0.0.1`，而 Rust 仅绑定
  `10.213.80.90`；第二次脚本把顶层 `metrics_port` 错写成
  `status.metrics_port`。两次均在 Rust 成功启动并优雅停止后留下
  `INVALIDATED.txt`，Server/Python 服务保持 200 且没有残留进程或端口；这些目录只用于
  说明测试工具错误，不作为正式通过证据。
- 当前停止位置：Python Server/Worker 正常运行，Rust Worker 已停止，`20150/20151`
  空闲；M4-D.2、M4-D.1、M4-D 与 M4 等待详细报告和用户审阅。
- 下一项允许执行的工作：直接交付本次实现与验证报告。用户接受后记录
  M4-D.1、M4-D.2、M4-D 和 M4 为 `accepted`，再讨论下一里程碑；不得把本次结果解释为
  Docker/vLLM 或模型推理能力已经实现。

### 2026-10-21：M4-D 文件系统闭环与 M4 正式接受

- 结果：用户审阅 M4-D.1 文件系统语义修正、M4-D.2 在线复核、正式证据和服务隔离
  报告后确认无问题；M4-D.1、M4-D.2、M4-D 与整个 M4 均由
  `ready_for_review` 更新为 `accepted`，M4 阶段完成。
- 接受范围：Rust Worker 已通过固定 v2.2.3 Server 的 maintenance
  resource-api-only 集成，包含双 A100 资源上报、Worker API、per-Worker token 认证、
  文件/日志/配置读取、Prometheus metrics、控制面保活、路径与脱敏边界以及 Python
  Worker 回滚。根文件系统的 `free`、`available` 和 `used = total - free` 已与 Linux
  `statvfs` 语义对齐，并由 Server、metrics 与宿主机同点采样交叉验证。
- 接受证据：主要 M4-D 正式证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d-formal-a3283b66-retry-1`；
  文件系统闭环证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m4d2-filesystem-online-f6faa63e-retry-2`。
  文件系统修正代码提交为
  `ad4ebfa39234de22690f8a28ee79b273eb3acc7d`，在线复核记录提交为
  `61c760a07c73975b3182604e557106d6c488bf94`；无效和失败尝试继续保持原状态，
  不提升为接受证据。
- 明确非结论：M4 没有实现或验证 Docker workload、vLLM 模型启动、Lab 推理、Managed
  ModelInstance 状态推进、跨 Worker 分布式推理或 Rust Worker 容器化；M4 的接受不授权
  任何新的维护窗口、停止 Python Worker、创建容器或使用 GPU。
- 当前停止位置：Python Server/Worker 正常运行，Rust Worker 已停止，`20150/20151`
  空闲；远端分支和 origin 同步，工作树干净。
- 下一项允许执行的工作：进入 M5 Docker runtime 与 Lab 的设计讨论，细化 Docker
  原语、所有权标签、WorkloadSpec、vLLM builder、本地状态、CLI、健康、日志与清理门禁。
  设计经用户冻结后才能开始离线实现；真实 Docker/vLLM/GPU 验证仍须单独维护授权。

### 2026-10-21：M5 Lab 与 Managed 核心边界确认

- 结果：用户确认继续采用既有 D019、D020、D021 与 D038；M5 保留
  `worker lab`，但它只是共享生产 runtime 的薄适配层，不发展为第二套模型管理或生产
  控制面。该核心边界状态为 `accepted`，没有修改 M4 结论。
- CLI 边界：`worker lab deploy` 直接驱动隔离的本地期望状态，用于演示和诊断 Rust
  Worker 的 Docker/vLLM 执行能力；`model deploy` 必须调用 Server API，由 Server
  创建 Model/ModelInstance/ModelFile 并保持期望状态权威。两种命令不得自动回退或
  静默切换模式，Lab 推理继续使用显式 `worker lab infer`。
- 复用约束：Lab 与 Managed 必须共用模型路径校验、分片解析、WorkloadSpec、planner、
  Docker runtime、日志、健康检查和清理原语。Lab 只增加本地状态 adapter、`mode=lab`
  所有权标签及 CLI 参数转换；不注册 Server、不使用 Worker/user token、不创建
  Server 数据库记录或 gateway route。
- 证据边界：M5 Lab 证据只证明 runtime 的 diagnostic/smoke 能力；M6 仍须通过
  `model deploy`、完整 ModelFile/ModelInstance 状态链和 Managed 推理单独验收。Lab
  成功不得提升为 Managed 兼容结论。
- 当前停止位置：M5 的 Lab/Managed 角色、共享实现原则和 CLI 分流已确认，具体
  Docker/runtime 契约与实现分段尚未冻结，也尚未开始编码。
- 下一项允许执行的工作：继续讨论并冻结 M5 的 WorkloadSpec、所有权标签、Runner/vLLM
  参数、GPU/端口/路径分配、本地状态、CLI 行为、健康与日志、幂等清理以及离线和真实
  Docker 验收门禁。当前确认不授权创建容器、停止 Python Worker 或使用 GPU。

### 2026-10-21：M5-A Docker runtime 与 Lab 契约接受

- 结果：用户审阅并接受 M5 Docker/runtime 详细设计；M5-A 状态为 `accepted`，允许
  进入 M5-B 离线 runtime 实现，但没有授予任何真实 Docker、GPU 或服务切换权限。
- 冻结架构：Lab 与 Managed 共用 `WorkloadSpecV1`、planner、reconciler、Docker
  runtime、健康、日志和清理，只保留不同的 desired-state adapter 与状态回写目标。
  Rust 通过 Docker Engine API 原生实现 R1 子集，不依赖 Python runtime 或调用
  `docker` CLI。
- 工作负载契约：normalized spec 使用规范化 JSON SHA-256；所有容器带 Rust、schema、
  mode、local owner、component、deployment 和 spec hash 标签。每次 stop/remove/
  cleanup 前重新验证完整 tuple，任何 Python、Managed、未知或冲突资源均不得修改。
- Lab 契约：单 GPU、tensor parallel size 1、loopback `127.0.0.1`、自动端口范围
  `42000-42063`。同名同 spec 幂等，同名异 spec 拒绝；Docker running 不等于就绪，
  `/v1/models` 必须包含 served model 才进入 RUNNING；失败保留现场，stop 不删除，
  cleanup 默认 dry-run。
- Runner 安全基线：使用 M1 固定 digest 和 `pull=never`，host network、10 GiB shm、
  NVIDIA DeviceRequest、只读模型 mount、独立 cache、restart policy `no`、
  `no-new-privileges`，默认非 privileged。若真实 smoke 证明需要放宽，必须作为设计
  修订先讨论，不能在实现或测试中静默改变。
- 只读 oracle：固定 Python Server/Worker commit
  `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365` 的 vLLM 路径使用 `vllm serve`、host
  network、无 Docker restart 和 `/v1/models` 健康判定；固定 Runner digest
  `sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`
  的 entrypoint 为 `tini --`。Python `gpustack-runtime 0.2.1` 和
  `gpustack-runner 0.1.27.post4` 只作为 oracle，不成为 Rust 依赖。
- 分段门禁：M5-B 是 fake/mock Docker runtime 离线实现；M5-C 是 Lab adapter/CLI
  离线实现；M5-D 需另行授权无 GPU Docker 集成；M5-E 需单独维护窗口完成 Qwen-7B
  单 GPU smoke 并恢复 Python Worker。M5-D 不能替代 M5-E，Lab smoke 不能替代 M6
  Managed 验收。
- 本次安全边界：只进行源码、安装包和 image metadata 的只读检查以及治理文档更新，
  没有连接 Docker socket 执行变更、创建或删除 container、停止 Python Worker、
  使用 GPU、加载模型或调用 Server 写接口。
- 当前停止位置：M5-A 契约已经冻结，M5 尚未开始代码实现；现有 Python Server/Worker
  保持原运行状态，Rust Worker 停止。
- 下一项允许执行的工作：进入 M5-B，先审计 Rust Docker client 的准确版本、feature、
  transitive dependency、Rust 1.99.1/MSRV 和 90 主机 Cargo cache/offline 可用性；
  审计通过后只实现 fake/mock 可验证的 runtime 基础。真实 Docker 仍未授权。

### 2026-10-22：M5-B Docker runtime 离线实现

- 结果：M5-B 状态为 `ready_for_review`。代码检查点
  `fbaf1a0426c02b82028aa1b836d42ea0138340cd` 实现 `WorkloadSpecV1`、规范化
  SHA-256、完整所有权标签核验、受控 vLLM command/container plan，以及可替换的
  Docker Engine API runtime 边界；尚未进入 M5-C。
- 依赖审计：独立 scratch crate 固定 `bollard 0.21.1`，关闭 default features 并只启用
  `pipe`，同时固定 `sha2 0.10.9`。Rust 1.99.1 的 online check、完整 offline
  metadata 和 clean target locked/offline check 均通过；可选 feature 图未启用 TLS、
  SSH、BuildKit 或 websocket。实际 workspace `Cargo.lock` SHA-256 为
  `fff13ee7507e6dc5874fad87931e5a5c4da98782ca8c6c9fa3dd825108799afe`。
- runtime 实现：`gpustack-runtime::docker` 定义 daemon/image/container/log 类型和
  object-safe `ContainerRuntime`，并用 Bollard 映射 ping/version、image inspect、
  label-filtered list、create/start/inspect/stop/remove 和 stdout/stderr log stream。
  create body 在发出请求前验证必要字段和绝对 mount，并显式映射 host network、bind
  mounts、NVIDIA DeviceRequest、restart `no`、非 privileged、security options、shm
  与 stop timeout。
- workload 实现：`gpustack-worker::workload` 只允许 M5 单 GPU 和 TP=1，要求稳定 NVIDIA
  UUID 与不可变 image digest，区分 Lab/Managed 标签和 bind address，固定模型只读、
  cache 可写、10 GiB shm、`no-new-privileges` 与 vLLM 健康契约。受保护的 endpoint、
  并行度、模型、cache、TLS 与认证参数不能通过 extra args 覆盖。
- 身份不变量：spec hash 对显式版本化、确定性排序后的结构计算，并排除 hash 自身；
  hash 随端口等身份输入变化。危险操作的共享前置检查要求实际容器逐项匹配 implementation、
  schema、mode、owner、component、deployment 和 spec hash，名称或本地记录不能替代标签。
- 自动化：`cargo fmt --all --check`、全 workspace/all-targets/all-features 的离线 locked
  Clippy（`-D warnings`）、78 个测试和 release build 全部通过；本阶段新增 13 个测试，
  覆盖 Docker 请求映射、日志、失败关闭、hash、命令、参数保护、所有权和安全默认值。
  仓库级 `make lint` 已尝试，但 90 未安装 `uv`，在启动 pre-commit 前以 127 退出且没有
  修改文件；因此本检查点不宣称 Python/pre-commit 全仓 lint 已通过。
- 注释审阅：只保留 3 条解释可替换 I/O 边界、完整标签核验和 hash 自排除原因的关键注释；
  没有逐字段、逐行或修改历史式注释。
- 安全边界：没有连接真实 Docker socket、创建或删除 container、停止 Python Worker、
  使用 GPU、加载 Runner/模型或调用 Server 写接口。M5-D/M5-E 授权边界保持不变。
- 隔离复核：Server `/healthz`、Python Worker `/healthz` 与 metrics 均返回 200；
  `gpustack-rs` 进程为 0，`20150/20151` 仍无监听。
- 当前停止位置：M5-B 等待详细实现报告和用户共同验收；D072 同为
  `ready_for_review`。用户接受前不得实现 M5-C。

### 2026-10-22：M5-B Docker runtime 离线实现接受

- 结果：用户审阅 M5-B 的依赖、runtime、workload planner、所有权、测试、隔离与限制
  详细报告后确认无问题；M5-B 与 D072 由 `ready_for_review` 更新为 `accepted`。
- 接受证据：代码检查点为 `fbaf1a0426c02b82028aa1b836d42ea0138340cd`，接受前
  治理 HEAD 为 `fc0b5408093efe39cddb60f567e9520670fd8730`，`Cargo.lock`
  SHA-256 为 `fff13ee7507e6dc5874fad87931e5a5c4da98782ca8c6c9fa3dd825108799afe`；
  78 个测试、离线 locked Clippy 和 release build 结果继续作为本阶段证据。
- 接受范围：M5-B 只证明 `WorkloadSpecV1`、Docker API 类型与调用边界、vLLM container
  plan、规范化 hash 和所有权失败关闭的离线正确性。没有把编译通过提升为真实 Docker、
  Runner、模型健康、推理或 Managed 兼容证据。
- 漂移审计：目标、v2.2.3 Server、单 GPU M5 范围、固定 Runner、Lab/Managed 分离、
  完整所有权标签和分段授权均未改变；结论为 `aligned`。
- 当前停止位置：M5-B 已接受，M5-C 尚未开始。Python Server/Worker 保持运行，Rust
  Worker 停止。
- 下一项允许执行的工作：进入 M5-C Lab adapter 与 CLI 的 fake/mock 离线实现；不得
  连接真实 Docker socket、创建或删除 container、停止 Python Worker、访问 GPU 或
  运行模型。

### 2026-10-22：M5-C Lab adapter 与 CLI 离线实现

- 结果：M5-C 状态为 `ready_for_review`。代码检查点
  `4cfd7d86af0eff7b36ac615266a7d3a7c98ac7f6` 实现隔离的 Lab 本地状态、完整
  CLI、可注入协调服务与失败关闭的资源操作；尚未进入 M5-D，也未把离线结果提升为
  真实 Docker、vLLM 或 GPU 证据。
- 状态与协调：`data_dir/lab` 使用 0700 目录、0600 文件、非阻塞排他锁和
  temp/fsync/rename 原子持久化 owner、deployment 与 cache；持久化
  `WorkloadSpecV1` 每次读取均重算 hash 并核验完整身份标签。Lab 在同一 data dir
  检测到 Managed lock 时拒绝 deploy，同名同 spec 幂等恢复，同名异 spec 冲突。
- 资源与运行边界：模型路径 canonicalize 后必须位于配置根目录，镜像必须是本地存在的
  Linux amd64 不可变 digest，GPU 只接受稳定 UUID/index 且在新建或重启前不得存在
  compute process，端口只绑定 `127.0.0.1` 并在 `42000-42063` 分配。HTTP 客户端显式
  禁用环境代理，健康只在 `/v1/models` 出现期望模型后进入 `RUNNING`。
- CLI 与安全行为：实现 `worker lab deploy|list|status|logs|infer|stop|remove|cleanup`；
  vLLM 参数经过结构化白名单和共享 workload builder，日志支持增量 follow，推理只访问
  owned loopback deployment。remove 仅允许 `STOPPED/FAILED`，cleanup 默认 dry-run，
  执行需要 `--execute --yes`；stop/remove/cleanup 均重新核验实际 Docker 标签，未知、
  冲突、运行中或缺少 manifest 的资源一律阻断。
- 故障与诊断：状态机完整保存 `CREATED -> PREPARING -> STARTING -> RUNNING` 以及
  `FAILED/STOPPED`；启动失败保留容器现场，记录有界、脱敏诊断和最多 20 行日志尾部。
  Docker 404 映射为 typed not-found，用于只重建已确认缺失的 owned container。
- 自动化：最终 `cargo fmt --all -- --check`、workspace/all-targets 的 locked/offline
  check、Clippy（`-D warnings`）、release build 与 100 个测试全部通过；M5-C 新增测试
  覆盖 CLI、原子存储/权限/锁、路径逃逸、GPU/端口冲突、状态推进、幂等、所有权、
  日志/推理、失败现场和两阶段清理。`Cargo.lock` SHA-256 为
  `8f86dfe7559d710f2abb5ec950cc047b19f383738961a0c839902406041362b2`。
- 仓库门禁限制：已运行 `make lint`，但 90 主机没有 `uv`，命令在 pre-commit 启动前
  以 127 退出且未修改文件；因此不宣称 Python/pre-commit 全仓 lint 已通过。变更没有
  修改 Python 文件、数据库 schema、route、依赖服务或 generated client。
- 注释审阅：关键注释只解释可替换 I/O 边界、持久化 identity 校验、完整标签核验与
  hash 自排除原因；没有逐行复述、修改历史式或无必要注释。
- 安全边界：本阶段没有连接真实 Docker socket、执行真实 NVML/HTTP 请求、创建或删除
  container、调用 Server 写接口、停止 Python Worker、使用 GPU、加载模型或发起推理。
- 当前停止位置：M5-C 等待详细实现报告和用户共同验收。代码已推送，90 工作树在代码
  检查点后干净；M5-D/M5-E 仍未授权。
- 下一项允许执行的工作：直接交付 M5-C 详细实现与验证报告。用户接受后记录 M5-C 为
  `accepted`，再单独讨论并授权 M5-D 无 GPU Docker 集成；不得自动进入真实 Docker
  或 GPU 测试。

### 2026-10-22：M5-C Lab adapter 与 CLI 离线实现接受

- 结果：用户审阅 M5-C 的本地状态、协调服务、CLI、状态机、幂等恢复、所有权保护、
  故障诊断、测试、隔离与限制报告后确认无问题；M5-C 由 `ready_for_review` 更新为
  `accepted`。
- 接受证据：代码检查点为 `4cfd7d86af0eff7b36ac615266a7d3a7c98ac7f6`，接受前
  治理 HEAD 为 `0a4642a6bd91adebd3d45bde5b7a59ac2af080d1`，`Cargo.lock`
  SHA-256 为 `8f86dfe7559d710f2abb5ec950cc047b19f383738961a0c839902406041362b2`；
  100 个测试、locked/offline check、Clippy（`-D warnings`）、格式和 release build
  结果继续作为本阶段证据。
- 接受范围：M5-C 只接受 Lab adapter/CLI 和共享 runtime 边界的离线实现。它不证明
  Docker daemon/image/container 原语在真实环境可用，也不证明 Runner、vLLM、模型
  健康、GPU 推理或 Managed 工作流兼容。
- 漂移审计：M5 单 GPU 范围、固定 Runner、Lab/Managed 分离、loopback、完整所有权
  tuple、两阶段清理与分段授权均未改变；结论为 `aligned`。
- 当前停止位置：M5-C 已接受。Python Server/Worker 保持运行，Rust Worker 停止，
  没有本阶段创建的容器、GPU 进程或 `127.0.0.1` Lab 端口监听。
- 下一项允许执行的工作：讨论并冻结 M5-D 无 GPU Docker 集成的准确命令、临时资源、
  所有权标签、失败 trap、清理证据和停止条件；连接真实 Docker socket 或创建容器前
  仍须获得用户的单独明确授权。M5-E GPU smoke 继续需要更严格的独立维护窗口授权。

### 2026-10-22：M5-D 无 GPU Docker 集成设计冻结

- 结果：用户接受 M5-D.0/M5-D.1/M5-D.2 分段、诊断容器契约、所有权拒绝、失败清理和
  证据方案；D073–D075 状态为 `accepted`。本次接受只授权 M5-D.0 离线准备。
- M5-D.0：实现冻结 CLI 中缺失的 `worker runtime info`，抽取生产 WorkloadSpec 与诊断
  probe 共用的完整 label 校验函数，并新增不随正式 CLI 发布、默认拒绝执行的 Rust
  example probe。所有行为通过 fake/mock 和静态门禁验证，不连接 Docker socket。
- M5-D.1：另获授权后只读连接 Docker，验证 daemon/API、固定缓存 Runner identity、
  Server/Python Worker/GPU 基线和无历史 M5-D 残留；失败时不进入容器创建。
- M5-D.2：再获授权后只创建一个唯一身份、network-none、无 GPU、无 mount、无端口、
  非 privileged 且最多运行 120 秒的固定 Runner 诊断容器；通过 Rust runtime 验证完整
  生命周期、日志、正确 tuple 和错误 owner 拒绝，并只读证明现有 Python 容器不归属。
- 清理与证据：正常路径不使用 force，任何 stop/remove 前都重新核验完整 tuple；失败时
  只有 tuple 完整匹配才自动清理。证据位于 Git 外 0700/0600 目录，必须记录源码、
  Cargo.lock、二进制、Docker/image、步骤、服务和最终零残留 identity，且不保存 secret。
- 解释边界：M5-D 只证明 Docker 原语和所有权防护，不能证明 vLLM、模型、GPU 或
  Managed 兼容；M5-E/M6 验收边界不变。漂移审计结论为 `aligned`。
- 当前停止位置：M5-D 设计已冻结，尚未开始 M5-D.0 源码实现；没有连接 Docker、读取
  GPU、创建容器或改变服务。
- 下一项允许执行的工作：实施并验证 M5-D.0，交付详细实现报告。M5-D.1 的 Docker
  只读访问和 M5-D.2 的容器变更仍未授权。

### 2026-10-22：M5-D.0 Docker 集成离线准备

- 结果：M5-D.0 状态为 `ready_for_review`。代码检查点
  `0fbc8d14b1792210e52aab782f92b15bc1fd9a32` 实现产品 CLI 的
  `worker runtime info`、生产 WorkloadSpec 与诊断 probe 共用的完整 label 校验，以及
  不随正式 CLI 发布的受保护 Rust example probe；尚未进入真实 Docker 读取或变更。
- CLI 与 runtime：`worker runtime info` 从有效配置取得 Docker socket 和 CLI timeout，
  通过现有 `ContainerRuntime::daemon_info` 返回 ping、Engine/API 最低版本、OS 和架构，
  支持稳定 table/JSON 输出；连接与 daemon 错误继续映射为 runtime 退出码。
- 诊断 probe：example 要求不可变 `repository@sha256` 镜像、受限 run ID 和显式
  `--execute`。执行门禁在 runtime 初始化前失败关闭；冻结 container spec 为
  network-none、无 mount、无 GPU、无端口、无环境变量、非 privileged、
  `no-new-privileges`、restart no 和 120 秒有界 shell。
- 所有权与清理：共享校验逐项要求完整 expected tuple。probe 在每次 stop/remove 和
  失败清理前重新 inspect 并核验完整标签，名称或 container ID 不作为所有权证明；正常
  清理不使用 force，冲突、未知或 transitional 状态均失败关闭。错误 owner 拒绝、现有
  Python 容器拒绝和最终 typed not-found/零过滤残留已编码为后续集成断言。
- 自动化：`cargo fmt --all -- --check`、workspace/all-targets 的 locked/offline check、
  两组 Clippy（含 all-features，均 `-D warnings`）、release build、example release build
  和 104 个测试全部通过。首次增量 check 因传输保留时间戳复用了旧 package artifact；
  仅清理 `gpustack-worker`/`gpustack-cli` 构建产物后，完整 locked/offline 门禁重跑通过。
  `Cargo.lock` SHA-256 为
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`。
- 默认拒绝证据：只运行了 CLI help 和未携带 `--execute` 的 example；后者在连接 runtime
  前以明确错误退出。没有运行 `worker runtime info`，也没有执行带 `--execute` 的 probe。
- 仓库门禁限制：已运行 `make lint`，但 90 主机没有 `uv`，命令在 pre-commit 启动前
  退出且未修改文件；因此不宣称 Python/pre-commit 全仓 lint 已通过。变更没有修改
  Python、数据库、route、generated client 或服务配置。
- 隔离复核：Server、Python Worker health 和 metrics 均返回 200；`gpustack-rs` 进程为
  0，`20150/20151` 无监听。阶段内未访问 Docker socket、daemon/image/container API、
  NVML/GPU、模型或 Server 写接口，未停止或重启任何现有服务。
- 当前停止位置：M5-D.0 等待详细实现报告和用户共同验收。代码已推送，90 工作树在代码
  检查点后干净；M5-D.1 的 Docker 只读访问、M5-D.2 的容器变更和 M5-E 的 GPU smoke
  均未授权。
- 下一项允许执行的工作：直接交付 M5-D.0 详细实现与验证报告。用户接受后才能讨论并
  单独授权 M5-D.1 只读 Docker 预检；不得自动连接 Docker 或进入容器生命周期测试。

### 2026-10-22：M5-D.0 Docker 集成离线准备接受

- 结果：用户审阅 `worker runtime info`、共享完整 label 校验、受保护 example probe、
  生命周期不变量、失败关闭清理、测试和隔离报告后确认无问题；M5-D.0 由
  `ready_for_review` 更新为 `accepted`。
- 接受证据：代码检查点为 `0fbc8d14b1792210e52aab782f92b15bc1fd9a32`，接受前
  治理 HEAD 为 `3f02c644d5928c7ae54ae8ca697d79a483dfe115`，`Cargo.lock`
  SHA-256 为 `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`；
  104 个测试、locked/offline check、两组 Clippy、release build 和默认拒绝执行结果继续
  作为本阶段证据。
- 接受范围：M5-D.0 只接受 CLI/runtime 接线、共享所有权检查和诊断 probe 的离线实现。
  它不证明真实 daemon/image/container API、Runner、vLLM、模型、GPU 或 Managed 兼容。
- 漂移审计：M5 单 GPU 范围、固定 Runner、Lab/Managed 分离、完整 ownership tuple、
  分段授权和 M5-E/M6 解释边界均未改变；结论为 `aligned`。
- 当前停止位置：M5-D.0 已接受。Python Server/Worker 保持运行，Rust Worker 停止；
  本阶段没有连接 Docker、创建容器或产生 GPU/端口残留。
- 下一项允许执行的工作：讨论并冻结 M5-D.1 只读 Docker 预检；实际连接 Docker socket
  前仍须用户单独明确授权。M5-D.2 容器变更和 M5-E GPU smoke 均继续禁止。

### 2026-10-22：M5-D.1 只读 Docker 预检冻结与授权

- 结果：用户接受 D076，并明确授权读取真实 Docker daemon、固定 Runner image、受保护
  容器元数据和 GPU 状态；M5-D.1 状态为 `ready`，尚未产生运行结果。
- 固定输入：从干净 `codex/rust-worker` HEAD 构建 release 二进制，Docker socket 为
  `/var/run/docker.sock`，Runner 固定为 M1 的 `quay.io/gpustack/runner@sha256:` identity，
  受保护容器为 `gpustack` 和 `gpustack-worker`，GPU UUID 仍为 M1 的两张 A100。
- 允许操作：运行 `worker runtime info`，使用精确格式的 image/container 只读查询，
  检查历史 M5-D 名称/标签残留，并在前后采集 Server、Python Worker、GPU、Rust 进程和
  端口基线；证据写入 Git 外 0700/0600 目录且不得包含 secret。
- 禁止操作：不得运行带 `--execute` 的 probe，不得 pull、create、start、stop、restart、
  remove、exec、读取容器日志或完整 inspect，不得停止服务、加载模型、运行推理或调用
  Server 写接口。任何 identity、健康、残留、GPU 或隔离门禁失败均停止且不现场修复。
- 解释边界：通过只证明 Rust daemon 读取路径和 M5-D.2 环境前置条件，不证明容器生命
  周期、Runner shell、vLLM、模型、GPU 推理或 Managed 兼容；漂移审计结论为 `aligned`。
- 当前停止位置：M5-D.1 已授权但尚未执行；Python Server/Worker 保持运行。
- 下一项允许执行的工作：执行 M5-D.1 只读预检，完成后停在 `ready_for_review` 并交付
  详细报告。M5-D.2 继续未授权。

### 2026-10-22：M5-D.1 首次只读预检被 GPU 前置条件阻断

- 结果：M5-D.1 在运行 Rust daemon 查询和 Runner image inspect 前以
  `stopped_precondition` 停止，不是 Rust runtime 失败，也不是通过结果。
- 输入 identity：源码与 origin 均为
  `861c6f47032f8d09726aa11023f2f8be12212357`，release 二进制 SHA-256 为
  `cea24c586d2688e4ce740ba8b62b16af721b3b8879fc99294a53ced85435a56b`，内嵌 commit
  为 `861c6f47032f`，`Cargo.lock` SHA-256 仍为
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`。
- 阻断事实：GPU 1 `GPU-b1f89e65-e9c4-26f5-a306-8a520df07708` 在执行前占用约
  48034 MiB、利用率 100%，存在 PID 2844996、用户 `liuwang` 的
  `VLLM::EngineCore`；执行后同一进程仍存在。项目没有停止、信号或修改该进程。
- 已完成只读检查：Server、Python Worker health 和 metrics 前后均为 200；受保护容器
  identity、running 状态、started-at 和 restart count 前后完全一致；完整受限容器清单
  一致；M5-D 名称/标签残留、Rust 进程和 `20150/20151` 监听均为 0。
- 未执行操作：没有运行 `worker runtime info`，没有 inspect 固定 Runner，没有执行
  probe、pull、create/start/stop/restart/remove/exec、容器日志、服务变更、Server 写入
  或模型推理；Docker 只读访问仅限容器列表和受保护容器的精确字段。
- 证据：有效停止记录位于 Git 外
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5d1-readonly-20261022T115722+0800/`，
  目录/文件权限为 0700/0600，24 个文件，secret scan 通过；`manifest.sha256` 自身
  SHA-256 为 `dbc90643583833801418fe89704e864ce925fbd19b18a85754290c30cf0bdac5`。
- 无效尝试：此前目录 `m5d1-readonly-20261022T115635+0800/` 因在仓库根目录而不是
  `rust/` 调用 Cargo，随后读取到旧二进制，被标记为 `invalidated`；该尝试没有访问
  Docker，不能作为 M5-D.1 证据。
- 解释：空闲 GPU 是 M5-D.1 进入 daemon/image 查询的冻结前置条件。外部用户工作负载
  使本次停止，不能据此评价 Rust Docker runtime、Runner identity 或 M5-D.2 可行性；
  漂移审计结论仍为 `aligned`。
- 当前停止位置：M5-D.1 尚未接受，Python Server/Worker 与外部 GPU 工作负载均保持原状。
- 下一项允许执行的工作：向用户交付阻断报告。只有在用户确认 GPU 1 工作负载已合法
  结束并允许重试后，才可重新执行 M5-D.1；不得由本项目清理未知进程或容器。

### 2026-10-22：M5-D.1 共享 GPU 主机隔离修订

- 结果：用户确认 GPU0 空闲并接受继续方案；D077 状态为 `accepted`，允许按修订门禁
  重试 M5-D.1。首次 `stopped_precondition` 记录继续有效，不被改写为失败或通过。
- 修订内容：M5-D.1 和 M5-D.2 都不得申请 GPU，只要求未来目标 GPU0
  `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3` 无计算进程并保持空闲。GPU1 上已识别的
  外部任务可以继续运行，但必须记录前后 UUID、PID/进程 identity 和资源快照；本项目
  不得停止、信号或修改它，快照发生不可归因变化时本次结果不通过。
- 后续 GPU 边界：M5-E 仍需独立维护窗口，只能按 GPU0 精确 UUID 分配；禁止使用 GPU
  index 范围、`all` 或同时申请 GPU1，且 Python Worker drain 与恢复门禁保持不变。
- 解释：这是基于稳定设备 UUID 的隔离修订，不把无 GPU M5-D 结果提升为 GPU 兼容证据，
  也不降低容器所有权、服务不变和分段授权要求；漂移审计结论为 `intentional change`
  且已获用户接受。
- 当前停止位置：M5-D.1 可按修订门禁重试，M5-D.2/M5-E 仍未授权。
- 下一项允许执行的工作：记录干净源码和二进制 identity，确认 GPU0 空闲及 GPU1 外部
  任务可归因后，完成 M5-D.1 的 Rust daemon 与固定 Runner 只读查询和前后对照。

### 2026-10-22：M5-D.1 修订后只读预检通过并待审阅

- 结果：修订后的 M5-D.1 只读门禁通过，状态为 `ready_for_review`，尚未标记
  `accepted`。源码与 origin 均为
  `34ac580699013d0cd06719cff21296e2969c96d3`；release 二进制 SHA-256 为
  `9b52f7f2dc55fa00ccc20a39d139a7c6a2915e5ddfdab8cad0f518a2733501c0`，内嵌 commit
  为 `34ac58069901`；`Cargo.lock` SHA-256 为
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`。
- Docker 与 Runner：`worker runtime info` 成功完成 daemon ping，报告 Engine
  `29.1.3`、API `1.52`、最低 API `1.44`、`linux/amd64`。缓存 Runner
  `quay.io/gpustack/runner@sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`
  的 image ID、repo digest、平台和 `tini --` 入口与固定 identity 一致；没有 pull。
- GPU 隔离：GPU0 `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3` 前后均为 0 MiB、
  0% 且无计算进程。GPU1
  `GPU-b1f89e65-e9c4-26f5-a306-8a520df07708` 的外部任务在采样期间由 PID 变化且显存
  从 47988 MiB 变为 15994 MiB，但稳定 principal 均为 `liuwang` 的
  `VLLM::EngineCore`；容器清单完全一致且本项目只执行 daemon/version 与 image inspect
  读取，因此变化可归因于外部任务自身，不是本项目操作。
- 服务与残留：Server、Python Worker health 和 metrics 前后均为 200；完整受限容器清单
  前后相同，`gpustack` 与 `gpustack-worker` 的 identity、运行状态、restart count 和
  started-at 完全一致。M5-D 历史容器残留、`gpustack-rs` 进程及 `20150/20151` 监听
  前后均为 0；Rust Worker 保持停止。
- 执行校正：首次 CLI 调用把 `--docker-socket` 放在顶层，被 Clap 在初始化 runtime 前
  拒绝；随后按 `worker --docker-socket ... runtime info` 正确执行。首次 `jq` 断言把
  image inspect 对象误当数组，正确断言后通过。最初要求 GPU1 PID 完全相同的断言比
  D077 的“可归因且本项目不得修改”门禁更严格，因此保留为无效断言；按 UUID、用户和
  进程类型组成的稳定外部 principal 复核通过。这三项均保存在证据中，不计作通过步骤。
- 安全边界：没有执行 example probe，没有 pull、create、start、stop、restart、remove、
  exec、容器日志或完整 inspect，没有停止服务、发送 Server 写请求、加载模型或申请
  GPU。结果只证明 Rust Docker daemon 读取路径、固定 Runner identity 和 M5-D.2 的环境
  前置条件，不证明容器生命周期、Runner shell、vLLM、模型、GPU 推理或 Managed 兼容。
- 证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5d1-readonly-retry-20261022T121520+0800/`
  为 0700，30 个文件均为 0600，secret scan 通过；`manifest.sha256` 自身 SHA-256 为
  `805aa4425e1113a2b8d8d463d36ef7cd2648a94605b9fb278c09a3249059e012`，`result.txt`
  SHA-256 为 `a76fa70e28c746e06a097030d612d36f00c2258806f1bc4cbe68fa6ac16c5685`。
- 当前停止位置：M5-D.1 等待详细报告和用户共同验收；Python Server/Worker 正常运行，
  Rust Worker 停止，GPU0 空闲，GPU1 外部工作负载未被本项目修改。
- 下一项允许执行的工作：直接交付 M5-D.1 详细报告并等待审阅。M5-D.2 的无 GPU 容器
  生命周期变更和 M5-E 的 GPU0 smoke 仍需分别讨论并获得明确授权。

### 2026-10-22：M5-D.1 修订后只读预检接受

- 结果：用户审阅 Docker daemon、固定 Runner、服务、容器、GPU 隔离、零残留、执行
  校正和解释边界报告后确认无问题；M5-D.1 由 `ready_for_review` 更新为 `accepted`。
- 接受证据：正式结果记录检查点为
  `f561204852cf5fbd0628462bb090f8b6e031ded6`；正式证据目录、identity 和哈希保持上一
  里程碑记录，不因接受而重写首次阻断或无效断言。
- 接受范围：只证明真实 Docker daemon 读取路径、固定缓存 Runner identity、受保护
  服务不变、共享 GPU 主机隔离和 M5-D.2 环境前置条件；不证明 container lifecycle、
  Runner shell、vLLM、模型、GPU 推理或 Managed 兼容。
- 漂移审计：固定 Runner、无 GPU M5-D、完整 ownership tuple、Python 服务保护、分段
  授权和 M5-E/M6 解释边界均未改变；结论为 `aligned`。
- 当前停止位置：M5-D.1 已接受。Python Server/Worker 正常运行，Rust Worker 停止；
  没有本项目创建的容器、GPU 工作负载或端口残留。
- 下一项允许执行的工作：讨论并冻结 M5-D.2 的精确 preflight、唯一 run identity、
  probe 执行、失败关闭清理、前中后服务/GPU 对照和证据封存步骤。实际运行带
  `--execute` 的 probe 前仍须用户单独明确授权；M5-E 继续未授权。

### 2026-10-22：M5-D.2 无 GPU Docker 生命周期诊断待审阅

- 结果：用户明确授权只创建、启动、停止并删除一个无 GPU 诊断容器且不得停止 Python
  Worker；正式门禁通过，状态为 `ready_for_review`，尚未标记 `accepted`。run ID 为
  `d2-20261022-123342`，container ID 为
  `f8e31cc2a4478e8aaa5b82160aab2141af79a993699753960e0a70729fed83f1`。
- 输入 identity：源码与 origin 均为
  `25df8bbbd2a95ba7b1b9144ced30ebe24167104d`，工作树干净；locked/offline release
  example 二进制 SHA-256 为
  `7aa48fb60e56f21cdf9c602a4aa0374927a168702392f0fae68750aa0249f613`，
  `Cargo.lock` SHA-256 为
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`；固定 Runner
  digest 与 M1/M5-D.1 一致且前后未变，没有 pull。
- 生命周期：probe 在约 0.5 秒内通过 Rust runtime 完成 `created → running → exited →
  removed`，读取到 `m5d-ready`，Docker events 为
  `create,start,kill,stop,die,destroy`；其中 `kill` 是正常 stop 发出的 SIGTERM，不是
  force remove。最终按 container ID inspect 返回 not found，名称和 ownership tuple
  查询均为零残留。
- 安全契约：运行中受限 inspect 证明 `network=none`、mount/bind/device request/port
  binding 均为空、`privileged=false`、`no-new-privileges=true`、auto-remove false、
  restart policy `no`，命令只输出 readiness marker 并 sleep 120 秒。正确完整 tuple
  通过；错误 owner 被共享校验拒绝后诊断容器仍为 running。
- Python 服务保护：probe 在诊断容器 running 后、stop 前验证 `gpustack-worker` 不匹配
  M5-D ownership，随后按 ID/state 复核未变化；旁路观察也捕获两台受保护容器的
  ID、running、restart count 和 started-at 与前后完全相同。Server、Python Worker 和
  metrics 执行前、观察点和执行后均为 200；连续 45 组采样全部为 200。
- GPU 隔离：GPU0 前中后均为 0 MiB、0% 且无计算进程，实际诊断容器
  `device_requests=[]`。GPU1 在执行前空闲，执行中由外部用户 `liuwang` 启动
  `VLLM::EngineCore`；执行后该 principal 可识别。由于诊断容器没有 GPU request、GPU0
  保持空闲且所有项目操作只针对唯一 Docker tuple，该变化按 D077 归因于外部任务，本
  项目没有停止、信号或修改它。
- 执行校正：首次 Runner 只读格式化命令假设镜像存在 `Config.Cmd` 键，被 Docker Go
  template 拒绝，发生在任何容器变更前；空输出和校正说明已保留，随后用可选字段 `jq`
  复核通过。另一个要求 HTTP 样本时间戳必须落在 164 ms 容器存活区间的断言得到 0 个
  样本；该要求不是冻结门禁且比“服务前中后状态不变”更严格，保留为
  `invalid_non_scoring`。正式中段证据使用 Rust probe 的有序 protected-container inspect，
  不用该时间重叠断言替代或提升结果。
- 证据：Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5d2-lifecycle-20261022T123342+0800/`
  为 0700，66 个文件均为 0600，secret scan 通过；`manifest.sha256` 自身 SHA-256 为
  `71f3f6200b2ab7e073d333dcfff753855e8b07a749de6e0a8b8036a64af25759`，`result.txt`
  SHA-256 为 `36fe4783251c928ef873afcd7e3e78e048b6e261b139ce5df6b45f1d564f2425`。
- 解释边界：该 diagnostic 只证明固定 Runner 下的 Docker 生命周期、日志、实际隔离字段、
  ownership 拒绝、服务保护和清理，不证明 Runner vLLM entrypoint、模型加载、GPU 推理或
  Managed 控制链。漂移审计结论为 `aligned`。
- 当前停止位置：M5-D.2 等待详细报告和用户共同验收。Python Server/Worker 正常运行，
  Rust Worker 停止，诊断容器已删除，GPU0 空闲，GPU1 外部任务未被本项目修改。
- 下一项允许执行的工作：直接交付 M5-D.2 详细报告并等待审阅。用户接受后才能把
  M5-D.2 和整个 M5-D 标记为 `accepted` 并开始讨论 M5-E；不得自动进入 GPU smoke。

### 2026-10-22：M5-D.2 与整个 M5-D 正式接受

- 结果：用户审阅 M5-D.2 的生命周期、安全字段、所有权拒绝、Python 服务保护、共享
  GPU 隔离、清理和证据说明后确认无问题；M5-D.2 与整个 M5-D 由
  `ready_for_review` 更新为 `accepted`。
- 接受证据：正式结果记录检查点为
  `f4d2c6b488e9fddfab75838395a411f17be9b919`；测试源码、二进制、Runner、run ID、
  container ID、证据目录及哈希保持上一里程碑记录，不因接受而改写首次阻断、命令校正
  或 `invalid_non_scoring` 断言。
- 接受范围：M5-D 只证明 Rust Docker daemon 读取、固定 Runner identity、无 GPU
  container create/inspect/start/log/stop/remove、完整 ownership tuple、错误所有者和受
  保护容器拒绝、真实隔离字段、服务保护与零残留。它不证明 Runner vLLM entrypoint、
  Qwen-7B 加载、GPU 推理、Lab 完整 CLI smoke 或 Managed 控制链。
- 漂移审计：M5-A 的共享 runtime、固定 digest、单 GPU、loopback、Lab 状态机、失败
  保留与所有权清理契约，以及 D077 的 GPU0 精确 UUID/GPU1 外部任务隔离均未改变；
  结论为 `aligned`。
- 当前停止位置：Python Server/Worker 正常运行，Rust Worker 停止；M5-D.2 诊断容器已
  删除，没有本项目容器、进程、端口或 GPU0 残留。M5-E 尚未获得执行授权。
- 下一项允许执行的工作：只讨论并冻结 M5-E 的模型 identity、Runner/vLLM 参数、GPU0
  与端口门禁、Lab 命令序列、证据、失败清理和 Python Worker 回滚方案。实际停止服务、
  创建模型容器、挂载模型或申请 GPU0 前必须另获明确维护窗口授权。

### 2026-10-22：M5-E 单 GPU Lab smoke 设计冻结与 M5-E.0 授权

- 结果：用户接受 D078–D081。M5-E 分为不改变 workload 的 M5-E.0 只读就绪检查和需
  另行维护授权的 M5-E.1 正式 smoke；当前只授权执行 M5-E.0。
- 固定输入：Qwen-7B 路径、固定 Runner digest、GPU0 完整 UUID、loopback 端口 42000、
  served name `qwen-7b-m5e`、tensor parallel 1、2048 context、0.5 GPU memory、dtype
  auto、trust remote code 和 eager execution。禁止 pull、GPU1、privileged、force remove
  和正式 run 中临时换输入。
- 正式验收序列：M5-E.1 将覆盖 deploy/list/status/logs、`/v1/models` readiness、同 spec
  幂等、异 spec 冲突、completion/chat、stop/remove 与 cleanup，并证明 Server 没有新增
  Lab 资源、Python Worker 恢复和最终零残留。
- 失败策略：只处置可重新证明完整 ownership tuple 的资源；ownership 或 GPU0 残留不可
  归因时失败关闭，不让 Python Worker 与未知 GPU workload 并行，保留 Server 并请求人工
  决策。正常路径使用独立 watchdog 提供有界回滚。
- 当前停止位置：Python Server/Worker 正常运行，Rust Worker 停止；尚未创建 M5-E 配置、
  证据、容器或 GPU workload。
- 下一项允许执行的工作：执行 M5-E.0，只读复核 source/binary/model/Runner/Server/
  service/GPU/port/residue identity，并建立 Git 外 0700/0600 配置与证据。M5-E.1 仍未
  授权。

### 2026-10-22：M5-E.0 只读就绪检查在 chat template 前置条件停止

- 目的：在不停止 Python Worker、不创建或改变容器、不申请 GPU 和不写 Server 资源的
  条件下，确认 M5-E.1 的固定输入、隔离条件、回滚材料与证据链是否完整。
- 结果：状态为 `stopped_precondition`。source/binary、模型 identity、固定 Runner、
  Server 资源、现有服务、GPU、端口、历史残留、回滚脚本和证据安全门禁均通过；但
  Qwen-7B 的 `tokenizer_config.json` 中 `chat_template` 为 `null`，顶层也没有 template
  文件。vLLM 0.25.1 要求 tokenizer 自带或启动时显式提供 chat template，因此当前冻结
  输入不能满足 D080 的 chat 非空响应门禁。
- 输入 identity：源码与 origin 均为
  `d19b784b296b192983180e4f40bf6f556f132916`；locked/offline release 二进制 SHA-256
  为 `3788a39ca59b38be97d0ae976b4f7e8c39b6faa574c2e4947608da2b47c49bfe`，
  `Cargo.lock` SHA-256 为
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`。
  Qwen-7B 顶层文件名/大小 manifest SHA-256 为
  `03f9cb2ad053674b076b5f93ef5389bfb482c01b5de1a603dd2909ba8bc9bc62`；固定
  Runner digest、内嵌 vLLM `v0.25.1`、CUDA `13.0.1` 与 M1/D079 一致。
- 环境与隔离：Rust CLI 和 `nvidia-smi` 均识别两张固定 UUID 的 A100；GPU0 为 0 MiB、
  0% 且无 compute process，GPU1 采样时同样空闲。Server、Python Worker health 与
  metrics 均为 200；两个受保护容器保持 running、restart count 0。Server 资源前后为
  Models 6、ModelInstances 0、ModelFiles 6；端口 42000 空闲，Rust container/process
  均为 0，预留 data/log 路径不存在。
- 回滚准备：Git 外证据中保存 ownership 失败关闭 rollback 与 1200 秒 watchdog；其
  SHA-256 分别为
  `27b9a1a2448c9638153fa24fb0f754e91366151a65b587747f812352b56644d7` 和
  `53648f837ef71a4db9074ff67875051c7f248193d963577571435a7e240013c3`。本阶段没有
  启动 watchdog，也没有执行任何 stop/remove/cleanup。
- 无效与非正式尝试：错误 Cargo 工作目录导致的 stale binary、管道子 shell 丢变量的
  source gate、递归模型 manifest、错误 `/v1/version` 与未处理空 `pgrep`、未加 `/v2`
  的资源路径、把现有 6 个 ModelFile 错判为必须为零、已删除历史 token、交互登录空输入、
  origin 展示污染和审计输出自检查权限均已分类为 `invalidated` 或
  `invalid_non_scoring`，未被提升为通过证据；正式替代文件均保存在同一证据目录。
- 证据：run ID 为 `e0-20261022-125241`；Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5e0-readiness-20261022-125241/`
  为 0700，共 58 个文件且均为 0600，临时登录文件已删除，secret scan 和 manifest
  自校验通过。`manifest.sha256` 自身 SHA-256 为
  `fcc3e8c34fc929319dd4851f787a6a757e9c48eb907a4e202dfd430dcc8032cc`，
  `result.txt` SHA-256 为
  `a6a4291baa9186f1457dbdba6307200c468bc046e9d66f74ddae76ed566a7601`。
- 漂移裁定：D079 未冻结 template，而 D080 要求 chat 成功；继续使用原命令并把 chat
  失败留到维护窗口会降低已冻结验收门禁。结论为 `intentional change pending`，不得
  静默增加参数或自动进入 M5-E.1。
- 当前停止位置：M5-E.0 已完整执行并封存，但未通过进入维护窗口的总体前置门禁。Python
  Server/Worker 保持原状态，Rust Worker 停止，系统无本阶段 workload 或 GPU0 残留。
- 下一项允许执行的工作：向用户报告并讨论是否以模型原生 ChatML 语义冻结一份显式
  template，通过现有 `--vllm-extra-arg` 传给 `--chat-template`。只有修订被接受并完成
  对应只读复核后，才可单独请求 M5-E.1 维护窗口授权。

### 2026-10-22：M5-E.0.1 Qwen ChatML 冻结与传递复核待审阅

- 结果：D082 修订方向已获用户同意，fixture、CLI 解析和 workload argv 回归已实现并
  推送；M5-E.0.1 状态为 `ready_for_review`。本阶段没有进入 M5-E.1，也没有把离线结果
  提升为模型加载或推理证据。
- 模型语义来源：90 主机固定 Qwen-7B 的 `qwen_generation_utils.py::make_context` 明确
  使用 `<|im_start|>/<|im_end|>` ChatML，并在默认 system 为空时仍生成 system 块；该
  文件 SHA-256 为 `f223e0f1bb987fdb93b7cf80e046d96e9e910650103ef2f136eb04887324de34`。
  `tokenizer_config.json` 的 `chat_template` 为 null，文件 SHA-256 为
  `9d4a57f708b43924364068ff3ae5e4c0aa9cf5bdab23d971a0c8f83137b81f52`。
- template identity：新增 `rust/fixtures/m5e/qwen-7b-chatml.jinja`，只覆盖 string
  content、system/user/assistant 与 `add_generation_prompt`。文件为 UTF-8 单行、唯一 LF
  结尾，共 382 bytes，SHA-256 为
  `0d06c62751b46ff03bde0e08ae4d351f056e95885b3c258382492686965af15d`；正式传递时删除
  结尾 LF，有效值为 381 bytes，SHA-256 为
  `74c5628e34e1d05c43a639966d7f5861d01cfd89ebafa39b3976f4d6c12dfd14`。
- 语义复核：90 主机 Jinja2 3.1.2 对单 user、显式 system 加 user、user/assistant 多轮
  三个样例逐字渲染均通过，并与固定 `make_context` 的空 system、逐轮换行和 assistant
  generation prompt 结构一致。vLLM 0.25.1 官方参数契约允许 `--chat-template` 接受单行
  template，并要求 tokenizer 未定义时显式提供。
- 传递复核：正式 Bash 命令只允许把有效值组成一个
  `--vllm-extra-arg=--chat-template=<template>` 参数，禁止 `eval`。现有 CLI 只按第一个
  `=` 拆分为 `--chat-template` 和完整 template；workload builder 再把二者作为两个独立
  container argv 元素传入，因此 Jinja 内容不经过容器 shell 二次解析，也不需要改变
  只读模型 mount。
- 自动化：代码检查点为 `77b402c41ecdcea377d4c4e8dfab962ff30daa6e`；新增 CLI 与
  workload 两项回归测试。固定 Rust 1.99.1 下 fmt、workspace/all-targets/all-features
  locked/offline check、Clippy `-D warnings`、106 项测试、release build 与 Rustdoc
  `-D warnings` 全部通过。没有新增依赖，`Cargo.lock` SHA-256 保持
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`；release binary
  SHA-256 为 `5578b43b774264bc2747367190f4776c09256226319345cb8a9c5e182b7a51f5`。
- 注释与实现边界：本次没有修改生产逻辑，只增加固定 fixture、说明和行为回归测试；
  测试名称已表达不变量，因此没有添加冗余逐行注释或修改历史式注释。
- 结束复核：source、origin 均为代码检查点且工作树干净；Server、Python Worker health
  与 metrics 均为 200，两个既有 GPUStack 容器保持运行；Rust 进程和
  `20150/20151/42000` 监听均为 0，两张 A100 均为 0 MiB、0%。没有连接 Docker 变更
  路径、创建容器、停止服务、挂载模型、申请 GPU 或运行推理。
- 漂移裁定：这是对 D079/D080 的 `intentional change accepted`，只补足固定 chat 输入，
  不改变 Runner、模型、GPU0、端口、资源参数、验收序列和 D081 回滚边界。
- 当前停止位置：M5-E.0.1 等待本聊天中的详细报告与用户共同验收；M5-E.1 仍未授权。
- 下一项允许执行的工作：完成报告与审阅。用户接受后才能单独讨论 M5-E.1 的即时预检、
  维护窗口和精确命令；不得自动停止 Python Worker、创建 vLLM 容器或申请 GPU0。

### 2026-10-22：M5-E.0.1 Qwen ChatML 冻结与传递复核接受

- 结果：用户审阅模板语义、双重 SHA-256 identity、CLI 到 container argv 的逐字传递、
  两项回归测试、106 项 Rust 门禁和服务/GPU 隔离结果后确认无问题；D082 与
  M5-E.0.1 由 `ready_for_review` 更新为 `accepted`。
- 接受证据：代码检查点为 `77b402c41ecdcea377d4c4e8dfab962ff30daa6e`，待审阅治理
  检查点为 `40cc0811cda8184f65e381572e0237cc2a1ba3f2`；fixture、有效模板、模型源文件、
  `Cargo.lock` 和 release binary identity 保持上一里程碑记录。
- 接受范围：只接受固定 Qwen ChatML 内容、identity、单个 CLI 参数和独立 container
  argv 的离线可复现性。它不证明 Runner 能加载 Qwen-7B、chat/completion 能返回内容、
  GPU0 runtime 可用或 Python Worker 回滚已在本阶段执行。
- 漂移审计：D082 是已接受的有意补充；Runner、模型、GPU0、端口、资源参数、Lab CLI
  序列、Server 资源不变和 D081 失败关闭边界均未改变。
- 当前停止位置：Python Server/Worker 正常运行，Rust Worker 停止；没有本阶段容器、
  端口、cache、模型 mount 或 GPU0 残留。M5-E.1 尚未授权。
- 下一项允许执行的工作：共同冻结 M5-E.1 的即时预检、服务切换、Lab 命令序列、证据、
  watchdog 与回滚步骤；实际维护操作仍须新的明确授权。

### 2026-10-22：M5-E.1 尝试 1 在容器创建前因瞬时端口冲突停止

- 目的：按 D078–D082 和用户明确维护授权，在 GPU0 上完成固定 Qwen-7B/Runner 的完整
  Lab CLI smoke，并验证服务切换、失败关闭和恢复证据链。
- 前置门禁：源码与 origin 均为
  `1602f3e38b41cb270dfb68af047572f25f27155c`，工作树已跟踪文件干净；Rust fmt、
  workspace Clippy `-D warnings`、locked/offline 测试和 release build 通过。release
  binary SHA-256 为
  `b99a924311265786028813e5f16ecd1c2db4298defdef083582f5ad0a19f2193`；模型、
  Runner digest、GPU0 UUID、ChatML 双 hash、服务、Server 资源和零残留门禁均通过。
- 维护动作：独立 1200 秒 watchdog 启动后，只停止了受保护的 `gpustack-worker`；Server
  保持 200，Worker health/metrics 按预期关闭，GPU0 保持空闲。Python Worker 容器 ID
  为 `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`。
- 停止事实：固定 spec 的 `worker lab deploy` 在约 12 秒后以退出码 50 返回
  `Lab port 127.0.0.1:42000 is already in use`。失败发生在 deployment、cache 和
  container 创建之前；没有模型 mount、GPU request 或推理。事后没有 42000 listener，
  但观测到本机 `192.168.122.1:42000` 到 `192.168.122.162:3389` 的 ESTABLISHED
  连接；稍后的直接 `bind(127.0.0.1:42000)` 又成功，因此不能把该连接认定为直接根因，
  只能确认部署时 Rust 真实收到瞬时端口冲突。
- 裁定：尝试 1 为 `invalidated_non_scoring`，M5-E.1 未通过。原只读预检只检查 LISTEN，
  没有执行真实 bind，且与 deploy 之间存在时间窗；不能因事后端口可绑定而把失败改判为
  成功，也不能静默改端口重试。D079–D082 仍保持不变。
- 回滚与最终隔离：接受的 rollback 执行成功，cleanup 删除数均为 0；Python Worker 以
  原容器 ID 恢复，Server/Worker/metrics 均为 200。Server 资源前后均为 Models 6、
  ModelInstances 0、ModelFiles 6；最终 Rust container/process/42000 listener、GPU0
  compute process、cache 和 deployment 均为 0。watchdog 租约已撤销，临时登录文件已
  逐个删除。
- 证据：run ID `e1-20261022-163941`；Git 外 0700 目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5e1-formal-20261022-163941/`
  共 39 个 0600 文件，known-secret 与 credential-pattern 扫描通过。`result.txt`
  SHA-256 为 `b9bd36f3eece12c58ab41e71b8a9f111e05b008ea95157e6c6b93ac2e53aeeaf`，
  `manifest.sha256` SHA-256 为
  `8c4a2b7422b965fa39920ed019efe96476fae8255dd1a87d9d3bdb88db247793`。
- 当前停止位置：现有 Python 服务完全恢复，系统无本阶段 workload 或 GPU0 残留；正式
  smoke 尚未产生任何模型加载、readiness、幂等、冲突或推理结论。
- 下一项允许执行的工作：讨论是否增加“停止 Worker 前和 deploy 紧邻时均以真实 bind
  验证固定端口”的操作门禁。该修订获接受后，仍须重新获得维护授权才可用同一固定 spec
  重试；当前不得自动重开维护窗口。

### 2026-10-22：D083 bind 双门禁与 M5-E.1 同 spec 重试获授权

- 决策：用户接受 D083。固定端口保持 `127.0.0.1:42000`；停止 Python Worker 前和
  drain 后各执行一次短生命周期真实 bind，第二次成功后不插入其他网络操作并立即 deploy。
- 不变项：模型、Runner digest、GPU0 UUID、served name、context、GPU memory、dtype、
  trust remote code、eager、ChatML、CLI 验收序列、Server 资源对照和 ownership 回滚均不变。
- 授权：用户明确允许用相同 spec 重试，允许再次停止和恢复 `gpustack-worker`，并在全部
  门禁通过后创建、启动、停止和删除唯一 Lab 容器；不得改端口或处置未知 socket。
- 当前停止位置：Server/Python Worker 正常，GPU0 空闲，无 Rust workload；尝试 1 证据
  保持非评分且不可覆盖。
- 下一项允许执行的工作：提交并同步本修订，从该干净 HEAD 重建 binary，建立新的 Git 外
  证据目录和 watchdog，然后严格按 D083 执行重试。

### 2026-10-22：M5-E.1 同 spec 正式重试确认模型与 Runner 不兼容

- 目的：在不改变 D079–D083 任何 workload 输入的前提下，排除尝试 1 的瞬时端口因素，
  真实验证固定 Qwen-7B、Runner、GPU0 与 Lab CLI 启动路径。
- 身份与门禁：从干净治理 HEAD `649e248ad9262435017fe5f95d7620c61b00d8a5`
  强制重建 release binary，SHA-256 为
  `a1c1c3b645120ac4f49ede20b6496697311a2b05dd7c794c9b463fb393756fe2`；停止
  Python Worker 前和 drain 后的 `127.0.0.1:42000` 真实 bind 均通过，第二次 bind 后
  立即执行固定 deploy。
- 实际覆盖：Lab `m5e-qwen7b-gpu0` 创建了 ID
  `eeae6832-cd30-418c-a554-0214122ab96a` 和唯一容器
  `4c41415f02c719c1a2c3256cb1175ed601080befae556b39e7eeb6442f801888`；容器的
  NVIDIA DeviceRequest 只包含固定 GPU0 UUID，spec hash 为
  `45471aaa9f92c4a3111413c1ec42617979737a7b7936b2b78dc70118939b2094`。
- 正式失败：固定 Runner label 证明其镜像为 `vllm/vllm-openai:v0.25.1-ubuntu2404`；
  vLLM 启动校验明确报告 `QWenLMHeadModel` 只支持到 v0.23.0，当前版本已不再支持。
  deploy 以 50 退出，容器以 1 退出，未达到 readiness，未执行 models、幂等/冲突、
  completion 或 chat 验收。该结果是固定输入的真实兼容性失败，不是端口或基础设施失效。
- 回滚缺陷：首次回滚已停止并删除容器，但 Runner 以 root 写入 cache，导致非 root Rust
  CLI 删除 14 个 root-owned 条目时收到 `Permission denied`。原回滚脚本再次执行时又因
  deployment 指向已删除容器而提前退出，证明 cache ownership 和中断后幂等重入都需修复。
- 受控恢复：账号没有 sudo 权限；改用已有 `gpustack/gpustack` 镜像创建一次性
  `--network none`、无 GPU 的恢复容器，只 bind 本次精确 cache 路径并恢复属主，容器随后
  自动删除。精确 `lab remove --yes` 与 cleanup 完成后，以受保护的原容器 ID 恢复 Python
  Worker，并撤销 watchdog 租约。
- 最终不变式：Server、Python Worker health 与 metrics 均为 200；Server 资源前后均为
  Models 6、ModelInstances 0、ModelFiles 6、Workers 2，Python Worker 为 `ready`，Rust
  Worker 保持 `maintenance`。42000 listener、Rust process、Lab manifest/cache/container、
  GPU0 compute process、repair container、watchdog 与临时登录文件均为 0。
- 裁定：本次为 `formal_failure`，M5-E 未通过；尝试 1 仍独立保持
  `invalidated_non_scoring`。不得在同一 run 内换模型、Runner 或端口，也不得自动发起第三次
  GPU 运行。
- 证据：run ID `e1r-20261022-170212`；Git 外 0700 目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5e1-retry-20261022-170212/`
  含 55 个被清单覆盖的 0600 文件和 `SHA256SUMS`；逐文件校验 0 失败，known-secret 与
  credential-pattern 扫描 0 命中。`27-result.txt` SHA-256 为
  `5833258b7f62e4d18479fa7ffb57330f36e10a21d2e3b992e42684dd606522bd`，清单
  SHA-256 为 `1f425b28c887999686f8d0a9b2a57110c735053964d921377e23cc74e86241e2`。
- 下一项允许执行的工作：先对两个清理/回滚缺陷做无 GPU 实现与回归，再共同接受新的
  模型/Runner 兼容性决策；任何新维护窗口均须重新明确授权。

### 2026-10-22：D084 选择 Qwen2.5-0.5B-Instruct 作为新 smoke 模型

- 决策：用户选择保留当前固定 Runner，并把 M5-E 模型改为公开、非 gated 的
  `Qwen/Qwen2.5-0.5B-Instruct`。固定 Hugging Face revision 为
  `7ae557604adf67be50417f59c2c2f167def9a775`，模型架构为 `Qwen2ForCausalLM`。
- 下载 identity：官方 revision 有 10 个顶层文件，总计 999,604,126 bytes；其中
  `model.safetensors` 为 988,097,824 bytes，LFS SHA-256 为
  `fdf756fa7fcbe7404d5c60e26bff1a0c8b8aa1f72ced49e7dd0210fe288fb7fe`。正式落盘后仍须
  为全部文件生成本地 SHA-256 manifest，不能只验证权重。
- 新 spec：目标路径固定为
  `/home/wujiaxing2/flowscale-system-validation/models/Qwen2.5-0.5B-Instruct`，Lab name
  为 `m5e-qwen25-05b-gpu0`，served name 为 `qwen2.5-0.5b-m5e`。Runner digest、GPU0
  UUID、`127.0.0.1:42000`、tensor parallel 1、maximum model length 2048、GPU memory
  utilization 0.5、dtype auto 和 eager execution 保持不变。
- 模板与代码信任：使用模型 revision 自带的 `tokenizer_config.json` chat template，不再
  传 D082 的 Qwen-7B ChatML extra arg，也不传 `--trust-remote-code`。D082 fixture 和测试
  作为旧模型输入的历史证据保留，不删除、不改写为 Qwen2.5 语义。
- 传输门禁：为避免 90 主机外网吞吐问题，先在本机 VPN 链路下载精确 revision，再通过
  局域网 SSH 传入 90 的唯一 staging 目录；两端核对文件列表、总字节数和 SHA-256 后才
  原子落到最终路径。下载和传输不授权停止 Python Worker 或运行 GPU workload。
- 当前停止位置：D084 只冻结输入，没有下载模型、修改服务或使用 GPU。
- 下一项允许执行的工作：先实现 Lab cache ownership 清理和回滚重入修复，完成离线及
  无 GPU Docker 回归后建立代码检查点；随后执行模型下载和完整性验证。

### 2026-10-22：D085 cache ownership 与回滚重入修复通过

- 目的：消除正式 M5-E.1 重试暴露的 root-owned cache 和“容器已删、manifest 尚存”时
  rollback 不能重入的两个缺陷，且在再次申请 GPU 维护窗口前完成无 GPU 证明。
- 实现：共享契约升级到 `WorkloadSpecV2`/schema `2`。LabEnvironment 用安全的 Rustix API
  读取 Worker 有效 UID:GID，workload 把它写入规范化 spec、spec hash 与 Docker create
  body 的 `user`；同时强制 `USER=gpustack`、`LOGNAME=gpustack`、deployment cache 下的
  `HOME` 和四个 cache 根。用户环境不能覆盖这些 Worker 控制项。
- 回滚：`lab stop` 改用 optional inspect。资源存在时仍先核验完整 ownership labels；资源
  已缺失或没有 container ID 时不调用 Docker，直接把 manifest 收敛为 `STOPPED`，随后
  `remove` 可清理 cache 与 manifest。新增测试覆盖 `deploy → 外部容器缺失 → status FAILED
  → stop STOPPED → remove`，并断言没有不安全的 remove 调用。
- 自动化：固定 Rust 1.99.1 下 fmt、104 项 workspace locked/offline 测试、workspace
  all-targets Clippy `-D warnings`、Rustdoc `-D warnings` 和 release build 全部通过。代码
  检查点为 `cadbc826a40e8dd8766f9d1f797ed4741e621170`；release binary SHA-256 为
  `108f10af170bc268feadc293a2409c5867525b8c5b49d9908d52b5865df4e309`，`Cargo.lock`
  SHA-256 保持 `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`。
- 真实无 GPU 探针：固定 Runner digest 以 `1004:1004`、network none、无 GPU、无端口、
  无模型 mount 启动；vLLM 0.25.1 导入成功，`USER=gpustack` 和 cache 下 HOME 生效，所有
  新建条目 `foreign_owner_entries=0`。唯一探针容器与临时目录已删除。
- 隔离：探针前后未停止 Python Worker、未申请 GPU、未运行 vLLM server 或模型；最终
  Server、Python Worker health/metrics 均为 200，远程 Git 工作树干净且无探针容器残留。
- 当前停止位置：D085 无 GPU 修复已通过；Qwen2.5 模型尚未下载，M5-E 仍未通过。
- 下一项允许执行的工作：按 D084 在本机下载固定 revision，生成完整 manifest，经局域网
  传输到 90 并复核；任何 GPU workload 或 Python Worker 维护仍须新的明确授权。

### 2026-10-22：Qwen2.5-0.5B-Instruct 固定 revision 已安装并验证

- 下载：本机直连 Hugging Face 在 TLS 阶段被重置，改用已知本机 VPN HTTP proxy
  `127.0.0.1:7897` 后完成固定 revision 下载；下载器支持断点续传，未使用 90 主机低速
  外网链路。解析出的 commit 与 D084 完全一致。
- 本机门禁：模型目录只含 10 个预期普通文件、总计 999,604,126 bytes；完整 SHA-256
  清单保存为 `rust/fixtures/m5e/qwen2.5-0.5b-instruct-7ae557604adf.sha256`。权重 hash 为
  `fdf756fa7fcbe7404d5c60e26bff1a0c8b8aa1f72ced49e7dd0210fe288fb7fe`，与冻结的上游
  LFS identity 一致；配置声明 `Qwen2ForCausalLM`，tokenizer chat template 非空。
- 传输与安装：经 `10.213.80.90` 局域网 SSH 以约 85 MiB/s 传入唯一 staging 目录，
  manifest 独立传输。90 主机复核文件数 10、子目录数 0、总字节数、manifest 自身 hash
  `645a03c556c40adb3d2d8e48e76c3aedd8875bcf84ee78b0778b9cdd24a0d4f6` 和全部 10 项
  SHA-256 后，才原子重命名为
  `/home/wujiaxing2/flowscale-system-validation/models/Qwen2.5-0.5B-Instruct`。
- 权限与隔离：最终目录为 `0700`、模型文件为 `0600`，与将运行容器的 `1004:1004`
  身份一致。下载、传输和安装期间未停止 Python Worker、未创建 Lab 容器、未申请 GPU；
  完成后 Server、Python Worker health/metrics 均为 200。
- 当前停止位置：固定模型已就绪，M5-E 仍未通过，也没有新的 GPU 运行结论。
- 下一项允许执行的工作：执行不改变服务或 GPU 的新模型 M5-E.1 只读预检并准备正式
  runbook；停止 Python Worker、创建 vLLM container 和申请 GPU0 仍须新的明确授权。

### 2026-10-22：Qwen2.5 M5-E.1 只读即时预检通过

- 源码与二进制：本地、origin 和 90 均为干净 HEAD
  `56c632472116e50c064ba9c89627a0b3a5dfb60a`；从该 HEAD 强制重建 release binary，内嵌
  commit `56c632472116`，SHA-256 为
  `bfa6ab9b21e99d50144c4b1f13579b5d389dd89c71e27e7ed76eebf8c8a90312`。
  `Cargo.lock` SHA-256 仍为
  `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`。
- 配置与 runtime：`worker validate-config` 返回 `valid=true`，`worker doctor` 返回
  `healthy=true`；唯一 warning 是 log dir 尚未创建，Worker 启动时会创建。Docker 为
  29.1.3、API 1.52，固定 Runner digest 解析为同一 image ID、Linux amd64、entrypoint
  `tini --`。最终模型目录再次逐项通过仓库 fixture 的 10 项 SHA-256。
- 隔离与端口：Server、Python Worker health/metrics 均为 200；Python Worker 原容器
  `68cd9a516eb2` 正常运行。Rust container、Rust process、Lab deployment 和 Lab cache
  均为 0。`127.0.0.1:42000` 无 listener，短生命周期真实 bind 成功。
- GPU：Rust `worker gpu list` 和 `nvidia-smi` 均识别 GPU0
  `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3` 与 GPU1
  `GPU-b1f89e65-e9c4-26f5-a306-8a520df07708` 为 A100 80GB；两卡当前 used memory 和
  utilization 均为 0，compute process 列表为空。正式 run 仍只允许请求 GPU0 完整 UUID。
- Server 基线：Models 8、ModelInstances 0、ModelFiles 6、Workers 2；Python Worker
  `r760xa=ready`，Rust Worker `rust-m3d-r760xa=maintenance`。后续验收必须以前后相同基线
  为准，不能沿用早期 Models 6 的历史快照。
- 固定 deploy：Lab name `m5e-qwen25-05b-gpu0`，served name
  `qwen2.5-0.5b-m5e`，模型为已验证最终路径；Runner、GPU0、42000、TP=1、max model
  length 2048、GPU memory utilization 0.5、dtype auto、eager 均按 D084。不传
  `--trust-remote-code`，不传 D082 ChatML，也不传任何 `--vllm-extra-arg`。
- 维护与验收序列：继续采用 D081/D083 的独立 watchdog、停止前与 drain 后真实 bind、
  第二次 bind 后立即 deploy，以及完整 ownership rollback。成功路径依次验证
  deploy/list/status/logs、`/v1/models`、同 spec 幂等、异 spec 冲突、completion、chat、
  stop/remove、cleanup dry-run/execute，最后恢复原 Python Worker 并复核 Server 基线与
  container/process/port/cache/GPU0 零残留。
- 当前停止位置：只读门禁通过，但没有停止服务、创建 container、挂载模型、申请 GPU 或
  运行推理。新的正式 run 必须获得用户对本次 Qwen2.5 维护窗口的明确授权。

### 2026-10-22：Qwen2.5 M5-E.1 正式 smoke 待审阅

- 目的与授权：用户明确授权本次维护窗口，只允许停止并恢复受保护的
  `gpustack-worker`，以及在固定 GPU0 UUID 上创建、启动、停止并删除唯一 Qwen2.5 Lab
  容器；GPU1、Runner、模型 revision、42000 端口和资源参数均不得改变。
- 无效预检：首个 Git 外目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5e1-qwen25-formal-20261022-214717-4zQEa2/`
  因运行手册遗漏 `version` 的 `--output json`，在 `preflight_identity` 阶段立即停止。
  Python Worker 从未停止，没有 container 或 GPU request；分类为 `invalidated_preflight`。
  该目录 13 个文件均为 `0600`，清单 SHA-256 为
  `c276f242f7cb787cd6229d5849df9fd5343c08c504506f257156cc1fa42be13e`。
- 正式身份：有效运行使用治理 HEAD
  `81aab8e7aaf10e5caa36a84d6878151d80a8697d`，并证明从二进制代码检查点
  `56c632472116e50c064ba9c89627a0b3a5dfb60a` 到治理 HEAD 没有 Rust 代码漂移。release
  binary SHA-256 为
  `bfa6ab9b21e99d50144c4b1f13579b5d389dd89c71e27e7ed76eebf8c8a90312`，`Cargo.lock`
  SHA-256 为 `9093caad63df8eab5b0a59801e3f92dc0f4f145e1bc066bf9854a3647d049a56`；
  10 项模型 manifest 再次全部通过。
- 维护与启动：独立 1800 秒 watchdog 就绪后，按完整容器 ID
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165` 停止 Python
  Worker；Server 保持健康。停止前和 drain 后两次短生命周期真实 bind 均通过，第二次
  bind 后立即执行固定 deploy。vLLM 在约 75 秒后达到 `/v1/models` readiness。
- 工作负载证据：Lab ID 为 `8f2cd296-41ac-4b6c-9b45-12355bb73b54`，container ID 为
  `96d9e1676ab21723640d3fbc9f5b21013702c4cb3cdb040674c78d3a67a4c6f4`，spec hash 为
  `09cf2988422f6148ac2fe0ad4bfffdee5c15da343e227f0707cac60f5db7dd7c`。捕获的 Docker
  契约证明只请求 GPU0 完整 UUID，容器用户为 `1004:1004`，固定 cache HOME/环境生效，
  模型 mount 只读，host network、10 GiB shm、非 privileged 和
  `no-new-privileges` 生效；argv 不含 `--trust-remote-code` 或旧 ChatML 参数。
- CLI 验收：deploy/list/status/logs 与 `/v1/models` 通过；同 spec 再次 deploy 返回同一
  Lab ID、container ID 和 spec hash。把 GPU memory utilization 改为 0.51 的异 spec
  请求以退出码 50 和 `different normalized spec` 拒绝，运行实例身份未变。completion
  返回非空文本，chat 对固定提示返回 `测试成功`。
- 清理与恢复：`lab stop`、`lab remove --yes`、cleanup dry-run/execute 均通过，证明
  D085 的真实 vLLM cache ownership 正常，不再需要 root 修复。恢复原 Python Worker 后，
  Server、Worker health 和 metrics 均为 200；Models、ModelInstances、ModelFiles、Workers
  前后为 8/0/6/2，前三类资源 ID 集不变，Worker 状态恢复为
  `r760xa=ready`、`rust-m3d-r760xa=maintenance`。
- 最终隔离：独立语法检查后的事后审计确认 Rust container、Lab deployment/cache、42000
  listener、watchdog、GPU0 compute process 和显存使用均为 0。事后审计前两条交互命令
  分别因宽泛进程匹配和 Bash 括号拼写被标记为 `invalidated_diagnostic`；它们只读且没有
  改变正式运行，最终 `post-audit.sh` 完整通过。
- 有效证据：Git 外 `0700` 目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5e1-qwen25-formal-20261022-215207-Mxm3Ak/`
  含 105 个 `0600` 文件；known Worker token 与 credential-pattern 扫描均为 0 命中，
  `result.txt` SHA-256 为
  `679050d4665b61e566ea4801671095a3aa6f016782ff9ae2cc145950adccad5d`，`SHA256SUMS`
  SHA-256 为 `7126ec45f421e01d144030a8561d3e4cad6016df5e839423e37441cd71a77cb5`。
- 解释与状态：该结果证明 M5 的宿主机进程形态、单 GPU Lab、固定 Runner/Qwen2.5、CLI
  推理、幂等、冲突保护、所有权清理和 Python Worker 回滚路径，状态为
  `ready_for_review`。它仍不是 Managed、双 GPU 或容器化 Rust Worker 证据。
- 当前停止位置与下一步：系统已回到维护前状态；先在聊天中完成详细报告和用户审阅。
  用户接受后才记录 M5-E/M5 `accepted` 并讨论 M6-A，不自动执行 Managed 写入或新维护窗口。

### 2026-10-22：Qwen2.5 M5-E.1 与整个 M5 接受

- 验收：用户在收到正式 smoke 的功能、实现、运行证据、失败分类、清理和恢复报告后明确
  接受结果。M5-E.1、M5-E 与整个 M5 状态由 `ready_for_review` 更新为 `accepted`。
- 接受范围：宿主机进程形态的 Rust CLI 已证明单 GPU Lab 能以固定 Runner 和固定
  Qwen2.5 revision 完成部署、查询、日志、OpenAI-compatible completion/chat、同 spec
  幂等、异 spec 冲突保护、停止、删除与 cleanup；D085 的非 root cache ownership 和正常
  清理路径也已由真实 vLLM workload 验证。
- 证据身份：有效证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m5e1-qwen25-formal-20261022-215207-Mxm3Ak/`；
  `result.txt` SHA-256 为
  `679050d4665b61e566ea4801671095a3aa6f016782ff9ae2cc145950adccad5d`，`SHA256SUMS`
  SHA-256 为 `7126ec45f421e01d144030a8561d3e4cad6016df5e839423e37441cd71a77cb5`。
  待审结果检查点为 `bf86ded9a8560104b36015df727c4a5a9136e7e2`。
- 分类保留：遗漏 JSON 输出的首次预检继续为 `invalidated_preflight`；两条只读事后审计
  交互命令继续为 `invalidated_diagnostic`；Qwen-7B 的端口无效尝试和 Runner 不兼容
  `formal_failure` 也不因本次成功而改写。
- 非接受范围：本次不证明 Managed Model/ModelInstance/ModelFile 控制链、跨 Worker 或
  双 GPU 分布式推理、Rust Worker 容器化、故障中断后的 GPU 回滚重入或生产发布门禁。
- 文档校验：待审检查点的 `git diff --check` 通过；仓库级 `make lint` 因 90 主机没有
  `uv`、`pre-commit` 或 Python `pre_commit` 模块而无法启动。该检查点只改治理文档，
  没有生产代码变化。
- 当前停止位置：Python Server/Worker 健康并以原身份运行，Rust Worker 停止，正式 Lab、
  container、port、cache、watchdog 和 GPU0 计算进程均无残留。
- 下一项允许执行的工作：仅讨论并冻结 M6-A Managed 本地模型文件准备、状态所有权与
  验收设计。M6-A 设计和实现门禁获接受且真实写入另获授权前，不执行 Server Managed
  资源写入或新的 GPU 维护窗口。

### 2026-10-23：M6-A Managed 文件准备设计接受

- 目的：在 M5 Lab runtime 已接受后，把第一次 Managed 实现限制为 Server 状态所有权、
  Worker 端口分配和本地 ModelFile 准备，不提前引入 Docker/vLLM/GPU runtime。
- 源码纠正：固定 v2.2.3 commit
  `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365` 证明服务端口由 Worker 的
  `_assign_ports` 在写 `INITIALIZING` 前从 `40000-40063` 分配，而不是 Server 预先分配；
  旧文档表述已按代码优先原则纠正。
- 决策：用户接受 D086–D091。M6-A 停在 Server 权威 `STARTING`，`--managed-file-only`
  不构造 Docker client；本地 resolver 强制根目录、canonical symlink、完整分片、大小和
  ready/error 结果；每次完整 PUT 前按 ID 刷新并复核归属。
- CLI：Context、`model deploy/list/get/status/delete` 前移到 M6-A，新增
  `worker maintenance enable/disable`；logs 与 inference 留在 M6-B。真实流程不能依赖
  Web UI 或未文档化原始请求。
- 分段：M6-A.1 为离线 Worker 实现，M6-A.2 为离线 CLI 实现，M6-A.3 才是另获授权的
  真实 Server 无 Docker smoke。M6-A.3 将精确调度固定 Qwen2.5 到 Rust GPU0，但不得
  创建 container、申请 Docker GPU DeviceRequest 或运行推理，并须恢复原 Python Worker。
- 当前停止位置：只完成并接受设计，代码、Server、maintenance、容器、服务和 GPU 均未
  改变；本地既有 `output/` 继续不属于项目变更。
- 下一项允许执行的工作：只实施 M6-A.1 离线代码、fixture 和 fake/mock 测试，完成后
  在聊天中交付 D033 详细实现报告并等待验收。M6-A.2 和 M6-A.3 不自动开始。

### 2026-10-23：M6-A.1 离线 Worker 实现完成

- 状态：`ready_for_review`，不是 `accepted`。
- 实现：`gpustack-client` 增加单个 ModelInstance GET；Worker 新增 Managed 端口分配、
  允许根目录内的本地路径/完整分片解析、递归大小计算，以及由 desired-state snapshot
  触发、按资源 ID 去重的协调器。每次完整 PUT 前重新 GET 并复核 assignment、状态与
  source 关键字段；`STARTING` 和 READY 资源只产生 no-op。
- 安全边界：resolver canonicalize 输入和目录中的 symlink，拒绝根目录逃逸、相对路径、
  缺失或总数不一致的分片；错误消息不含原始路径且限制为 512 字符。端口分配排除同
  Worker 权威实例占用并通过可替换 bind probe 检查未知监听，不处置监听进程。
- 离线证据：固定 Rust 1.99.1、`Cargo.lock` 和 `--offline` 下，Client 契约测试 13 项、
  Managed 定向测试 17 项、全 workspace `--all-targets` 124 项及全部 doc-test 通过；
  `cargo fmt --check`、`cargo check --workspace --all-targets` 和
  `cargo clippy --workspace --all-targets -- -D warnings` 通过。90 主机没有 `uv`，因此依赖
  `uv run pre-commit` 的仓库级 `make lint` 未执行，未把缺失工具记为成功证据。
- 非执行项：没有读取真实 token，没有发出 Server 请求，没有连接 Docker socket/NVML，
  没有启动 Worker、容器或 vLLM，没有修改 maintenance、Python Worker、端口监听或 GPU。
- 当前停止位置：实现和离线门禁完成，等待聊天中的 D033 详细报告与用户验收。
- 下一项允许执行的工作：只交付并审阅 M6-A.1 报告；接受后才能记录验收检查点并开始
  M6-A.2 离线 CLI，实现之外的真实 Server/维护窗口仍须到 M6-A.3 单独授权。

### 2026-10-23：M6-A.1 离线 Worker 实现接受

- 决策：用户审阅详细实现报告后明确接受 M6-A.1；状态从 `ready_for_review` 变为
  `accepted`。
- 证据：实现提交 `976e80617bb9919949d276a4034970ea07a357e4`；Client 契约测试
  13 项、Managed 定向测试 17 项、全 workspace 124 项、doc-test、fmt、check 和
  `clippy -D warnings` 均通过。90 主机缺少 `uv`，仓库级 `make lint` 未执行的限制继续
  保留，不被本次接受改写。
- 接受范围：Managed 端口选择、本地 ModelFile 安全解析、完整写前刷新、按资源 ID 去重、
  assignment 漂移保护、ready/error 构造和 `STARTING` no-op 的离线实现与 fake/mock 证据。
- 明确非结论：没有真实 Server 请求，没有正式 `worker run --managed-file-only` 接线，
  没有 maintenance 变化、Docker/vLLM 容器、推理或 GPU 证据；M6-A.3 仍未授权。
- 当前停止位置：M6-A.1 已接受，源码、GitHub 与 90 主机均以实现提交为共同基线。
- 下一项允许执行的工作：只实施 M6-A.2 离线 Context、最小 Model CRUD/status 和 Worker
  maintenance CLI，完成后交付新的详细实现报告；M6-A.3 真实验证仍须另行明确授权。

### 2026-10-23：M6-A.2 离线 CLI 实现完成

- 状态：`ready_for_review`，不是 `accepted`。
- 实现：增加 `context add/use/list/remove`、`model deploy/list/get/status/delete` 和
  `worker maintenance enable/disable`。Context 只保存 Server URL 与 token 文件引用；
  Model 命令只调用类型化 Server client，不接触 Docker；maintenance 完整 PUT 会保留
  Server 返回的 Worker name 和 labels，并且 disable 与 delete/remove 均有确认门禁。
- 输出与等待：table/JSON 输出稳定并转义终端控制字符；`model deploy --wait` 在 stderr
  逐次报告观察到的 ModelInstance 状态转换，最终 JSON 不混入进度文本。配置错误、控制面
  错误和内部序列化错误继续分别使用退出码 10、30 和 1。
- 凭据边界：Context store 采用版本化 JSON、`0700` 父目录、`0600` 原子替换文件；token
  读取拒绝 symlink、组/其他用户可读模式、超限文件、非 UTF-8、首尾空白与控制字符。
  token 值不进入 Context、table/JSON、Debug、错误信息或请求调试输出。
- 离线证据：实现提交
  `aff61fe2c7e98c50d3b5d273f6fbc582877a633f`；固定 Rust 1.99.1 与 `--locked --offline`
  下，全 workspace `--all-targets` 140 项测试、全部 doc-test、fmt、check、Clippy
  `-D warnings` 和 build 通过。`Cargo.lock` SHA-256 为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`；从干净实现提交
  重建的 `gpustack-rs` SHA-256 为
  `a6dfb727935e4b33c13795a845670977104d701850fa017b9cbc702cf4cc0106`，内嵌 commit
  `aff61fe2c7e9`。90 主机仍缺少 `uv`，所以依赖它的仓库级 `make lint` 未执行，未把缺失
  工具记作成功证据。
- 非执行项：没有读取真实运维 token，没有连接真实 Server、Docker socket 或 NVML，
  没有启动 Rust Worker、创建/删除 Model 或容器、改变真实 maintenance、停止 Python
  Worker、申请 GPU 或运行推理。M6-A.3 仍未授权。
- 当前停止位置：实现、离线门禁、Git 提交和 fork 推送完成，等待聊天中的 D033 详细报告
  与用户验收。
- 下一项允许执行的工作：只交付并审阅 M6-A.2 报告；用户接受后才能记录接受检查点并
  讨论 M6-A.3 的独立只读预检与真实无 Docker smoke，不能自动执行。

### 2026-10-23：M6-A.2 离线 CLI 实现接受

- 结果与状态：用户审阅 D033 详细实现报告后确认无问题；M6-A.2 由
  `ready_for_review` 更新为 `accepted`。
- 接受证据：实现提交为 `aff61fe2c7e98c50d3b5d273f6fbc582877a633f`，待审治理检查点
  为 `6a55c8d98ea5a6d0bfdd9dea35e8fa12bef6c329`。固定 Rust 1.99.1 下 140 项 workspace
  测试、全部 doc-test、fmt、locked/offline check、Clippy `-D warnings` 和 build 均通过；
  `Cargo.lock` 与干净实现提交二进制 SHA-256 分别为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b` 和
  `a6dfb727935e4b33c13795a845670977104d701850fa017b9cbc702cf4cc0106`。
- 接受范围：版本化且受权限保护的 Context store、类型化最小 Model CRUD/status、保留
  Worker name/labels 的完整 maintenance PUT、危险操作确认、稳定 table/JSON 和退出码、
  `model deploy --wait` 状态转换，以及 mock transport 契约测试。
- 明确非结论：本次接受不证明真实凭据、真实 Server 写入、真实 maintenance、Managed
  Worker 联调、Python Worker drain、Docker/vLLM、推理或 GPU 能力；M6-A.3 未获执行授权。
- 当前停止位置：M6-A.2 已接受，代码、治理文档、fork 与 90 主机工作树保持同一 Git
  基线；运行中的 Python Server/Worker 和 GPU 环境没有因本阶段发生变化。
- 下一项允许执行的工作：只讨论并冻结 M6-A.3 的独立预检、真实无 Docker smoke、维护
  窗口和回滚 runbook；任何真实环境写操作仍须用户另行明确授权。

### 2026-10-24：M6-A.2.1 离线生产入口接线修订接受

- 发现：M6-A.1 已实现 `ManagedCoordinator`，M6-A.2 已实现控制面 CLI，但正式
  `WorkerRunArgs` 只有 control-plane-only 和 resource-api-only；文档中的
  `worker run --managed-file-only` 尚无生产调用方，不能直接作为 M6-A.3 的验证入口。
- 决策：用户接受 D092–D094，在真实 smoke 前增设 M6-A.2.1。该阶段增加互斥 CLI mode，
  复用持久 Worker identity、system/NVML、Worker API、metrics 和 control plane，接入
  Managed coordinator，并以结构化脱敏事件记录状态观察和协调结果。
- 安全边界：启动时要求 Worker 已处于 maintenance，但 Rust 进程不得自动修改它；不得
  读取真实 token、连接真实 Server、停止 Python Worker、访问 Docker socket、构造
  WorkloadSpec、创建容器、申请 GPU 或运行推理。全部门禁只使用 fixture/fake/mock。
- 状态：修订已冻结，M6-A.2.1 为 `running`；M6-A.3 仍未授权。
- 下一项允许执行的工作：只完成 M6-A.2.1 源码、离线测试、质量门禁和 D033 详细实现
  报告。报告获用户接受前，不进入真实预检或维护窗口。

### 2026-10-24：M6-A.2.1 离线生产入口接线完成

- 结果与状态：M6-A.2.1 为 `ready_for_review`。实现提交
  `e1e3ee4a662099c1acfc60a8cfae0c8129b7d762` 把正式
  `worker run --managed-file-only` 接到共享资源 supervisor 和 M6-A.1
  `ManagedCoordinator`；`dc53b9aedd6465a0564ecc07aeda03b1cf0c70fb` 补齐三种受限
  Worker mode 的 CLI help。两项均已推送 fork。
- CLI 与生命周期：三种 mode 两两互斥且必须显式选择。managed-file-only 复用持久身份、
  system/NVML 资源、只读 Worker API、metrics、heartbeat/status 与三资源 full-sync/watch；
  启动先验证 Server Worker maintenance 已启用，再把 control-plane desired-state revision
  交给 coordinator。进程本身不修改 maintenance。
- 协调与观察：协调结果携带 watch 快照中的观察状态。结构化事件记录资源类型、数字 ID、
  观察状态、端口分配/复用、ModelFile 路径数量与字节数、有界错误或 no-op 理由；因此
  `STARTING` 会明确记录为 no-op。优雅退出摘要保存最终 desired 集合/版本、各结果计数和
  control-plane health，不记录 token 或模型路径。
- 安全边界：model roots 在创建网络 client 前 canonicalize 并失败关闭；启动要求持久
  per-Worker identity 和 maintenance。生产 resource supervisor 源码静态审计没有
  `gpustack_runtime`、Docker client、`WorkloadSpec` 或 `docker_socket` 引用，且本阶段没有
  新依赖，`Cargo.lock` SHA-256 仍为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`。
- 离线验证：固定 Rust 1.99.1 下 `cargo fmt --check`、workspace all-targets locked/offline
  check、workspace locked/offline Clippy `-D warnings`、test、doc-test 和 build 全部通过；
  workspace 共 142 项测试。新增覆盖 mode 互斥、maintenance profile、观察状态随 revision
  进入协调器、`STARTING` no-op 事件、结果计数和旧 resource metrics mode 标签兼容。
- 构建证据：从干净提交 `dc53b9ae` 重建的 debug CLI 报告
  `git_commit=dc53b9aedd64`、`rust_toolchain=1.99.1`，SHA-256 为
  `9009d9486f39e6aca9f648aae5c92a11c7b08c70c500d3a09bd5492ecde9e619`；帮助输出列出并解释
  `--control-plane-only`、`--resource-api-only` 和 `--managed-file-only`。
- 外部副作用：没有启动 Rust Worker、读取真实 token、连接真实 Server API、改变
  maintenance、停止 Python Worker、访问 Docker socket、创建容器、申请 GPU 或运行推理。
- 漂移审计：目标、固定 Server v2.2.3 契约、R1 单 Worker/单 GPU 范围、D086
  `STARTING` 边界、D087–D090 状态/端口/文件/CLI 所有权和 M6-A.3 单独授权均未改变；
  本次只修复阶段分解与生产入口缺口，结论为 `aligned`。
- 当前停止位置：实现、离线证据、代码提交和 fork 推送完成，等待聊天中的 D033 详细报告
  与用户验收；这不证明真实 Server 状态链、真实 maintenance 或部署能力。
- 下一项允许执行的工作：只交付并审阅 M6-A.2.1 报告。用户接受后才能记录验收检查点
  并讨论 M6-A.3；真实预检或维护窗口不自动开始。

### 2026-10-24：M6-A.2.1 离线生产入口接线接受

- 结果与状态：用户审阅 D033 详细实现报告后确认无问题；M6-A.2.1 从
  `ready_for_review` 更新为 `accepted`。
- 接受证据：实现提交为 `e1e3ee4a662099c1acfc60a8cfae0c8129b7d762`，CLI 帮助补充
  提交为 `dc53b9aedd6465a0564ecc07aeda03b1cf0c70fb`，待审治理检查点为
  `9b923f5838c4126152a9edec30a2a75192839195`。固定 Rust 1.99.1 下 142 项 workspace
  测试、doc-test、fmt、locked/offline all-targets check、Clippy `-D warnings` 和 build
  全部通过；干净二进制 SHA-256 为
  `9009d9486f39e6aca9f648aae5c92a11c7b08c70c500d3a09bd5492ecde9e619`。
- 接受范围：显式且互斥的 `--managed-file-only` CLI、共享资源 supervisor、持久身份和
  maintenance 启动门禁、control-plane desired-state 到 `ManagedCoordinator` 的生产接线、
  结构化脱敏事件、退出摘要和旧 resource-only 行为兼容。
- 明确非结论：本次接受不证明真实 Worker token、真实 Server 状态写入、maintenance
  切换、Python Worker drain、Docker/vLLM、推理或 GPU 能力；M6-A.3 尚未获执行授权。
- 漂移审计：接受结论只使用冻结离线证据，没有把未执行的真实 smoke 提升为通过；目标、
  D086 `STARTING` 边界和 M6-A.3 单独授权继续有效，结论为 `aligned`。
- 当前停止位置：M6-A.2.1 已接受，代码、治理文档、fork 与 90 主机工作树保持同一 Git
  基线；本次验收检查点不读取或改变远程运行服务状态。
- 下一项允许执行的工作：只讨论并冻结 M6-A.3 的独立只读预检、真实无 Docker smoke、
  维护窗口、证据和回滚 runbook；任何真实环境操作仍须用户另行明确授权。

### 2026-10-24：M6-A.2.2 ModelFile 清理 CLI 修订冻结

- 发现：源码核对确认 Model 删除会级联删除 ModelInstance，但独立 ModelFile 缓存记录不会
  自动删除；仅使用现有 `model delete` 无法证明 M6-A.3 测试资源零残留。
- 决策：用户接受 D095–D097，在真实 smoke 前增设 M6-A.2.2，增加
  `model file get <id>` 与 `model file delete <id> --yes`。删除只针对正整数 ID，先读取最新
  对象并限制为有 Worker 归属和非空本地路径的 `local_path` ModelFile，随后固定以
  `cleanup=false` 删除 Server 元数据；本地 Qwen2.5 文件必须保留。
- 状态：M6-A.2.2 为 `running`。本机、fork 和 90 主机在开始时共同位于
  `3f7dbb2c159548bf73c1c3a771dd7969d2d02bb4`；90 工作树干净，本地只有既有且无关的
  `output/`。
- 漂移审计：该修订补全 D091 已冻结的测试资源清理闭环，不改变 D086 `STARTING` 边界、
  固定模型/Worker/GPU/Runner 或真实 smoke 的解释，结论为 `aligned`。
- 外部副作用：本次修订只授权文档、Rust 源码和离线测试；不读取真实 token、不连接真实
  Server、不改变 maintenance、不停止 Python Worker，也不访问 Docker 或 GPU。
- 当前停止位置：设计已冻结，开始实现和离线验证；尚无实现或真实环境结论。
- 下一项允许执行的工作：只完成 M6-A.2.2 实现、mock/CLI 测试、固定 Rust 质量门禁、提交
  与详细报告。报告获用户接受前，不进入 M6-A.3 预检或维护窗口。

### 2026-10-24：M6-A.2.2 ModelFile 清理 CLI 实现完成

- 结果与状态：M6-A.2.2 为 `ready_for_review`，不是 `accepted`。设计检查点提交为
  `3fd938abb34e043b7ef31002b68d9429534d1e64`，实现提交为
  `f19a8fcd41ed8368931509ae3120a6b0d7098043`，均已推送 fork。
- 实现：在类型化 client 中增加固定 `cleanup=false` 的 ModelFile 元数据删除请求；CLI 增加
  `model file get <id>` 和 `model file delete <id> --yes`。删除只接受正整数 ID，确认后重新
  GET 最新对象，限制为有 Worker 归属和非空本地路径的 `local_path` ModelFile，再删除
  Server 记录；输出明确报告 `local_files_preserved=true`。
- 安全与测试：确认缺失和非法 ID 均在网络请求前失败；非本地来源只允许 GET 校验且不得
  发出 DELETE；正式删除请求精确验证为
  `/v2/model-files/{id}?cleanup=false`；mock 请求和输出均不包含 operator token。
- 质量证据：固定 Rust 1.99.1 下 144 项 workspace 测试、全部 doc-test、`cargo fmt`
  check、locked/offline all-targets check、Clippy `-D warnings` 和 locked/offline build 全部
  通过。`make lint` 已执行但 90 主机缺少 `uv`，在 pre-commit 启动前以 status 127 退出；
  该环境限制不被记为通过，也没有触发新的依赖安装。
- 构建证据：从干净提交 `f19a8fcd` 重建的 debug CLI 报告
  `git_commit=f19a8fcd41ed`、`rust_toolchain=1.99.1`，SHA-256 为
  `4e601e9675852515652dc55bde272a906958f143db30b987a95f0ef7754e7a82`；Cargo.lock SHA-256
  保持 `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`。
- 外部副作用：没有读取真实 token、连接真实 Server、创建或删除真实 ModelFile、改变
  maintenance、停止 Python Worker、访问 Docker socket、创建容器或使用 GPU。
- 漂移审计：实现与 D095–D097 对齐，只补全 D091 的清理能力；D086 `STARTING` 边界和
  M6-A.3 单独授权继续有效，结论为 `aligned`。
- 当前停止位置：实现、离线证据、代码提交和 fork 推送完成，等待聊天中的详细实现报告与
  用户验收。
- 下一项允许执行的工作：只交付并审阅 M6-A.2.2 报告。接受后才能记录验收检查点并讨论
  M6-A.3.0 只读预检；真实 Server 写入和维护窗口仍未授权。

### 2026-10-24：M6-A.2.2 ModelFile 清理 CLI 接受

- 结果与状态：用户审阅详细实现报告后确认无问题；M6-A.2.2 从 `ready_for_review` 更新为
  `accepted`。
- 接受证据：设计检查点为 `3fd938abb34e043b7ef31002b68d9429534d1e64`，实现提交为
  `f19a8fcd41ed8368931509ae3120a6b0d7098043`，待审治理检查点为
  `64b56abaa6f9cd39c8e2b8790f4010256108024e`。固定 Rust 1.99.1 下 144 项 workspace
  测试、doc-test、fmt、locked/offline all-targets check、Clippy `-D warnings`、build 和
  干净二进制身份继续作为接受依据。
- 接受范围：类型化 `model file get/delete`、正整数与显式确认门禁、删除前最新 GET、
  `local_path`/Worker/路径安全检查、Server 引用冲突和固定 `cleanup=false` 元数据删除语义。
  宿主机模型文件删除不在该命令能力范围内。
- 已知限制：仓库级 `make lint` 因 90 主机缺少 `uv` 未能启动 pre-commit；该限制继续保留，
  不因用户接受而改写为通过。
- 明确非结论：本次接受不证明真实 operator token、真实 ModelFile 查询或删除、真实 Server
  状态链、maintenance 切换、Python Worker drain、Docker/vLLM、推理或 GPU 能力。
- 漂移审计：接受只使用已冻结的离线证据，没有把未执行的 M6-A.3 提升为通过；D086
  `STARTING` 边界、D091 清理要求和真实环境分段授权均未改变，结论为 `aligned`。
- 当前停止位置：M6-A.2.2 已接受；本次验收只核对 Git 基线，没有重新探测或改变 90 主机
  上的 Server、Worker、Docker、端口或 GPU 运行状态。
- 下一项允许执行的工作：只讨论并冻结 M6-A.3.0 只读预检和 M6-A.3.1 维护窗口 runbook；
  M6-A.3.0 的实际远程检查与 M6-A.3.1 的任何真实写操作仍须分别明确授权。

### 2026-10-24：M6-A.3 真实文件准备验证手册冻结

- 目的：在第一次真实 Managed 文件准备写入前，固定可证伪主张、输入、两级授权、状态
  证据、停止条件、清理和 Python Worker 恢复顺序。
- 决策与状态：用户接受 D098–D102。M6-A.3.0 为独立只读预检，M6-A.3.1 为预检通过并
  共同审阅后另获授权的维护窗口；手册状态为 `frozen`。静态核对同时发现当前 CLI 缺少
  预检需要的只读 Server Worker 查询和按 Worker 的 ModelFile 列表，因此 M6-A.3.0 为
  `not_ready`，M6-A.3.1 为 `not_started`。
- 固定输入：Server v2.2.3/`1cfcbbff`、Rust Worker `rust-m3d-r760xa`、固定本地
  Qwen2.5 revision/path、Model name `m6a3-qwen25-05b-gpu0`、固定 Runner digest、GPU0、
  TP=1、2048 context、0.5 GPU memory、dtype auto 和 eager。正式部署禁止 `--wait`。
- 接受边界：必须以连续证据证明 `SCHEDULED -> INITIALIZING -> DOWNLOADING -> STARTING`
  和 ModelFile `downloading -> ready`，随后在 `STARTING` 观察 60 秒；不得出现 Docker
  client/container、vLLM、inference listener、GPU compute process、可归因显存增长或
  `RUNNING`。
- 隔离与回滚：正式维护窗口仍停止并恢复精确 Python Worker，以避免同一物理 GPU 的两个
  Worker reporter 削弱结果归因。清理先恢复 Rust maintenance，再删除精确 Model/
  ModelInstance 和 `cleanup=false` 的 ModelFile 元数据，核对本地模型不变，停止精确 Rust
  PID，最后恢复原 Python Worker 并验证资源 ID、容器、端口和 GPU 零残留。
- 证据：完整协议见 `rust/docs/m6a3-managed-file-runbook.md`；原始运行证据未来写入 Git 外
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal`，目录在预检时
  必须尚不存在。文档冻结本身没有生成任何运行证据。
- 漂移审计：方案保留 D086 `STARTING` 边界、D087 Worker 端口责任、D088 本地路径规则、
  D089 写前刷新、D090 CLI-first 和 D091 独立授权；没有把 M5 Lab 或 M6 离线 artifact
  提升为 Managed 证据，结论为 `aligned`。
- 新发现前置条件：当前 CLI 只有 `worker maintenance enable|disable` 与
  `model file get/delete`。若直接执行预检，maintenance/身份和同路径 ModelFile 冲突只能
  借助 Web UI 或未文档化原始请求，违反 D090。候选补充接口为
  `worker get <worker>` 和 `model file list --worker <worker>`；接口及新增门禁尚未获得用户
  接受或实现，不能默认为授权。
- 外部副作用：本次只修改治理文档，没有连接真实 Server、读取 token、启动 Rust Worker、
  改变 maintenance、停止 Python Worker、访问 Docker 或使用 GPU。
- 当前停止位置：M6-A.3 方法已冻结，但 CLI 前置缺口未关闭，M6-A.3.0 尚未执行。
- 下一项允许执行的工作：只讨论并冻结最小只读 CLI 前置门禁。该门禁实现、离线验证、
  D033 详细报告和用户接受完成后，才能请求 M6-A.3.0 的单独执行授权。

### 2026-10-24：M6-A.2.3 只读预检 CLI 设计冻结

- 决策与状态：用户接受 D103–D106，将 `worker get <worker-id-or-exact-name>` 和
  `model file list --worker <worker-id-or-exact-name>` 冻结为 M6-A.2.3；阶段进入离线实现，
  尚未达到 `ready_for_review`。
- Worker 契约：数字 selector 按 ID，其他值按精确名称解析；无结果或重名失败关闭。输出
  采用安全白名单，不透传 extensions、provider config、principal ID 或未知字段，也不伪造
  固定 v2.2.3 public schema 没有的 `worker_uuid`。
- ModelFile 契约：强制 `--worker` scope，先解析唯一 Worker，再请求其 ModelFile，按 ID
  稳定排序；JSON 与现有 get schema 一致，table 使用固定摘要列，空列表成功。
- 实现与证据边界：不新增依赖，不实现 ModelInstance list；只允许源码、fixture/mock、
  文档和离线质量门禁。不得读取真实 token、连接真实 Server、改变 maintenance、停止
  Python Worker、访问 Docker 或使用 GPU。
- 漂移审计：新增门禁只关闭 D090 CLI-first 前置缺口，D086 `STARTING` 边界以及
  D098–D102 的预检/维护窗口授权保持不变，结论为 `aligned`。
- 下一项允许执行的工作：完成 M6-A.2.3 源码与离线测试，提交 D033 详细报告。即使该阶段
  获接受，M6-A.3.0 仍须另行明确执行授权。

### 2026-10-24：M6-A.2.3 只读预检 CLI 实现完成

- 结果与状态：`worker get <worker-id-or-exact-name>` 和
  `model file list --worker <worker-id-or-exact-name>` 已完成实现、离线测试、提交和 fork
  推送；阶段为 `ready_for_review`，尚未接受。
- Git 证据：设计检查点为 `775ea707801a2650d1092758c37b2c4a8d55a74a`，实现提交为
  `1130546ca89f99f59dc318d9694a6552a023fd8a`。本机、fork 和 90 工作树同步到实现提交，
  目标 tracked 文件干净。
- 实现证据：Worker 数字 ID/精确名称解析、正整数门禁、无结果/重名失败、安全白名单
  table/JSON 和 GPU 数量摘要已覆盖；ModelFile 列表强制 Worker scope、调用类型化
  `/v2/model-files?page=-1&worker_id=<id>`、按 ID 排序并支持空列表。
- 测试证据：固定 Rust 1.99.1 下 152 项 workspace 测试、全部 doc-test、fmt、
  locked/offline all-targets check、Clippy `-D warnings` 和 locked/offline build 全部通过。
  mock 覆盖 ID/精确名称、URL 编码、无结果、重名、401/403/404/5xx、敏感扩展排除、稳定
  排序、table/JSON 与空列表。
- 构建证据：从干净实现提交重建的 debug CLI 报告
  `git_commit=1130546ca89f`、`rust_toolchain=1.99.1`，SHA-256 为
  `fd20877b521e14558b2e76ab47e716548eb708c0b30044969ed12d7203e4579c`；Cargo.lock SHA-256
  保持 `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`，没有新增依赖。
- 仓库级 lint：`make lint` 已执行，但 90 主机仍缺少 `uv`，在 pre-commit 启动前以
  status 127 退出；该环境限制不记为通过，也没有安装新工具。
- 外部副作用：没有读取真实 Context/token、连接真实 Server、改变 maintenance、停止
  Python Worker、访问 Docker socket、创建容器、申请 GPU 或运行推理。
- 漂移审计：实现与 D103–D106 对齐，只补齐 D090 的只读 CLI 证据入口；D086
  `STARTING` 边界和 D098–D102 的分段授权未改变，结论为 `aligned`。
- 当前停止位置：等待聊天中的 D033 详细实现报告和用户验收；M6-A.3.0 尚未执行且仍为
  `not_ready`。验收本阶段也不会自动授权预检或维护窗口。

### 2026-10-24：M6-A.2.3 只读预检 CLI 接受

- 结果与状态：用户审阅 D033 详细实现报告后确认无问题；M6-A.2.3 从
  `ready_for_review` 更新为 `accepted`。
- 接受证据：设计检查点为 `775ea707801a2650d1092758c37b2c4a8d55a74a`，实现提交为
  `1130546ca89f99f59dc318d9694a6552a023fd8a`，待审治理检查点为
  `1a756a7d7f3be9ead1649dbaf2cbda16ed23ae02`。固定 Rust 1.99.1 下 152 项 workspace
  测试、全部 doc-test、fmt、locked/offline check、Clippy `-D warnings`、build 和干净
  二进制身份继续作为接受依据。
- 接受范围：`worker get` 的 ID/精确名称解析、安全白名单 table/JSON，以及强制 Worker
  scope、按 ModelFile ID 稳定排序的 `model file list`。没有接受全局 Worker/ModelFile
  枚举、ModelInstance list 或新的 Server API。
- 已知限制：`make lint` 仍因 90 主机缺少 `uv` 未能启动 pre-commit；该限制没有因用户
  接受而改写为通过，也没有安装新依赖。
- 明确非结论：本次接受只证明离线 CLI、mock 契约和构建门禁，不证明真实 operator
  token、真实 Worker/ModelFile 响应、Server 状态链、maintenance、Python Worker drain、
  Docker/vLLM、推理或 GPU 能力。
- 漂移审计：接受没有改变 D086 `STARTING` 边界、D098–D102 的验证协议或两级授权；没有
  把离线 artifact 提升为真实 Managed 证据，结论为 `aligned`。
- Git 状态：接受前复核本机、fork 和 90 均为 `1a756a7d`；90 tracked 工作树干净，本机
  仅有既存未跟踪 `output/`，未纳入提交。
- 当前停止位置：M6-A.2.3 已接受；M6-A.3.0 从 CLI 缺口导致的 `not_ready` 更新为
  `ready_for_authorization`，但尚未连接真实 Server 或执行任何预检检查。
- 下一项允许执行的工作：只讨论或由用户单独明确授权 M6-A.3.0。即使预检通过，M6-A.3.1
  的 Server 写入、maintenance 切换和 Python Worker 维护窗口仍须新的明确授权。

### 2026-10-24：M6-A.3.0 因缺少 operator Context 停止

- 授权与范围：用户在 M6-A.2.3 接受后确认继续，授权执行 M6-A.3.0 只读预检。范围允许
  读取既有 Context/token、查询真实 Server/Worker/ModelFile、检查文件/Docker/GPU/端口
  并建立 Git 外证据；禁止 Server 写入、maintenance 变化、停止 Python Worker、启动 Rust
  Worker、容器、GPU workload 或推理。
- 源码门禁：本机、fork 和 90 均为治理提交
  `e0a4d1c0d32dde94be6e6289340931ccbff72623`，90 tracked 工作树干净；M6-A.2.2
  `f19a8fcd` 和 M6-A.2.3 `1130546c` 均为祖先，Cargo.lock SHA-256 保持
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`。
- 无效封装尝试：首次第 1 组命令的检查内容均显示通过，但本机 PowerShell 管道给远端脚本
  末行引入 CRLF，使 `exit 0` 参数解析失败。该尝试发生在证据目录建立前，未改变文件或
  外部状态，分类为 `invalidated_harness`；改用无 CRLF 的 Base64 传输后同一检查组正式
  通过。
- 构建证据：从干净治理 HEAD 使用固定 Rust 1.99.1 和 locked/offline 依赖重建 debug
  CLI；内嵌 commit 为 `e0a4d1c0d32d`，二进制 SHA-256 为
  `813a18e1746585c0766cacfd9fc6adce0f5747714372c592512c691a6de0099c`。
- 停止事实：正式 CLI `context list` 返回空数组，Context 数量和 active Context 数量均为
  0；`~/.config/gpustack-rs` 不存在。第 2 组因此在读取 token、请求 `/version`、查询 Worker
  或模型之前按硬门禁停止。M6-A.3.0 状态为 `stopped_preflight`，不是
  `passed_preflight`。
- 非评分诊断：90 上仍有 mode 0600 的 M3 cluster registration token，以及 mode 0600 的
  Rust Worker identity/per-Worker token；它们分别属于注册和 Worker system principal，不能
  代替 operator Context，未读取其内容。
- 证据：停止证据位于
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal`，目录 mode 0700，
  7 个文件均为 0600，秘密扫描通过；`manifest.sha256` 自身 SHA-256 为
  `d5875fbe699bd7a54a79309ccf154e8376c18c9f39d74685b9f365ee91711eda`。固定证据路径现在
  已被本次停止占用，不得删除或静默覆盖。
- 外部副作用：只发生 Cargo artifact 清理/重建和 Git 外证据写入。没有读取任何 token
  内容，没有发出 Server 请求，没有改变 maintenance、停止 Python Worker、启动 Rust
  Worker、访问 Docker socket、创建容器、申请 GPU 或运行推理。
- 漂移审计：按 D098 的只读边界和手册停止条件执行，没有把缺失前置条件绕过为 curl、
  cluster token 或 Worker token，也没有把部分第 1 组证据提升为预检通过，结论为
  `aligned`。
- 当前停止位置：M6-A.3.0 停在 operator Context 前置条件；M6-A.3.1 仍为 `not_started`
  且未授权。
- 下一项允许执行的工作：只讨论并冻结如何安全获得 operator token、创建 active Context，
  以及如何保留本次证据并为重跑提供未使用路径。完成准备后也必须重新检查外部漂移并获得
  新的 M6-A.3.0 执行授权。

### 2026-10-24：M6-A.3 operator Context 准备门禁冻结并获授权

- 源码核查：固定 Server `1cfcbbff` 的 `POST /auth/login` 接受表单认证但只把默认 120 分钟
  JWT 写入 `gpustack_session` cookie；Rust `ReqwestTransport` 固定使用 Bearer。Server 的
  `authenticate_request` 对 cookie 解码 JWT、对 Bearer/X-API-Key 调用 API Key 校验，因此
  login JWT 不能直接作为 Rust Context token。
- 决策：用户接受 D107–D110。创建唯一 `rust-worker-m6a3-operator-20261024` API Key，
  scope 仅 `management`、有效期 7 天；token 文件固定为
  `/home/wujiaxing2/.config/gpustack-rs/credentials/m6a3-operator.token`，active Context 固定为
  `lab90`。不复用 Cluster 或 Worker system credential。
- 授权：用户明确同意该一次 API Key Server 写入和本地 Context/token 写入。授权不包含
  maintenance、Model/ModelInstance/ModelFile、Python Worker、Rust Worker、Docker、GPU、
  推理或重跑 M6-A.3.0。
- secret 边界：管理员用户名和密码只由用户在 90 终端无回显输入；密码、session cookie、
  完整 Key 响应只允许进入 mode 0600 临时文件，验证后逐文件清除，不进入参数、终端、聊天、
  Git 或证据。此前聊天中出现的密码不得被助手复用。
- 证据滚动：第一次停止证据目录 `m6a3-formal` 保持不可变；下一次获授权的完整预检固定使用
  尚未创建的 `m6a3-formal-attempt-2`。准备完成不自动开始预检，仍需重新检查漂移并获得新
  授权。
- 漂移审计：凭据准备是第一次预检暴露出的真实前置条件；API Key 创建是经用户单独授权的
  intentional change。它不放宽 D098–D102 的只读预检、维护窗口、状态链或回滚门禁，结论为
  `intentional_change_approved`。
- 当前停止位置：设计和授权已完成，状态为 `authorized_pending_human_secret_entry`；等待
  用户在 90 主机执行交互命令并返回脱敏结果。
- 下一项允许执行的工作：只执行 Context 准备脚本、确认临时 secret 已清除，并用正式 CLI
  只读查询精确 Rust Worker。成功后记录准备证据，但不得自动重跑 M6-A.3.0。

### 2026-10-24：第一次 operator 交互登录被拒绝并安全清理

- 用户在 90 主机执行固定辅助脚本并输入本地管理员用户名和隐藏密码；`POST /auth/login`
  返回 401，脚本在调用 API Key 创建 endpoint 前按失败关闭，未重试也未输出凭据。
- 清理复核：最终 token 文件和 `contexts.json` 均不存在，`.m6a3-context.*` 临时秘密目录为
  0；Server health 与既有 Python Worker health 均为 200。因此本次没有创建 API Key、
  Context 或其他 Server 资源，也没有影响 Worker。
- 判定：这是凭据输入/认证失败，不是 M6-A.3.0 预检结果，不能提升为 Context 准备通过。
  D107–D110 和用户对一次专用 API Key 创建的授权保持有效；状态仍为
  `authorized_pending_human_secret_entry`。
- 下一项允许执行的工作：用户先确认当前本地管理员凭据，再运行同一受保护脚本。若再次
  返回 401，则停止重复尝试，转入只读认证配置与账户状态诊断。

### 2026-10-24：第二次 operator 登录被拒绝并转入认证恢复等待

- 用户明确要求助手使用其凭据登录。为避免把密码放入工具参数和审计记录，用户在 90 主机
  将密码无回显写入 mode 0600 临时文件；助手只引用固定路径向同一受审计脚本提供标准输入。
- 结果：临时文件 metadata 检查通过，但正式 `POST /auth/login` 再次返回 401；脚本仍在
  API Key 创建前失败关闭。外层 trap 删除密码文件，内层 trap 删除表单/cookie 临时文件；
  最终 token、Context 和 `.m6a3-context.*` 目录均不存在。
- 只读诊断：公开 `/auth/config` 显示没有 external auth、OIDC 或 SAML；Server 容器没有通过
  environment、command 或 config-file 参数覆盖管理员用户名。Server 和 Python Worker
  health 均为 200，近期容器日志没有提供额外的脱敏认证原因。
- 判定：两种独立输入路径对默认本地管理员身份均得到相同 401，当前实际密码与输入不匹配；
  不能继续猜测或把认证失败归因于 Context。凭据准备状态更新为
  `waiting_for_local_auth_recovery`，不是 M6-A.3.0 预检失败。
- 下一项允许执行的工作：由用户在新的浏览器会话验证当前本地登录；若无法登录，则先讨论
  官方密码恢复的影响并获得单独写授权。认证恢复前不再调用登录 endpoint，不创建 API Key，
  也不开始第二次预检。

### 2026-10-26：operator Context 通过 Web 管理会话恢复并验收

- 认证纠偏：用户随后确认此前多次 401 均包含密码误输。第三次受保护文件尝试仍返回 401，
  外层 trap 删除密码文件；只读数据库核对仅确认 `admin` 为启用的 Local 平台管理员和密码
  行有效，没有读取密码哈希。此后停止调用 `/auth/login`，没有执行密码重置。
- 泄露处置：用户曾把一个完整推理 API Key 发到聊天和截图；该 Key 立即视为泄露，未被助手
  使用，用户从 Web 页面删除。随后创建的临时网页 Key 在 mode 0600 文件中验证管理 API
  返回 403，证明它只有推理权限；本地副本随即删除，Server 记录由用户在 Web 页面删除。
- 正式创建：用户通过既有已认证 Web 管理会话调用正式 `/v2/api-keys`，把完整值直接无回显
  写入 90 主机，不进入聊天、工具参数或终端输出。API 权威核对发现该 Key 实际为永久且
  scope 为 `management,inference`，与冻结契约不符，因此未创建 Context。
- 最小权限修复：用不合规 Key 创建 ID 18、30 分钟、仅 `management` 的桥接 Key 并将恢复
  值保存在 mode 0600 文件；验证桥接管理能力后删除 ID 17，创建 ID 19、同名
  `rust-worker-m6a3-operator-20261024`、仅 `management`、7 天到期
  `2026-11-02T08:49:57.571942Z` 的正式 Key，原子替换 token 后删除桥接 Key 和恢复文件。
- Context 验收：`lab90` 指向 `http://127.0.0.1/` 和固定 token 文件并处于 active；token 与
  `contexts.json` 均为 owner `wujiaxing2`、mode 0600、单链接。正式 CLI
  `worker get rust-m3d-r760xa` 成功读取 ID 5、maintenance Rust Worker，证明只读管理链路
  可用。Server health、Python Worker health/metrics 均为 200，90 Git 工作树保持干净。
- 清理与证据：临时密码、cookie、创建响应、网页引导、桥接和修复文件残留均为 0。脱敏证据
  位于 `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-operator-context-20261026`，
  目录 mode 0700、6 个文件均为 0600，秘密扫描通过；`manifest.sha256` 自身 SHA-256 为
  `910bf0143f09f7388005007a6d8af1329e900dc9055c87bec7e4d357008e10e9`。正式第二次预检目录
  `m6a3-formal-attempt-2` 仍未创建。
- 漂移与授权：最终状态完全符合 D107–D110，恢复路径冻结为 D111–D113。没有改变 Worker、
  maintenance、Model/ModelInstance/ModelFile，没有停止 Python Worker、启动 Rust Worker、
  访问 Docker、创建 workload、使用 GPU 或推理。Context 准备状态为
  `operator_context_ready`，不是 `passed_preflight`。
- 下一项允许执行的工作：只讨论或由用户重新明确授权第二次 M6-A.3.0 只读预检。即使预检
  通过，M6-A.3.1 的 Server 写入、maintenance 切换和 Python Worker 维护窗口仍须新的明确
  授权。

### 2026-10-26：第二次 M6-A.3.0 因 Worker identity 漂移停止

- 授权与范围：用户在 operator Context 验收报告后回复“没问题”，明确允许执行第二次
  M6-A.3.0 只读预检。范围仅包含冻结源码构建、真实 GET/CLI 查询、文件/GPU/端口/Docker
  只读基线和 Git 外证据；不包含任何 Server 写入、maintenance 变化、停止 Python Worker、
  启动 Rust Worker、Docker/GPU workload 或推理。
- 源码门禁：本机、fork 和 90 均为 `e50717982a93645df8a9c1b261199376771c736d`，90 tracked
  工作树干净；M6-A.2.2 `f19a8fcd` 与 M6-A.2.3 `1130546c` 均为祖先，后续 Rust 源码、
  manifest、toolchain 和 `Cargo.lock` 无漂移。`Cargo.lock` SHA-256 为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`。
- 构建证据：使用固定 Rust/Cargo 1.99.1、`--locked --offline` 从冻结提交重建 CLI；内嵌
  commit 为 `e50717982a93`，二进制 SHA-256 为
  `bd3b07fc358c88abc3fd733934cdbc52daa12164c7571238640514ec70544dae`。
- 硬停止事实：`m3d/managed/worker-identity.json` 为 mode 0600，记录 Worker ID 2、名称
  `rust-m3d-r760xa` 和 UUID `f38b7c2c-90f7-4a76-a2c5-dfe1ff63fea0`；正式 CLI 对同名
  Worker 的权威查询返回 ID 5。名称一致但 ID 不一致，触发手册的 identity mismatch 停止
  条件，预检状态为 `stopped_preflight`，不是 `passed_preflight`。
- 非评分只读诊断：当前 `workers` 表只有同名 ID 5，创建时间为
  `2026-10-22 12:22:40.232608`，旧 ID 2 已不存在；当前行没有原持久 UUID。因此该差异是
  Server identity 外部漂移，不能在同一次预检中通过改写本地 identity、删除或复用 ID 5
  绕过。进一步枚举只读 identity metadata 发现 ID 5/UUID
  `7c4e07a3-6b97-4577-9ff0-1fc6c2319596` 的匹配 identity 和 per-Worker token 位于
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/1/managed/`，两文件均为 owner
  `wujiaxing2`、mode 0600、单链接；没有读取 token 内容。冻结的 M6 数据目录 `m3d` 仍保存
  ID 2，因此问题具体收敛为多个持久数据目录与当前 Server 身份的选择漂移，而非 ID 5
  凭据完全丢失。
- 未执行检查：发现硬停止后没有查询或删除目标 Model/ModelInstance/ModelFile，没有验证
  模型 manifest、GPU、Managed 端口、进程或 Docker/Python Worker 恢复基线，也没有创建
  任何 Server 资源。停止后的安全复核显示 Server、Python Worker health/metrics 均为
  200，`gpustack-rs` 进程为 0，`20150/20151` 空闲，`gpustack-worker` 保持 running、restart
  count 0。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-2` 为 mode
  0700，13 个文件均为 0600，秘密扫描通过；`manifest.sha256` 自身 SHA-256 为
  `109d4747dd452e7987046c6c3a43e62a3d9fea845f5c275c0894f6e66087be33`。第一次停止目录和
  operator Context 证据目录均未修改。
- 外部副作用与漂移审计：仅清理/重建 Cargo artifact 并写入新的 Git 外证据目录；没有
  改变 Server、Worker、maintenance、模型、容器、端口或 GPU 状态。按冻结停止条件失败
  关闭，结论为 `aligned`。
- 下一项允许执行的工作：只讨论并冻结是采用 ID 5 的既有 `/1` 数据目录，还是把其身份
  受控迁移到新的明确目录，同时固定第三次证据目录和新的 M6-A.3.0 授权；不得直接覆盖
  `m3d` 中 ID 2 的历史身份。M6-A.3.1 仍为 `not_started` 且未授权。

### 2026-10-26：M6-A.3 当前 Worker identity 恢复已冻结并应用

- 决策：用户接受 D114–D116，选择直接采用现有
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/1`，不复制或迁移 Worker 凭据。该目录
  的 identity 为 ID 5、名称 `rust-m3d-r760xa`、UUID
  `7c4e07a3-6b97-4577-9ff0-1fc6c2319596`；旧 `m3d` 中 ID 2 保持历史只读状态。
- 只读身份验证：使用 `/1/managed/worker-token` 调用 `GET /v2/workers?me=true` 返回 HTTP
  200 和唯一 ID 5/name，与本地 identity 一致。固定 v2.2.3 的 `me` 响应不返回 UUID，
  因此仍按 D035 从受保护本地 identity 恢复 UUID；token 值未输出、未写入证据或 Git。
- 目录审计与修复：`/1` 仅含 mode 0700 的 `managed/` 及两个 mode 0600、单链接身份文件，
  没有锁文件或 Lab 状态；顶层目录从 0775 收紧为 0700。未移动、覆盖或删除 `/1`、`m3d`
  及前两次正式证据中的任何身份文件。
- 安全复核：临时 Authorization header/response 目录残留为 0；Server、Python Worker
  health 和 metrics 均为 200，`gpustack-rs` 进程为 0。没有修改 Server、maintenance、
  Model/ModelInstance/ModelFile，没有停止 Python Worker、启动 Rust Worker、访问 Docker、
  创建 workload 或使用 GPU。
- 证据：脱敏恢复证据位于
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-identity-recovery-20261026`，
  目录 mode 0700、文件 mode 0600，秘密扫描通过；`manifest.sha256` 自身 SHA-256 为
  `955f20e6efc42c903800dbb2b92365ce82cf01bec1e1ea6c894f804c83fd629e`。
- 漂移与状态：只修订当前持久身份路径和证据滚动路径；固定 Server、Worker name、模型、
  GPU、状态链、验收条件及回滚顺序不变。第三次预检目录固定为尚未创建的
  `m6a3-formal-attempt-3`，M6-A.3.0 状态为 `ready_for_authorization`，不是
  `passed_preflight`。
- 下一项允许执行的工作：只讨论或由用户另行明确授权第三次 M6-A.3.0 只读预检。第三次
  预检通过并共同审阅前，M6-A.3.1 仍为 `not_started` 且未授权。

### 2026-10-26：第三次 M6-A.3.0 因无效 CLI 调用不计分

- 授权与范围：用户在 identity 恢复检查点后回复“没问题”，授权第三次 M6-A.3.0 只读
  预检。范围仍只有冻结源码构建、真实只读查询和 Git 外证据；不包含 Server 写入、
  maintenance 变化、停止 Python Worker、启动 Rust Worker、Docker/GPU workload 或推理。
- 外部漂移门禁：本机、fork 和 90 均为
  `813920eb56278a63cad285cdde21b7380c16e2f8`，90 工作树干净；已接受代码提交
  `1130546ca89f99f59dc318d9694a6552a023fd8a` 为祖先且后续无 Rust/Cargo/toolchain 漂移。
  当前 `/1` 为 mode 0700、identity ID 5/name 正确，旧 `m3d` ID 2 保持不变；前两次停止
  证据和 identity 恢复证据的 manifest 文件哈希均未漂移。
- 构建证据：使用 Rust/Cargo 1.99.1、`Cargo.lock` 和 `--locked --offline` 重新构建成功；
  `Cargo.lock` SHA-256 为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`，二进制内嵌 commit
  `813920eb5627`，SHA-256 为
  `1a4b110e20eb352e487f92ff574d93ee6628e8d040972ed6f541f586f3bbdc5e`。
- 无效调用：身份门禁的第一条命令错误使用
  `gpustack-rs --context lab90 --output json context list`。Context 管理命令按产品契约拒绝
  `--context`，CLI 在本地参数检查阶段退出；正确形式应为不带 selector 的
  `gpustack-rs --output json context list`。因此没有读取 Context token、没有发送该 CLI
  Server 请求，Worker/Model/ModelInstance/ModelFile、模型 manifest、GPU、端口和 Docker
  正式门禁均未执行。
- 判定：原 `preflight-result.txt` 保留 `STOP/operator_context_list_failed` 原始结果，另以
  `adjudication.txt` 标记 `INVALIDATED/invalid_context_list_invocation`。该尝试不计分，不能
  解释为系统预检失败，也不能在同一证据目录改命令继续。
- 安全与证据：Server、Python Worker health/metrics 均为 200，`gpustack-rs` 进程为 0；
  没有读取或输出 secret，没有任何 Server/maintenance/Worker/Docker/GPU 副作用。证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-3` 为 0700，
  14 个文件均为 0600，秘密扫描通过；`manifest.sha256` 自身 SHA-256 为
  `e0920b96a175989550baaa4562a10732ea0ad7525e29e3f7223826e3fbee36b4`。
- 当前停止位置：M6-A.3.0 为 `waiting_for_retry_amendment`，新的未占用证据路径和重试授权
  尚未冻结。M6-A.3.1 仍为 `not_started` 且未授权。

### 2026-10-26：第四次 M6-A.3.0 修订冻结并获授权

- 决策与授权：用户接受 D117–D119，将新证据路径固定为尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-4`，并授权
  第四次 M6-A.3.0 的冻结构建、真实只读查询和 Git 外证据写入。
- 调用修正：`context list` 固定为不带 selector 的
  `gpustack-rs --output json context list`；只有 Worker、Model 和 ModelFile 等 Server
  命令使用 `--context lab90`。不修改 Context store、token 或任何冻结输入。
- 边界：attempt 1、attempt 2、无效 attempt 3 和 identity 恢复证据保持不可变。授权不包含
  Server 写入、maintenance 变化、停止 Python Worker、启动 Rust Worker、Docker/GPU
  workload 或推理；M6-A.3.1 仍为 `not_started`。
- 下一项允许执行的工作：完成外部漂移复核后执行第四次 M6-A.3.0；任一硬门禁失败立即
  停止并封存 attempt 4。

### 2026-10-26：第四次 M6-A.3.0 因 GPU0 被既有 Lab 占用停止

- 源码和构建：本机、fork 和 90 均为
  `6684a32643d82380a570ce5ebfe94fcd8dbab533`，90 工作树干净；已接受代码提交
  `1130546ca89f99f59dc318d9694a6552a023fd8a` 为祖先且后续无 Rust/Cargo/toolchain 漂移。
  Rust/Cargo 1.99.1、`--locked --offline` 构建通过，`Cargo.lock` SHA-256 为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`；二进制内嵌 commit
  `6684a32643d8`，SHA-256 为
  `5731421f280545f82e92b13cc2b97da687238902965898b2d67f8b8255fa4a1e`。
- 身份与资源门禁：修正后的 Context 枚举、active `lab90`、固定配置均通过。Server Worker
  与 `/1` identity/per-Worker token 均为唯一 ID 5/name `rust-m3d-r760xa`，UUID 为
  `7c4e07a3-6b97-4577-9ff0-1fc6c2319596`，状态为 maintenance。目标 Model count、该 Worker
  的 ModelInstance count 和 ModelFile count 均为 0。
- 模型门禁：固定 Qwen2.5 路径位于允许根目录，10 个顶层普通文件、0 个子目录、
  999,604,126 bytes、完整 manifest、权重 SHA-256、`Qwen2ForCausalLM` 和非空 chat template
  均与已接受 D084 证据一致。
- GPU 硬停止：GPU0 UUID/name 未漂移，但存在 PID 2204755 `VLLM::EngineCore`，占用
  76,034 MiB。cgroup 精确映射到既有容器
  `gpustack-rs-lab-47b11d29-f749-4250-9ca3-8fa8c5bdfa45`；容器运行固定 Runner、restart count
  0。受保护 Lab 状态文件将其标识为 `qwen2.5-0.5b-m5e/RUNNING`，位于
  `m5e-e0-20261022-125241/lab/`。Server 全局 ModelInstance 为 0，证明它是独立 Lab，且
  `created_by_attempt4=false`。
- 未执行检查：发现 GPU0 非空闲后，没有继续执行正式端口/进程门禁、Python Worker Docker
  恢复基线、回滚 CLI help 或全局资源 ID 基线；停止后的容器/cgroup/Server 查询仅为
  非评分归因诊断。没有停止、删除或修改该 Lab。
- 安全与证据：Server、Python Worker health/metrics 均为 200，`gpustack-rs` 进程为 0；
  没有改变 Server、maintenance、Python Worker、Rust Worker、Docker 或 GPU workload。
  正式证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-4` 为 0700，
  27 个文件均为 0600，秘密扫描通过；`manifest.sha256` 自身 SHA-256 为
  `03e8ff6c78ce4135e545efd9849d57b3c1aa9aded499eecaaf02581ec30a5d5b`。
- 判定与停止位置：attempt 4 为有效 `STOP/gpu0_not_idle`，M6-A.3.0 状态为
  `stopped_preflight`，不是 `passed_preflight`。下一项只允许讨论并授权该精确 Lab 的处置、
  新证据路径和后续只读预检；M6-A.3.1 仍为 `not_started`。

### 2026-10-26：用户清理既有 Lab，GPU0 blocker 已解除

- 外部动作：用户确认 `qwen2.5-0.5b-m5e` 是此前测试部署，并自行完成停止和删除。本项目
  没有代替用户执行该删除，也没有修改 attempt 4 的证据目录。
- 只读复核：精确容器 ID
  `6afffa063ff89f0747c03f361b94cf753bb1b1f78948155b925752ddbb3c5e99` 的 Docker 记录为 0，
  精确 deployment state 文件不存在；GPU0 保持固定 UUID/name，显存占用和利用率均为 0，
  compute process 数为 0。
- 数据与服务安全：固定 Qwen2.5 目录仍存在且含 10 个顶层普通文件；此前完整 manifest
  复核保持通过。Server、Python Worker health 和 metrics 均为 200，`gpustack-rs` 进程为
  0，`20150/20151` 均无监听。
- 解释：这次清理只改变了 attempt 4 结束后的外部运行状态。attempt 4 仍是有效
  `STOP/gpu0_not_idle`，不能借当前 GPU 空闲追溯改判；未执行的端口、Docker 恢复、回滚
  CLI 和全局 ID 门禁仍然未执行。
- 漂移审计：固定 Server、Worker ID 5、模型、Runner、GPU、状态链和验收标准均未修改；
  当前外部状态与再次执行只读预检的前置条件一致，但没有新的正式证据目录或执行授权。
- 当前停止位置：M6-A.3.0 为 `ready_for_retry_amendment`，M6-A.3.1 仍为 `not_started`。
- 下一项允许执行的工作：讨论并冻结第五次 M6-A.3.0 的唯一未占用证据路径和只读执行
  授权；获得明确授权后必须从头重跑全部门禁，不得从 attempt 4 的中断位置续跑。

### 2026-10-26：第五次 M6-A.3.0 已冻结并获只读授权

- 决策与授权：用户在 GPU blocker 清理报告后回复“没问题”，接受 D120–D122。第五次
  证据目录固定为尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-5`，并授权
  冻结构建、真实只读查询和 Git 外证据写入。
- 重试边界：必须从头执行全部门禁，不能复用 attempt 4 已通过的中间结果或补跑其未执行
  检查。attempt 1～4 和 identity 恢复证据保持不可变。
- 漂移审计：固定 Server、Worker ID 5、模型、Runner、GPU、状态链、通过条件和回滚协议
  均未改变；唯一外部变化是用户删除旧测试 Lab 后 GPU0 恢复空闲，结论为 `aligned`。
- 授权边界：不允许 Server 写入、maintenance 变化、停止 Python Worker、启动 Rust Worker、
  Docker/GPU workload 或推理；M6-A.3.1 仍为 `not_started`。
- 当前停止位置：M6-A.3.0 attempt 5 为 `authorized_pending_execution`。
- 下一项允许执行的工作：从新的未占用目录执行第五次完整只读预检；任一硬门禁失败立即
  停止并封存证据。

### 2026-10-26：第五次 M6-A.3.0 因 Cargo working directory 错误不计分

- 执行事实：attempt 5 建立新证据目录并通过源码 HEAD、origin、干净工作树、已接受代码
  祖先、无 Rust drift、Rust/Cargo 版本和 `Cargo.lock` identity 检查。随后脚本在仓库根
  `/home/wujiaxing2/workspaces/gpustack` 执行 `cargo clean -p gpustack-cli`；Rust workspace
  实际位于其 `rust/` 子目录，Cargo 因找不到 `Cargo.toml` 以退出码 101 停止。
- 判定：这是预检执行器的 working directory 调用错误，不是源码、构建、Server 或环境
  门禁失败。原 `preflight-result.txt` 保留
  `STOP/unexpected_command_failure_exit_101`，治理判定为非评分
  `INVALIDATED/invalid_cargo_working_directory`；不得在同一目录修正后续跑。
- 未执行范围：没有生成正式 binary，没有读取 operator 或 per-Worker token，没有发送
  Worker/Model/ModelInstance/ModelFile 查询，也没有进入模型、GPU、端口、Docker/Python
  Worker、回滚 CLI 或全局 ID 门禁。
- 安全与证据：Server、Python Worker health/metrics 均为 200，`gpustack-rs` 进程为 0；
  没有任何 Server、maintenance、服务、容器或 GPU 副作用。证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-5` 为 0700，
  8 个文件均为 0600，秘密扫描为 0；`manifest.sha256` 自身 SHA-256 为
  `2dd631a89066be9ccb5636a547756162fb9e2c390817e080059cc60db02d9cb4`。
- 当前停止位置：M6-A.3.0 为 `waiting_for_retry_amendment`，M6-A.3.1 仍为 `not_started`。
- 下一项允许执行的工作：讨论并冻结新的唯一证据路径，先把 Cargo working directory 修正
  为 `$REPO/rust` 并完成脚本静态/只读审计，再另获新的 M6-A.3.0 执行授权。

### 2026-10-26：第六次 M6-A.3.0 已冻结并获只读授权

- 决策与授权：用户在 attempt 5 无效报告后回复“没问题”，接受 D123–D125。第六次证据
  目录固定为尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-6`，并授权
  脚本审计、冻结构建、真实只读查询和 Git 外证据写入。
- 执行器修正：Cargo `clean/build` 显式指定 `$REPO/rust/Cargo.toml`；正式目录创建前必须
  通过 `bash -n`、`cargo metadata --manifest-path ...` 和与 attempt 5 脚本的窄范围差异
  审计。日志同步写入 evidence，最终摘要使用独立文件描述符，避免 manifest 生成后尾写；
  attempt 5 manifest 加入前序证据检查。
- 漂移审计：固定 Server、Worker ID 5、模型、Runner、GPU、状态链、通过条件和回滚协议
  均未改变；修订只作用于预检执行器，结论为 `aligned`。
- 授权边界：不允许 Server 写入、maintenance 变化、停止 Python Worker、启动 Rust Worker、
  Docker/GPU workload 或推理；M6-A.3.1 仍为 `not_started`。
- 当前停止位置：M6-A.3.0 attempt 6 为 `authorized_pending_execution`。
- 下一项允许执行的工作：通过证据目录外的脚本审计后，从新的未占用目录执行第六次完整
  只读预检；任一硬门禁失败立即停止并封存证据。

### 2026-10-26：第六次 M6-A.3.0 完整只读预检通过

- 目的与授权：按 D123–D125 从头执行 M6-A.3.0，只允许脚本审计、冻结构建、真实只读
  查询和 Git 外证据写入；不允许改变 maintenance、停止 Python Worker、启动 Rust Worker、
  写 Server 资源或创建 Docker/GPU workload。
- 预执行审计：正式证据目录创建前，脚本通过 `bash -n`、显式
  `cargo metadata --manifest-path .../rust/Cargo.toml` 和 attempt 5/6 窄范围差异核对。
  正式脚本 SHA-256 为
  `9b2eba10c581401e4f5e4f902b7bf46cfbdae20faed296510fc911a9f3ad84f0`；差异只包含新
  attempt identity、Cargo manifest 路径、同步 evidence 日志/独立最终摘要和 attempt 5
  前序证据检查。
- 源码与构建：本机、fork 和 90 使用提交
  `61b5aab437d0a9b6c643a4469e5a29fcd34626b8`，90 tracked 工作树干净；已接受代码
  `1130546ca89f99f59dc318d9694a6552a023fd8a` 为祖先且无后续 Rust 漂移。Rust/Cargo
  1.99.1、`--locked --offline` 构建通过；`Cargo.lock` SHA-256 为
  `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`，二进制内嵌
  commit `61b5aab437d0`，mode 0700，SHA-256 为
  `99a73e07efac81107f49f39690365e91406320a1a3c7b66726db6a05af2942d4`。
- 身份与资源：active Context 为 `lab90`；持久 identity、Server Worker 和 per-Worker
  `me` 均指向唯一 ID 5/name `rust-m3d-r760xa`，UUID 为
  `7c4e07a3-6b97-4577-9ff0-1fc6c2319596`，Worker 保持 maintenance。目标 Model、该 Worker
  的 ModelInstance 和 ModelFile 数均为 0；全局基线分别为 Model
  `[1,2,3,4,6,7,8,9]`、ModelInstance `[]`、ModelFile `[1,2,3,4,5,6]`、Worker `[1,5]`。
- 模型与 GPU：固定 Qwen2.5 revision、canonical path、10 个顶层文件、999,604,126 bytes、
  全文件 manifest、权重 SHA-256、架构和 chat template 均通过。GPU0 保持固定 A100 UUID，
  显存占用 0 MiB、compute process 0；GPU1 只记录外部基线。
- 端口、Docker 与恢复：`20150/20151` 和 `40000-40063` 无监听，`gpustack-rs` 进程为 0。
  已记录精确 Python Worker container ID
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`、固定 image digest、
  `unless-stopped`、host network、命令和两个 mount；Server、Python Worker health/metrics
  均为 200。
- 证据与判定：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-formal-attempt-6` 为 0700，
  45 个文件均为 0600，44 个 manifest 条目逐项校验通过，秘密扫描为 0；
  `manifest.sha256` 文件 SHA-256 为
  `984919960979ff8d0df503da0a0355d5b703850ad162bd4f585e0c4a0ea04c59`。结果为
  `PASS/all_read_only_preflight_gates_passed`，M6-A.3.0 状态为 `passed_preflight`。
- 副作用与收尾：所有 mutation 标志均为 false；独立复核确认服务仍健康、GPU0 无 compute
  process、Rust/受管端口无监听，远端临时脚本按精确路径删除。attempt 1～5 和 identity
  恢复证据均未修改；漂移审计结论为 `aligned`。
- 当前停止位置：M6-A.3.0 已通过，M6-A.3.1 为 `ready_for_authorization`，尚未开始且未
  获授权。该结果没有证明 Managed 文件准备状态链。
- 下一项允许执行的工作：共同审阅本检查点，并由用户单独明确授权 M6-A.3.1 的真实无
  Docker 维护窗口。授权必须精确包含停止/恢复原 Python Worker、切换 Rust Worker
  maintenance、创建/清理唯一 Model/ModelInstance/ModelFile 和启动/停止
  `worker run --managed-file-only`；仍不允许 Docker/vLLM workload、GPU 使用或推理。

### 2026-10-26：M6-A.3.1 attempt 1 已冻结并获维护窗口授权

- 授权：用户在 M6-A.3.0 PASS 的详细报告和精确维护范围后回复“没问题”，接受 D126–D128。
  允许停止并恢复预检记录的 `gpustack-worker`、切换 Worker ID 5/name
  `rust-m3d-r760xa` maintenance、创建并清理唯一测试 Model/ModelInstance/ModelFile，
  以及启动并停止 `worker run --managed-file-only`。
- 证据身份：attempt 1 固定使用尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-1`；
  M6-A.3.0 attempt 1～6 和 identity 恢复证据不得修改。
- 授权排除项：不允许 Docker/vLLM workload、GPU compute、推理、实例进入 `RUNNING`，
  也不允许换模型、Worker、GPU、Runner、端口策略、状态链或超时迁就结果。
- 授权前只读复核：新证据路径未占用，90 工作树干净；Server 与 Python Worker
  health/metrics 均为 200，精确 Python Worker container ID 仍为
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165` 且正在运行；GPU0
  compute process 和 `gpustack-rs` 进程均为 0。固定输入、成功标准和回滚协议无漂移，结论
  为 `aligned`。
- 当前停止位置：M6-A.3.1 attempt 1 为 `authorized_pending_execution`，尚未进入维护窗口。
- 下一项允许执行的工作：提交并同步本授权检查点后，完成证据目录外的执行器静态审计和
  全量外部漂移门禁；全部通过后才能执行一次 900 秒内的真实无 Docker smoke。任一失败先
  恢复 Python Worker 和 Rust Worker maintenance，再封存 attempt 1，不能自动重试。

### 2026-10-27：M6-A.3.1 attempt 1 在维护窗口前停止

- 预执行审计：执行器和独立 900 秒 watchdog 均通过 `bash -n`；目录模型的
  `resolved_paths` 断言已在正式执行前按代码契约修正为单个规范化目录。最终 executor
  SHA-256 为 `ff5362b84327f4bf8bd462b45347ea8e8b7bf2d90e500f9179cd5f8143c3bb52`，
  watchdog SHA-256 为
  `a206010455c5d99bbbc4a2084d1fc60c47c252be86459e3759305bcf45761c44`，二者均复制进证据链。
- 外部漂移门禁：源码、origin 和 90 HEAD 均为
  `581c95f632116e14d69b9b1504a865e4a1e8e675`，远端工作树干净；Server/Python Worker
  health/metrics 为 200，Worker ID 5 处于 maintenance，目标 Model/ModelFile 无冲突，
  固定模型 manifest 通过，GPU0、`20150/20151` 和 `40000-40063` 均空闲。
- 停止原因：冻结源码完成 `--locked --offline` 构建后，执行器使用
  `jq -r '.id' managed/worker-identity.json`，而该文件的权威字段是 `worker_id=5`，因此在
  `identity_resource_and_environment_gate` 返回
  `STOP/persisted_worker_id_mismatch`。这是执行器字段错误，不是 Worker identity 漂移。
- 未进入范围：`python-worker-stop.txt`、`rust-worker.pid`、`maintenance-disable.json` 和
  `model-deploy.json` 均未生成；Python Worker 未停止，Rust Worker 未启动，maintenance 未
  解除，没有创建 Model/ModelInstance/ModelFile、Docker/vLLM workload、GPU compute 或
  推理。`model_id`、`model_instance_id`、`model_file_id` 和 assigned port 均为 `none`。
- cleanup 判读：停止发生在 `before-global-ids.json` 建立之前，通用 cleanup/final-check 因
  缺少该基线把 `cleanup_ok` 记录为 0；其窄范围发现逻辑没有匹配到任何可删除资源，也没有
  执行 maintenance enable、Model 删除或 ModelFile 删除。独立事后审计确认 target Model/
  ModelFile 为 0，Worker 仍为 maintenance，Python Worker 与 Server 健康，Rust 进程和端口
  无残留，GPU0 显存与 compute process 为 0，远端工作树仍干净。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-1`
  为 0700，42 个文件均为 0600，41 个 manifest 条目逐项校验通过，秘密扫描为 0；
  `manifest.sha256` 文件 SHA-256 为
  `acca6ea071ebae4ed3c52d7bf32b81fb85ed7dca375671c3bcd19f240283999c`。watchdog 在正式
  seal 后生成的 log/PID/exit 另存于
  `m6a3-managed-file-smoke-attempt-1-watchdog-2`：目录为 0700，7 个文件均为 0600，6 个
  manifest 条目通过，秘密扫描为 0，清单文件 SHA-256 为
  `c16b337f85b0b14a96f22277bb74bb65a200bb94fa2a2e57d3dadbafc487934f`。第一次补充封装目录
  `m6a3-managed-file-smoke-attempt-1-watchdog` 因零匹配 `grep` 在 `pipefail` 下退出而未 seal，
  作为不计分的 incomplete artifact 原样保留并由 `watchdog-2` 记录其文件哈希。
- 判定与停止位置：attempt 1 为有效 `stopped_before_window`，不是 M6-A.3.1 PASS，也不能
  在原目录修正或续跑。下一项只允许共同审阅停止证据、修订 identity 与 pre-window cleanup
  分支并冻结新的 attempt 2 证据路径；再次执行必须重新通过外部漂移门禁并取得新的维护窗口
  授权。M6-B 仍未开始。

### 2026-10-27：M6-A.3.1 attempt 2 修订方案已冻结

- 决策范围：用户审阅 attempt 1 STOP 报告后回复“没问题”，接受 D129–D131。attempt 2
  正式证据固定为尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-2`；
  attempt 1 正式证据和 watchdog 补充 artifact 均不得修改。
- 执行器修正：持久 identity 改为读取 `worker_id`；新增 `baseline_ready`。全局 ID、Docker、
  Worker 和模型基线完成前若 fail-closed，且 `window_entered=0`，finalizer 只做无写安全复核，
  不执行依赖 `before-global-ids.json` 的删除和集合比较。基线完成或进入窗口后继续使用 D128
  的完整 maintenance、资源、Rust PID、Python Worker、模型数据和零残留回滚。
- 不变项：Server v2.2.3、Worker ID 5/name/UUID、Qwen2.5 revision、Runner digest、GPU0、
  模型参数、`20150/20151`、`40000-40063`、状态链、60 秒 `STARTING` 保持和 900 秒 watchdog
  均不改变；仍禁止 Docker/vLLM workload、GPU compute、推理和 `RUNNING`。
- 授权边界：本次“没问题”只授权文档冻结、执行器准备、证据目录外静态审计和真实只读
  漂移检查。不得创建 attempt 2 正式证据目录，不得停止 Python Worker、改变 maintenance、
  创建测试资源或启动 Rust Worker。
- 当前停止位置：attempt 2 为 `executor_preparation_authorized`。下一项允许执行的工作是完成
  修正执行器、语法/fixture/cleanup 分支审计和只读外部门禁；通过后报告精确脚本 identity，
  状态转为 `ready_for_authorization`，再由用户单独授权维护窗口。

### 2026-10-27：M6-A.3.1 attempt 2 在维护窗口前停止

- 授权与准备：attempt 2 executor SHA-256 为
  `0bc46ec6394fa6a7e335323e54a43617c7c2ac5297cecf011f7dc02360ef274c`，watchdog SHA-256 为
  `b879ddb3a078b7af3f9ecf8aad33dee82f83fb3f34c579e1005ee76d5f4e80ad`。两者通过 `bash -n`
  和 ShellCheck；pre-window failure injection 证明 `baseline_ready=0` 时只做无写安全复核。
  完整只读门禁确认源码/origin/90 HEAD 均为
  `a199649f7818a248e74a21f1dcc27e117d226a08`，工作树干净，Server/Python Worker 健康，
  Worker ID 5 处于 maintenance，目标资源为 0，固定模型 manifest 通过，GPU0 和受管端口空闲。
  用户随后在精确维护范围后回复“没问题”，按 D132 授权一次真实 attempt 2。
- 停止原因：正式执行完成冻结构建和 source gate 后，identity 门禁正确读取
  `worker_id=5`，但把同一持久文件的 `worker_name` 错读为 `.name`，因此返回
  `STOP/persisted_worker_name_mismatch`。受保护文件实际为 `worker_id=5`、
  `worker_name=rust-m3d-r760xa` 和固定 UUID，与 Server 当前 Worker 一致；这是执行器错误，
  不是实现或外部身份漂移。
- 范围与恢复：结果记录 `baseline_ready=0`、`window_entered=0`、`cleanup_ok=1`。没有停止
  Python Worker、切换 maintenance、创建 Model/ModelInstance/ModelFile、启动 Rust Worker、
  创建 Docker/vLLM workload、使用 GPU 或推理。事后审计确认 Server、Python Worker
  health/metrics 为 200，精确 Python Worker 容器仍运行；Worker ID 5 仍为 maintenance，
  目标 Model/ModelFile 为 0，Rust 进程、`20150/20151` 和 `40000-40063` 监听均为 0，GPU0
  显存/利用率/compute process 为 0，远端源码仍干净。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-2`
  为 0700，30 个文件均为 0600，29 个 manifest 条目通过，秘密扫描为 0；清单文件 SHA-256
  为 `5777af9731fe639a10840217f02f598d3e0ed03b6b2ff62f5ba006db1cd17b0a`。watchdog 补充目录
  `m6a3-managed-file-smoke-attempt-2-watchdog` 为 0700，7 个文件均为 0600，6 个 manifest
  条目通过，秘密扫描为 0；清单文件 SHA-256 为
  `220c46ec3d01dddc762d2219e0bc00b379d57091e10cb397d1bbed088f48911b`。
- 判定与停止位置：attempt 2 是有效 `stopped_before_window`，不能在原目录修正或续跑，
  M6-A.3.1 仍未通过。下一项只允许共同审阅该 STOP，冻结 attempt 3 新证据路径和
  `.worker_name` 窄修正；随后重新执行静态/只读门禁并取得新的维护窗口授权。不得自动重试，
  M6-B 仍未开始。

### 2026-10-27：M6-A.3.1 attempt 3 已冻结并获维护窗口授权

- 决策与路径：用户审阅 attempt 2 STOP 和零副作用审计后回复“没问题”，接受 D133–D135。
  attempt 3 唯一正式目录固定为尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-3`；
  attempt 1、attempt 2 及 watchdog artifact 均保持不可变。
- 唯一方法修正：从 attempt 2 封存 executor 派生，把持久 identity 名称读取从 `.name` 改为
  `.worker_name`；同时只更新 attempt、证据路径、冻结 HEAD 和脚本 identity。`worker_id`、
  `worker_uuid`、`baseline_ready`、完整回滚、固定 Server/Worker/模型/Runner/GPU/端口、
  状态链、超时和成功标准不变。
- 授权：静态、pre-window failure injection 和完整只读漂移门禁全部通过后，允许执行一次
  attempt 3，包括停止/恢复精确 Python Worker、切换 Worker ID 5 maintenance、创建/清理
  唯一 Model/ModelInstance/ModelFile 和启动/停止 `--managed-file-only`。不允许 Docker/vLLM
  workload、GPU compute、推理或 `RUNNING`。
- 当前停止位置：attempt 3 为 `authorized_pending_execution`。下一项允许执行的工作是提交并
  同步本检查点，准备并审计最小差异执行器；准备门禁失败不得创建正式目录，正式运行失败则
  必须恢复、封存并停止，不能自动重试或进入 M6-B。

### 2026-10-27：M6-A.3.1 attempt 3 在维护窗口内失败并完成恢复

- 准备与输入：授权检查点 HEAD 为
  `8d371da6e37732f6ddcd69c333c54aff52db81c1`；executor SHA-256 为
  `9b9c85846239fd2454e917470e6858981d872919c39d6fa6ad0a30d14b9ed73b`，watchdog SHA-256 为
  `8098c8b2ee911552784e410a1f377d82a3e60e7fb9ad640aeeb1fc5cf8e597cf`。与 attempt 2 的差异只含
  attempt/路径/HEAD/脚本 identity 和 `.worker_name` 修正；`bash -n`、ShellCheck、pre-window
  failure injection 及完整只读漂移门禁通过。
- 执行经过：源码构建和 identity/resource/environment 门禁通过，记录完整 baseline 后停止
  精确 Python Worker，`python_worker_stop_gate` 通过。`rust_worker_start_gate` 启动 Rust
  Worker 后，第一次 API probe 尚未监听；命令替换内的 curl 返回 7，在顶层 `set -e` 下直接
  触发 EXIT trap，未进入设计的 120 次重试。Rust 日志稍后证明 Worker 已使用持久 ID 5 启动、
  上报两张 GPU，并保持 maintenance-required/runtime-disabled。
- 结果与范围：正式结果为 `FAIL/maintenance_window_or_cleanup_failed`，记录
  `baseline_ready=1`、`window_entered=1`、`smoke_passed=0`、`cleanup_ok=1`。maintenance 从未
  disable，`model_id`、ModelInstance、ModelFile 和 assigned port 均为 none；没有 Docker/vLLM
  workload、GPU compute 或推理。
- 恢复与独立审计：cleanup 对精确 Rust PID 先 SIGINT、后 SIGTERM，随后恢复原
  `gpustack-worker`。Server、Python Worker health/metrics 均为 200；Worker ID 5 仍处于
  maintenance；目标 Model/ModelFile、Rust 进程、`20150/20151`、`40000-40063` 监听和 GPU0
  负载均为 0。前后全局资源 ID、Docker ID 集和模型 manifest 一致，远端工作树干净。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-3`
  为 0700，60 个文件均为 0600，59 条 manifest 全部通过，秘密扫描为 0；清单文件 SHA-256
  为 `e7d3d05710ebb5755a363658daf7580fcbc0701065ee49ca9b33873347a6e180`。watchdog 补充目录
  `m6a3-managed-file-smoke-attempt-3-watchdog` 为 0700，7 个文件均为 0600，6 条 manifest 通过，
  秘密扫描为 0；清单文件 SHA-256 为
  `a51a74bbb9e3a1fec29bb512d0527dd3813f0133f6f4446f8b6e111ba879c324`。
- 判定与停止位置：attempt 3 是有效 `failed_during_window`，不能在原目录续跑；M6-A.3.1
  仍未通过。下一项只允许讨论并冻结 attempt 4 新证据路径和 readiness probe 的 `errexit`
  窄修正，随后重新执行静态/failure-injection/只读门禁并取得新的维护窗口授权。不得自动
  重试，M6-B 仍未开始。

### 2026-10-27：M6-A.3.1 attempt 4 已冻结并获维护窗口授权

- 用户决定：用户询问近期问题偏多的原因，并明确要求后续同类问题由执行者直接解决、必要时
  再询问；同时对上一条 attempt 4 精确授权文本回复“没问题”。D136–D138 因此冻结 attempt 4
  和有限自主处理边界。
- 证据路径与唯一修正：正式目录固定为尚未创建的
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-4`。
  executor 从 attempt 3 封存副本派生，只在两个 readiness curl 后增加 `|| true`，并更新
  attempt/路径/HEAD/脚本 identity；其他正式输入、状态链、超时、回滚和排除项不变。
- 增强准备门禁：除 `bash -n`、ShellCheck、最小 diff、pre-window failure injection 和完整
  只读漂移检查外，新增三步 synthetic readiness fixture，必须证明两次 curl 7 后第三次 200
  能在 `set -e` 下继续并成功；同时审计所有等待预期瞬态状态的外部命令。
- 自主处理边界：若后续仍出现纯执行器字段、shell 错误处理、传输或证据封装缺陷，只有在上次
  已封存、恢复审计通过、新证据路径、最小差异和完整门禁同时满足，且不改变产品代码、正式
  输入、资源范围、超时、成功标准或回滚协议时，才可不再逐次询问。任何方法/风险扩大、破坏性
  清理或恢复不确定仍须停止询问。
- 当前停止位置：attempt 4 为 `authorized_pending_execution`。下一项允许执行的工作是提交并
  同步本检查点、准备和审计最小差异执行器，门禁全部通过后执行一次正式维护窗口。

### 2026-10-27：M6-A.3.1 attempt 4 因探针地址错误失败并完成恢复

- 准备与输入：授权检查点 HEAD 为
  `9ec413929492a02d6558b2fe75809f5e59948d5a`；executor SHA-256 为
  `6235fe0b2e84c7e7c29272b1c0695d3fa99293a6a31cb0d4a2fec358c4e40875`，watchdog SHA-256 为
  `6f1dcb6de3dc837eb21add81a03712394f1daacf4e6828f4b88e065fb4328cb7`。与 attempt 3 的行为差异
  仅为两个 readiness curl 增加 `|| true`；静态审计、三步 synthetic retry、真实空端口、
  pre-window failure injection 和完整只读漂移门禁均通过。
- 执行经过：source/build、identity/resource/environment 和 Python Worker stop 门全部通过。
  Rust Worker 使用持久 ID 5 正常启动并监听 `10.213.80.90:20150/20151`，两个 Worker IP 探针
  均返回 200；执行器却仍轮询 `127.0.0.1`，现场该地址返回 000，因此在 120 次重试后以
  `rust_worker_startup_gate_timeout` 进入 cleanup。
- 结果与范围：正式结果为 `FAIL/rust_worker_startup_gate_timeout`，记录
  `baseline_ready=1`、`window_entered=1`、`smoke_passed=0`、`cleanup_ok=1`。maintenance 从未
  disable，Model、ModelInstance、ModelFile、assigned port 均为 none；没有 Docker/vLLM
  workload、GPU compute 或推理。
- 恢复与独立审计：cleanup 精确停止 Rust Worker并恢复原 `gpustack-worker`。Server、Python
  Worker health/metrics 为 200；Worker ID 5 仍处于 maintenance；目标资源、Rust 进程、
  `20150/20151`、`40000-40063` 监听和 GPU0 负载均为 0。前后全局资源 ID、Docker ID 集和
  模型 manifest 一致，远端工作树干净。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-4`
  为 0700，60 个文件均为 0600，manifest 全部通过，秘密扫描为 0；清单文件 SHA-256 为
  `bb259eb9b0162c86f24417f1ae20b28091d6a15d0ac8f0daf4446cc8d7775e5e`。watchdog 补充目录
  `m6a3-managed-file-smoke-attempt-4-watchdog` 为 0700，7 个文件均为 0600，manifest 通过，秘密
  扫描为 0；清单文件 SHA-256 为
  `65495a2d2835f07bf8ff09628035e622ded1e57905e857462538f6f060b601ae`。
- 判定与下一步：attempt 4 是有效 `failed_during_window`，不能在原目录续跑。该问题属于 D138
  允许自主处理的执行器传输地址缺陷；D139 将 attempt 5 固定为新证据目录，并只把两个
  readiness probe 改向冻结 Worker IP `10.213.80.90`。完成最小差异、现场地址、
  failure-injection 和全量漂移门禁后可直接执行 attempt 5；M6-B 仍未开始。

### 2026-10-27：M6-A.3.1 attempt 5 因 Worker 状态断言错误失败并完成恢复

- 准备与输入：检查点 HEAD 为 `5606b09ca8594bead150aa041190d1b6a2947e89`；executor
  SHA-256 为 `f83919bf0409fecf96eb3d67da0ab1c0643a9105a7d94fd63f2496a366484181`，watchdog
  SHA-256 为 `2293a9f73a18a37cec417394062b946c4cab63977e3ff2b7b0605f00ab58d862`。相对
  attempt 4 的行为差异只有两个 readiness URL 改为 Worker IP；地址 fixture、failure
  injection 和全量漂移门禁通过。
- 执行经过：source/build、identity/resource/environment 和 Python Worker stop 门通过；Rust
  Worker 在 `10.213.80.90:20150/20151` 正常监听，探针均为 200。Server 权威响应为
  `state=maintenance`、`maintenance.enabled=true`、`unreachable=false`、`gpu_count=2`；执行器
  却要求 `.state == "ready"`，因此在 120 次循环后以 `rust_worker_startup_gate_timeout` 失败。
- 结果与恢复：正式结果为 `FAIL/rust_worker_startup_gate_timeout`，`baseline_ready=1`、
  `window_entered=1`、`smoke_passed=0`、`cleanup_ok=1`。maintenance 从未 disable，Model、
  ModelInstance、ModelFile 和 assigned port 均为 none；无 Docker/GPU workload 或推理。cleanup
  精确停止 Rust Worker并恢复原 Python Worker；服务、端口、GPU、全局资源、Docker 集和模型
  manifest 的独立审计全部通过。
- 证据：正式目录 `m6a3-managed-file-smoke-attempt-5` 为 0700，62 个文件均为 0600，manifest
  通过、秘密扫描为 0；清单文件 SHA-256 为
  `139821ac350946463a1413da0f455decb8172ab006f02d468004122407ecfb2b`。watchdog 目录为 0700，
  7 个文件均为 0600，manifest 通过、秘密扫描为 0；清单文件 SHA-256 为
  `4ed10c279a5afb982885a64172c3b9805be0b7767e1dae830550c28afead8d60`。
- 整体下游排练：为避免继续逐点暴露执行器假设，随后运行 CLI Managed 17 个测试、Worker
  coordinator 8 个测试和 STARTING no-op 事件测试 1 个，全部通过；另用正式脚本同一组 jq/
  regex/cleanup 表达式演练 STARTING、ModelFile ready、端口和事件链，也全部通过。
- 判定与下一步：attempt 5 是有效 `failed_during_window`。D140 按 D138 冻结 attempt 6 新目录，
  唯一行为修正是 readiness 要求合法的 `state=maintenance`，同时保留 maintenance、reachable
  和双 GPU 收紧条件。全部准备门通过后可直接执行 attempt 6；M6-B 仍未开始。

### 2026-10-27：M6-A.3.1 attempt 6 暴露 Rust CLI cluster context 缺口

- 准备与输入：检查点 HEAD 为 `517255ea8e3fc5ff0d137cea13c4b39149b7d456`；executor
  SHA-256 为 `9f676eddff7343b126acccd0e1da753a7a44470be0deb3a6fff0fb127d9f5ca8`，watchdog
  SHA-256 为 `dfa5557f1bd43d740fd40b68e91675a5fe230430ff9c711c0f629c2f1339ea91`。相对
  attempt 5 的唯一行为修正为合法 maintenance 状态断言；真实状态 fixture、failure injection、
  全量漂移门及此前 26 个下游测试/表达式排练全部通过。
- 执行经过：source/build、identity/resource/environment、Python Worker stop 和
  `rust_worker_start_gate` 首次全部通过，随后 CLI 成功把 Worker ID 5 的 maintenance 关闭。
  不带 `--wait` 的固定 `model deploy` 随即返回退出码 30；Server 报 HTTP 400：手工 GPU 选择
  缺少 cluster context，无法验证 `rust-m3d-r760xa`。执行器在 Model 创建前进入 cleanup。
- 根因：只读 API 核对确认目标 Worker 的 `cluster_id=1`。Python Server 的
  `validate_gpu_ids` 要求手工 `gpu_ids` 同时具有有效 Model `cluster_id`；Rust
  `gpustack_client::ModelCreate` 不包含该字段，CLI deploy 也未先解析目标 Worker 集群，因此
  请求必然缺少上下文。这是产品代码/Server 契约兼容缺口，不是执行器断言。
- 结果与恢复：正式结果为 `FAIL/maintenance_window_or_cleanup_failed`，`cleanup_ok=1`；
  `model_id`、ModelInstance、ModelFile 和 assigned port 均为 none，无 Docker/GPU workload 或
  推理。cleanup 恢复 maintenance、停止 Rust Worker并恢复原 Python Worker；Server/Worker、
  端口、GPU、前后资源 ID、Docker 集和模型 manifest 的独立审计全部通过。
- 证据：正式目录 `m6a3-managed-file-smoke-attempt-6` 为 0700，66 个文件均为 0600，manifest
  通过、秘密扫描为 0；清单文件 SHA-256 为
  `79c532457a5106eb7e81829c19d81fb682cdb2335fc922467da454d74419bd1d`。watchdog 目录为 0700，
  7 个文件均为 0600，manifest 通过、秘密扫描为 0；清单文件 SHA-256 为
  `5c456c399188bbe2a6097831a03ef7f19eb860f7e390c12862edb54cda418b94`。
- 当前停止位置：attempt 6 是有效 `failed_during_window`。下一步必须先共同决定是否修改 Rust
  产品代码：从唯一目标 Worker 推导非空 `cluster_id` 并写入 `ModelCreate`，配套请求体和失败
  回归测试。未经接受不得冻结 attempt 7，M6-B 仍未开始。

### 2026-10-27：D141 cluster context 修复完成离线验收

- 决策与范围：用户授权后续同类范围明确问题由执行者直接解决，仅在风险或设计选择必要时
  询问。D141 保持现有 `model deploy` 参数和固定 Worker/GPU/Runner 输入不变：deploy 先按既有
  规则唯一解析 Worker，读取 typed `cluster_id` 并写入 `ModelCreate`；无集群归属时在 Model
  POST 前 fail closed。
- 实现：`WorkerPublic` 增加可选 `cluster_id`，`ModelCreate` 显式携带可选字段；CLI 从唯一
  Worker 填入非空值。代码仅保留一处解释 Server 集群作用域的关键注释，没有逐行注释或无关
  重构。代码检查点为 `208ac76dfd78beca4c697afd05235e0c974bdd8d`。
- 回归覆盖：部署请求先 GET Worker、随后 POST Model且 body `cluster_id=7`；无集群 Worker 只
  产生一次 GET并返回 typed control-plane error；既有 `--wait` 状态转换测试适配新请求顺序。
  固定 Server fixture 继续验证 `cluster_id=null` 的兼容反序列化。
- 证据：90 上 `cargo fmt --all -- --check` 通过；Server v2.2.3 契约测试 6/6、Managed CLI
  测试 18/18 通过；`cargo clippy --locked --offline -p gpustack-client -p gpustack-cli
  --all-targets -- -D warnings` 通过；`cargo test --locked --offline --workspace` 共 150 个测试
  全部通过。测试未连接网络、数据库、Docker 或真实 GPU。
- 当前停止位置：产品修复已接受并同步到本地、origin 和 90；真实服务状态未因该修复改变。
  下一步允许冻结并完成 attempt 7 的无中断准备门。停止 Python Worker、切换 maintenance 和
  执行真实 smoke 仍需单独明确授权；M6-B 尚未开始。

### 2026-10-27：M6-A.3.1 attempt 7 无中断准备门通过

- 冻结输入：D142 固定 attempt 7 正式/Watchdog 新目录，继续使用 Server v2.2.3、Worker
  ID 5/name/UUID、Qwen2.5 固定 revision、Runner digest、GPU0、`20150/20151`、
  `40000-40063`、60 秒 STARTING hold 和 900 秒 watchdog。产品修复检查点为
  `208ac76dfd78beca4c697afd05235e0c974bdd8d`。
- 只读预检：`m6a3-formal-attempt-7` 在治理 HEAD
  `092e1e20afe04d42ca97e85318d867e5a3dd09ae` 上 `PASS`；45 个文件、目录 0700、文件全 0600、
  秘密扫描为 0，清单通过且清单文件 SHA-256 为
  `f018b990caf44cf2201101d6468aebb2421e2b978eae69d170b70b3c58ef622a`。结果明确记录未改变
  maintenance、未停止 Python Worker、未启动 Rust Worker、未写 Server 资源且无 Docker/GPU
  workload。
- 执行器审计：相对 attempt 6 的差异只有 attempt/路径/identity 常量、接受 D141 的代码
  checkpoint，以及将 cleanup 维护提示从错误的 attempt 2 改为 attempt 7；两个脚本均通过
  `bash -n`。当前 90 环境没有 ShellCheck 命令，因此未声称重新运行；逻辑主体直接继承此前
  已通过 ShellCheck 的 attempt 6 封存脚本，并以最小 diff、故障注入和完整外部门补强。
- 故障注入：非正式目录 `m6a3-managed-file-smoke-attempt-7-pre-window-injection` 故意使用错误
  HEAD，在 source gate 以 `STOP/source_head_mismatch` 退出；`baseline_ready=0`、
  `window_entered=0`、`cleanup_ok=1`，19 个文件 manifest 通过、秘密扫描为 0，Server/Python
  Worker健康且 Rust 进程为 0。清单文件 SHA-256 为
  `e9a1090a3fedd3c5dc27d04a8e97ed656d77182d56ad069d5ca3d724bdd3f398`。
- 外部漂移门：源码/origin/90、binary、预检 manifest、模型 manifest、脚本 identity、Worker
  cluster/maintenance、目标资源、Docker/Python Worker、GPU0、Rust 进程和端口全部通过；正式
  attempt 7/Watchdog 目录保持不存在。
- 当前停止位置：提交本 D142 检查点后，只允许把 executor 的 EXPECTED_HEAD 绑定到最终治理
  commit并重跑无写外部门。通过后状态为 `ready_for_maintenance_authorization`；未获明确授权前
  不得停止 Python Worker、切 maintenance、创建 Server 资源或启动 Rust Worker，M6-B 未开始。

### 2026-10-27：M6-A.3.1 attempt 7 在 Worker READY 门失败并完整恢复

- 执行与结果：用户明确授权固定维护范围后，attempt 7 在治理 HEAD
  `c0bd0d4081964fe0c28d2c941d747edc51080cd3` 进入真实维护窗口。D141 修复生效：`model deploy`
  成功创建 `cluster_id=1` 的 Model 10，Server 创建 ModelInstance 25。
- 失败证据：实例在 300 秒内始终为 `pending`、`worker_id=null`，权威消息为
  `Matched 0/1 workers by READY status`。maintenance 已由 operator 关闭且 heartbeat、Worker
  API、metrics 和双 GPU 均正常，但 Rust Worker 状态为 `not_ready`，消息仍为
  `Rust M6-A managed file preparation; runtime execution disabled`。因此没有进入 `SCHEDULED`，
  也没有创建 ModelFile 或分配端口。
- 根因：`ResourceApiProfile::status_report` 对 `managed-file-only` 的每次健康报告仍写入受限模式
  消息；固定 Server 对 `NOT_READY` 且非空 `state_message` 直接保留显式故障状态，不再计算为
  `READY`。这与已冻结的 operator-controlled 调度语义不一致，D143 将修复范围限制为该字段。
- 恢复：正式结果为 `FAIL/state_chain_did_not_reach_starting`、`cleanup_ok=1`。Model 10、Instance
  25 已删除，Worker ID 5 恢复 maintenance，精确 Python Worker 容器已恢复；Server、Worker
  health/metrics 均为 200，Rust 进程和 `20150/20151`、`40000-40063` 监听为零，两张 GPU 的
  显存、利用率和 compute process 为零。前后全局资源 ID、Docker ID、GPU 摘要与固定模型
  manifest 逐项一致。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6a3-managed-file-smoke-attempt-7`
  为 0700，72 个文件均为 0600；71 个 manifest 条目全部通过，秘密扫描为 0；
  `manifest.sha256` 文件 SHA-256 为
  `81e34f127d853eaf8bd5e326e071156a3fd539f958c08ab82371aecc48d0a43e`。executor 与 supervisor
  SHA-256 分别为 `72380a70317ea9df9a32f242e97f7170f5999018a30d47f30ff84b75ab9c22e7` 和
  `4624e61958f62d7fac4a0265f1cfc8c09148b07a867dcf690ee639162db6b5fb`。
- 当前停止位置：attempt 7 已封存为有效 `failed_during_window`，M6-B 未开始。下一项允许工作是
  按 D143 实现健康状态上报修复并完成离线回归；新的真实维护窗口需另行冻结和授权。

### 2026-10-27：D143 Managed 健康状态修复完成离线验收

- 实现：代码检查点 `85d6b8f478de2b096e35d0c22ddaa8ab1768fa39` 为不同受限模式分离
  周期状态消息。`resource-api-only` 继续发送 maintenance 原因，防止误调度；
  `managed-file-only` 的健康报告发送 `state_message=null`，使 operator 解除 maintenance 后
  Server 可按 heartbeat、可达性和资源状态计算 READY。注册请求仍以 maintenance 和原消息启动。
- 回归：两种模式分别断言非空和空状态消息，防止安全模式互相污染。90 上目标测试 6/6；
  `cargo test --locked --offline --workspace` 共 150 个测试通过；rustfmt 与
  `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` 通过。测试没有连接
  Server、Docker 或 GPU，也没有改变现有服务。
- 漂移判断：该修复实现 `architecture.md` 已冻结的 operator-controlled 调度语义，不改变 CLI、
  Server schema、协调器、状态链、固定输入、Docker/runtime 边界或成功标准。
- 当前停止位置：D143 已同步本地、origin 和 90。D144 冻结 attempt 8 的全新证据路径并只允许
  无中断准备门；真实维护窗口仍需单独明确授权，M6-B 未开始。

### 2026-10-27：M6-A.3.1 attempt 8 无中断准备门通过

- 冻结输入：D144 保持 Server v2.2.3、Worker ID 5、Qwen2.5 revision、Runner digest、GPU0、
  端口、状态链、300 秒到 STARTING、60 秒 hold、900 秒 watchdog 和 cleanup 不变；接受代码为
  `85d6b8f478de2b096e35d0c22ddaa8ab1768fa39`。
- 只读预检：`m6a3-formal-attempt-8` 在治理 HEAD
  `af9ea236ddd949ca6718beed7f023718b336f8a5` 上 `PASS`；目录 0700、45 个文件全 0600、秘密
  扫描为 0、manifest 全通过，清单文件 SHA-256 为
  `2acf1400baea3948a5e823ea91100c8728431d500794cd7822053f104b5ff777`。
- 故障注入：`m6a3-managed-file-smoke-attempt-8-pre-window-injection` 使用错误 HEAD，在正式
  baseline 和窗口前以 `STOP/source_head_mismatch` 停止；`baseline_ready=0`、
  `window_entered=0`、`cleanup_ok=1`，19 个文件全 0600、秘密扫描为 0、manifest 全通过，
  清单文件 SHA-256 为 `e94f833beceb96bf3ba881cc4619803d31ba9cf42dc35650f07b8679fa732262`。
- 外部状态：Server/Python Worker health 和 metrics 为 200，Worker ID 5 仍为 maintenance，目标
  Model/ModelFile 为 0，Rust 进程与受管端口为空，两张 GPU 的显存/利用率为 0；正式和 watchdog
  目录保持不存在。准备未执行任何运行态写操作。
- 当前停止位置：提交本检查点后只允许把 executor 的 EXPECTED_HEAD 绑定到最终治理提交并重跑
  无写外部门；通过后为 `ready_for_maintenance_authorization`。真实 attempt 8 和 M6-B 均未开始。

### 2026-10-27：M6-A.3.1 attempt 8 暴露资源保留字段缺口并完整恢复

- 执行与结果：用户明确授权固定维护窗口后，attempt 8 在冻结 HEAD
  `57a47a92cb425152ec455e768fc69c71f723ea86` 通过源码、身份、服务、Python Worker stop、Rust
  Worker 启动和 maintenance disable 门。D143 修复生效，Worker 进入 READY；CLI 创建 Model
  11 和 ModelInstance 26。
- 失败证据：实例在 300 秒观察期内保持 `pending`、`worker_id=null`，权威消息为
  `Failed to find candidate: 'NoneType' object has no attribute 'vram'`。没有 ModelFile、分配端口、
  Docker/vLLM container、GPU workload 或推理。
- 根因：Rust 的注册与周期状态请求发送 `system_reserved=null`；固定 Server 的资源计算直接读取
  `worker.system_reserved.vram`。Python Worker 对未配置值发送 `{ram: 0, vram: 0}`，因此该差异是
  Rust wire contract 缺口，不是调度时序或执行器问题。
- 恢复：正式结果为 `FAIL/state_chain_did_not_reach_starting`，`baseline_ready=1`、
  `window_entered=1`、`cleanup_ok=1`。Model 11/Instance 26 已删除，Worker ID 5 恢复 maintenance，
  精确 Python Worker 容器、health/metrics 恢复；Rust 进程和受管端口为 0，GPU0 为 0 MiB/0%，
  前后全局资源 ID、Docker ID、GPU 摘要和模型 manifest 一致，仓库仍处于冻结提交且干净。
- 证据安全：正式目录原 seal 后发现 `before/after-python-worker-inspect.json` 的容器环境包含
  `GPUSTACK_TOKEN`。文件始终为 0600 且从未进入 Git/聊天；立即只把该字段替换为 `<redacted>`，
  `security-redaction.txt` 记录原 manifest SHA-256
  `ab6865984cf59718295f1c353870e5c18303642162ecd3b016b1a9838f4b7eef`、原/新快照哈希和
  `experiment_result_changed=false`。重新封存后目录含 73 个文件、72 个 manifest 条目，校验
  通过，清单文件 SHA-256 为
  `efdf1c89566cf9936bdb8bf066b66c262367e04065e2246b9eb487ea4a7bb735`。
- 当前停止位置：attempt 8 保留为有效 `failed_during_window`，M6-A.3.1 未通过，M6-B 未开始。

### 2026-10-27：D145 Worker 资源保留字段修复完成离线验收

- 实现：代码检查点 `8b06832440f222600721171f8d1ede7e9bab4004` 在 client wire types 中
  新增 `SystemReserved { ram, vram }`，并让 control-plane-only、resource-api-only 和
  managed-file-only 的注册请求与周期状态都明确发送默认双零对象。没有新增配置、CLI 参数、
  runtime 行为或 Server schema。
- 回归：resource-api-only 与 managed-file-only 测试均断言注册和状态上报为双零对象；既有 frozen
  Server fixture、认证、状态消息和协调器测试继续通过。90 上
  `cargo test --workspace --all-targets --locked --offline` 为 153/153；
  `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`、rustfmt、
  workspace build 和 `git diff --check` 均通过。
- 漂移判断：D145 只恢复 Python Worker 已实现的固定 v2.2.3 请求语义，不改变正式模型、Worker、
  GPU、Runner、端口、状态链、超时、清理或成功标准；结论为 `aligned`。
- 当前停止位置：代码已同步本地、origin 和 90，工作树仅保留用户已有的本地 `output/`。下一项
  允许工作是冻结 attempt 9 新路径并准备经过预落盘 secret 过滤的 executor；准备门通过后仍需
  新的明确维护窗口授权。

### 2026-10-27：M6-A.3.1 attempt 9 无中断准备方法冻结

- 决策：D146 固定 `m6a3-formal-attempt-9`、`m6a3-managed-file-smoke-attempt-9`、对应
  `-pre-window-injection` 和 `-watchdog` 四个尚未占用的路径。固定输入、状态链、时间限制、通过
  标准和 cleanup 均继承 attempt 8。
- 唯一安全修订：预检、正式执行、cleanup 和 final check 的每份 `docker inspect` JSON 都必须
  在写盘前通过 `jq` 删除整个 `Config.Env`；未过滤环境不得落盘。其余恢复所需字段必须保留。
- 授权边界：当前只允许脚本准备、静态与最小差异审计、冻结构建、故障注入、真实只读查询和
  Git 外受保护证据写入。不得停止 Python Worker、改变 maintenance、写 Server 测试资源、启动
  Rust Worker、创建 Docker/GPU workload 或推理。
- 当前停止位置：执行 attempt 9 无中断准备门；全部通过后状态只能成为
  `ready_for_maintenance_authorization`，不能自动执行真实维护窗口。

### 2026-10-27：M6-A.3.1 attempt 9 无中断准备门通过

- 静态审计：attempt 9 的 preflight、executor 和 supervisor 均从 attempt 8 封存副本派生并
  通过 `bash -n`。除 attempt/路径/HEAD/D145/前序证据 identity 外，行为差异仅为三份完整
  `docker inspect` 在写盘前执行 `jq 'map(del(.Config.Env))'`；状态链、超时和 cleanup 未改变。
- 只读预检：`m6a3-formal-attempt-9` 在治理 HEAD
  `6a61fd2966f34481e8f8bdddf3db77a2c410681c` 上 `PASS`；目录 0700、45 个文件全 0600、
  秘密扫描为 0、44 个 manifest 条目全部通过，清单文件 SHA-256 为
  `c1e7fcbdea35d2a142c8259a5abc724e8a35e414fcfaf0ac8907d270d6d2fb1d`。
- 故障注入：`m6a3-managed-file-smoke-attempt-9-pre-window-injection` 故意使用错误 HEAD，按
  `STOP/source_head_mismatch`、`baseline_ready=0`、`window_entered=0`、`cleanup_ok=1`
  封存；18 个 manifest 条目通过、秘密扫描为 0、`Config.Env` 路径数为 0，清单文件 SHA-256
  为 `1cdb433cf52ba63d681b79ed39cffabd371511eefbb6deb79d1095fa86bf4743`。
- 外部状态：Server/Python Worker health/metrics 为 200，原 Python Worker容器仍运行，Rust
  进程和受管端口为 0，GPU0 为 0 MiB/0%；正式和 watchdog 路径未创建，准备没有运行态写入。
- 当前停止位置：提交本检查点后，把最终 executor/supervisor 绑定到新的治理 HEAD并重跑完整
  无写漂移门。通过后状态为 `ready_for_maintenance_authorization`；真实 attempt 9 和 M6-B
  均未开始。

### 2026-10-27：M6-A.3.1 attempt 9 暴露单 Worker 分布式占位契约并完整恢复

- 执行与结果：用户明确授权后，attempt 9 在冻结 HEAD
  `482e2fa2747021eb3afbcbb355bb39d540771c20` 进入维护窗口。D145 修复生效：Rust Worker
  通过 READY 门，CLI 创建 Model 12，Server 将 ModelInstance 27 调度到 Worker ID 5，并计算
  GPU0 的 40 GiB 显存声明。
- 失败证据：Server 返回的单 Worker 实例包含默认
  `distributed_servers={mode:"initialize_later", download_model_files:true,
  subordinate_workers:null}`。Rust 协调器把任何非空 `distributed_servers` 都视为跨 Worker
  推理，因而对 `scheduled` 实例记录 `outcome=noop`，实例未进入 `initializing`，也没有创建
  ModelFile 或分配端口。300 秒后结果为 `FAIL/state_chain_did_not_reach_starting`。
- 恢复：`baseline_ready=1`、`window_entered=1`、`cleanup_ok=1`。Model 12/Instance 27 已删除，
  Worker ID 5 恢复 maintenance，精确 Python Worker 容器和 health/metrics 恢复；Rust 进程、
  `20150/20151` 与 `40000-40063` 监听为 0，GPU0 为 0 MiB 且没有 compute process。前后全局
  资源 ID 与 Docker ID 一致，仓库回到冻结提交且干净；没有 Docker/GPU workload 或推理。
- 证据：正式目录 `m6a3-managed-file-smoke-attempt-9` 为 0700，73 个文件全为 0600，72 个
  manifest 条目通过、秘密扫描为 0，清单文件 SHA-256 为
  `b582cea03604a926b480e6714c400564345feb13ed86e8aafd9152929683f5de`。watchdog 目录为
  0700，7 个文件全为 0600，6 个 manifest 条目通过、秘密扫描为 0，清单文件 SHA-256 为
  `1de3bd24e1cada13fbf2978c21cdb43b230cb3a7f32b6f2972a1a10652eb06a0`。本轮所有完整
  `docker inspect` 证据在落盘前删除了 `Config.Env`。

### 2026-10-27：D147 单 Worker 分布式占位契约修复完成离线验收

- 实现：代码检查点 `50bc840b5b00cdedbde4cd3e32676054f1cc91e6` 将 R1 Managed 范围判断
  与 Python `ModelInstance.spans_workers` 语义对齐：`distributed_servers` 为 null，或
  `subordinate_workers` 为 null/空数组时仍是单 Worker；只有非空从属 Worker 列表属于当前
  不支持的跨 Worker 推理。非对象或非数组的畸形结构继续保守拒绝。
- 回归：新增真实 Server 默认占位对象可初始化、非空从属 Worker 必须 no-op、客户端 update
  校验与协调器一致三组覆盖。90 上 `cargo test --workspace --all-targets --locked --offline`
  共 156 个测试通过；all-features/all-targets Clippy `-D warnings`、rustfmt、workspace build 和
  diff check 全部通过。
- 漂移判断：D147 不改变 CLI、模型、Worker、GPU、Runner、端口、超时、状态链、Docker/runtime
  边界或成功标准，只纠正固定 Server 已有的单 Worker wire shape 解释；结论为 `aligned`。
- 当前停止位置：D148 冻结 attempt 10 的新预检、故障注入、正式和 watchdog 路径。允许先完成
  无中断准备门；真实维护窗口仍须新的明确授权，M6-B 未开始。

### 2026-10-27：M6-A.3.1 attempt 10 无中断准备门通过

- 静态审计：preflight、executor 与 supervisor 从 attempt 9 封存副本派生；除 attempt/路径、
  HEAD、接受 D147 的代码检查点、前序证据 identity 和恢复提示外无行为变化。三个完整
  `docker inspect` 写盘点继续先删除 `Config.Env`，脚本均通过 `bash -n`。
- 只读预检：`m6a3-formal-attempt-10` 在治理 HEAD
  `e6ca2f074e087a8f2d90ba1d7131b6cbf7e5cf60` 上 `PASS`；目录 0700、45 个文件全 0600、
  44 个 manifest 条目全部通过、秘密扫描为 0，清单文件 SHA-256 为
  `9cd18a8398d0e4b940456df7b2b4405a11020149d1c8a065ce6840f3015bfde7`。
- 故障注入：`m6a3-managed-file-smoke-attempt-10-pre-window-injection` 使用全零错误 HEAD，按
  `STOP/source_head_mismatch`、`baseline_ready=0`、`window_entered=0`、`cleanup_ok=1`
  封存；目录 0700、19 个文件全 0600、18 个 manifest 条目通过、秘密扫描为 0，唯一容器
  inspect 快照中 `Config.Env` 路径数为 0，清单文件 SHA-256 为
  `cc7403475b5646bf09f30b01ce0647df09559a4f5c85434f13bb61ad26f89086`。
- 外部状态：Server/Python Worker health/metrics 为 200，Python Worker 容器仍运行；Rust 进程、
  `20150/20151` 和受管端口为空，GPU0 为 0 MiB，正式和 watchdog 证据路径未创建。
- 当前停止位置：提交本准备记录后，只允许把最终 executor/supervisor 绑定到新的治理 HEAD并
  重跑完整无写漂移门。通过后状态为 `ready_for_maintenance_authorization`；不得自动进入真实
  attempt 10 或 M6-B。

### 2026-10-27：M6-A.3.1 attempt 10 核心 smoke 通过但正式清理失败

- 执行：用户明确授权后，在治理 HEAD `6ca290153af6ebd20fcc76406531ad0bf5e2c01a`
  启动冻结 executor/watchdog。Python Worker按约停止，Rust Worker以持久 Worker ID 5 启动并
  解除 maintenance；CLI 创建 Model 13，Server 创建 Instance 28 并调度到 GPU0、端口 40000。
- 核心证据：D147 生效，Rust 接受 `subordinate_workers=null` 的单 Worker默认对象。实例完成
  `scheduled -> initializing/downloading -> ready -> starting`；ModelFile 7 解析固定本地目录，
  `size=999604126`、`download_progress=100`、单元素规范路径正确。`starting` 连续保持超过
  60 秒，assigned port 没有 listener，Docker 容器 ID 集未变化，GPU0 始终 0 MiB/无 compute，
  没有 runtime、推理、`RUNNING` 或 `ERROR`。核心门记录 `smoke_passed=1`。
- 正式判定：正式结果保持 `FAIL/maintenance_window_or_cleanup_failed`，不是 PASS。固定 Server
  返回 `cleanup_on_delete=null`，执行器却只接受 false；状态链循环因此等待满 300 秒，且超时
  后只检查 `reached_starting` 和非空文件 ID，错误进入保持期。cleanup 同一错误又拒绝删除
  ModelFile 7，最终 `cleanup_ok=0`。
- 恢复：统一 cleanup 已删除 Model 13/Instance 28、恢复 Worker maintenance、停止 Rust Worker
  并启动原 Python Worker。独立事后审计确认 ModelFile 7 不属于基线且严格匹配 Worker ID 5、
  `local_path` source 和固定路径后，只删除该 Server 元数据。最终全局资源 ID、Docker ID 与实验
  前逐项一致；Server/Python Worker health/metrics 为 200，Rust 进程和 `20150/20151`、
  `40000-40063` listener 为 0，GPU0 为 0 MiB/无 compute，模型 manifest 保持通过。
- 证据：正式目录 `m6a3-managed-file-smoke-attempt-10` 为 0700，84 个文件全 0600，83 个
  manifest 条目通过、秘密扫描为 0，清单文件 SHA-256 为
  `fb4c1a8412498e9dbd31484f542d64605293101c2f52b6a92aa7404a091c9c76`。watchdog 目录 7 个
  文件/6 个条目，清单文件 SHA-256 为
  `44671e99ac99883e8b8489d52a89be2f0f92a6b20ed75b1213a5512c2e912ad8`。第一次事后审计因
  jq 作用域错误在变更前 `STOP`，清单 SHA-256 为
  `994e28b445209ac854287b8dcc78862bdd4bd7ff271deaff0db8d978472e48b2`；第二次审计完成精确
  清理和恢复，清单 SHA-256 为
  `f8b95648a83601d3b34dee451e8e752f5c5b9b40a8df3cd966bb6fb71e190466`。全部证据秘密扫描为
  0；两份完整容器快照落盘前删除 `Config.Env`。
- 解释与修订：Python schema 默认该字段为 null，Python Worker只在值为 truthy 时删除本地
  文件；Rust 原样保留 null 与原实现一致。因此无需修改产品代码。D149-D150 显式接受 null/
  false 两种保留语义，并要求 300 秒循环以完整复合条件硬失败。
- 当前停止位置：attempt 10 为有效 `failed_during_cleanup_harness`，不得提升为正式通过。
  attempt 11 的协议修订已冻结，可执行新路径的静态审计、预窗口故障注入、冻结构建和只读
  漂移门；新的维护窗口仍须用户另行明确授权，M6-B 尚未开始。

### 2026-10-27：M6-A.3.1 attempt 11 无中断准备门通过

- 方法与范围：从 attempt 10 封存脚本派生，只更新 attempt/路径/HEAD/前序证据 identity，并按
  D149-D150 把 ready/cleanup 的 `cleanup_on_delete` 谓词修为 null 或 false、增加独立
  `state_chain_complete` 标志及超时后硬断言。Server、Worker、模型、Runner、GPU0、端口、
  300/60/900 秒界限、无 runtime/Docker/GPU workload 终点和统一恢复顺序均未改变。
- 静态与语义审计：preflight、executor、故障注入和 supervisor 均通过远端 `bash -n`；SHA-256
  分别为 `f1c01e491c9d453b11c983540e75bd9de1435fc78ef1c5d933efb615020a1211`、
  `e8d7cdf5738dac251713bb916be56e115bf1fa47840563afc1071f366b6597d0`、
  `a34bd745ec5a7a43cb4aea7fc094edc04fcc52d3eace293588f0db1853485d12` 和
  `7f837c88650d793e44298743dc675b4affc7a0cf0e1b24f5dd752dfdbd4e8427`。独立 jq 探针只选中
  字段存在且值为 null/false 的对象，拒绝 true 与缺失字段。
- 只读预检：治理 HEAD `538cb499563229546de3ea1ab15acad7239b1440` 上结果为 PASS；
  `m6a3-formal-attempt-11` 为 0700、45 个文件全为 0600、44 个 manifest 条目通过、秘密扫描为
  0，清单文件 SHA-256 为
  `ec5cb0c271285f79e243bc8b8ac699d149dd86f1e50d7f667bb936925b24b1d7`。
- 故障注入：全零错误 HEAD 在窗口前按 `STOP/source_head_mismatch`、`baseline_ready=0`、
  `window_entered=0`、`cleanup_ok=1` 封存；目录 0700、19 个文件全 0600、18 个条目通过、
  秘密扫描为 0，唯一容器快照不含 `Config.Env`，清单文件 SHA-256 为
  `c4d7841b520c4823bf056c56085b0496a2d9d080cb9355d66b489874a182a2f2`。
- 外部状态：目标 Model、Worker 5 的 ModelFile 均为 0；Worker保持 maintenance。Server/Python
  Worker health/metrics 为 200，Python Worker容器运行；精确 Rust 进程、`20150/20151`、
  `40000-40063` listener 为 0，两张 GPU 均 0 MiB/0%。正式与 watchdog 证据路径未创建。
- 当前停止位置：提交本准备记录后，把最终 executor/supervisor 绑定到新的治理 HEAD并执行最后
  一次无写漂移门。通过后才能请求 attempt 11 的独立维护授权；不得自动重跑正式 smoke，M6-B
  尚未开始。

### 2026-10-27：M6-A.3.1 attempt 11 正式通过并完成独立恢复审计

- 执行与身份：用户明确授权后，在治理 HEAD
  `0c1ff02ab4b3d30f4cf1fb71ebdacf9e62c2ed12` 通过最终只读漂移门，再启动冻结的
  executor/supervisor。最终脚本 SHA-256 分别为
  `a4dd35aedce9d3682945fae8aaca57d15d4465a85700833b4fec406a9112640f` 和
  `757c55823ab23f8ce6c1eacf9b9c93614205832e9e63a120de7a9168ea592de0`；总 watchdog
  仍为 900 秒，没有修改固定 Server、Worker、模型、Runner、GPU、端口或超时边界。
- 正向状态链：Python Worker按协议停止后，Rust Worker以持久 Worker ID 5 启动并由 operator
  CLI 解除 maintenance。Model 14/Instance 29 被调度到 GPU0 和端口 40000；同一次权威快照
  证明 Instance=`starting`，ModelFile 8=`ready`、`download_progress=100`、
  `size=999604126`、规范本地路径正确且 `cleanup_on_delete=null`，因此 D149-D150 的
  `state_chain_complete` 复合硬门通过。
- 隔离与恢复：`starting` 保持 60 秒期间 assigned port 无 listener，Docker ID 集不变，GPU0
  无 compute process 且显存为 0，没有 runtime、vLLM、推理、`RUNNING` 或 `ERROR`。统一
  cleanup 删除精确 Model/Instance/ModelFile 元数据、保留宿主机模型文件，恢复 Worker
  maintenance，停止 Rust Worker并启动原 Python Worker。
- 正式判定：runner 返回 `exit_code=0`，正式结果为
  `PASS/managed_file_state_chain_and_cleanup_passed`，其中 `smoke_passed=1`、`cleanup_ok=1`、
  `baseline_ready=1`、`window_entered=1`。正式目录
  `m6a3-managed-file-smoke-attempt-11` 为 0700，87 个文件全为 0600，86 个 manifest 条目
  全部通过、秘密扫描为 0，清单文件 SHA-256 为
  `737d35976a595cadc3f21fdff8e67e603656e43ef5bd95cb6d5ab046f2e64a3a`。watchdog 目录
  7 个文件/6 个条目，清单文件 SHA-256 为
  `768cd133fbf7d026c7d684f36c5dfd3ae165e4c826f05ca96ab9472eebebaa0b`。
- 独立审计：`m6a3-managed-file-smoke-attempt-11-post-run-audit` 独立重验正式和 watchdog
  清单、文件权限、秘密扫描、关键状态谓词、源码与脚本 identity，并重新读取实时 Server、
  Docker、端口、进程和 GPU 状态。结果为 PASS；24 个文件/23 个 manifest 条目，清单文件
  SHA-256 为 `2dffa63f45943d0b630d5f4e1d41a5fcc8988d5a9b7ddcccdaf7c39aae930613`。
  审计时全局资源 ID 和 Docker ID 与基线一致，测试资源为 0，Worker 5 保持 maintenance，
  Server/Python Worker health/metrics 为 200，Rust 进程、`20150/20151` 和受管端口 listener
  为 0，两张 GPU 均为 0 MiB/0%。全部持久化 Docker inspect 快照均不含 `Config.Env`。
- 判定与停止位置：M6-A.3.1 状态更新为 `accepted`。该结论只接受 Managed 文件准备状态链和
  无 runtime 隔离，不证明 Docker/vLLM 启动或推理。M6-B 尚未开始；下一项允许工作是共同
  讨论并冻结 M6-B 的 runtime 启动范围、维护窗口、成功门和回滚设计，不得直接复用本次授权
  创建 Docker/GPU workload 或执行推理。

### 2026-10-28：M6-A.3.1 阶段专用凭据已退役

- 目的与范围：按 D108 的完成条件，只清理 M6-A.3.1 专用凭据，不修改模型、Worker、Docker、
  GPU 或服务。删除前只读确认唯一 API Key ID 19、名称
  `rust-worker-m6a3-operator-20261024`、描述和有效期均与阶段记录一致。
- 结果：Server `DELETE /v2/api-keys/19` 返回 200，原 token 随后访问管理 API 返回 401；
  `lab90` Context 已通过 Rust CLI 删除，`m6a3-operator.token` 文件已删除，最终 Context 列表
  为空。Server 和 Python Worker health 仍为 200，Rust 进程与 listener 仍为 0。
- 证据：`m6a3-credential-retirement-attempt-11` 为 0700，15 个文件全为 0600，14 个 manifest
  条目通过、秘密扫描为 0，清单文件 SHA-256 为
  `a30b8840776ea7b7bbd16c4e894208de81f900a4f096813341dce377ade8f605`。
- 当前停止位置：M6-A.3.1 保持 `accepted` 且不再保留管理凭据。若后续 M6-B 真实 Server
  验证需要 operator 权限，必须在其设计冻结后重新创建新的阶段专用最小权限凭据；不得恢复或
  复用已撤销的 Key 19。

### 2026-10-28：M6-B.0 Managed 单 GPU runtime 设计已冻结

- 目的与结论：在 M6-A.3.1 已接受且阶段凭据已退役的基线上，共同冻结 M6-B 的真实
  Docker/vLLM、推理代理、日志、CLI、清理和验证边界。状态为 `accepted_design`，尚未产生
  M6-B 产品代码或真实 runtime 证据。
- 接口与状态：新增显式 `worker run --managed-runtime` 设计；保持 Server/Scheduler、Server
  Controller 和 Rust Worker既有状态所有权。Rust 只在最新权威 `STARTING` 上创建或接管
  workload，vLLM `/v1/models` 返回期望 served model 后才写 `RUNNING`，失败写有界脱敏
  `ERROR`。所有副作用前都刷新并复核 assignment/spec。
- runtime 与隔离：Lab 和 Managed 复用聚焦的 Docker/ownership/health/logging 原语，但保留
  独立状态机。M6-B 只支持固定 digest Runner、本地路径、单 Worker/单 GPU/TP=1、host
  network 和受管端口；Managed 完整标签 tuple 增加 `component=vllm`，多匹配、缺标签或
  spec 冲突均 fail closed。
- 请求链路：固定正式路径为 CLI/user -> Server `/v1/...` -> Worker `20150` -> 内部健康
  route table -> 本机 vLLM。Worker严格解析实例 header，只代理支持的 OpenAI 路径，删除
  Worker认证和 hop-by-hop headers，支持 buffered/SSE。`model logs` 仍走 Server 日志 API。
- 路线与权限：D152–D159 把后续拆成 M6-B.1～B.5。当前只允许 B.1 共享 runtime/planner
  的离线实现与 fake 测试；不授权真实 Docker socket、Server 写入、maintenance 变化、停止
  Python Worker、GPU workload 或真实推理。B.5 需要新的阶段专用最小权限凭据和独立维护
  窗口授权。
- 当前停止位置：M6-B.0 已完成，下一项允许执行 M6-B.1。离线实现完成后必须运行完整 Rust
  workspace 质量门，并按 D033 在聊天中交付详细实现报告再共同验收。

### 2026-10-28：M6-B.1 共享 runtime 与 Managed planner 离线实现完成

- 代码身份：产品代码检查点为
  `db6550311075c9eac5f0472fccc8029f4348bf09`，固定 Rust 1.99.1，`Cargo.lock`
  SHA-256 为 `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`。
- 共享 runtime：新增不依赖 Lab 或 Managed 状态机的 Docker image/container ownership、
  vLLM `/v1/models` 健康观测和有界脱敏诊断原语。Lab 改为复用这些原语，
  同时保留原有独立状态、存储和编排语义。
- Managed planner：对最新 Model/ModelInstance/Worker/GPU 输入执行 fail-closed 校验，
  只允许单 Worker、单空闲 GPU、TP=1、本地受信模型根、固定 digest image、
  `40000-40063` 分配端口和白名单 backend 参数。输出稳定 `WorkloadSpecV2`、
  spec hash 和完整 Managed ownership labels。
- 恢复语义：容器发现只用 ModelInstance ID 做宽查询，随后对完整 owner、
  deployment、spec hash 和 component tuple 做严格检查。零匹配规划为缺失，唯一
  精确匹配可接管，多匹配、缺标签或值不一致全部失败关闭。
- 验证：90 服务器对精确检查点通过 `cargo fmt --all -- --check`、
  all-features/all-targets Clippy `-D warnings`、`cargo test --workspace --all-targets
  --locked --offline`（162 项通过、0 失败）、locked/offline workspace build 和
  `git diff --check`。原有 Lab 测试保持通过；本阶段没有新增 Cargo 依赖或修改
  `Cargo.lock`。
- 安全边界与停止位置：本次全部为 locked/offline 实现和 fake/mock 测试，未连接
  真实 Docker socket、未写入 Server、未变更 maintenance、未停止 Python Worker、
  未占用 GPU 或执行推理。状态为 `ready_for_review`；用户接受详细报告前不得
  进入 M6-B.2。

### 2026-10-28：M6-B.1 详细实现报告已接受

- 验收：用户已审阅 M6-B.1 的功能、实现数据流、文件映射、测试证据、安全
  边界、局限和后续范围，并明确确认无问题。阶段状态从 `ready_for_review`
  更新为 `accepted`。
- 当前停止位置：下一项允许执行 M6-B.2 Managed reconciler 离线实现。
  该授权只包括 fake Server/runtime/filesystem 与 locked/offline 质量门；仍不允许连接
  真实 Docker socket、写入真实 Server、停止 Python Worker、切换 maintenance、创建
  GPU workload 或执行真实推理。

### 2026-10-28：M6-B.2 Managed reconciler 离线实现完成

- 代码身份：最终源码检查点为
  `6550ac6a419b0253f2219b0b3f0456a3c5e42bf0`；功能提交为 `edbff3e1`，后续
  `6550ac6a` 只补齐同一 Rust 1.99.1 formatter 结果。`Cargo.lock` 未改变，SHA-256
  仍为 `4094d427f9ec18e671e9d639bd9a576c0d620af9da1ca87970da05319dd4857b`。
- 显式模式：CLI 新增与前三种受限模式互斥的 `worker run --managed-runtime`。只有该模式
  构造 Docker runtime 协调器；`control-plane-only`、`resource-api-only` 和
  `managed-file-only` 的既有启动边界不变。
- 权威协调：协调器只处理最新 Server 上仍分配给本 Worker 的 `STARTING` 实例。创建、
  启动、`RUNNING`/`ERROR` 写回和删除清理前均重新 GET 并校验 assignment/spec；重复事件
  接管唯一完整 ownership tuple，不重复创建。只有 `/v1/models` 返回期望 served model
  后才写 `RUNNING`，退出或超时写有界脱敏 `ERROR` 并保留失败容器供诊断。
- 本地状态与清理：新增 0700 Managed 目录、0600 原子 manifest 和当前 session 日志，
  restart count 固定为 0。Managed 在完整生命周期同时持有 Lab/Managed 排他锁。缓存缺口
  不能授权删除；只有精确实例经 Server 反复确认 404 后，才会对完整 owned tuple 执行
  stop/remove，并删除该实例的 cache、日志和 manifest。未知或冲突资源保持 fail closed。
- 验证：90 服务器在干净、已提交且已推送的精确源码 HEAD 上通过
  `cargo fmt --all -- --check`、workspace all-targets/all-features Clippy `-D warnings`、
  `cargo test --workspace --all-targets --locked --offline`（176 项通过、0 失败）、
  locked/offline workspace build 和 `git diff --check`。新增 fake 覆盖健康后晋级、重复事件
  幂等、退出/超时错误、写前状态漂移、缓存缺口、权威删除、输入漂移、私有权限、symlink
  拒绝和 Lab/Managed 排他锁；秘密文件扫描为 0，未新增依赖。
- 安全边界与停止位置：本次没有连接真实 Docker socket、写入真实 Server、切换
  maintenance、停止 Python Worker、创建 GPU workload 或执行推理。完整 crash/restart
  恢复、动态 readiness、推理代理和面向用户的 logs/inference CLI 尚未实现。状态为
  `ready_for_review`；用户接受详细实现报告前不得进入 M6-B.3。

### 2026-10-28：M6-B.2 详细实现报告已接受

- 验收：用户已审阅 M6-B.2 的显式模式、权威刷新、容器创建/接管、健康门、状态写回、
  日志/manifest、精确清理、测试证据、安全边界和未实现范围，并明确确认无问题。阶段状态
  从 `ready_for_review` 更新为 `accepted`。
- 当前停止位置：下一项允许执行 M6-B.3 推理代理与 CLI 离线实现。该授权只覆盖 mock
  transport、fake runtime 和 locked/offline 质量门；仍不允许连接真实 Docker/Server endpoint、
  停止 Python Worker、切换 maintenance、创建 GPU workload 或执行真实推理。

### 2026-10-28：M6-B.3 推理代理、动态 readiness 与 CLI 离线实现完成

- 代码身份：产品代码检查点为
  `c78cfc5652808ee5c16b40b11df411dadc7d6b6d`；固定 Rust 1.99.1，`Cargo.lock`
  SHA-256 为 `90f1aeaa22b4f06dc77e48497f2fe3394ab07ab55441c8ddb3124a67dca07010`。
- 路由与 readiness：新增同进程 Managed route registry。vLLM 健康后先发布实例 ID 到固定
  loopback 端口的路由，再向 Server 写 `RUNNING`；写回失败、实例错误和权威删除都撤销
  路由。只有 `--managed-runtime` 在 Docker 先决条件和首次权威收敛成功后返回 ready，退出
  或基础设施/API 收敛失败时恢复 unready；单个模型进入 `ERROR` 不把整个 Worker 判为
  unready。
- 推理代理：Worker只注册 `/v1/chat/completions` 与 `/v1/completions` 两个受认证 POST
  路径，严格要求唯一正十进制 `X-GPUStack-Model-Instance`，并且只能从内部健康路由表选择
  `127.0.0.1:40000-40063`。转发双向删除认证、实例、hop-by-hop、Host 和 Content-Length
  headers，请求体有 16 MiB 上限；buffered 错误和 SSE 分块均保持上游状态与字节流。
- Client/CLI：`model deploy` 设为 `enable_model_route=true`；新增
  `model logs <model> [--tail] [--follow] [--previous]`、`inference models`、
  `inference chat` 和 `inference completion`。日志先解析唯一 R1 ModelInstance，再只调用
  Server 日志 API；Managed 推理只调用 active Context 的 Server `/v1/...`，流式字节增量
  输出。没有上一 restart 时 `--previous` 明确返回 404，不回退当前日志。
- 验证：90 服务器在干净、已提交且已推送的精确代码 HEAD 上通过 workspace rustfmt、
  all-targets/all-features Clippy `-D warnings`、181 项 locked/offline 测试、全部 doc-tests、
  all-targets/all-features locked/offline build 和工作树清洁门。新增 fake/mock 覆盖动态
  readiness、健康路由发布/撤销、严格 header parser、loopback 目标、敏感/hop-by-hop header
  清理、buffered/SSE 代理、日志唯一实例解析、Server-only OpenAI 路径和流式分块保持。
- 依赖与安全边界：没有引入新的第三方包；CLI 只显式复用 workspace 已有
  `futures-util`，因此 lockfile 仅更新该 workspace package 的直接依赖记录。本阶段没有连接
  真实 Server/Docker endpoint、切换 maintenance、停止 Python Worker、创建容器、占用 GPU
  或执行真实推理。
- 状态与下一步：M6-B.3 为 `ready_for_review`，不是 `accepted`。当前只允许交付并共同审阅
  D033 详细实现报告；接受后才能记录验收检查点并进入 M6-B.4 只读预检与离线故障注入。
  M6-B.4 的通过也不自动授权 M6-B.5 维护窗口或真实 GPU smoke。

### 2026-10-28：M6-B.3 详细实现报告已接受

- 验收：用户已审阅 M6-B.3 的内部健康路由表、动态 readiness、Worker 推理代理、
  Server-only 日志/推理 CLI、测试证据、安全边界、局限和后续范围，并明确确认无问题。
  阶段状态从 `ready_for_review` 更新为 `accepted`。
- 当前停止位置：下一项允许执行 M6-B.4 只读预检与离线故障注入。该阶段只允许读取并核对
  Server/Python Worker、Docker daemon 与固定镜像、Qwen manifest、GPU0、端口、冲突项、
  回滚材料和凭据准备边界，并用 fake 或执行门禁证明失败时不产生真实副作用；不得停止
  Python Worker、切换 maintenance、写入真实 Server、创建或改变真实容器、申请 GPU、
  启动 vLLM 或执行真实推理。M6-B.4 通过后仍需另行讨论和明确授权 M6-B.5 维护窗口。

### 2026-10-28：M6-B.4 只读预检与故障注入协议冻结

- 协议：新增 `m6b4-managed-runtime-preflight.md`，冻结产品代码、Server/Worker、Python
  Worker、Runner、Qwen2.5 revision/manifest、GPU0、端口、只读查询、离线故障注入和证据
  权限要求。前两次交互式查询只用于修正 Docker 29 模板和 Server `/v2` 路径，不是正式
  计分证据。
- 授权边界：正式执行只允许 GET/本机只读检查、locked/offline fake/mock 测试和受保护证据
  写入。不得停止 Python Worker、改变 maintenance、写 Server、改变容器、启动 Rust/vLLM、
  申请 GPU 或推理。当前无活动 operator Context 是 M6-B.5 前置缺口，不是 B.4 失败。
- 当前停止位置：提交并同步本协议后，允许把正式执行器绑定到新的干净治理 HEAD并运行一次
  M6-B.4。结果在详细报告和用户审阅前最多为 `ready_for_review`；不得自动进入 M6-B.5。

### 2026-10-28：M6-B.4 attempt 2 只读预检与故障注入通过

- 固定身份：治理 HEAD `a4e2aa2620efab7bb09667fa3640c8b358a374ad`，产品代码祖先
  `c78cfc5652808ee5c16b40b11df411dadc7d6b6d`，Rust 1.99.1，`Cargo.lock`
  SHA-256 `90f1aeaa22b4f06dc77e48497f2fe3394ab07ab55441c8ddb3124a67dca07010`。
- attempt 判定：attempt 1 的外部前后快照一致，但清单封存后仍追加 `console.log`，独立哈希
  复核失败，已保留并标记 `invalidated`。attempt 2 修正封存顺序后通过；执行器 SHA-256 为
  `3ec89d149c347fab539358b693767fd2a84e28c865ac5d3221ad609fc9dd1e2f`。
- 只读环境门：Server v2.2.3/`1cfcbbf`、Server/Python Worker/metrics HTTP 200；Worker ID 5
  唯一、maintenance、无 ModelInstance 或 `m6b` 模型；精确 Python Worker 容器持续运行；
  固定 Runner digest 存在，零 Rust-owned 容器。Qwen2.5 模型 canonical path、10 个文件、
  999,604,126 bytes、权限、架构、chat template 和完整 manifest 全部通过。
- 隔离与故障门：GPU0 固定 UUID、0 MiB、0% 且无 compute process；`gpustack-rs` 为 0，
  `20150/20151` 和 `40000-40063` 空闲。locked/offline workspace build 和六项精确 fake/mock
  故障注入通过，覆盖配置前置失败、创建前输入漂移、RUNNING 写回前状态漂移、readiness
  超时、缓存缺口不得清理以及受限 loopback 推理代理。全部正式 before/after 快照一致。
- 证据：attempt 2 目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6b4-readonly-preflight-a4e2aa26-attempt-2`
  为 0700，44 个文件全部 0600，秘密扫描与独立清单复核通过；清单 identity 为
  `412f05b238fbdd4fbdb1553cf19cdf9806765e97d614d2f25ac7251a26361346`。
- 状态与停止位置：M6-B.4 为 `ready_for_review`，不是 `accepted`。当前没有活动 operator
  Context；这是 M6-B.5 前置准备项。用户接受详细报告后，也只能讨论并冻结新的短期最小权限
  Key、正式资源名、watchdog、回滚和维护窗口；本次通过不授权停止 Python Worker、改变
  maintenance、创建模型/容器、申请 GPU、启动 vLLM 或推理。

### 2026-10-28：M6-B.4 详细验证报告已接受

- 验收：用户已审阅 M6-B.4 的阶段目的、只读环境门、六项 fake/mock 故障注入、attempt 1
  无效判定、attempt 2 证据链、前后不变性、凭据缺口和结论边界，并明确确认无问题。
  阶段状态从 `ready_for_review` 更新为 `accepted`。
- 当前停止位置：下一项只允许讨论并冻结 M6-B.5 的阶段专用最小权限 API Key/Context、唯一
  测试资源 identity、独立 watchdog、维护窗口进入门、完整状态链、推理/日志验收、删除后
  零残留和 Python Worker 恢复方案。尚未授权创建凭据、停止 Python Worker、改变
  maintenance、创建模型/容器、申请 GPU、启动 vLLM 或推理。

### 2026-10-28：M6-B.5.0 正式 Managed smoke 方案已冻结

- 决策：用户接受三段式 M6-B.5；新增 `m6b5-managed-runtime-smoke.md` 和 D160–D165，冻结
  B.5.0 文档、B.5.1 短期凭据/只读准备、B.5.2 独立维护窗口，以及唯一模型、GPU0、Runner、
  20 分钟 watchdog、完整状态链、Server-only 推理/日志、三轮重复协调、精确清理、Python
  Worker恢复和三条证据链。
- 凭据：API Key name 固定为 `rust-worker-m6b5-operator-20261028`，有效期不超过 24 小时；
  Context 为 `m6b5-operator`，token file 为
  `/home/wujiaxing2/.config/gpustack-rust/m6b5-operator-token`。用户须直接把 token 写入 90，
  不能通过聊天或日志传递；不能复用 Cluster token 或 M6-A Key。
- 当前停止位置：M6-B.5.0 为 `accepted_design`。下一项只允许用户创建阶段 API Key，以及在
  token 安全落盘后执行 B.5.1 的认证 GET、只读漂移门、locked/offline build、执行器/watchdog
  静态审计和无写故障注入。B.5.2 仍须新的明确维护窗口授权。

### 2026-10-28：M6-B.5.1 operator 凭据完成窄幅修订

- 观察：用户按初版方案创建的 API Key ID 20、名称
  `rust-worker-m6b5-operator-20261028`，公开元数据显示 scope 仅为 `management`，有效期为
  7 天。v2.2.3 源码确认 management 与 inference 是两个独立门，因此该 Key 不能支持冻结的
  Server-only 推理，也不满足 24 小时生命周期。
- 决策与授权：用户明确接受 D166。使用 ID 20 创建替代 Key ID 21、名称
  `rust-worker-m6b5-operator-20261028-v2`、scope `management,inference`、有效期精确
  86400 秒；不改变其余正式 workload 或授权边界。
- 结果：ID 21 分别对 `/v2/workers` 和 `/v1/models` 返回 200 后原子替换
  `/home/wujiaxing2/.config/gpustack-rust/m6b5-operator-token`；文件 mode 0600、owner
  `wujiaxing2:wujiaxing2`、link count 1。旧 Key ID 20 删除成功，旧 token 随后返回 401。
  完整 token 未进入聊天、命令参数、日志、Git 或证据。
- 当前停止位置：`operator_credential_ready`。下一项允许在包含 D166 的干净治理 HEAD 上创建
  `m6b5-operator` Context 并执行 B.5.1 只读预检/执行器准备；仍不授权停止 Python Worker、
  改变 maintenance、创建模型/容器、申请 GPU 或推理。

### 2026-10-28：M6-B.5.1 正式门脚本与前两次准备结果

- 正式脚本：提交 `03fe57bd385a61441db26052ed01fb9b39cb3adc` 新增 Git 管理的
  `preflight.sh`、`executor.sh` 和独立 `watchdog.sh`。执行器只使用 `worker run
  --managed-runtime`，覆盖完整状态链、Server-only models/chat stream/chat buffered/completion、
  tail/follow 日志、三轮同进程幂等、精确 Model/ModelFile/owned runtime 清理、精确 Rust PID
  终止和 Python Worker恢复；watchdog 的硬超时为 1200 秒。
- attempt 1：在 HEAD `03fe57bd385a61441db26052ed01fb9b39cb3adc` 的凭据门停止。原因是
  deployed Server v2.2.3 的 API Key 管理路径为 `/v2/api-keys`，脚本误写为 `/v1/api-keys`；
  Context 正确，未进入构建、服务切换或业务写入。修正提交为
  `120096f10fba429385bf9c31d7a2a20c0149b60d`。
- attempt 2：九组准备门实质通过。locked/offline workspace build、六项 Managed failure
  injection、脚本静态审计、错误 HEAD 无写执行器注入、前后资源/容器/GPU/端口/进程不变、
  秘密扫描和独立清单复核均通过；清单文件 SHA-256 为
  `4a9218109ef6792faeeb80a9d03ae9ed48b2344c00a7ad216a3c48d0deac9dd2`。独立复核时发现
  `preflight-result.txt` 的 attempt 字段仍硬编码为 1，因此该证据保留但不作为最终维护窗口
  授权门。
- 当前停止位置：预检 attempt 号已改为强制显式输入。必须在包含本记录的最终干净治理 HEAD
  上执行 attempt 3；只有 attempt 3 完整通过才能请求 B.5.2 的独立维护窗口授权。此前未停止
  Python Worker、未改变 maintenance、未创建模型/容器、未使用 GPU、未执行推理。

### 2026-10-28：M6-B.5.2 attempt 1 正式失败、恢复完成并完成离线修复

- 准备与窗口：attempt 3 在治理 HEAD
  `145437bc852cd30fae318aceeb9dea1e07f84adc` 通过，清单文件 SHA-256 为
  `c570b918ad7a6b1f6cd70ee2f605ee830c5ba96aadb031dd2ab5ba27f22813e5`；用户随后明确授权
  B.5.2 attempt 1。最终漂移门和 watchdog 先行门通过，精确 Python Worker停止后 Rust
  Worker启动、readiness 和两张 A100 上报均通过。
- 正式失败：解除 maintenance 后执行器立即创建 Model 15/Instance 30，Worker 尚未稳定
  READY；CLI 先观察 `analyzing`，随后观察因 READY 排除而回退的 `pending`，因此完整状态链
  门已不可满足。该实例之后仍经 ModelFile 9（999,604,126 字节、ready）进入 `starting`，
  创建唯一容器 `f1d9876d28bd21fbfccffb4e98aba70dd942aa15e9f0c6c52192a9b9989b1b78`，并在真实
  vLLM 健康后进入 `running`；这些只作为失败诊断证据，不能提升为正式通过。
- 清理与恢复：finalizer 恢复 maintenance 并删除 Model，权威 Instance 30 返回 404；固定
  Server 未及时向 Worker送达删除 watch，原 5 分钟 full sync 又超过 180 秒 cleanup 门，
  因而自动 runtime 清理未发生。严格核对唯一完整 ownership tuple 后只对该测试容器执行
  fallback stop/remove，并删除精确 manifest/cache/session log；ModelFile 9 元数据删除，宿主
  模型目录保持完整。Rust PID 未在 SIGINT/SIGTERM 后退出，最终在精确 PID/starttime/exe/hash
  核对且 workload 为零后 SIGKILL。精确 Python Worker恢复。
- 证据判定：watchdog `status=FAIL`、executor exit 137、`recovery_ok=0`，其清单文件 SHA-256
  为 `5b558069d35cf8f6a0530ff151db0a2f690ce00e1dc7bba6f400d3f79266dc3a`。独立事后审计为
  PASS，清单文件 SHA-256 为
  `4d7c71a269cc6d965ff6d649afaf9d38de646ff4da3fbc095ec8b20d435e28a8`，证明 Server
  资源集合、Python Worker、maintenance、Docker、端口、GPU0、本地状态和 Qwen 文件恢复
  基线。它只证明恢复，不改变 attempt 1 的 `failed_during_window` 判定。
- 修复：D167-D170 在代码 HEAD `e66634c523ca37c2e08d50a7656710cb6b16480b` 实现创建前
  ModelInstance watch、稳定 READY 门、七状态有序子序列检查、30 秒权威 full sync、协调中
  shutdown、15 秒顶层退出上界、精确 watchdog 信号升级和显式 attempt 号。新增五个针对性
  回归测试，完整 locked/offline 门通过 188 项测试、格式、all-features/all-targets Clippy、
  build 与 doc-tests；没有停止服务、写 Server、创建容器或使用 GPU。
- 当前停止位置：`retry_fix_offline_verified`。下一步只允许把本记录纳入干净治理 HEAD，三端
  同步后运行全新的 preflight attempt 4 和无写注入。通过后状态最多为
  `ready_for_maintenance_authorization`；正式 attempt 2 必须重新取得明确维护窗口授权。

### 2026-10-28：M6-B.5.1 preflight attempt 4 因旧产品检查点安全停止

- 目的：在不进入维护窗口的前提下，用包含 D167-D170 离线修复和治理记录的干净 HEAD
  执行 retry 2 的首次只读准备门。
- 结果：attempt 4 在第一组 `source_and_scripts` 返回 `STOP`、`failed_step=source_and_scripts`。
  预检脚本仍把 attempt 1 的产品提交
  `c78cfc5652808ee5c16b40b11df411dadc7d6b6d` 作为固定检查点，因此正确拒绝了 D167-D169
  已验证修复对 `rust/crates` 造成的预期差异。
- 证据与影响：证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m6b5-preflight-attempt-4`
  只包含 `console.log` 和 `preflight-result.txt`；无写注入目录未创建。此次停止发生在凭据、
  Server/Worker health、Docker、GPU、端口和进程检查之前，没有改变外部运行状态。
- 判定：attempt 4 保持不可改写的安全 STOP，不作为维护窗口授权证据。D171 将 retry 2 产品
  检查点显式滚动到已完成全部离线门的
  `e66634c523ca37c2e08d50a7656710cb6b16480b`，不改变 workload、验收标准或授权边界。
- 当前停止位置：`retry_checkpoint_rollover_pending_preflight`。下一项只允许在新的干净治理
  HEAD 上使用 `m6b5-preflight-attempt-5` 和
  `m6b5-managed-runtime-smoke-attempt-5-pre-window-injection` 完整重跑只读准备门；正式
  B.5.2 attempt 2 仍须新的明确维护窗口授权。

### 2026-10-28：M6-B.5.1 preflight attempt 5 因远端跟踪缓存安全停止

- 结果：attempt 5 仍在第一组 `source_and_scripts` 返回 `STOP`。逐项复核证明产品提交
  ancestry/diff、Rust 1.99.1、`Cargo.lock` 和干净工作树均正确；唯一失败项是 90 本地
  `origin/codex/rust-worker` 仍为 `2817aef01e93a61f0889399d4511fb41054ac7ef`，而 90 HEAD
  和 GitHub 分支已为 `5912b4eedc1cf983acb0775d1f1004441a84d27c`。
- 处理与影响：在本机 `git ls-remote` 独立确认 GitHub 身份后，90 执行有 60 秒硬超时的
  `git fetch origin codex/rust-worker`，6 秒内把远端跟踪引用同步到 `5912b4ee`。未手工改写
  引用。attempt 5 只产生 `console.log` 和 `preflight-result.txt`，没有进入凭据、服务、Docker、
  GPU、端口或进程检查，无写注入目录未创建。
- 当前停止位置：`remote_tracking_synced_pending_preflight`。下一项只允许使用全新的
  `m6b5-preflight-attempt-6` 和 `m6b5-managed-runtime-smoke-attempt-6-pre-window-injection`
  完整重跑只读准备门；正式 B.5.2 attempt 2 仍须新的明确维护窗口授权。

### 2026-10-28：M6-B.5.1 preflight attempt 6 通过并停在维护授权门

- 执行：治理 HEAD `cdb2a5eeaf7f8f7ffe11fb4eff34ec6259867562` 上的九组准备门全部
  通过，包括固定产品代码/工具链/脚本、双 scope Context、完整外部基线、Runner/模型/GPU0/
  端口/Python Worker身份、locked/offline build、Managed failure injection、脚本静态审计、
  错误 HEAD 无写执行器注入，以及前后不变式和证据封存。
- 证据：`m6b5-preflight-attempt-6` 为 0700，55 个 manifest 条目全通过，文件均为 0600，
  秘密扫描 PASS，清单文件 SHA-256 为
  `bb394acc499cf03169ea74547554a76f44d77e7cd414b7001e7b762abe26dab2`。对应无写注入目录
  同为 0700，9 个 manifest 条目全通过、文件均为 0600、秘密文件数为 0，清单文件 SHA-256
  为 `6a071b9d646687d7a6a0c8c1da9af4982126223193bd12eee579b1b23f78e0cc`；注入以
  `source_head_mismatch`、`window_entered=0`、`cleanup_ok=1` 正确停止。
- 独立复核：Server、Python Worker health/metrics 均为 200；Rust 进程和 Rust Managed 容器为
  0；GPU0/GPU1 均为 0 MiB、0%；90 HEAD、远端跟踪引用与 GitHub 一致且工作树干净。没有
  停止服务、改变 maintenance、写 Server 资源、创建容器或使用 GPU。
- 当前停止位置：`ready_for_maintenance_authorization`。下一项只能由用户明确授权正式
  B.5.2 attempt 2；该授权应限定精确 Python Worker stop/restore、Worker maintenance、唯一
  测试 Model/Instance/File、唯一 Rust vLLM 容器、GPU0、Server-only 推理/日志及精确回滚。

### 2026-10-28：M6-B.5.2 attempt 2 完整状态链后失败并恢复

- 授权与执行：用户对精确维护范围回复“没问题”。最终漂移门通过后，独立 watchdog 启动，
  精确 Python Worker停止，Rust Worker启动并通过 maintenance/双 GPU/稳定 READY 门。Model
  16、Instance 31、ModelFile 10 和唯一容器
  `da22527ac44242607fac1af3d9e0585eb98fa889f45eef431ca65faf361f8a9e` 被创建；完整观察
  `pending -> analyzing -> scheduled -> initializing -> downloading -> starting -> running`。
- 正式失败：Server watch 在 `20:20:27.668637972+08:00` 观察 RUNNING，Rust 的
  `outcome=running` 日志在 `20:20:27.689129112+08:00` 输出。执行器无法用后置日志证明健康
  先于写回，因此在 Server-only 推理前以 `server_running_preceded_runtime_health` fail closed；
  `state_chain_complete=1`，`inference_passed=0`，`idempotency_passed=0`。
- 清理与证据：统一 cleanup 自动恢复 maintenance、删除精确 Model/Instance/File 和 owned
  runtime，Rust 优雅退出，精确 Python Worker恢复。正式结果 `cleanup_ok=1`，watchdog
  `recovery_ok=1`；两处清单 SHA-256 分别为
  `f32b8f86380c438236af1f97fa884b601bef1f7c0aaddbd7aa9b1a5537e01de6` 和
  `fa137abae7d87ef75a3633cbc5aa3f9eab7981ae622c733a4c89df9664a72843`，秘密扫描均为 0。
- 独立审计：首次目录完成业务检查但因零秘密匹配被 `pipefail` 中断，未生成 manifest，保持
  不可采纳。新目录 `m6b5-managed-runtime-post-audit-attempt-2-retry-1` 重新执行相同只读检查并
  PASS，清单 SHA-256 为 `313313059d5174d675461212b86435a8373ba2dbd41c890fc2bba3adaaab8c24`；
  全局资源、Python Worker、maintenance、Docker、GPU、端口、本地状态和模型文件恢复基线。
- 修复与验证：产品提交 `799351f1068adabfded57ab2a6cd2a56749352e6` 在 health Ready 后、
  Server RUNNING update 前捕获 `health_ready_at_unix_nanos`，executor 与 Server watch 时间统一
  转成 Unix 纳秒比较。新增两个回归测试，完整离线门通过 189 项测试、格式、Clippy、build、
  doc-tests 和真实 shell 时间 fixture。
- 当前停止位置：`retry_3_fix_offline_verified`。下一项只允许补齐治理提交并执行全新的
  preflight attempt 7 和无写注入；通过后正式 attempt 3 仍须新的明确维护窗口授权。

### 2026-10-28：M6-B.5.1 preflight attempt 7 通过

- 三端与传输：90 到 GitHub 的精确 fetch 连续两次在 60 秒硬超时内无进展；本机
  `git ls-remote` 已确认 GitHub 为 `aa691887fb9caedff0fb7e7dec9bcdd53a5fe735`，随后通过既有
  增量 bundle 补充路径同步 90 的远端跟踪缓存。bundle 两端 SHA-256 均为
  `9154c497a91d8922ed379e3b0ec2c2eda04b615ee3992bcf79b1c1206a77c370`，工作树未改变。
- 结果：治理 HEAD `aa691887fb9caedff0fb7e7dec9bcdd53a5fe735` 上的九组准备门通过。
  `m6b5-preflight-attempt-7` 为 0700、55 个 manifest 条目全通过、文件均为 0600、秘密扫描
  PASS，清单文件 SHA-256 为
  `8f3eb6a3e5443013daeb11f49f0a03f0b51c42e2fef08bcf98b796665b0b4a58`。
- 无写注入：对应目录为 0700、9 个 manifest 条目全通过、文件均为 0600、秘密文件数为 0，
  清单文件 SHA-256 为 `b7522c7465e5add88f2b069d17e2bb3919158fac441018c1bdac8db6d3f9b8ce`；
  以 `source_head_mismatch`、`window_entered=0`、`cleanup_ok=1` 正确停止。
- 外部不变式：Server、Python Worker health/metrics 均为 200，无 Rust 进程和 Managed 容器，
  GPU0/GPU1 均为 0 MiB、0%；没有停止服务、写 Server、创建容器或使用 GPU。
- 当前停止位置：`ready_for_maintenance_authorization`。下一项只能由用户明确授权正式
  B.5.2 attempt 3，授权范围仍限于精确 Python Worker、maintenance、唯一测试资源、唯一
  owned vLLM 容器、GPU0、Server-only 推理/日志及冻结回滚。

### 2026-10-28：M6-B.5.2 attempt 3 完整状态链后在 Worker 推理认证失败并恢复

- 授权与执行：用户重新明确授权 formal attempt 3。治理 HEAD
  `12a175bae7c19c1f60820a9f848deccb0c5fc7b3`、产品代码
  `799351f1068adabfded57ab2a6cd2a56749352e6` 和 preflight attempt 7 identity
  通过最终漂移门后，独立 watchdog 启动并进入维护窗口。Rust Worker稳定 READY 后创建
  Model 17、Instance 32、ModelFile 11 和唯一容器
  `0178168ca0c6401b22eca4141c59fd0491b5a1bd425ef03e21dbd25ef68f5ba3`；完整观察
  `pending -> analyzing -> scheduled -> initializing -> downloading -> starting -> running`。
- 健康顺序：vLLM Ready 的预写回时间为 Unix 纳秒
  `1793191487433701106`，Server watch 在
  `2026-10-28T20:44:47.468634423+08:00` 观察 RUNNING，修订后的健康先于写回门通过。
  `inference models` 随后经 Server 返回唯一目标模型，证明 operator Key 的 inference scope、
  Server 模型路由和列表接口可用。
- 正式失败：第一条 buffered chat 经 Server 路由后返回
  `401 Unauthorized: Invalid authentication credentials`，因此
  `state_chain_complete=1`、`inference_passed=0`、`idempotency_passed=0`。API Key ID 21
  在失败后仍可分别通过 management API 与不存在模型的 inference 认证门，且有效期未到；
  它不是根因。源码交叉审计确认固定 Server 的 ai-proxy 对自托管模型使用 Cluster
  registration token，而 Python Worker 的 `worker_auth` 同时接受 per-Worker token 与
  registration token；当前 Rust Worker受保护路由只接受 per-Worker token，因而真实推理
  请求在 Rust Worker认证层被确定性拒绝。这是 M6-B.3 对固定 Server 数据面凭据的协议误判。
- 清理与恢复：统一 finalizer 重新启用 maintenance，删除精确 Model/Instance/File 和完整
  owned runtime，Rust Worker优雅退出并恢复精确 Python Worker。正式目录和 watchdog
  均为 FAIL，但 `cleanup_ok=1`；两处清单文件 SHA-256 分别为
  `26e74a828d1f5e2a6d66f278817979b60e1f5375d4835408b9c76a4ca417067d` 和
  `5f0d6794016a545d7ed8d69b5233a4b62b28ff2d6a6833f27a82a907d9dce84d`，秘密扫描为 0。
  executor 的 `set -e` 直接退出没有把 401 写入 `failure_reason`，所以封存结果只留下通用
  `maintenance_window_or_cleanup_failed`；原始 `live.log` 保留真实错误，后续执行器必须为每个
  推理/日志命令显式记录失败门。
- 独立审计：首次 post-audit 的业务检查全部通过，但 PowerShell 到 SSH 的最后一个回车符在
  manifest 生成后追加到 `live.log`，清单复核失败，目录保持不可采纳。全新
  `m6b5-managed-runtime-post-audit-attempt-3-retry-1` 对源码、正式/watchdog 清单、三项服务、
  Server 资源 ID、maintenance、Docker/Python Worker身份、Rust 进程和端口、两张 GPU、
  Qwen manifest 全部复核为 PASS；22 个文件均为 0600，秘密文件数为 0，清单文件 SHA-256
  为 `5105207d88c14a21efd237518f0dc18dc4d9ab78ab8cae4e8ae8773ae8cac708`。
- 判定与停止位置：attempt 3 固定为 `failed_during_window`；恢复成功不能改判业务结果。
  下一项必须先讨论并冻结 Managed 推理路由对 Cluster registration token 的最小兼容修订，
  同时保持 M4 resource API、日志、文件、config 与 `/token-auth` 的 per-Worker-only 边界。
  修订接受前不得实现该认证变化或再次进入维护窗口。

### 2026-10-28：M6-B.5 retry 4 托管推理鉴权兼容已离线实现

- 接受边界：用户接受 D178 的最小修订。只有 Managed chat/completion 路由同时接受
  per-Worker token 与 Cluster registration token；`/token-auth`、文件、日志、config 和其他
  Worker API 不放宽。Bearer 仍优先，两种允许凭据均使用 constant-time 比较。
- 实现：`WorkerApiState` 分离普通 Worker 认证和 Managed inference 认证；
  `--managed-runtime` 在启动早期通过 `CredentialStore` 从受保护 `token_file` 读取 Cluster
  registration token，缺失或不安全文件 fail closed。正式执行器为 models、buffered/streaming
  chat、completion、tail logs、幂等 status 和幂等后 chat 分别记录精确失败原因。
- 安全测试：新增回归断言证明 per-Worker 与 Cluster token 都能通过 Managed inference，
  Cluster token 不能通过普通 Worker 认证，无效 Bearer 不能靠有效 `X-API-Key` 绕过。没有
  把任何 token 值写入代码、Git、日志或文档。
- 验证：产品提交 `e3028fae364b299091b5e93be9b30d15815689ca` 在 90 上通过新增测试
  1/1、Worker lib 131/131、workspace 190/190、all-targets/all-features Clippy `-D warnings`、
  doc-tests、格式、`git diff --check`、executor shell 语法和 locked/offline build。验证没有停止
  Python Worker、改变 maintenance、写 Server 资源、创建容器或占用 GPU。
- 当前停止位置：`retry_4_fix_offline_verified`。下一项只允许在包含 D177-D179 的干净治理
  HEAD 上执行全新的 preflight attempt 8 和无写注入；通过后 formal attempt 4 仍须新的明确
  维护窗口授权。

### 2026-10-28：M6-B.5.1 preflight attempt 8 通过

- 结果：治理 HEAD `9024116de93a1d2ce4a4dcb5b99cf9bc344f96d6` 上九组准备门全部
  通过，包括 retry 4 产品检查点、双 scope Context、完整外部基线、Runner/模型/GPU0/端口/
  Python Worker身份、locked/offline build、Managed failure injection、脚本静态审计、错误
  HEAD 无写执行器注入、前后不变式与秘密扫描。
- 证据：`m6b5-preflight-attempt-8` 为 0700，55 个 manifest 条目全部通过、文件均为 0600，
  清单文件 SHA-256 为
  `9259b2d17c1d9efb8d9e0184ee42fbe8da160ae1a7dc2334a2a4d7422a7add43`。无写注入目录
  同为 0700，9 个条目全部通过、文件均为 0600，清单文件 SHA-256 为
  `a1b214fd5fc384392c3547e1a6a94ace427323589267e79d1e8155d0a92d709d`；结果为
  `STOP/source_head_mismatch`、`window_entered=0`、`cleanup_ok=1`。
- 独立复核：Server、Python Worker health/metrics 均为 200；精确 Python Worker运行；Rust
  进程和 Managed 容器为 0；GPU0/GPU1 均为 0 MiB、0%；90 HEAD、远端跟踪引用和工作树
  一致且干净。没有停止服务、改变 maintenance、写 Server、创建容器或使用 GPU。
- 当前停止位置：`ready_for_maintenance_authorization`。下一项只能由用户明确授权 formal
  attempt 4；授权范围仍限于精确 Python Worker stop/restore、Worker 5 maintenance、唯一
  测试 Model/Instance/File、唯一 Rust-owned vLLM 容器、GPU0、Server-only 推理/日志和冻结
  回滚。attempt 3 的授权不延伸。

### 2026-10-28：M6-B.5.2 attempt 4 在 Rust Worker启动前失败并恢复

- 授权与窗口：用户明确授权 formal attempt 4。治理 HEAD
  `fda60c7a2619471ebebd6749bb7191ae76b5ff97`、产品代码 `e3028fae`、preflight attempt 8
  和最终漂移门通过后，独立 watchdog 启动并停止精确 Python Worker。
- 正式失败：Rust Worker在启动阶段立即返回
  `resource Worker mode requires configuration field token_file`；formal reason 为
  `rust_worker_exited_during_startup`。此时 `model_id=none`、`owned_container_id=none`，未创建
  Model/Instance/File、未启动 vLLM、未使用 GPU，也未进入状态链、推理或幂等门。
- 恢复与证据：统一 cleanup 和 watchdog 恢复精确 Python Worker；health/metrics 均为 200，
  无 Rust 进程或 Managed 容器。formal 为 FAIL、`cleanup_ok=1`，watchdog 为 FAIL、
  `recovery_ok=1`；两处清单文件 SHA-256 分别为
  `d5f2e72f785c14bd8f68300421d71a8b8834194f6751cec6f476942fd586feb8` 和
  `d936540b4de28307887c2b896f90fdc9cbabc487d5840cc14ccb5bb282b9bd08`。
- 独立事后审计：`m6b5-managed-runtime-post-audit-attempt-4` 对 formal/watchdog 清单、三项
  服务、全局资源 ID、Worker maintenance、Docker/Python Worker身份、Rust 进程和端口、
  两张 GPU、固定模型 manifest 与源码身份全部复核为 PASS；21 个清单条目全部通过，秘密
  文件数为 0，清单文件 SHA-256 为
  `93db665b14f6a0eac63f95abb3d521b47610d46b12e278a7e91983fb6e2de3ca`。
- 根因与修复：D178 使 Managed runtime 必须读取 Cluster registration token，但 executor 的
  固定 Worker 参数遗漏 `--token-file`。修订后显式传入既有受保护文件，并在 config 中核对
  精确路径；preflight 增加文件安全、只读认证 200 和静态参数审计。90 上 shell 语法与真实
  `validate-config` 路径检查通过，token 值未进入日志、Git 或证据。
- 当前停止位置：`attempt_4_recovered_retry_5_fix_pending_checkpoint`。下一项只允许提交修复、
  完成独立事后审计并执行全新的 preflight attempt 9；formal attempt 5 必须重新获得明确授权。

### 2026-10-28：M6-B.5.1 preflight attempt 9 通过

- 结果：治理 HEAD `dd8406df05bbdb915252894ca5bce12b407d02ba` 上九组准备门全部
  通过。除既有门外，新增检查确认 Cluster registration token 文件非 symlink、mode 0600、
  owner 正确、link count 1、只读认证返回 200；executor 静态审计确认 `--token-file` 与
  `CLUSTER_TOKEN_FILE` 均存在。
- 证据：`m6b5-preflight-attempt-9` 为 0700，56 个 manifest 条目全部通过、文件均为 0600，
  清单文件 SHA-256 为
  `c580bbcf22991e1ef17f2f79ef37ae44a348ea2ef9ca69e6f7b1b57ceab7d87e`。无写注入目录
  同为 0700，9 个条目全部通过、文件均为 0600，清单文件 SHA-256 为
  `b6f60ed99d90bdbe554c00e1bfd84eb45dad49425df238a5f48abefd14168843`；结果保持
  `STOP/source_head_mismatch`、`window_entered=0`、`cleanup_ok=1`。
- 独立复核：Server、Python Worker health/metrics 均为 200；Python Worker运行；无 Rust
  进程或 Managed 容器；GPU0/GPU1 均为 0 MiB、0%；仓库干净。准备过程没有停止服务、切换
  maintenance、写 Server、创建容器或使用 GPU。
- 当前停止位置：`ready_for_maintenance_authorization`。下一项只能由用户重新明确授权 formal
  attempt 5，attempt 4 的授权不延伸。

### 2026-10-28：M6-B.5.2 attempt 5 在 buffered chat 失败并恢复

- 授权与运行：用户在 preflight attempt 9 通过后明确授权 formal attempt 5。最终漂移门通过，
  独立 watchdog 停止精确 Python Worker；Rust Worker带 Cluster registration token 启动，解除
  maintenance 后稳定 READY，并在 GPU0 创建唯一 Qwen2.5-0.5B-Instruct vLLM 容器。
- 成功前缀：Model 18、Instance 33、ModelFile 12 和端口 40000 完成
  `pending -> analyzing -> scheduled -> initializing -> downloading -> starting -> running`；健康时间
  早于 Server `RUNNING` 观测，`inference models` 也经 Server 路径返回目标模型。
- 正式失败：第一条 buffered chat 返回 `HTTP 400 BadRequest: Invalid request`。formal reason 为
  `buffered_chat_request_failed`，因此 streaming chat、completion、logs 和三轮幂等未执行，
  attempt 5 保持 FAIL。
- 回滚与证据：统一 cleanup 删除本 attempt 的 Model/Instance/ModelFile、唯一 owned 容器、
  listener 和本地辅助状态，释放 GPU0，恢复精确 Python Worker；`cleanup_ok=1`、
  `recovery_ok=1`。formal 与 watchdog 清单文件 SHA-256 分别为
  `4cda778e8b3cb1d12a3ee714e00a0b32827384c2ce0b655294fc1b21257c5d32` 和
  `3c1f88229e18fb2c1cca62b020f59739df041273556d550062ee497948e7c53e`。
- 独立事后审计：`m6b5-managed-runtime-post-audit-attempt-5` 对上游清单、三项服务、Server
  全局资源 ID、Worker maintenance、Docker/Python Worker身份、Rust 进程和端口、两张 GPU、
  固定模型 manifest 与源码身份复核为 PASS；22 个清单条目全部通过，秘密文件数为 0，清单
  文件 SHA-256 为
  `65f2d38720a25714234c363ddf8386e5f72d3dfb93a841aca188ea4d5cf5af6f`。
- 根因与修复：固定 Server发送 `X-GPUStack-Model-Instance: model-18-33.static`，原 Python
  Worker从复合 destination 中解析 Instance ID；Rust Worker却只接受纯数字。产品提交
  `c725436bb2e117228866441f59715c332bfa042a` 改为解析原格式及可选 alias，同时继续拒绝重复、
  缺失和畸形头并在转发前剥离内部头。90 上 17 个聚焦 API 测试、131 个 Worker 测试、
  workspace 190 个测试、fmt、Clippy `-D warnings`、doc-tests 和 locked/offline build 全部通过。
- 当前停止位置：`retry_6_preflight_pending`。下一项只允许绑定新产品提交、建立 preflight/
  injection attempt 10 并运行离线/只读门；formal attempt 6 必须重新取得明确授权。

### 2026-10-28：M6-B.5.1 preflight attempt 10 通过

- 结果：治理 HEAD `255f87c916462b485e4ddb69bd4bf9d65de262a9` 上九组准备门全部
  通过；产品 ancestry 固定到 `c725436b`，新增复合 destination 解析回归测试和原推理代理测试
  均通过，locked/offline workspace build、凭据元数据、双 scope 与 Cluster token 只读认证、
  Runner/模型/GPU0/端口/Python Worker身份和脚本静态门全部通过。
- 证据：`m6b5-preflight-attempt-10` 为 0700、57 个 manifest 条目全部通过、文件均为 0600，
  清单文件 SHA-256 为
  `1c08a998d040a2a264d29194c1ecb3aeccb0c798299a62e39eeeccd88f9b06d2`。对应无写注入目录
  为 0700、9 个条目全部通过，清单文件 SHA-256 为
  `6c9f520e16bad891aaffa24a83e61f3d037d604592fb318bcc8b9c29e0bfae2f`；结果按预期保持
  `STOP/source_head_mismatch`、`window_entered=0`、`cleanup_ok=1`。
- 独立复核：Server、Python Worker health/metrics 均为 200；精确 Python Worker运行；无 Rust
  进程或 Managed 容器；GPU0/GPU1 均为 0 MiB/0%；HEAD、origin 和工作树一致且干净。
- 当前停止位置：`ready_for_maintenance_authorization`。下一项只能由用户明确授权 formal
  attempt 6，attempt 5 的授权不延伸。

### 2026-10-29：M6-B.5.2 attempt 6 在 vLLM 上游连接失败并恢复

- 授权与成功前缀：用户明确授权 formal attempt 6。最终漂移门通过后 watchdog 停止精确
  Python Worker，Rust Worker稳定 READY；Model 19、Instance 34、ModelFile 13、端口 40000
  和唯一 GPU0 vLLM 容器完成完整七状态链，健康先于 `RUNNING`，`inference models` 通过。
- 正式失败：第一条 buffered chat 已通过网关 destination 解析并进入 Rust Worker，但 Worker
  返回 `502 Managed inference upstream failed`，Server外层返回 503。formal reason 仍为
  `buffered_chat_request_failed`；streaming、completion、logs 和三轮幂等未执行，attempt 6
  固定为 `failed_during_window`。
- 根因：vLLM 按冻结 workload 在 host network 上监听 `10.213.80.90:40000`，健康检查也访问
  该地址；Rust 代理却固定请求 `127.0.0.1:40000`。这与原 Python Worker通过配置的
  `worker_ip` 代理到实例端口的语义不一致，连接因此在发送 HTTP 请求前失败。
- 回滚与审计：cleanup/watchdog 删除本次 Model/Instance/ModelFile、owned 容器、listener 和
  本地状态，释放 GPU0 并恢复精确 Python Worker；`cleanup_ok=1`、`recovery_ok=1`。formal、
  watchdog 清单文件 SHA-256 分别为
  `bc51a04aab4e8ea21d68b5d9b80ab7715bbf57e70aca55ddedc822a49cff48ad`、
  `f837e04a3b7b54172ce6e24c39bf8276ae26581d10f17bd98bac86cf10943ff7`。独立 post-audit
  attempt 6 的 22 个条目全部通过，清单文件 SHA-256 为
  `fcb934464a1126dba66e8f963f234d461a63ba95ac2a478ecc80b0eff05c157a`。
- 离线修复：产品提交 `d4920e71b89d6507f8e82fb2aff7dfbb24490103` 从受管理状态保存
  `worker_ip`，用 `SocketAddr(worker_ip, assigned_port)` 构造 upstream，并在缺少 Worker IP
  时 fail closed。真实节点地址转发回归、17 个 Worker API 测试、131 个 Worker 测试、
  workspace 190 个测试、fmt、Clippy `-D warnings`、doc-tests 和 locked/offline build 全部通过。
- 当前停止位置：`retry_7_preflight_pending`。下一项只允许使用全新 preflight/injection
  attempt 11 验证新检查点；formal/watchdog/post-audit attempt 7 必须重新取得明确授权。

### 2026-10-29：M6-B.5.1 preflight attempt 11 通过

- 结果：治理 HEAD `76c0f5d855de3878fefb0a826da64053d070bd76` 上九组准备门全部
  通过；产品 ancestry 固定到 `d4920e71`，真实 Worker地址代理回归、locked/offline workspace
  build、凭据元数据与双 scope、Cluster token只读认证、Runner/模型/GPU0/端口/Python Worker
  身份和脚本静态门全部通过。
- 证据：`m6b5-preflight-attempt-11` 为 0700、57 个 manifest 条目全部通过，清单文件
  SHA-256 为 `1c76b57e12b6540fc835ca81eec340de22e003a3b3805497d5cafc43b1ea10c9`；
  对应无写注入目录为 0700、9 个条目全部通过，清单文件 SHA-256 为
  `1a9fe515f3f6c3ff39961802b6c70020b2c709d68e0b3b283a6e75b13df5e6eb`。注入按预期为
  `STOP/source_head_mismatch`、`window_entered=0`、`cleanup_ok=1`。
- 独立复核：Server、Python Worker health/metrics 均为 200；精确 Python Worker运行；无 Rust
  进程或 Managed 容器；两张 GPU 均为 0 MiB/0%；HEAD、origin 和工作树一致且干净。
- 当前停止位置：`ready_for_maintenance_authorization`。下一项只能由用户明确授权 formal
  attempt 7，attempt 6 的授权不延伸。

### 2026-10-29：M6-B.5.2 formal attempt 7 全链通过并恢复

- 授权与执行：用户明确授权停止并恢复精确 Python Worker、切换 Worker 5 maintenance、创建
  并删除唯一 `m6b5-qwen25-05b-gpu0` 资源和 Rust vLLM 容器、仅使用 GPU0，并要求 watchdog
  完整回滚。最终漂移门通过后，独立 watchdog 以 1200 秒硬超时保护正式执行器。
- 控制链：Rust Worker稳定 READY 后创建 Model 20、Instance 35、ModelFile 14，分配端口
  40000 和唯一 owned container
  `c63e726ffb484825f6a25fa731f610f2b3d1b225fcd08904e68e4d9e0930c106`；真实观察到
  `pending -> analyzing -> scheduled -> initializing -> downloading -> starting -> running`，
  vLLM 健康时间早于 Server `RUNNING` 写回。
- 数据面与日志：只经 active Context 的 Server 路径完成 `inference models`、buffered chat、
  SSE streaming chat、completion、错误模型拒绝、`model logs --tail` 和有界 `--follow`；
  D189 的 `worker_ip + assigned_port` upstream 在真实节点地址上通过。
- 幂等：模型进入 `RUNNING` 后覆盖至少三轮同进程协调，Model/Instance/port、容器 ID、spec
  hash 和 ownership labels 均未变化，Rust-owned 容器始终为 1；随后再次 chat 成功。
- 清理与恢复：先恢复 maintenance，再删除精确 Model 并等待 Instance 404，协调器删除唯一
  owned runtime 和本地状态，精确清理 ModelFile，优雅停止 Rust Worker，最后恢复原 Python
  Worker container。`smoke_passed=1`、`cleanup_ok=1`、正式和 watchdog 均为 PASS。
- 证据：正式目录含 87 个清单条目，清单文件 SHA-256 为
  `c81af217bf80a4ca568de8c45e5a602c624fe87507967c6ce1f6f4dbe9fc9eb3`；watchdog 含 5 个
  条目，清单文件 SHA-256 为
  `cabb29165c85b5a8b68cbe1023b8863ab2d12bc1d4385eed1eb271899c947fa7`。独立 post-audit
  的 22 个条目全部通过，清单文件 SHA-256 为
  `8d60613d2086ec708261368a126079f896bd49f96bba067ffac931ee3a6482da`，外部变更为 `none`。
- 最终现场：Server、Python Worker health/metrics 均为 200；精确 Python Worker运行；Rust
  进程、Managed 容器、20150/40000 listener 和 GPU compute process 均为 0；两张 GPU 均为
  0 MiB/0%，源码 HEAD、origin 和工作树一致。
- 当前停止位置：`ready_for_review`。用户审阅详细报告前不得标记 `accepted` 或进入 M7；审阅
  通过后只允许先退役阶段专用 API Key、Context 和 token 文件并证明旧 token 返回 401。

### 2026-10-29：M6-B.5 阶段凭据退役并完成验收

- 用户验收：用户接受 formal attempt 7 的详细报告，按 D193 只解锁阶段凭据退役，不自动执行
  M7。
- 精确删除：删除前再次确认唯一 API Key ID 21、名称
  `rust-worker-m6b5-operator-20261028-v2`、scope `management,inference` 和本地 active Context
  identity。Server `DELETE /v2/api-keys/21` 返回 200，原 token 随后访问 Worker管理接口返回
  401；只删除 `m6b5-operator` Context 和
  `/home/wujiaxing2/.config/gpustack-rust/m6b5-operator-token`。
- 保留边界：M3-D 的 Cluster registration token 文件仍为相同 inode/size/mtime identity；没有
  删除或改写其他 API Key、Context、Worker credential、模型文件、Server 资源或容器。
- 独立复核：退役证据目录 mode 0700、15 个文件均为 0600，manifest 全部通过，秘密扫描无
  命中，清单文件 SHA-256 为
  `87e34cef088ee9506a8ced0157d2bd1eadb5f55f99292d5469089c473a04e6a0`。Server、Python
  Worker health/metrics 均为 200；Rust 进程、Managed 容器和 20150/40000 listener 均为 0，
  两张 GPU 均为 0 MiB/0%。
- 当前停止位置：M6-B.5 更新为 `accepted`。下一项只允许共同讨论和冻结 M7 的目标、故障模型、
  验收门和授权边界；本次验收不授权启动 M7、停止服务、创建 workload 或使用 GPU。

### 2026-10-29：M7-0 恢复与双 GPU 设计冻结

- 用户决定：接受 M7 继续使用宿主机 Rust Worker完成恢复能力和双 GPU TP=2，Worker容器化及
  最终 R1 重跑留在 M8；本次只冻结设计，不执行维护窗口或 GPU 操作。
- 冻结范围：启动时以 Server 权威 full sync 和 Docker 实际状态接管唯一完整 tuple/spec 匹配
  的健康容器；多匹配、缺标签和 spec 冲突 fail closed；Worker退出不删除健康 Managed workload。
  `restart_on_error` 对齐 Python Worker 的 0/10/20/40/80 秒至 300 秒封顶退避，持久
  `restart_count` 与进程内连续失败计数分离，日志保留当前和上一代。
- 故障与实验：Server/watch/Docker 短暂故障不能授权删除；90 上使用只影响 Rust Worker 的
  TCP/Unix socket 代理，不停止真实 Server 或 Docker daemon。单 GPU 恢复拆为 Worker crash
  接管、vLLM crash 自动恢复、连接故障恢复三个独立授权窗口；双 GPU继续使用固定
  Qwen2.5-0.5B、Runner digest、GPU0/GPU1 和 TP=2。
- 证据角色：M7 的真实结果是宿主机阶段证据；M8 必须使用容器化 Worker重跑恢复与单/双 GPU
  套件后才能形成最终 R1 candidate。所有真实窗口继续要求 Python Worker精确 stop/restore、
  watchdog、独立事后审计、短期凭据退役和用户审阅。
- 漂移审计：目标、Server/Docker 权威边界、固定 vLLM/Docker/local-path/单 Worker范围、未知
  容器保护和 CLI-first 原则均未改变。没有把 M6 的同进程幂等证据提升为 crash recovery，也
  没有把宿主机证据提升为容器化发布证据，结论为 `aligned`。
- 结果：M7-0 `accepted`。本检查点只修改治理文档，没有改产品代码、连接真实 Docker socket、
  写 Server、停止 Python Worker、切换 maintenance、创建 workload、使用 GPU 或创建凭据。
- 当前停止位置：下一项只允许进入 M7-A 启动接管的离线实现和自动化验证；完成后必须先在聊天
  中交付逐项实现报告并由用户审阅。M7-B 及任何真实阶段不能自动开始。

### 2026-10-29：M7-A 启动接管离线实现待审阅

- 目的与范围：只实现 Worker进程重启后的本地启动接管路径，继续使用 fake Server、fake
  Docker、临时文件系统和模拟健康探针；没有连接真实 Docker socket、写真实 Server、停止
  Python Worker、切换 maintenance、创建 workload、使用 GPU 或创建凭据。
- 实现：revision 0 的空 watch seed 不再被当成 Server 权威空状态；首次 full sync 后分别按
  `STARTING` 和 `RUNNING` 规划。`RUNNING` 只接管唯一完整 ownership tuple、spec hash、镜像、
  运行状态和 `/v1/models` 健康均匹配的容器，并在健康探测后再次刷新 Server 和 Docker 两个
  权威来源，随后重建 cache、manifest、当前日志跟踪和内存 route。已接管实例的后续协调直接
  `Noop`，不重复探测或修改 runtime。
- 失败边界：缺失或不健康的 `RUNNING` 容器、冲突 manifest、多匹配、部分标签、spec 漂移和
  非零 `restart_count` 均 fail closed；不创建、启动、停止、删除容器，不发布 route，也不写回
  Server。只有权威 `STARTING` 继续使用既有创建路径；`RUNNING` 缺失后的自动恢复、日志代际和
  连续故障监测留给 M7-B/C。
- 代码与证据：产品提交为
  `852e16c87be2f6dfb6b0d0b9bc1c925399bb04a5`，只修改
  `rust/crates/gpustack-worker/src/managed/runtime.rs` 和
  `rust/crates/gpustack-worker/src/managed/reconciler.rs`。90 上 `cargo fmt --all --check`、
  workspace/all-targets/all-features Clippy `-D warnings`、197 项 locked/offline all-target 测试、
  doc-tests 和 locked/offline build 全部通过；目标文件的本地 pre-commit 和 `git diff --check`
  通过。90 的仓库级 `make lint` 因环境没有 `uv` 未能启动，未产生文件或外部状态变化。
- 解释：证据证明启动接管的离线判定、状态重建、幂等和 fail-closed 行为，不证明真实 Docker
  crash recovery、vLLM 自动重启、日志代际、连接故障恢复或双 GPU；这些不能从本阶段外推。
- 当前停止位置：M7-A 为 `ready_for_review`，不是 `accepted`。下一项只允许在聊天中交付并由
  用户审阅详细实现报告；接受后才能进入 M7-B 离线设计/实现，任何真实阶段仍需独立授权。

### 2026-10-29：M7-A 用户验收

- 用户决定：用户审阅 M7-A 逐项实现、关键数据流、fail-closed 边界、自动化结果和未执行的
  风险操作后明确表示接受，M7-A 从 `ready_for_review` 更新为 `accepted`。
- 接受证据：产品提交
  `852e16c87be2f6dfb6b0d0b9bc1c925399bb04a5`、治理检查点
  `22d207291f707487329c7735097d968b2356f857`，以及 90 上 fmt、Clippy `-D warnings`、197 项
  all-target 测试、doc-tests 和 locked/offline build 结果保持有效。
- 解释与边界：本次接受只覆盖启动 full sync 后对既有健康容器的离线安全接管、状态重建、
  幂等和冲突保护；不外推为真实 crash recovery、自动重启、日志代际、连接故障或双 GPU 证据。
- 当前停止位置：M7-A `accepted`。下一项只允许进入 M7-B restart-on-error 与日志代际的离线
  源码复核、实现、fake/mock 验证和详细报告；任何真实 Server、Docker、服务或 GPU 操作仍未
  获得授权。

### 2026-10-29：M7-B 自动重启与日志代际离线实现待审阅

- 目的与范围：只实现固定 Python Worker兼容的 `restart_on_error`、连续失败退避、持久重启
  元数据和日志代际；全部验证使用 fake Server、fake runtime、临时文件系统和模拟健康探针。
  没有连接真实 Docker socket、写真实 Server、停止 Python Worker、切换 maintenance、创建
  真实 workload、使用 GPU 或创建阶段凭据。
- 故障状态链：协调器持续监测已接管的 `RUNNING` runtime。健康时保持 route 并清零进程内
  连续失败计数；容器进入终止状态或权威 runtime 缺失时，在再次确认 Instance 仍由本 Worker
  管理且状态仍为 `RUNNING` 后写 `ERROR`。HTTP/model 暂时未就绪、Docker API 错误或权威冲突
  只产生本地结果，不把不确定性升级为批量 Server 状态写入。
- 重启策略：`restart_on_error=false` 时实例停留 `ERROR`。启用时，暂态失败计数产生
  0、10、20、40、80、160、300 秒封顶的实际序列；到期后重新获取权威 plan、镜像和 ownership，
  只停止并删除完整 tuple/spec 匹配的失败容器，再把 Server 持久 `restart_count` 加一、写
  RFC3339 `last_restart_time`、清空 message 并设置 `SCHEDULED`。只有 Server 更新成功才记录
  本次暂态尝试，随后由既有权威调度链重新进入 `STARTING -> RUNNING`。
- 日志与代际：manifest、创建、启动接管和日志捕获均使用权威 `restart_count`。新一代日志开始
  前只保留当前代和前一代；`model logs --previous` 因而可以读取上一代。权威永久删除会清除该
  Instance 的全部精确日志代际，同时不修改其他 Instance 的文件；异常文件类型继续 fail closed。
- 契约和测试：client 增加 `Model.restart_on_error`，固定 v2.2.3 fixture 证明该值为 true，缺失
  字段按兼容默认 true 处理。新增/更新 planner ERROR 重建、策略关闭、首次立即重启、连续退避、
  健康复位、非零代际接管、两代保留、全部清理和容器副作用计数测试。产品提交为
  `421e5d3232a1890064729fedc8163b2dd9db3d0c`。
- 质量门：90 上 `cargo fmt --all --check`、workspace/all-targets/all-features locked/offline
  Clippy `-D warnings`、203 项 all-target 测试、doc-tests 和 locked/offline build 全部通过；本地
  六个目标文件的 pre-commit 与 `git diff --check` 通过。90 的仓库级 `make lint` 仍因环境没有
  `uv` 不可执行，本阶段没有因此修改文件或外部状态。
- 解释与边界：本阶段证明离线状态机、重启授权、退避、日志代际和幂等保护，不证明真实 vLLM
  crash recovery、watch/Server/Docker 连接故障矩阵、健康超时、端口竞争、真实 GPU 或双 GPU。
  这些只允许在后续 M7-C～F 的各自门禁和授权下验证。
- 当前停止位置：M7-B 为 `ready_for_review`，不是 `accepted`。下一项只允许在聊天中交付并由
  用户审阅详细实现报告；用户接受后才能进入 M7-C 离线故障矩阵，任何真实阶段仍须独立授权。

### 2026-10-29：M7-B 用户验收

- 用户决定：用户审阅 M7-B 的状态链、自动重启、退避、日志代际、关键安全检查、203 项测试、
  外部隔离边界和后续限制后明确表示接受，M7-B 从 `ready_for_review` 更新为 `accepted`。
- 接受证据：产品提交
  `421e5d3232a1890064729fedc8163b2dd9db3d0c`、治理检查点
  `ee85317db40ede80f59a8c39c958f3ae4310151d`，以及 90 上 fmt、Clippy `-D warnings`、203 项
  all-target 测试、doc-tests、locked/offline build 和本地目标文件 pre-commit 结果保持有效。
- 漂移审计：目标仍服务于固定 v2.2.3 Server、本地 Docker、vLLM、local path、单 Worker 和
  CLI-first 的 R1 范围；没有增加后端、运行时、分布式能力或把离线结果提升为真实恢复证据，
  结论为 `aligned`。
- 当前停止位置：M7-B `accepted`。下一项只允许进入 M7-C 离线故障矩阵的源码复核、实现、
  fake/mock 验证和详细报告；任何真实 Server、Docker、服务、GPU 或凭据操作仍未获得授权。

### 2026-10-29：M7-C 离线故障矩阵待审阅

- 目的与范围：以 fake Server、fake Docker/runtime、临时文件系统、模拟健康探针和已有端口
  probe 验证 M7 冻结的恢复故障矩阵。没有连接真实 Docker socket、写真实 Server、停止
  Python Worker、切换 maintenance、创建真实 workload、使用 GPU 或创建阶段凭据。
- 控制面矩阵：既有 watch 断线测试证明保留最后快照并在重连 full sync 后替换；新增周期 full
  sync 失败场景证明失败刷新不会清空 assignment，watch 继续连接，下一次完整成功后才原子替换
  快照。已有 partial refresh 测试继续证明三类资源任一列表失败都不能发布部分状态。
- runtime 矩阵：新增 Server read、Docker list 和 vLLM health probe 短暂失败场景，证明已发布
  RUNNING route、容器和 Server 状态均保持，恢复后继续同容器协调。新增 Docker start 失败场景
  证明 `STARTING` 保留权威状态和已创建容器，下一轮原位接管并启动，不重复创建。
- 删除与退避：新增退避期间 Server 删除场景，证明 stale desired 和 404 不会直接触发副作用，
  只有后续 full sync 移除 assignment 后才按重复 404 和完整 ownership 清理。删除期间 Server
  read 或 Docker list 失败同样保留容器、manifest 和日志；两者恢复后才完成精确清理。
- 所有权保护：未知无匹配标签容器与 owned workload 并存时不受影响；相同 Instance ID 但 Lab
  mode 或错误 spec hash 的容器均 fail closed，停止、删除和 Server 更新计数保持为零。既有
  multiple candidate、部分标签、启动退出、健康 deadline、端口冲突和 Worker crash 接管测试
  构成矩阵其余项目。
- 产品修正：`STARTING` 协调现在区分基础设施不确定错误和确定性 workload 错误。Server API、
  Docker Client/Request/NotFound/响应异常、NVML、store、registry 与环境错误只返回本地
  `Failed`；Docker `InvalidSpec`、planner/resolve、ownership 安全冲突和确认的 workload 故障
  仍走脱敏 `ERROR` 写回。分类本身有独立单元契约测试。
- 代码与质量门：产品提交为
  `0d861a4c9d5502341cbc78eefc60e30bb32c24fd`，只修改 `control.rs` 和
  `managed/reconciler.rs`。90 上 workspace fmt、all-targets/all-features locked/offline
  Clippy `-D warnings`、212 项 all-target 测试、doc-tests 和 locked/offline build 全部通过；
  本地两文件 pre-commit 与 `git diff --check` 通过。90 没有 `uv`，本地没有 `make`，因此
  仓库级 `make lint` 无法启动；没有因此产生文件或外部状态变化。
- 漂移审计：范围仍是固定 v2.2.3 Server、本地 Docker、vLLM、local path、单 Worker 和
  CLI-first；矩阵没有加入新后端、运行时或真实故障操作，也没有把 fake/mock 结果提升为真实
  恢复证据，结论为 `aligned`。
- 当前停止位置：M7-C 为 `ready_for_review`，不是 `accepted`。下一项只允许交付并共同审阅
  详细实现报告；用户接受后才能进入 M7-D 90 只读预检。M7-D 仍不得停止服务、创建 workload
  或使用 GPU，M7-E 的每个真实窗口仍需各自明确授权。

### 2026-10-29：M7-C 用户验收

- 用户决定：用户审阅 M7-C 的错误分类、完整故障矩阵、212 项测试、代码提交、隔离边界和
  未证明的真实恢复范围后明确表示接受，M7-C 从 `ready_for_review` 更新为 `accepted`。
- 接受证据：产品提交
  `0d861a4c9d5502341cbc78eefc60e30bb32c24fd`、治理检查点
  `c34cda417c712454693d1c1122b7b103c6f52982`，以及 90 上 fmt、Clippy `-D warnings`、212 项
  all-target 测试、doc-tests、locked/offline build 和本地目标文件 pre-commit 结果保持有效。
- 漂移审计：目标、固定 Server/Docker/vLLM/local-path/single-Worker 范围、Server/Docker 权威
  边界、未知容器保护和宿主机阶段证据角色均未改变；没有把 fake/mock 结果提升为真实恢复证据，
  结论为 `aligned`。
- 当前停止位置：M7-C `accepted`。下一项只允许执行 M7-D 90 只读预检并交付结果；不得停止
  服务、切换 maintenance、创建 workload、使用 GPU、创建凭据或执行 M7-E。M7-D 通过也只会
  进入 `ready_for_maintenance_authorization`，不会自动授权任一真实恢复窗口。

### 2026-10-29：M7-D 90 只读预检通过

- 目标和授权：只冻结 M7-E/F 的源码、binary、Server、Worker、Python Worker恢复材料、Runner、
  模型、双 A100、端口、专用代理和短期凭据准备条件。没有停止服务、切换 maintenance、写
  Server、创建 workload、启动代理、创建凭据或使用 GPU。
- 源码和构建：治理 HEAD/origin 为
  `d6bba026d818370cae3ed0b46e6958ec3af693b0`，M7-C 产品提交
  `0d861a4c9d5502341cbc78eefc60e30bb32c24fd` 为祖先，工作树干净；Rust 1.99.1 完成
  workspace/all-targets/all-features locked/offline build。`Cargo.lock` 和 binary SHA-256 分别为
  `90f1aeaa22b4f06dc77e48497f2fe3394ab07ab55441c8ddb3124a67dca07010`、
  `6d147b8bb723833aa0b1432a16218f5d40cdc4479ee694a37967a0861d680a75`，binary 自报 commit
  `d6bba026d818`。
- 真实身份：Server 为 v2.2.3/`1cfcbbf`；Cluster 和 per-Worker token 的独立只读查询都解析为
  Worker ID 5/name `rust-m3d-r760xa`，本地 identity UUID 为
  `7c4e07a3-6b97-4577-9ff0-1fc6c2319596`。Worker 处于 maintenance、可达且没有关联实例，
  operator Context 为空，M7 operator token 路径未使用。
- Runtime 输入：Runner digest 精确匹配；Qwen2.5-0.5B 固定 revision、规范路径、10 文件、
  999,604,126 字节、架构、chat template 和全文件 manifest 两次通过。GPU0/GPU1 UUID 与
  80 GiB identity 精确匹配，均为 0 MiB、0% 且没有 compute process；Rust 进程、ownership
  容器和 18080/20150/20151/40000-40063 监听均为 0。
- 恢复与故障边界：Python Worker固定为同一运行容器
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`，恢复动作只能 start 同一
  对象并等待 health/metrics 200。M7 Server代理固定为 loopback `18080 -> 80`，Docker代理固定
  为 M7 state 下的独立 Unix socket；两者必须以独立进程组仅注入 Rust Worker，真实 Server、
  Docker daemon 和 Python Worker路径不变。本阶段只验证工具、权限、端口和路径，没有启动代理。
- 诊断尝试：attempt 1 因旧 `version --format json` 参数在 binary identity 门停止；attempt 2 因
  Docker image 稀疏 Config 不含非必要 `User` 键在 Runner read 门停止。两次均未进入外部写入，
  分别以清单 identity `059254c0b4d26b24026047a70b033ab37bac052c74960df318a16a18447fd427` 和
  `dc6e0465918390b88703366f8b9aae109a6a51d05a98619125baa72bf72fb079` 封存，不计为通过证据。
- 正式证据：attempt 3 为 `PASS`；证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m7d-readonly-preflight-d6bba026-attempt-3`，
  清单文件 SHA-256 为 `6a2fcd779b51f20c0e31fc62c8c00c22d227912cadcfd57e521c7a8e323957c2`。
  独立复核确认 49 个文件全为 `0600`、无 raw response、秘密扫描和 manifest 通过，13 组正式
  before/after 快照一致；完成后 Server/Python Worker/metrics 仍为 200，Python Worker容器未变，
  两卡空闲，仓库干净。
- 漂移审计：检查范围仍是固定 v2.2.3 Server、本地 Docker、固定 Runner/Qwen、单 Worker、
  宿主机阶段和 CLI-first；没有引入新后端、Kubernetes、跨 Worker推理或容器化 Worker，也没有
  把只读准备结果提升为真实恢复证据，结论为 `aligned`。
- 当前停止位置：M7-D 为 `ready_for_maintenance_authorization`。下一项只能请求并冻结 M7-E.1
  独立维护窗口；M7-D 结果不授权 M7-E.1，也不能扩展为 M7-E.2、M7-E.3 或 M7-F 的授权。

### 2026-10-29：M7-E.1 维护协议草案

- 目标：把 M7-E.1 限定为“Rust Worker crash 后接管同一健康 vLLM”，与 M7-E.2 的 vLLM
  restart-on-error 和 M7-E.3 的专用代理故障隔离开。
- 固定草案：唯一模型名 `m7e1-qwen25-05b-gpu0`、固定 Qwen revision/local manifest、固定
  Runner digest、GPU0、TP=1、Worker ID 5、既有 data/log 目录、动态 Managed 端口、阶段专用
  operator Context/token 路径，以及 attempt 1 的 formal/watchdog/post-audit/preflight identity。
- 故障边界：只对经 PID、starttime、canonical executable、binary SHA、参数 SHA、PGID 与两个
  listener owner 重复验证的宿主机 Rust Worker PID 发送 `SIGKILL`；禁止 `pkill`、进程组广播、
  容器信号或任何 Python/Server/Docker daemon故障。
- 核心验收：Worker缺席期间直连 vLLM models/chat 成功；重启后 container ID、`StartedAt`、端口、
  spec/ownership、Server resource ID、restart count、last restart time 和 generation 0 日志不变；
  Docker event 无生命周期动作；Server-only CLI 与三轮幂等恢复。
- 恢复设计：独立 1200 秒 watchdog 识别计划内 crash marker；失败时先精确终止 Rust、优先权威
  删除唯一模型，必要时只按完整 ownership tuple 精确删除记录容器，确认 GPU/端口/容器清空后
  才恢复固定 Python Worker。正常 cleanup 后再执行独立现场审计与证据封存。
- 漂移审计：仍限定固定 v2.2.3 Server、单机 Docker、vLLM、固定 Qwen/Runner、单 Worker、
  GPU0 和宿主机阶段；没有加入 Kubernetes、其他后端、跨 Worker推理、GPU1 workload 或 Worker
  容器化，也没有把 M7-D 只读结果提升为恢复通过，结论为 `aligned`。
- 状态：`proposed / ready_for_review`。本记录没有停止服务、写 Server、访问 Docker socket、
  创建凭据/workload、使用 GPU 或注入故障。用户接受方案后仍须完成脚本静态门、只读
  preflight、无写注入和新的精确维护窗口授权。

### 2026-10-30：M7-E.1 协议接受与 attempt 1 工具链实现

- 用户决定：接受 M7-E.1 协议，并只授权编写与静态审计 attempt 1 脚本；明确不授权创建凭据、
  停止 Python Worker、切换 maintenance、写 Server、创建 workload、使用 GPU 或真实 SIGKILL。
- 工具链：新增 `lib.sh`、`preflight.sh`、`executor.sh`、`watchdog.sh` 和 `post-audit.sh`。共享库
  集中固定 identity、PID/ownership guard、安全恢复和证据封存；preflight 冻结源码/凭据/输入并
  做错误 HEAD 无写注入；executor 实现正式同容器接管状态机；watchdog 以独立 session armed
  identity 和 1200 秒边界保护；post-audit 独立对照 preflight 基线。
- SIGKILL guard：发送信号前两次复核 Rust PID/starttime/executable/binary SHA/参数 SHA/PGID/SID、
  20150/20151 owner 与 vLLM 容器隔离。接管验收逐字段比较同一 container、manifest、Server
  runtime contract 和 generation 0 log inode，并检查 Docker event 禁止生命周期动作。
- 恢复边界：正常和异常路径都优先通过唯一模型做权威删除；只有 Instance 已 404 且完整
  ownership/spec tuple 匹配才可 fallback stop/remove 记录容器。Rust-owned 容器、Managed 端口、
  两卡进程和显存全部清空后才允许恢复固定 Python Worker。
- 静态证据：五份脚本固定在提交 `d549825c1a0069ee75ea56895eda9d58f0e87551`。本机 Git Bash
  与 90 的 `bash -n` 全部通过；90 临时解包 Ubuntu ShellCheck 0.9.0，对五份脚本执行
  `--shell=bash --external-sources` 后零告警，临时工具目录已删除。脚本 SHA-256 为 executor
  `94b070b827168f5df4fb5e5141506573ed29ad181377e0fa1da88c739abad37b`、lib
  `70b7361e04ba1554ab3b59cb8fd3e735bdfb082dfca1d52e1e2d03aa2d401cde`、post-audit
  `383b02cabceb2cf1b9d9d850131eefca8e07cfe52787798bbc9f43986cd28a99`、preflight
  `4d806068e2c124d24acb8ed25ec5089bf4a20b6613b19c5cee71a0f49f49eabd`、watchdog
  `aae2a9977460404e6b5747dbabd889716d5ef50a5f1d65efa99f7c25d2321b03`。
- 静态安全门：精确 signal、Docker event、进程 identity、完整 ownership、Python Worker安全
  恢复、1200 秒 timeout 和 watchdog session leader 必需模式通过；`pkill`、进程组宽杀、
  `rm -rf`、危险 Git reset、Docker prune 和 world-write 禁止模式通过。仓库脚本按主机 umask
  检出为 0775，但 Git内容干净且正式 tools/evidence 副本强制 0700/0600并校验 SHA。
- 只读现场：HEAD/origin/branch一致，M7-C 产品树无漂移，六个 attempt 1 路径和 operator token
  路径均未使用；Server、Python Worker health、metrics 均为 200，Rust-owned 容器和进程为 0，
  GPU0/GPU1 均为 0 MiB、0%。没有执行五份脚本、访问凭据、停止服务、写 Server/Docker或使用 GPU。
- 漂移审计：目标仍是固定 v2.2.3 Server、本地 Docker、vLLM、固定 Qwen/Runner、单 Worker、
  GPU0 和宿主机阶段；没有加入 Kubernetes、其他后端、跨 Worker、GPU1 workload 或 M8 容器化，
  也没有把脚本实现提升为真实恢复证据，结论为 `aligned`。
- 当前停止位置：`credential_pending`。下一项必须单独授权准备最长 24 小时的短期 operator
  凭据和运行只读 preflight/错误 HEAD 无写注入；formal attempt 1 还需要新的精确维护窗口授权。

### 2026-10-30：M7-E.1 阶段凭据就绪与工具链身份门加固

- 授权与凭据：用户授权准备阶段专用凭据以及执行 attempt 1 只读 preflight/错误 HEAD 无写
  注入。使用既有受保护管理凭据调用正式 `/v2/api-keys`，创建 API Key ID 23、名称
  `rust-worker-m7e1-operator-20261030`、scope `management,inference`，`created_at` 为
  `2026-10-30T02:35:33.249928Z`，`expires_at` 为 `2026-10-31T02:35:33.178646Z`，计算生命周期
  为精确 86,400 秒。
- 秘密边界：完整 token 原子写入
  `/home/wujiaxing2/.config/gpustack-rust/m7-operator-token`；文件 mode 0600、owner
  `wujiaxing2:wujiaxing2`、link count 1。新 token 对 API Key 管理、Worker 管理和 inference
  models 均返回 200；active Context `m7e1-operator` 精确引用该文件。完整 token 未进入聊天、
  命令参数、输出、日志、Git 或证据。
- 现场不变式：准备前后 Server、Python Worker health/metrics 均为 200；Rust 进程和 owned
  容器均为 0，两张 GPU 均为 0 MiB/0%。五个 attempt 1 证据路径仍未使用，没有停止服务、
  切换 maintenance、创建 workload、启动 vLLM 或使用 GPU。
- 安全审计：恢复执行前发现 executor 只复核 preflight 清单和 PASS 状态，尚未把 preflight
  内的治理 HEAD 与当前正式脚本逐项绑定。按 D209 窄幅加固 executor/post-audit，新增 HEAD、
  产品提交、Cargo.lock 和脚本 SHA 绑定；`git diff --check`、Git Bash `bash -n` 和经官方
  SHA-256 校验的 ShellCheck 0.11.0 均通过。
- 当前停止位置：`preflight_pending`。下一项是在包含 D208-D209 的干净新治理 HEAD 上执行
  attempt 1 只读 preflight 与错误 HEAD 无写注入。即使通过，也只进入
  `ready_for_maintenance_authorization`，不得自动进入 formal 窗口。

### 2026-10-30：M7-E.1 preflight attempt 1 安全停止

- 运行：在治理 HEAD `0238bba1b7e526d2b01e6597d60e0cec047c2892` 启动 attempt 1。
  源码/脚本身份、locked/offline 构建与六项接管测试、凭据/Context 双 scope 认证、外部基线均
  已通过；第 5/8 步固定输入检查调用 GPU 显存辅助函数时停止。
- 根因：`lib.sh` 的 gawk 调用使用 `-v index=...`，而 `index` 是 gawk 内置函数名，90 返回
  `cannot use gawk builtin 'index' as variable name`。这是正式脚本的可移植性错误，不是产品、
  GPU、Server、Docker 或凭据失败。
- 失败证据：preflight attempt 1 目录为 700，40 个文件全为 0600、无 symlink，内容树
  SHA-256 为 `35fbcbf969adf8da3107faa0c41d41da31218275d6d2fb647ba9e8f25209dc0f`；operator/Cluster
  token 内容扫描零命中。原 attempt 1 injection 路径未创建，formal/watchdog/post-audit 路径
  仍未使用。
- 外部不变式：停止后 Server、Python Worker health/metrics 均为 200；Rust 进程和 owned
  容器为 0；GPU0/GPU1 均为 0 MiB/0%。没有停止服务、切换 maintenance、创建 Server 资源、
  启动 vLLM 或使用 GPU。
- 修正：仅把 shell 局部变量和 awk 变量从 `index` 改为 `gpu_index`；五份脚本重新通过 Git
  Bash `bash -n`、ShellCheck 0.11.0 和 `git diff --check`。按 D210，下一次只读准备滚动到全新
  `m7e1-worker-crash-preflight-attempt-2` 和对应 injection attempt 2，并从头执行八步。
- 当前停止位置：`preflight_retry_2_pending`；该修正与重跑不扩展 formal 维护窗口授权。

### 2026-10-30：M7-E.1 preflight attempt 2 secret scan 误报停止

- 运行：attempt 2 在治理 HEAD `12ffa3410431579c07583ba026d683649d4cd4b7` 从头执行。源码、
  locked/offline 构建和六项测试、凭据、外部基线、固定输入和静态安全门均通过；错误 HEAD
  executor 已在 `window_entered=0` 的 pre-window gate 停止。
- 根因：executor 封存时对整个 injection evidence 递归 secret scan。复制进去的固定 `lib.sh`
  包含 scanner 自身的 `Cookie:` 正则文本，该文本被自己的正则匹配，导致结果从预期 STOP
  改写为 `FAIL/secret_scan_detected_sensitive_content`。命中文件只有 `lib.sh`；operator 和
  Cluster token 值对 preflight/injection 两目录的精确扫描均为零。
- 证据：preflight 目录 700、43 个文件全 0600、内容树 SHA-256
  `f5c7abb1081c7dcf2bb372389b0c777f3b9014bf47519cd5af6cee25d2795d91`；injection 目录
  700、11 个文件全 0600，manifest 复核通过，manifest 文件 SHA-256 为
  `dad9ffe2576c8911c5284cae666252a7b621fdbee199623cdf757a48e957ab1e`。
- 修正与回归：不排除任何文件，只把 `Authorization`/`Cookie` header 名拆成不含冒号的局部
  片段，在运行时组装原正则。固定源码扫描为 0；通过 `/dev/stdin` 输入合成 Cookie、Bearer
  和 API Key 时各返回 1。`bash -n`、ShellCheck 0.11.0 和 `git diff --check` 通过。
- 外部边界：停止后健康端点仍为 200，Rust进程/容器为 0，`window_entered=0`；没有停止服务、
  改 maintenance、创建模型/vLLM 或使用 GPU。下一次使用全新 preflight/injection attempt 3，
  必须从头执行，formal 窗口仍未授权。

### 2026-10-30：M7-E.1 preflight attempt 3 通过与 formal attempt 1 失败恢复

- preflight：治理 HEAD `acf46012136bcd473027b478ed3e1fffc66f4deb` 上的 attempt 3 从头
  通过八步。preflight 目录 0700、60 个 manifest 条目；injection 目录 0700、10 个 manifest
  条目，错误 HEAD 执行器以 `STOP/source_head_mismatch`、`window_entered=0` 结束。两份 manifest
  文件 SHA-256 分别为 `7df6fdc823df2c1cb004bbd2ed3b07b3bd147aaa12fadd6b4a50c5ff227da4b4`
  和 `f94f8cb0173921d3107c74feecbd62c8f34f73e81aeab0ebd0dc3c19c19c71a4`；双 token与
  通用 secret 模式零命中，八组 before/after 外部快照一致。
- 授权与执行：用户明确授权 formal attempt 1 的精确窗口。最终 pre-window gate 再次确认三项
  健康端点 200、目标 Worker maintenance、模型名未占用、Rust进程/容器/端口为零、两卡空闲。
  watchdog 以独立 session leader 启动，停止精确 Python Worker容器后启动宿主机 Rust Worker。
- 业务通过前缀：Model 22、Instance 37、ModelFile 16 和端口 40000 完成七状态链；唯一容器
  `e60554585d3e30226ae389937538044bcd254fdbf8cf65190e6653b4ebd40a51` 使用 GPU0。crash 前
  Server/直连推理通过；PID 817109 经完整 identity/listener guard 后收到 SIGKILL并以 137 退出。
  Worker缺席期间 container identity、runtime contract、日志和直连 vLLM 推理保持不变，GPU0
  仍为唯一计算进程，GPU1 未使用。
- 正式失败：重启 PID 824543 只存活约一秒，事件日志明确返回
  `Server Worker maintenance must remain enabled`。脚本在部署前 disable maintenance 后没有在
  crash 前重新 enable，故重启安全不变量按设计拒绝进程；attempt 未进入同容器 adoption、
  Docker event、恢复后 Server推理或三轮幂等判据。formal 固定为
  `FAIL/rust_worker_restart_ready_timeout`，不能解释为产品接管失败或成功。
- 自动回滚失败：权威模型和 ModelFile 已删除，GPU workload 最终退出；Docker stop 曾返回
  `tried to kill container, but did not receive an exit event`，容器稍后实际变为 stopped。原精确
  fallback validator 只接受 running，formal/watchdog 均拒绝删除该 stopped 容器；其存在又使
  Python Worker安全恢复 guard fail closed。formal/watchdog manifest 文件 SHA-256 分别为
  `141517ae2694dcb22888da7a748d48678afb587a069ff581bfce03885cc52a89` 和
  `d9a4bc49c5f133938af4584b67fa61411854e0d42f1768f94d701bf95a19efd4`，结果均为 FAIL。
- 精确补救：只读复核确认容器已 stopped 且 labels 中 Worker UUID、Instance 37、mode/component、
  schema 和 spec hash 全部匹配，随后只删除该唯一容器并启动同一 Python Worker ID
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`。三项健康端点恢复 200，
  Rust容器/进程/20150/20151/40000 监听为零，两卡 0 MiB、无计算进程。
- 证据安全修复：手工补救首次把完整 Python `docker inspect` 写入两个受保护 JSON，精确扫描
  发现其中包含 Cluster token 环境值。密钥内容未输出到聊天或命令结果；两个文件立即原地替换
  为 Id/Image/Name/restart/network/mount/running/status 白名单字段，记录原始与脱敏 SHA，重建
  manifest。脱敏后 operator/Cluster token 和通用模式均为零命中；补救 manifest SHA-256 为
  `132e45918cc1632069c2c61f6c0cf96ee721d755f4ab4dc83e866cc12f8b6daf`。
- 独立恢复审计：原 post-audit 因 watchdog `recovery_ok=0` 在 evidence-chain 门正确失败。补救后
  recovery audit attempt 2 独立重查 Git、Server资源、Worker maintenance、同一 Python Worker、
  Docker、Rust进程、端口、GPU、四组 manifest/权限和秘密，结果 PASS；manifest SHA-256 为
  `5e4ec4568e51a47bab4da4ccb7e0d1f3c0e92781366af0ab875cd8b6c3dc2477`。恢复 PASS 不改变
  formal attempt 1 的 `failed_during_window` 判定。
- retry 2 修订：executor 在 crash 前重新 enable maintenance，并再次验证 Worker、完整 runtime
  identity、直连与 Server推理；shared cleanup把 ownership/spec identity 与 running状态分离，
  对同一 stopped 容器可直接 remove，对 stop 返回错误则轮询真实状态后再决定；watchdog 对已
  删除模型保持幂等；pre/post 不把已停止 Rust Worker的 unreachable maintenance 对象误判为
  漂移。preflight 新增 maintenance 顺序静态门和 stopped-container mock 回归。
- 当前停止位置：`retry_2_validation_pending`。只允许完成质量门、提交同步和全新只读
  preflight/injection attempt 4。formal/watchdog/post-audit attempt 2 必须使用新路径并重新取得
  明确维护授权；attempt 1 授权已消费，不得自动重试或进入 M7-E.2/E.3/F。

### 2026-10-30：M7-E.1 preflight attempt 4 通过与 formal attempt 2 安全恢复

- 准备门：治理 HEAD `dc36582fab2d6ee96f92338cc0bb196c654edc34` 上的 preflight/injection
  attempt 4 从头通过八步；manifest 文件 SHA-256 分别为
  `5459ff56e57db60f60fd8637f9c206fc06c51d20fb23d83eca9247143102dd27` 和
  `859858c5cb9be9ced81fdb7b151c7386ace6318cda21f5ebaeffc46dd50b9aa6`。最终窗口前复核确认
  三项既有健康端点 200、目标 Worker maintenance、模型名和正式路径未使用、Rust容器/进程/
  端口为零、两卡空闲。
- 正式执行：用户明确授权 formal attempt 2。watchdog 启动并停止精确 Python Worker后，宿主机
  Rust Worker成功运行：20150 health/ready、20151 metrics、持久 Worker ID 5 和两张 GPU上报
  均正常，Server心跳从 `2026-10-30T03:11:07Z` 推进到 `2026-10-30T07:24:39Z`。
- 失败位置：`wait_for_worker_ready` 同时硬编码 `.unreachable == false`。Server返回的 maintenance
  对象仍为 `state=maintenance`、`gpu_count=2`、`unreachable=true`，因此等待 120 秒后以
  `FAIL/initial_rust_worker_ready_timeout` 结束。执行器尚未创建 Model、ModelInstance、ModelFile、
  vLLM容器，未使用 GPU，也未发送计划 SIGKILL，故没有形成任何接管业务结论。
- 根因：Server v2.2.3 的 worker syncer先在内存更新 reachability，但只在 `state` 或
  `state_message` 变化时持久化；maintenance 的 `compute_state()` 始终返回同一 maintenance state，
  使独立 `unreachable` 字段可能保留 Worker启动前的旧值。这是 harness 对 maintenance 派生字段
  的错误假设，不是 Rust Worker启动失败。
- 恢复与证据：executor cleanup、watchdog recovery 和独立 post-audit 全部完成，同一 Python
  Worker恢复，目标 Server资源、Rust容器/进程、20150/20151/Managed端口和两卡 workload 均为零。
  formal/watchdog/post-audit manifest 文件 SHA-256 分别为
  `b94d5bfc2a65daebc9e92c1c97656a80cb66fc948d2d7570106f9d5d672a144c`、
  `b68d0f78e60f7e2a49cb6bc983695db6718d88dfa79076dfa48d217dcf01ad0f` 和
  `9bc77c4ebcd04290ae899f85a226f4f3deaf753266575e275e347428c0aa0360`。formal attempt 2 保持
  `failed_during_window`，恢复 PASS 不改变该判定。
- retry 3 修正：maintenance 启动/重启改用启动前 Worker快照作为心跳下界，要求 Server观察到
  严格更新的 `heartbeat_time`，并继续要求三个 Worker端点、精确 PID/listener owner、进程
  identity、maintenance/state 和 `gpu_count=2`。非 maintenance 的稳定 READY 门仍严格要求
  `unreachable=false`。preflight 加入 stale-unreachable/new-heartbeat 正反回归。
- 当前停止位置：`retry_3_validation_pending`。下一项只允许完成质量门、提交同步以及全新只读
  preflight/injection attempt 5；formal attempt 3 必须重新取得明确维护窗口授权，不能复用
  attempt 2 授权或进入 M7-E.2/E.3/F。

### 2026-10-30：M7-E.1 formal attempt 3 同容器接管通过

- 准备与授权：治理 HEAD `3dc036f12ad141faafda96f82af7a9d5ce0a4bec` 上的 preflight/
  injection attempt 5 从头通过。两份 manifest 文件 SHA-256 分别为
  `b0e7a6a472432ebae9ed9d59d92a977c9e6712e488f7df0bc52904e3be57cb8c` 和
  `607419375060707275afee447feb01e3df170b6eed87ddcbf1d1962137fc291f`；62/10 个条目、0700/
  0600 权限、秘密扫描和九组外部 before/after 不变式通过。用户随后明确授权唯一 formal
  attempt 3，最终七项只读门再次确认源码、工具、凭据、Worker、Python Worker、资源、端口和
  双 GPU 均符合冻结输入。
- 运行基线：停止精确 Python Worker后，D216 的 maintenance 新心跳门在真实窗口通过。创建
  Model 23、ModelInstance 38、ModelFile 17，Managed端口 40000；唯一 vLLM 容器为
  `0fb3c4c4b6b024fcbe8d27f06f7531c2dcaf7a4eafe825a732f0ed0124c89416`，spec hash 为
  `4448ae2641aa3456eacd64707a08c8589a4dcae0488861cc25972a683b355da1`，只使用 GPU0。
  crash 前直连和 Server models/chat/completion/logs 全部通过。
- 精确故障：maintenance 重新启用并证明 runtime/推理不变后，对通过 PID、starttime、binary、
  cmdline、PGID/SID和 20150/20151 listener owner 复核的宿主机 Rust Worker PID `1616884`
  发送唯一 SIGKILL；进程以 137 退出，Worker API/metrics listener 消失，vLLM进程保持运行。
- 缺席与接管：Worker缺席期间，pre-crash 与 worker-absent 的 runtime contract、完整 container
  inspect 白名单、recovery manifest、log文件集合和 inode identity 逐字节一致；直连 models/chat
  成功，GPU0 保持唯一计算进程，GPU1未使用。新 Rust Worker随后输出同一 container ID 的
  `outcome=running` 并接管；after-adoption 及三轮 idempotency 的五组 identity 与 pre-crash
  全部逐字节一致。
- 验收细节：crash-to-adoption Docker event 中 create/start/die/stop/kill/restart/destroy 数量为
  0；ModelInstance始终 `running`、worker 5、端口 40000、`restart_count=0`、
  `last_restart_time=null`；只有 `38.0.log`。接管后直连推理、Server models/chat/completion/logs和
  最终 buffered chat 全部通过。
- cleanup 与审计：正常删除唯一模型和 ModelFile，Rust容器/manifest/cache/log收敛，优雅停止
  Rust Worker并恢复同一 Python Worker ID。formal 154 条 manifest、watchdog 7 条 manifest、
  post-audit 26 条 manifest 的文件 SHA-256 分别为
  `eaf2bdba3403d7bec847284f73ccf482c34febe2fc7beead1ad8c786aff66d98`、
  `8447cb8230ae9ba57f97b5c4f11fce381a1d313cf71373fdd056eff7f50b0d4e` 和
  `5f9e1a639571eae646c00afcc95bf7c34f7c4a8ddd5cd4a6becf4b98bba919ed`，三者均为 PASS。
  独立审计确认三个健康端点 200、Server资源/Rust容器/进程/端口为零、双卡 0 MiB/0%、同一
  Python Worker运行、清单复算和双 token精确扫描通过。
- 结论与边界：M7-E.1 的“Rust Worker crash 后接管同一健康 vLLM且服务连续”主张通过；结果不
  外推到 vLLM crash、Docker/Server代理故障、GPU1或跨 Worker恢复。当前为 `ready_for_review`；
  用户接受报告后才退役 API Key ID 23、`m7e1-operator` Context和 operator token文件并证明旧
  token 401。不得自动进入 M7-E.2/E.3/F。

### 2026-10-30：M7-E.1 阶段凭据退役并完成验收

- 用户验收：用户接受 formal attempt 3 的详细报告，授权只退役 API Key ID 23、
  `m7e1-operator` Context和受保护 operator token文件，并明确不进入 M7-E.2、M7-E.3 或 M7-F。
- 精确删除：删除前再次确认 Key ID 23、名称 `rust-worker-m7e1-operator-20261030`、scope
  `management,inference`、active Context、token文件 mode/owner/link和 post-audit PASS。
  `DELETE /v2/api-keys/23` 返回 200，内存保留的原 token随后访问 `/v2/workers/5` 返回 401。
- 本地退役：只删除 `m7e1-operator` 和
  `/home/wujiaxing2/.config/gpustack-rust/m7-operator-token`；删除前后的其他 Context经排序白名单
  比较完全一致。token文件删除前再次核对 device/inode/mode/owner/link/size/mtime，未按路径宽删。
- 保留边界：M3-D Cluster registration token在退役前后保持同一 device/inode/mode/owner/link/
  size/mtime且内容内存比较一致；没有删除其他 API Key、Context、Worker credential、模型文件、
  Server资源、容器或证据。
- 独立复核：退役证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m7e1-credential-retirement-attempt-1`
  为 0700，23 个文件全为 0600、无 symlink；manifest复算、Cluster token精确扫描和通用秘密扫描
  通过，清单文件 SHA-256 为
  `1b92ded9aa88df05390345e3b8827259c266ffe879a28983a60391700dfa3614`。Server、Python Worker
  health/metrics均为 200，同一 Python Worker运行，Rust容器/进程/监听为零，两张 GPU空闲。
- 当前停止位置：M7-E.1 更新为 `accepted`。下一项最多讨论和冻结 M7-E.2 的 vLLM crash自动恢复
  协议；不得自动创建凭据、停止 Python Worker、创建 workload、使用 GPU或执行 M7-E.2/E.3/F。

### 2026-10-30：M7-E.2 vLLM crash自动恢复协议接受

- 用户决定：用户接受 M7-E.2 设计；本次只冻结文档和后续无副作用工具链范围，没有创建凭据、
  停止服务、切换 maintenance、创建模型/容器、使用 GPU或执行故障注入。
- 单一故障：在 GPU0固定 TP=1 workload健康 RUNNING且重新进入 maintenance后，对经过 full ID、
  image、Worker UUID、ModelInstance、mode/component/schema、spec hash和 GPU assignment复核的唯一
  Rust-owned vLLM容器执行一次精确 `docker kill --signal KILL`。Rust Worker PID/listeners、Server、
  Docker daemon、Python/未知容器和 GPU1保持不变。
- 状态与资源：预先启动 Server watch和 Docker event采集，要求观察
  `RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`。同一 ready/100%
  ModelFile直接复用，不要求重启链再次经过 DOWNLOADING；端口、Runner、模型路径、GPU0、spec、
  ownership和 Model/Instance/File identity保持不变，旧容器 kill/die/destroy后只出现一个新容器。
- 退避边界：真实窗口只证明健康 RUNNING后的首次 0 秒层级、`restart_count 0 -> 1`和有效
  `last_restart_time`。完整 0/10/20/40/80/160/300 秒序列继续引用 M7-B/C离线证据；不在同一
  formal attempt中复合制造 replacement启动失败，真实 10 秒层级需要时另立 M7-E.2b。
- 日志与业务：generation 0/1必须同时存在，current/previous选择正确；恢复后完成 Server-only
  models、buffered chat、completion、logs和直连 vLLM，三轮至少 6 秒重复协调不得出现第二个
  replacement、generation 2或 restart count漂移。
- 安全框架：冻结 1200 秒独立 watchdog、attempt专用 formal/watchdog/post-audit/preflight/
  no-write路径、权威优先和完整 ownership fallback cleanup、Python Worker安全恢复、0700/0600
  证据、Config.Env预落盘删除、秘密扫描和验收后 401凭据退役。
- 当前停止位置：`accepted / tooling_pending`。下一项只允许实现并静态验证
  `rust/scripts/m7e2/` 的五份正式脚本；不得创建或读取新阶段凭据，不得停止 Python Worker、切换
  maintenance、创建 workload、使用 GPU或执行容器 SIGKILL，也不得进入 M7-E.3/M7-F。

### 2026-10-30：M7-E.2 正式工具链实现与静态验证

- Git身份：五份正式脚本已在提交 `b6ec4eac6c506e6d7a3ad96011c5b8b58d35f24d` 完成，路径固定为
  `rust/scripts/m7e2/` 的 lib、preflight、executor、watchdog和 post-audit。
- 故障与证据：executor在 maintenance重新启用且 runtime不变后启动 ModelInstance watch与
  `docker wait`，只对完整 ID旧 vLLM执行精确 SIGKILL；Rust Worker PID/starttime/cmdline/listener
  identity必须全程不变。验收固定检查 137、六状态恢复链、restart count 1、有效 last restart、
  首次 0 秒退避、新容器/同端口与 spec、同一 ready ModelFile、GPU0和 Docker kill/die/destroy +
  create/start事件。
- 日志与业务：工具固定 generation 0/1、Worker serve log options、CLI current/previous日志、
  Server-only models/chat/completion/logs、直连 vLLM和三轮至少 6 秒幂等门；任何 generation 2、
  第二次 restart、GPU1或 Worker identity漂移均失败闭合。
- 回滚：shared lib和 watchdog按完整 Worker UUID、ModelInstance、component/mode/schema和 spec hash
  逐个验证，最多处理旧/新两代容器；权威模型删除优先，随后精确本地状态清理和同一 Python
  Worker安全恢复。任何未知第三容器、未知进程或 GPU残留都会拒绝恢复 Python Worker。
- 质量门：本机 pre-commit ShellCheck通过；本机与 90 Bash语法通过；90 上 Cargo fmt、workspace
  all-targets/all-features locked/offline build、9 项精确定向 Rust测试通过；恢复状态链正反例和两代
  stopped-container cleanup mock通过。脚本本机/90 SHA-256逐项一致。全仓 `make lint`没有记为
  PASS：本机缺少 `make`，90 的 lint入口在执行 hook前因缺少 `uv`停止；目标文件 pre-commit已独立
  完成并通过。
- 外部不变式：验证后 Server、Python Worker API和 metrics均返回 200，既有 Server/Python Worker
  容器保持运行，两张 GPU无计算进程。本次没有创建或读取阶段 credential，没有停止服务、切换
  maintenance、创建模型/容器、使用 GPU或执行真实 SIGKILL。
- 当前停止位置：`accepted / tooling_ready / credential_pending`。下一步须另行授权创建最长 7 天、
  management + inference 的 M7-E.2阶段凭据以及只读 preflight/错误 HEAD无写注入；formal attempt、
  M7-E.3和 M7-F仍未授权。

### 2026-10-30：M7-E.2 凭据准备与 preflight attempt 1通过

- 授权边界：用户明确授权创建 M7-E.2阶段凭据并运行只读 preflight/错误 HEAD无写注入；没有
  授权停止 Python Worker、切换 maintenance、创建 workload、占用 GPU或执行容器 SIGKILL。
- 凭据：使用既有受保护管理凭据经官方 API创建 API Key ID 24，名称
  `rust-worker-m7e2-operator-20261030`，scope `management,inference`，生命周期 604,800 秒，创建/
  到期时间为 `2026-10-30T11:49:31.418096Z` / `2026-11-06T11:49:31.342438Z`。完整 token只写入
  `/home/wujiaxing2/.config/gpustack-rust/m7e2-operator-token`，mode 0600、owner
  `wujiaxing2:wujiaxing2`、单硬链接；active Context为 `m7e2-operator`，management与inference
  认证均返回200。
- 凭据证据：目录 `m7e2-credential-prepare-attempt-1`含9个0600文件、0 symlink，真实 operator/
  registration token精确扫描和通用秘密扫描均为0；manifest文件 SHA-256为
  `3030c072729685874cad12d2ae86cb6378ebdcb8e37fd3b145abe7523f48082b`。
- preflight：attempt 1在治理 HEAD `321b97861830b8f358154da5d0d6600cedb78bd3`依次通过源码/五脚本
  identity、locked/offline build与9项重启测试、双 scope、外部基线、固定 Server/Runner/模型/
  Worker/Python Worker/双 GPU identity、状态链/双代 cleanup mock、错误 HEAD注入和前后不变式。
- 注入判定：错误 HEAD执行器证据为预期 `STOP`，reason `source_head_mismatch`、`window_entered=0`；
  它只证明执行器在维护窗口前失败闭合，不是 formal失败或产品结果。
- 独立复核：preflight/injection目录分别有67/11个0600文件、0 symlink，manifest重算通过；manifest
  文件 SHA-256分别为 `4f38f32c855ed094aa1608e547f20058b9f99f0a574b45e812f978e5aec61209`和
  `dcddc7cf5c0c97555d7efae5b12b246d24bd7a5be2eaa9d21977189e61a94e6f`。复核时 Server、Python
  Worker API和metrics均为200，Rust进程、20150/20151监听和GPU计算进程均为0，Git HEAD/远端一致。
- 当前停止位置：`ready_for_maintenance_authorization`。本次凭据/preflight授权已消费；formal
  attempt 1必须取得新的明确维护授权，M7-E.3和 M7-F仍未授权。

### 2026-10-31：M7-E.2 formal attempt 1失败、完整恢复与产品修复

- 授权与最终门：用户以“没问题”接受上一条列明的单次维护范围。纯文档检查点使治理 HEAD前进后，
  没有降低 executor的精确 HEAD门，而是在 `4d8a4a314c3d394c382a9fb0e9067ea305f689d0`
  重新运行 preflight/injection attempt 2；67/11个0600文件、零 symlink、清单复算和前后不变式
  通过，manifest文件 SHA-256分别为
  `b9e3e26d0b907d5b762bec6f778c1cced905f3a75f28aaed4ff1c87973328aa2`和
  `0bf2f6639417eda1b843e343c31525dcb3d41c99564e8061e67172f67557cb28`。
- 正式成功前缀：1200秒独立 watchdog武装后停止精确 Python Worker，宿主机 Rust Worker以 PID
  `4186566`启动。Model 24、Instance 39、ModelFile 18、端口40000和唯一 GPU0 vLLM建立健康
  基线；旧完整容器 ID `9a7dede1f2a99926f12d008688cd22091de80ecd52e4d2fcc6605ca6457dc2fd`
  经 identity复核后收到唯一 SIGKILL并以137退出。Rust Worker PID/listeners保持不变，Server watch
  观察到 `RUNNING -> ERROR -> SCHEDULED`，restart count从0变为1且 last restart有效。
- 失败判定：进入 SCHEDULED后没有创建 replacement。Rust事件连续9次记录
  `ModelInstance is outside the R1 Managed scope`；Server watch中的恢复对象5次带有
  `mounted_loras: []`。R1协调器当时以 `mounted_loras.is_some()`拒绝任何非 null值，把 Server的
  空集合表示误判为实际 LoRA挂载。300轮恢复观察后正式结果固定为
  `FAIL/automatic_vllm_recovery_timeout`、`recovery_passed=0`，不得以回滚成功改判。
- 回滚与独立审计：正常 cleanup删除唯一 Model/Instance/ModelFile和本地 attempt状态，停止精确 Rust
  Worker并恢复同一 Python Worker。formal含111个0600文件，`cleanup_ok=1`；watchdog含17个0600
  文件，`recovery_ok=1`；独立 post-audit含27个0600文件并为 PASS。三者均无 symlink，三个健康
  端点为200，Rust进程/容器/监听、Server测试资源和双卡显存/计算进程均为0。三份 manifest文件
  SHA-256依次为 `5a5c1f6d123af25d1cbd7934325df900451bad45b26f55559fcc203599b0aef3`、
  `d8b1e4791071009d18643c3ee30045d94cdb98b47be56f9912988c7ddd9714d9`和
  `e78aff45d13d6abe9e2ba22a1d4c6906e5052722d1502323838371f937782652`。
- 产品修复：提交 `d2f7044dc89db74466be96fc2fda3c3a72eb9ec9`只把空 LoRA数组按“未挂载”
  处理，非空数组和非数组值继续拒绝；新增两个协调器正反回归。90 上 `cargo fmt --check`、全部155项
  `gpustack-worker`测试和 all-targets/all-features Clippy `-D warnings`通过，没有新增依赖或修改
  `Cargo.lock`。
- 当前停止位置：`retry_preflight_pending`。下一项只允许冻结 attempt 2互不复用的 formal/watchdog/
  post-audit/preflight/injection路径，更新脚本内产品提交 identity并运行新的离线和只读门。attempt 1
  授权已消费；真实 retry、M7-E.3和 M7-F均未授权。

### 2026-11-02：M7-E.2 formal attempt 2固定失败、完整回滚与时间解析修复

- 预窗口门：preflight/injection attempt 3在治理 HEAD
  `c0d48e60cc26f5f47c9c1b4dbb22b76c741fe256`通过；69/11个文件全部0600、无symlink，manifest
  文件 SHA-256分别为 `86c336748de7ef2dd9b40d1abc8db212a8112310bdc6915910aaab291fd6b8ac`
  和 `0cf420d0461fcd662f49626c092a8031cd13884b8fe8cd455199dbc740eb67a6`。错误 HEAD注入按预期为
  `STOP/source_head_mismatch/window_entered=0`。
- 正式恢复事实：用户单次授权后，旧容器
  `f1280d419f184d22fa8cae872d9299dca391f8236e4c33f36f45721650cbdb18`经完整 identity复核后收到
  精确 SIGKILL并以137退出；Rust Worker PID保持存活。replacement
  `692e9ca63972e8ef32d81da80bcad2ed321cba5c4fd2ec6a185dc05a6e84249b`创建成功，Model 25、
  Instance 40、ModelFile 19、端口40000和 spec hash保持一致，Server watch得到
  `RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`，restart count为1。
- 失败判定：formal结果固定为 `FAIL/last_restart_time_outside_recovery_window`。故障 epoch为
  `1793414984`，`last_restart_time=2026-10-31T02:49:46Z`正确解析为`1793414986`；但 Server watch
  的 `scheduled.updated_at=2026-10-31T02:49:46.306224`省略 UTC后缀，原 executor在 CST宿主机
  按本地时间解析，产生8小时假偏差。executor在恢复后推理、current/previous日志和三轮幂等门前
  失败，因此已观察恢复不能提升为完整 formal PASS。
- 回滚与证据：formal/watchdog/post-audit分别含123/17/27个0600文件、0 symlink，manifest复算
  PASS，文件 SHA-256分别为
  `2316e8de4e410c232625c700bb736bee69599c7f151bc40fc827f3d948ed2295`、
  `6c718e20887cb099e1fc70ec31e1f0446d214f665527a5366f25fa9f4ff221d1`和
  `29c2e428ef8b03e6a573194117b28ff916accdfa109623aced0d0e3d1c151b54`。`cleanup_ok=1`、watchdog
  `recovery_ok=1`和独立 post-audit PASS；同一 Python Worker、三个健康端点、Server资源、Rust
  进程/容器/端口和两张 GPU均恢复基线。
- 工具修复：共享函数只把严格无后缀 ISO-8601 Server时间解释为 UTC，显式 `Z`/offset保持原义，
  其他形状拒绝；API Key、心跳、last restart和 scheduled字段统一使用。90 上五脚本 Bash语法与
  attempt 2原值的无后缀/`Z`/`+08:00`等价性正反自测通过，三者 epoch均为`1793414986`；本地
  ShellCheck 0.11.0五脚本零告警，90 当前没有 ShellCheck二进制。
- 当前停止位置：`retry_preflight_pending`。下一项只允许提交同步并在新 HEAD运行全新
  preflight/injection attempt 4；formal attempt 3仍需新的明确维护授权。M7-E.3和 M7-F未授权。

### 2026-11-02：M7-E.2 formal attempt 3固定失败、完整恢复与 Worker API取证修复

- 预窗口门：preflight/injection attempt 4在治理 HEAD
  `63f82b6f15bcf8c445782f6e438afb3131093d67`通过；70/11个文件全部0600、无symlink，manifest文件
  SHA-256分别为 `721ffd3c1e4dec6730e7821c579179a896b9f39a893876dab62b94d66d7771f3`和
  `53ccf11418b3e005b1ae03364326433cbe17b45f27708cf2a83841dec8b1d737`。错误 HEAD注入按预期为
  `STOP/source_head_mismatch/window_entered=0`。
- 正式恢复：旧容器 `1c228092197f1016dd71e12df1e124f913e6cf44b744a310b1a6fd4fdbc25d7d`
  精确 SIGKILL并以137退出，Rust Worker PID `3077144`保持运行；replacement
  `7de388d2b2f3a0d9a836df76afb05a9d4caf896775d640072d62f57a6f8e4d11`成功创建。Model 26、
  Instance 41、ModelFile 20、端口40000和 spec hash保持一致，六状态链、restart count 1、修正后的
  UTC恢复窗口及 Docker kill/die/destroy/create/start门全部通过。恢复后直连 vLLM、Server-only
  models/chat/completion/logs均通过。
- 失败判定：formal结果固定为 `FAIL/two_log_generation_contract_failed`。CLI current/previous日志
  分别3865/3853字节，SHA-256为
  `6e81eca546a82d2ed3940843fd600e49f40d03b987eeff4f9c9a9e82786c66e0`和
  `ad92156193195305186950f8c39b873ab216c590713e8b8912aa116403a8582c`；持久文件正好是`41.0.log`和
  `41.1.log`。随后 executor用 Cluster registration token直连只接受 Worker token的
  `/serveLogOptions/41`，原始响应为401。三轮幂等未执行，不能把已有恢复和日志证据提升为 PASS。
- 回滚与证据：formal/watchdog/post-audit分别含137/17/27个0600文件、0 symlink，manifest复算
  PASS，文件 SHA-256分别为
  `43bedbbba5b71cb56690706b1ea4d176df6ba934049b4e9ec86d407dc9dda193`、
  `f246038d3ae4ef7b9f74406a41a2e5892b7f8203e702f19745de6d7970ebe8d5`和
  `2c82078b7193744d7115e8271892e4809fd1b195efce1eced11f79a902e284cc`。`cleanup_ok=1`、watchdog
  `recovery_ok=1`和独立 post-audit PASS；三个健康端点、同一 Python Worker、Server资源、Rust
  进程/容器/端口和两张 GPU均恢复基线。
- 工具修复：shared lib新增 persisted Worker token principal；只有 Worker API日志选项取证切换到
  它，operator/Cluster用途不变。preflight新增 Worker token权限、principal dispatch和失败 raw
  临时文件清理正反测试；formal/watchdog/preflight/post-audit统一精确扫描三种 token。五脚本
  Bash语法、ShellCheck、helper正反测试和既有 attempt 3证据秘密扫描通过。
- 当前停止位置：`retry_preflight_pending`。下一项只允许质量门、提交同步和新 HEAD上的
  preflight/injection attempt 5；formal attempt 4仍须新的明确维护授权。M7-E.3和 M7-F未授权。

### 2026-11-02：M7-E.2 formal attempt 4通过、完整恢复与审阅停止点

- 预窗口门：preflight/injection attempt 5在治理 HEAD
  `d3ad24c4352319bbd26a1e146a35a641931b74f6`通过；71/11个文件全部0600、无 symlink，manifest文件
  SHA-256分别为 `b9feac9beadd328c2b4bafc9feef9865f93a9dff5029e126e0820f48ac5720f0`和
  `5baebc2cf514a38f8def32691c25a4245541566c078fec53d7559742d0a5d226`。错误 HEAD注入按预期为
  `STOP/source_head_mismatch/window_entered=0`；最终漂移审计确认源码、脚本、服务、资源、端口、
  容器和双 GPU未漂移。
- 故障与恢复：Model 27、Instance 42、ModelFile 21在端口40000、GPU0和固定 Runner上达到健康
  RUNNING。完整 identity复核后，旧容器
  `372882403fb047f42985d5964104f72379816be96bb5d1ca06538bd911883329`收到唯一 SIGKILL并以137
  退出；Rust Worker PID `3126097`和 listeners保持不变，自动创建 replacement
  `5f2a2ca810bf45db2c9805c3d4397614161e0d03e8fe18195f779be6bd185341`。Server有序观察到
  `RUNNING -> ERROR -> SCHEDULED -> INITIALIZING -> STARTING -> RUNNING`；故障 epoch
  `1793589608`、重新调度/last restart epoch均为`1793589609`，restart count精确为1。
- 身份与功能：新旧 StartedAt不同，但端口、Runner image、GPU0 UUID、Model/Instance/File、
  spec hash `52e42770c3bbd4622c64dabb13b8d2141517d26d72460df9d21e9f6d595cf373`和 ownership保持一致；
  ModelFile保持 ready/100%、999,604,126字节且未重新下载。Docker事件只有一次
  kill/die/destroy和一次 create/start，没有 Docker restart或第二个 replacement。恢复后直连
  vLLM和 Server-only models/chat/completion/logs全部通过。
- 日志与幂等：持久日志恰为`42.0.log`和`42.1.log`，serve log options正确标识 current/previous；
  CLI current/previous证据分别3865/3853字节，SHA-256为
  `099234158dd08f87ffb2e56af85f814e4ebb3878fdb9cf3170e4452bac96a4f1`和
  `fc0127b1adc665e7e9a4532dd8c981bf3d0bc8ababf7eaf8de0b659e5a4b3094`。连续三轮中 Instance 42
  始终 RUNNING、restart count 1、端口40000、GPU0和两代日志不变，最后一次 buffered chat通过。
- 结果与恢复：formal为
  `PASS/vllm_crash_restart_two_log_generations_inference_idempotency_and_cleanup_passed`，
  `cleanup_ok=1`；watchdog为 PASS、`recovery_ok=1`，独立 post-audit为 PASS。formal/watchdog/
  post-audit分别含164/8/27个0600文件、0 symlink，manifest复算和三 token精确/通用秘密扫描通过，
  manifest文件 SHA-256分别为
  `73668123892189d0ef2ec0b90f28db1e561bd3792e01afc9192d2325ecb8f26e`、
  `1540d66e8cbd7e5972f6a021567a3f81fbe29e7690ccf0a122c665e180b8468e`和
  `f83247ca03c22a02efbfb71e87c02fdf354e3f7da8fbaa4401293676d0bcadf8`。同一 Python Worker和三个
  健康端点恢复，Rust进程/容器/端口和双 GPU回到空闲基线。
- 当前停止位置：`ready_for_review`。用户接受详细报告后才允许退役 API Key ID 24、
  `m7e2-operator` Context和 operator token文件并验证旧 token返回401；退役前不得把 M7-E.2标记
  为 `accepted`。M7-E.3和 M7-F未授权。

### 2026-11-02：M7-E.2阶段凭据退役并完成验收

- 用户验收：用户接受 formal attempt 4详细报告，授权只退役 API Key ID 24、
  `m7e2-operator` Context和 operator token文件；Cluster registration token、persisted Worker
  token、服务和后续 M7阶段均不在本次授权范围。
- 删除前 STOP：retirement attempt 1在 API Key、Context和文件删除前，把数组形式的
  `model list`误读为`.items`并安全停止。Key 24、Context和 token文件均确认仍存在，外部变更为零；
  11个文件全部0600、无symlink，manifest文件 SHA-256为
  `09fe39a471dcc97d3a461c101bf774c080a6a2ffeb4757aeb9014db31077644b`。
- 精确退役：attempt 2重新确认 Key ID 24、名称、`management,inference` scope、active Context和
  三类 token文件身份；目标测试模型为零。`DELETE /v2/api-keys/24`返回200，内存中的旧 token随后
  访问`/v2/workers/5`返回401。只删除`m7e2-operator`和
  `/home/wujiaxing2/.config/gpustack-rust/m7e2-operator-token`，保留 Context排序比较完全一致。
- 保留与审计：Cluster registration token和 persisted Worker token的 device/inode/mode/owner/
  link/size/mtime及内容前后不变。post-delete进程正则曾匹配远程 Bash命令行，精确进程名复核为零；
  秘密扫描的零匹配在`pipefail`下显式处理后通过。attempt 2含29个0600文件、0 symlink，manifest
  复算和独立现场审计通过，manifest文件 SHA-256为
  `78660c810f862ac9b10bdfe809831e621dbb4cdba828e331ce48dc7275e80a9b`。
- 运行基线：Server、Python Worker和 metrics均为200；同一 Python Worker运行，Rust进程/容器/
  20150/20151监听和GPU计算进程为零，两张GPU均为0 MiB/0%，Git HEAD/远端跟踪一致且工作树干净。
- 当前停止位置：M7-E.2更新为 `accepted`。下一项只允许讨论和冻结 M7-E.3；不得自动创建凭据、
  停止 Python Worker、启动故障代理、使用GPU或执行 M7-E.3/M7-F。

### 2026-11-02：M7-E.3协议冻结并进入工具验证

- 用户决策：接受一个维护窗口内两个严格串行子阶段；先Server代理故障并完整恢复，再Docker代理
  故障，两个故障不得重叠，前一阶段失败时不执行后一阶段。
- 故障边界：只允许终止完整身份匹配、独立session中的Rust Worker专用`socat`进程组。真实
  GPUStack Server、Docker daemon、Rust Worker、vLLM容器、Python Worker以外容器和GPU1均不是
  故障对象。
- 判定冻结：Server故障至少70秒，必须观察heartbeat/status/watch失败和重连；Docker故障至少
  20秒，必须观察2秒runtime协调的本地failed及ready降级。全程ModelInstance保持`RUNNING`、
  restart count 0、同容器/端口/spec/ownership/generation 0和推理连续，Docker生命周期事件为零；
  Docker故障期日志可暂不可读，但恢复后必须恢复。
- 工具设计：`rust/scripts/m7e3/`沿用M7-E.2已验证的五件套证据、watchdog、cleanup和post-audit
  骨架，新增代理完整进程身份、串行恢复屏障、控制面metrics和runtime失败证据。watchdog超时冻结
  为1500秒，先恢复代理再清理runtime并恢复同一Python Worker。
- 工具结果：提交`3a01873f050f9c7aefee8d4d6bc9c45cdda758f3`新增五份正式脚本。本机项目
  锁定环境ShellCheck零告警；90五脚本`bash -n`、八项精确定向测试和workspace all-targets/
  all-features locked/offline build通过。代理参数与cmdline SHA契约自测通过，90实际`socat`
  executable解析为`/usr/bin/socat1`并由工具使用解析后路径启动。
- 只读现场：Server、Python Worker和metrics均为200；18080无监听，Docker代理socket和父目录
  不存在，无Rust进程；两张A100均为0 MiB/0%，Git工作树和远端跟踪保持原基线。未启动代理、
  未停止服务、未创建资源且未使用GPU。
- 当前停止位置：`tooling_ready / credential_pending`。下一项只允许在单独授权下创建最长7天、
  management/inference双scope凭据并运行只读preflight/错误HEAD无写注入；未授权停止Python
  Worker、启动代理、创建workload、使用GPU、执行真实故障或进入M7-F。

### 2026-11-02：M7-E.3凭据准备与preflight attempt 1通过

- 授权边界：用户授权创建最长7天的M7-E.3双scope阶段凭据，并运行只读preflight和错误HEAD
  无写注入；没有授权停止Python Worker、启动Server/Docker代理、切换maintenance、创建
  workload、使用GPU、执行真实连接故障或进入M7-F。
- 凭据：使用既有受保护管理凭据调用正式`/v2/api-keys`，创建API Key ID 25、名称
  `rust-worker-m7e3-operator-20261102`、scope`management,inference`，创建/到期时间为
  `2026-11-02T08:00:20.452609Z`和`2026-11-09T08:00:20.377427Z`，生命周期604,800秒。
  完整token只原子安装到`/home/wujiaxing2/.config/gpustack-rust/m7e3-operator-token`，文件为
  0600、owner`wujiaxing2:wujiaxing2`、单硬链接；active Context为`m7e3-operator`，management
  和inference认证均为200。
- preflight：attempt 1在治理HEAD`6a86b6e9b98a431293c24093511061c6331e6e12`依次通过源码和
  五脚本identity、locked/offline workspace构建与八项恢复测试、三种token和双scope、外部基线、
  固定Server/代理/Runner/模型/Worker/Python Worker/双GPU identity、串行故障与回滚静态门、错误
  HEAD无写注入以及前后不变式。注入结果为预期`STOP/source_head_mismatch/window_entered=0`。
- 独立复核：credential/preflight/injection目录分别含12/65/11个0600文件、0 symlink，manifest
  复算通过；manifest文件SHA-256依次为
  `c13e2148f27409072a982f7beec5c355be2bec25b8cedf913dc190ef0ee79ebe`、
  `6d2660661c3d9fb8e81f8139c271c96515dc11823efdf705aa92376026f2dddc`和
  `8bff07ab657903771717d88b7854c469397a060024b3ad75b27e75cc07ed44b6`。复核时三个健康端点200，
  Rust进程/Managed容器/18080监听和Docker代理socket均为零，两张A100为0 MiB/0%，没有遗留秘密
  临时目录。
- 当前停止位置：记录本结果会推进治理HEAD，因此下一步只允许在新HEAD运行全新的只读
  preflight/injection attempt 2。通过后状态才重新回到`ready_for_maintenance_authorization`；
  formal attempt 1仍须新的明确维护授权。

### 2026-11-02：M7-E.3 formal attempt 1代理启动失败、精确补救与工具修复

- 正式判定：用户明确授权attempt 1后，治理HEAD
  `5d4b0a3af8843ff76d1b23bc7700e2d9583013ae`的最终门通过，精确Python Worker进入维护停止。
  Server代理启动时，后台PID `3950838`、starttime `154751884`仍处在`setsid`到`socat1`的exec
  竞态窗口，identity记录为`/usr/bin/setsid`并被严格门拒绝，formal固定为
  `FAIL/server_proxy_start_failed`。没有启动Rust Worker、创建Model/ModelInstance/ModelFile或
  vLLM容器，没有使用GPU，也没有执行Server/Docker连接故障子阶段。
- 恢复缺陷：该PID随后exec为完整匹配预期参数的`/usr/bin/socat1`并继续监听18080，但正式
  current identity尚未发布，executor cleanup没有归因它；watchdog在探针可达时直接返回，又没有
  identity门，因此错误记录`recovery_ok=1`。首次post-audit在第4组发现18080残留并固定FAIL，证明
  独立审计正确阻止了错误恢复结论。
- 精确补救：只读复核确认PID/starttime未变化，重新采集后PID=PGID=SID、executable和cmdline
  SHA全部匹配专用Server代理；只对该进程组发TERM。18080随后清空，真实Server保持200。
  formal封存后代理退出向原本为空的`server-proxy-initial.log`写入唯一退出行，使其从空文件哈希
  `e3b0c442...`变为`91718f58...`；formal manifest因此固定为`INVALIDATED`，不被重写或提升。
- 恢复审计：首次proxy recovery目录因封存后`tee`摘要写入也产生单文件manifest漂移；第一次
  supplemental audit在该证据链门FAIL并封存。attempt 2显式裁决两项已知漂移后，独立确认三个
  健康端点200、Worker 5 maintenance、Server/Docker资源与preflight基线一致、代理/进程/容器/
  端口/socket清空、双A100为0 MiB且无计算进程、秘密扫描为零。26个文件全部0600、无symlink，
  manifest文件SHA-256为
  `8d5589ce89768113730fcc790fc0d2b3c6c6ee41b2f0f483c9678cc2a7ac7093`。
- 工具修复：shared lib新增等待最终proxy identity的函数，最长等待exec完成，只在executable、
  cmdline、PID/PGID/SID全部匹配后发布正式identity；executor和watchdog统一使用。watchdog对探针
  可达但没有匹配identity、或没有identity却仍有专用listener/socket的情况失败闭合。preflight
  静态门新增三项强制使用检查。
- 质量证据：本地目标脚本pre-commit/ShellCheck和diff检查通过；90仓库外验证的四脚本`bash -n`
  通过，Server TCP代理和Docker Unix代理各连续20次完成启动、最终`socat1`身份确认和精确终止，
  无`setsid`/`bash`误记录。测试后服务、容器、端口、socket和双GPU基线通过。
- 当前停止位置：`retry_preflight_pending`。attempt 1授权已经消费；下一步只允许把修复和本记录
  纳入干净治理HEAD，运行新的只读preflight/错误HEAD注入。真实formal retry仍须新的明确维护
  授权，M7-F未授权。

### 2026-11-02：M7-E.3修复后preflight attempt 3通过

- 执行：代理identity修复和attempt 1失败记录纳入提交
  `777506c53c66aa75ee41fe9c5c8a0054dc3240b6`并同步三端后，运行全新的只读preflight和错误HEAD
  无写注入。八组门全部通过，状态为`ready_for_maintenance_authorization`。
- 新增修复门：静态审计强制executor/watchdog使用`m7e3_wait_for_proxy_identity`，并强制watchdog
  对可达代理核验已发布identity；此前90仓库外Server/Docker各20次真实循环已证明最终记录的
  executable为`socat1`且PID=PGID=SID。
- 证据：preflight/injection分别含65/11个0600文件、0 symlink，manifest复算通过；manifest文件
  SHA-256分别为`17eb437eb8d75b3469cb28dbc2d1dda4a4a20617e82caa9adba3c8a778d51a04`和
  `c289aa0c8fd1a5285cec5cf0f9890d759d88114850257794e00f4efef3c64883`。注入结果为预期
  `STOP/source_head_mismatch/window_entered=0`。
- 外部不变式：三个健康端点200，无Rust进程/Managed容器/18080监听/Docker代理socket，两张A100
  为0 MiB/0%。没有停止服务、创建资源、启动代理或使用GPU。
- 当前停止位置：记录本结果会推进治理HEAD，下一步只允许在最终文档HEAD运行新的attempt 4；
  通过后才重新进入`ready_for_maintenance_authorization`。formal retry仍须用户重新明确授权。

### 2026-11-02：M7-E.3 formal attempt 2失败、精确恢复与Worker身份修复

- 授权与最终门：用户重新明确授权attempt 2。治理HEAD
  `260da89e727674474131ca08c42c29bc4c48b060`上的preflight/injection attempt 4分别使用
  `m7e3-preflight-attempt-4`和`m7e3-pre-window-injection-attempt-4`，manifest文件SHA-256为
  `5f36fb9748d9065bbe06ae1371f8c6f0dbf8b775dc7cab49f1c5cf554bd9af85`和
  `f62b26e0ede24bc22a23a123b270e559f710baae6de4509773c8f04483e7144b`；最终只读门再次通过。
- 正式失败：精确停止Python Worker并建立Server/Docker双代理后，Rust Worker后台PID在`setsid`
  到`gpustack-rs`的exec窗口内被立即读取，identity校验拒绝过渡进程，formal以
  `FAIL/initial_rust_worker_start_failed`停止。未创建Model、ModelInstance、ModelFile或vLLM
  容器，Server和Docker连接故障子阶段均未开始，不能据此解释产品恢复能力。
- cleanup阻塞与精确补救：Worker随后完成exec并保持运行，但正式identity尚未发布；原cleanup把
  缺失identity误当成无需终止，随后对仍存活后台PID执行`wait`而阻塞。只读核对确认PID
  `4020688`的父进程为本次executor，且starttime、PID=PGID=SID、目标二进制和完整固定cmdline
  SHA全部匹配；只对该PID依次有界发送INT/TERM。补救目录为0700、4个0600文件、0 symlink，
  manifest文件SHA-256为
  `9843fac5ebf1a52adc387a65c76470a9d2acc528e77a0383143e5d01a90ef04f`。
- 正式证据判定：formal为`FAIL/cleanup_ok=0`，64个文件、0 symlink，manifest文件SHA-256为
  `516f4f29c6275e7c4331bf2818d57c88e88f5016415978ee89abb9efd25a1a79`。watchdog为
  `FAIL/recovery_ok=0`，15个文件、0 symlink，manifest文件SHA-256为
  `d7ee34fd49b4b4d202a3b1375587301cc728ba669853b65b1efca2e154e8633a`。独立post-audit在第1组
  `evidence_chain`因`watchdog_recovery=0`停止，只有7个诊断文件且无manifest，不得作为恢复PASS。
- attempt 1遗留处理：发现PID `3950876`是attempt 1 cleanup启动、socket已不可达的Docker代理。
  原身份记录恰在exec前保存了`/usr/bin/bash`，但PID、starttime和cmdline SHA与当前最终
  `/usr/bin/socat1`完全相同；重新采集最终identity并同时匹配原三项后，只终止该专用进程组。
  清理证据为0700、5个0600文件、0 symlink，manifest文件SHA-256为
  `ff72ddb97735bdefad803157295b65e0e9da8c153093dc9e3db0658dd65ba46d`。
- 外部GPU漂移：Python Worker恢复后，GPU0一度被用户`sco`从独立VS Code/Codex会话启动的宿主机
  vLLM benchmark占用约69.9 GB；它不属于GPUStack、Docker或本项目，未被停止或修改。最终复核时
  该进程已自行结束，GPU0/GPU1均为0 MiB/0%。
- 工具修复：提交`e994ed68e0bb134083a42094b3000f78ea5c0409`新增
  `m7e3_wait_for_worker_identity`和Worker专用identity验证；只有最终`gpustack-rs`、固定cmdline、
  role和PID=PGID=SID全部匹配才原子发布。executor/watchdog停止前再次验证；缺少identity时立即
  fail closed，不再无限等待。preflight新增静态强制门和两次过渡失败、第三次成功的身份转换测试。
- 质量与当前现场：`git diff --check`、四脚本ShellCheck、90四脚本`bash -n`和身份转换测试通过。
  Server、Python Worker、metrics均为200，同一Python Worker运行；Rust/代理进程、18080监听和
  Docker代理socket均为零，双GPU为空。90仓库仍在旧治理HEAD且工作树干净，等待本次提交同步。
- 当前停止位置：`retry_preflight_pending`。attempt 2授权已经消费，formal/watchdog/post-audit失败
  和两份补救证据保持原样。下一步只允许提交同步并在新治理HEAD运行全新只读preflight/错误HEAD
  注入；通过后才能请求formal attempt 3的新维护窗口授权。M7-F未授权。

### 2026-11-02：M7-E.3 formal attempt 3暴露数据面readiness耦合并完成修复

- 前置门：最终治理HEAD`055cabdc31a36ecd3046c23bd32c79d4697f44d6`上的preflight/injection
  attempt 5通过。两目录分别含66/11个0600文件、0 symlink，manifest文件SHA-256为
  `897a1b130e872cd241801051f85d54aa0ec037ce7775d59b785a6efe953a1d45`和
  `22ac7e81b216621ca684ed172115c94dc14b691ca22a8dfaeb5a174ed4f0bc3f`；错误HEAD仍在
  `window_entered=0`停止。用户随后授权attempt 3维护窗口。
- 基线建立：final gate通过后精确停止Python Worker，双代理和Rust Worker身份门通过；唯一模型
  ID 28、实例43、ModelFile 22和容器
  `44a70d253878481d98c4d1c23fdf2db5b34d0a7994f9836c94ddaa19a9544c07`在GPU0、端口40000达到
  `RUNNING`。GPU1未使用，直连和Server-only基线推理通过。
- 正式失败：21:12:12只停止Server代理。即时直连/Server推理通过；约40秒时直连health/models/
  chat仍成功，实例仍为`RUNNING`、restart count 0、同一容器/StartedAt/端口/spec/ownership和
  generation 0日志不变，但Server模型列表成功后chat返回503
  `Managed Worker runtime is not ready`。executor以
  `FAIL/server-outage-40s_server_inference_failed`停止；未满足70秒故障下限，未执行Docker子阶段。
- 根因：2秒协调连续记录对`/v2/model-instances/43`的HTTP transport失败；协调结果把registry
  readiness降为false，而Worker chat/completion代理把该全局位作为前置门。健康vLLM和最后确认
  route均仍存在，因此这是控制面健康与数据面可用性的实现耦合，不是模型、GPU或外网下载失败。
- 恢复证据：formal正常cleanup为`cleanup_ok=1`；其158个0600文件、0 symlink，manifest文件
  SHA-256为`70342776a72066ad0083f1e73a4ac899fc4309ebf9c82beb0c5765c01d5ddd7d`。watchdog因
  identity文件仍在但记录PID已被正常cleanup停止而误判，写出`recovery_ok=0`；23个0600文件、
  manifest文件SHA-256为`f73ab46479d530bad0e1dd28370434f8eeb948edd5e66093d180f7582f8414fb`。
  post-audit在证据链门停止，7个诊断文件且无manifest。三者均保持FAIL。
- 补充现场审计：独立只读审计确认三个健康端点200、同一Python Worker、Git和全局资源ID回到
  preflight基线，Rust进程/容器/代理/端口/socket为空，两张GPU均0 MiB且无计算进程。21个0600
  文件、0 symlink、秘密扫描和清单复算通过，manifest文件SHA-256为
  `1c4b25523a58cfde2a2bfb52f72972ab7cb84ad0de3865ec0bb86283e1472f83`；该PASS只证明现场恢复。
- 产品修复：inference proxy按最后确认且仍存在的route转发，不再因全局readiness为false直接503；
  `/readyz`仍按registry readiness返回503。新增回归同时证明readyz降级和数据面转发连续，认证、
  ModelInstance目标header、敏感header过滤及缺失route/上游失败边界不变。
- watchdog修复：记录PID已不存在时把精确Worker终止视为幂等完成；PID仍存在时继续完整身份验证，
  malformed identity保持失败闭合。preflight新增已退出/格式错误identity正反测试和静态门。
- 质量门：本地目标ShellCheck和`git diff --check`通过；90上Rustfmt、Bash语法、156项Worker库测试、
  workspace all-targets/all-features locked/offline build及已退出identity正反测试通过。没有启动新的
  Worker、容器或GPU workload。
- 第一次修复后预检：提交`2f72d2bd46bdb6e71ea3f4df7d32fb98e375925c`同步后，preflight
  attempt 6在`source_and_script_identity`按旧`PRODUCT_COMMIT`的`rust/crates`漂移门安全STOP；
  只创建诊断目录，没有执行构建、错误HEAD注入、服务停止、代理启动、资源创建或GPU使用。M7-E.3
  产品基线显式推进到该修复提交，下一次必须使用全新attempt 7路径。
- 修复后完整预检：治理HEAD`eb10dd63f8f9c636e255686b1a35d5b990076fce`上的preflight/
  injection attempt 7通过。preflight含68个0600文件、0 symlink，manifest文件SHA-256为
  `2f68debd7207735769e9b08d5d4e05aa675f1dce52c32858dba7a302c01c55a2`；injection含11个0600
  文件、0 symlink，结果为`STOP/source_head_mismatch/window_entered=0`，manifest文件SHA-256为
  `8ee991ed6229138570d5becc712f9487b22556ed5eb09dbb8f4de5a3e9cba812`。九项恢复测试、新数据面
  连续性测试、已退出/格式错误identity正反测试、清单复算、秘密扫描和前后外部不变式通过。
- 当前停止位置：`retry_preflight_pending`。attempt 3授权已消费。下一步只允许提交并同步本修复与
  检查点，在新HEAD运行全新只读preflight/错误HEAD注入；formal attempt 4须重新明确授权，M7-F
  未授权。

### 2026-11-03：M7-E.3 formal attempt 4完成双故障并暴露Docker恢复观察器误判

- 前置门与授权：治理HEAD`027e42aa9bbfea6be21e1711b09578873e6bb1e3`上的preflight attempt 8
  含68个0600文件、0 symlink，manifest文件SHA-256为
  `ced62732015f07e45ae15d804a899524a92e3d88eb83e2e4198ca767a1d10c35`；错误HEAD注入含11个
  0600文件、0 symlink，按预期在`window_entered=0`以`STOP/source_head_mismatch`停止，manifest
  文件SHA-256为`055492a3f09db6a08fed5952e76ad3e382f40a25bf6e8291564667fcd1455f1d`。用户随后明确授权
  formal attempt 4维护窗口。
- 基线：精确停止Python Worker后，双代理和Rust Worker通过身份门。模型ID 29、实例44、
  ModelFile 23、容器`3e3c8a112948a9010e3dd2e914c09fc7b2d93cb86f667891a4d156db349e6f43`
  在GPU0、端口40000达到`RUNNING`；GPU1未被本实验使用。
- Server故障：21:58:20停止唯一Server代理。即时、40秒、70秒的Server-only chat/completion/models
  和直连vLLM探针全部成功；同一实例、容器和runtime contract保持，21:59:52控制连接恢复门通过，
  21:59:57独立故障屏障通过。attempt 3暴露的数据面readiness耦合修复因此得到真实70秒验证。
- Docker故障与误判：21:59:57停止唯一Docker socket代理，2秒协调记录Docker list连接失败，
  readyz降级为503；故障期直连和Server-only推理继续成功，容器未发生生命周期变化。代理恢复后
  从22:00:19起同一实例每2秒记录`outcome=noop reason="RUNNING Managed workload is already adopted"`，
  说明Docker枚举和原容器采用已经恢复；观察器却只搜索`outcome=running container_id=...`，在60秒
  后以`FAIL/docker_runtime_reenumeration_timeout`停止。后续完整连接证据、三轮幂等和正常cleanup
  未执行，故不能把该次运行提升为PASS。
- 回滚与外部漂移：cleanup删除了唯一模型、实例、ModelFile、Rust容器、Worker进程和双代理。
  同期出现不属于GPUStack/Docker/本项目的DiffKV宿主机任务，先后占用GPU0/GPU1；项目未终止或
  修改它。旧恢复函数要求整机双GPU空闲，因此formal写出`cleanup_ok=0`，watchdog写出
  `recovery_ok=0`并未自动启动Python Worker。确认Rust所有物已归零后，只启动精确原容器ID
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`；25秒后Server、Python
  Worker和metrics均为200。
- 证据：formal含215个0600文件、0 symlink，manifest文件SHA-256为
  `3208d53fc1eef34001f2ed8aa3a46f86e1c5ba65fdd0bec22fb881f3eb2d251f`；watchdog含23个0600
  文件、0 symlink，manifest文件SHA-256为
  `a1fd74f945fd9af018536135eec3500bb3cf62b7ded5b39a35a9a8850543d422`。标准post-audit按预期在
  `watchdog_recovery=0`证据链门停止，含7个文件、无manifest，三者保持FAIL。精确恢复审计含22个
  0600文件、0 symlink，manifest文件SHA-256为
  `1fb0e21bfe960578951943dfd3f032c05ba8701483ed42d3050f0302f8d7b04a`，只证明服务和本实验所有物
  恢复；因外部GPU任务仍运行，完整基线为`DEFERRED_EXTERNAL_GPU_ACTIVITY`。
- 工具修复与质量门：提交`8427f657940fa80b5326b3e28eda9939445db7dd`新增按观察起点、实例ID和
  容器ID判定的Docker恢复契约，接受`running`和`noop/already adopted`两种合法形状，门后继续执行
  完整runtime contract比较。Python Worker恢复新增Rust进程门并移除对无关GPU进程的全局阻塞。
  preflight新增观察起点、错误实例、失败事件、错误容器和两种成功形状的正反回归；本机正式
  pre-commit ShellCheck、90三脚本`bash -n`及定向回归通过。
- 完整恢复审计：外部DiffKV自然结束后，GPU0/GPU1均回到0 MiB且无计算进程。独立补充审计重新
  比较preflight 8的全局资源ID、Docker ID、同一Python Worker、maintenance、端口、代理、本地
  实例44残留和双GPU；23个0600文件、0 symlink、秘密扫描和清单复算通过，manifest文件SHA-256为
  `fb6ff649fe9fa64428ddd13b6cdc2fcdbadc60f9981994a6782e1359e0ea4e67`。该PASS只证明现场完整恢复，
  formal/watchdog/post-audit仍保持FAIL。
- 当前停止位置：`retry_preflight_pending`。下一步在包含本记录的新治理HEAD运行全新preflight/
  injection attempt 9。attempt 4授权已消费；任何formal attempt 5仍须新的明确维护授权，M7-F
  未授权。

### 2026-11-03：M7-E.3 preflight attempt 9因GPU1共享任务停止并修正资源边界

- 安全停止：治理HEAD`f3bbc1c98f6925a232cac471f5776677a1bd3682`上的attempt 9完成源码与
  脚本identity、locked/offline构建与九项定向测试、阶段凭据双scope以及服务/Docker/GPU/资源基线
  四组检查；随后外部DiffKV在GPU1启动`humaneval`子任务，第5组旧双GPU空闲断言返回
  `STOP/fixed_runtime_inputs`。目录为0700，含43个诊断文件、0 symlink、无manifest；错误HEAD
  injection目录未创建，没有停止Python Worker、启动代理、创建Server资源、容器或使用GPU。
- 归属证据：attempt 4的冻结容器证据明确记录
  `DeviceRequests.DeviceIDs=[GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3]`；managed manifest同时记录
  `gpus=[{host_index:0,uuid:GPU0 UUID}]`。每个故障采样均比较完整容器和manifest，因此可以直接证明
  workload只使用GPU0，无需要求共享主机的GPU1空闲。
- 工具修正：提交`8fb4d3e761a045958d72c41ade37ded1bbc8c3c2`保留GPU0预窗口零进程/零显存门和
  部署后唯一GPU0计算进程门，新增容器GPU0 DeviceRequests及manifest GPU0绑定强校验；移除GPU1
  活动成败断言，但继续在所有快照中记录GPU1。preflight前后只比较GPU0进程，cleanup/post-audit
  继续以Rust托管容器、Rust进程、专用监听、全局资源ID和Docker ID证明本实验资源归零。
- 回归与质量：新增正确GPU0请求通过、GPU1请求拒绝，以及静态禁止GPU1活动硬门；本机正式
  pre-commit ShellCheck、90四脚本`bash -n`和定向正反测试通过。本次只修实验工具，不修改
  `rust/crates`产品基线。
- 当前停止位置：`retry_preflight_pending`。下一步在包含本记录的最终治理HEAD运行全新preflight/
  injection attempt 10；即使通过也只进入`ready_for_maintenance_authorization`。formal attempt 5
  仍须新的明确维护授权，M7-F未授权。

### 2026-11-03：M7-E.3 preflight attempt 10自指静态门安全停止

- 结果：治理HEAD`1f0653a68da1cc4ccd047545844afb2a99eaa312`上的attempt 10通过源码/构建、
  阶段凭据、服务资源基线、固定runtime identity和GPU0排他/GPU1只观测五组门；在GPU1外部任务
  活跃时仍正确通过第4/5组。第6组扫描`preflight.sh`自身，匹配到静态检查语句里的
  `m7e3_gpu_compute_count "$M7E3_GPU1_UUID"`字面量，因而以`STOP/script_static_audit`结束。
- 外部影响：目录为0700，含44个诊断文件、0 symlink、无manifest；未创建错误HEAD injection目录，
  未停止Python Worker、启动代理、创建Server资源、容器或使用GPU。
- 修正：提交`af8bbf13f84f46606ff85c06399c5dec865c1cac`只把GPU1字面量静态扫描从
  `preflight/executor/post-audit`收窄到`executor/post-audit`。preflight自身仍在第4/5组动态验证GPU0
  空闲和固定UUID，第8组验证GPU0前后计算进程不变；本机ShellCheck、90 Bash语法与静态正向检查
  通过。
- 当前停止位置：`retry_preflight_pending`。下一步只在包含本记录的最终治理HEAD运行全新preflight/
  injection attempt 11；通过后状态最多为`ready_for_maintenance_authorization`。formal attempt 5
  仍须新的明确维护授权，M7-F未授权。

### 2026-11-03：M7-E.3 preflight attempt 11与formal attempt 5启动重入失败

- 只读准备：治理HEAD`954b1a393607284c3a1648c0bf2a572fdfc20ad3`上的preflight attempt 11
  八组门全部通过；72个0600文件、0 symlink，manifest文件SHA-256为
  `c90e6e2d4e3f6efa2598aa8f25f7586f242c26790b284341f8525adae396ff1d`。错误HEAD注入含11个
  0600文件、0 symlink，固定为`STOP/source_head_mismatch/window_entered=0/cleanup_ok=1`，
  manifest文件SHA-256为
  `4435f46889b391a02f638b78efa29f8ab37c995b94079a910ad783e6ed33fa47`。两份清单独立复算通过，
  Server/Python Worker/metrics为200，Rust进程、容器、代理和监听为零。
- 授权与共享GPU边界：用户在完整维护范围之后回复同意，并确认GPU1已有外部任务。窗口前复核
  GPU0为0 MiB/0%，GPU1由`diffkv-paper`占用约74.5 GiB；按D247只要求GPU0排他，GPU1全程只
  观察。三份attempt 5证据路径均未使用，固定Python Worker ID、源码、origin和工作树通过。
- 正式停止点：formal通过源码构建、最终外部漂移、精确Python Worker停止、双代理和Rust Worker
  身份门。model 30、instance 45、ModelFile 24依次观察到`pending -> analyzing -> scheduled ->
  initializing -> downloading -> starting`；随后CLI等待到`ERROR`并以30退出。两次错误消息均为
  `Managed runtime contract failed: GPU index 0 has active compute processes`，因此未建立健康runtime，
  也未进入Server或Docker连接故障子阶段。
- 原因：第一次runtime协调已记录一次`Starting`并启动唯一GPU0容器；Docker在成功start后的短暂
  窗口仍报告`Created`。下一轮`STARTING`协调再次调用首次启动授权，NVML此时已看到该容器自己的
  GPU0 Python进程，于是GPU空闲门将其当成外部冲突并写回`ERROR`。自动restart再次遇到相同重入。
  GPU1外部任务与错误无关，Docker DeviceRequests和GPU查询均未把GPU1交给本实验。
- 正式判定与恢复：formal为`FAIL/cleanup_ok=1`，84个0600文件、0 symlink，manifest文件SHA-256为
  `ceda8d49ce881e61edc1681776bb311de458ced092b0ce7de80f94a25e458c86`。watchdog为
  `FAIL/executor_exit=1/recovery_ok=1`，23个0600文件、0 symlink，manifest文件SHA-256为
  `f1e23e5fadb17f1a71ca6826ddcad0bc99e9faa701fdc614c7c3ed03369439da`。独立post-audit为
  `PASS/recovery_baseline=restored`，27个0600文件、0 symlink，manifest文件SHA-256为
  `5f60ac45a7de9830ce8631f5152136b551fc646ef1257bba73f7cc024200bc89`。同一Python Worker及三个
  端点恢复，测试Model/Instance/File、Rust容器/进程、代理/socket/端口和GPU0全部清空；GPU1外部
  任务未被修改。三目录全部0700、文件0600、秘密扫描和清单复算通过。

### 2026-11-03：M7-E.3启动授权持久化修复

- 产品实现：提交`e842c01ffbe011cda45c6b0e4447e5bea95288ac`在Docker start成功返回后把同一
  Managed manifest的`last_observed_state`写为`starting`。若下一轮仍看到精确owned容器为
  `Created`，该持久状态证明start已授权，协调器不再重复GPU空闲门和Docker start，只恢复/保持
  日志采集并继续等待健康。start真实失败时写入不会发生，manifest保持`created`，原重试语义不变。
- 回归测试：新增延迟Docker状态转换场景，第一次start保持容器`Created`，随后把GPU计算进程设为1；
  第二轮必须返回同一容器`Starting/adopted`、create count 1、start count 1且Server更新为空。既有
  `transient_docker_start_failure_preserves_starting_state_and_recovers`继续证明真实start失败可重试。
- 质量门：90上Rust格式检查通过；30项managed reconciler测试、workspace all-targets/all-features
  locked/offline共216项测试全部通过；`gpustack-worker` all-targets/all-features Clippy以
  `-D warnings`通过。没有新增依赖、API、路由、迁移或秘密处理变化。
- 停止点：M7-E.3 `PRODUCT_COMMIT`推进为`e842c01f...`，preflight新增该回归。下一步提交脚本和
  治理记录后，只能在新的最终治理HEAD使用全新preflight/injection attempt 12；formal attempt 5
  授权已消费，attempt 6仍须新的明确维护授权，M7-F未授权。

### 2026-11-04：M7-E.3协议正文GPU边界纠偏

- 恢复审计发现协议5.1、5.5和cleanup步骤仍保留早于D247的“双GPU空闲/无GPU1活动”文本，而
  D247、正式脚本和已执行现场均已固定为GPU0排他、GPU1只观测。
- 只修正文档：窗口前只要求GPU0空闲；容器DeviceRequests和managed manifest必须始终只绑定
  GPU0；GPU1活动完整记录但不参与调度、容器、清理、Python Worker恢复或formal成败。
- 本纠偏不改变代码、产品提交、故障时长、推理连续性、同容器identity、GPU0安全门或证据判定。
  attempt 12目录仍未创建；下一步在包含本纠偏的新治理HEAD运行attempt 12，formal attempt 6
  仍须预检通过后的独立维护授权。

### 2026-11-04：M7-E.3 preflight attempt 12与formal attempt 6完整通过

- 最终准备门：治理HEAD`cd24ac93e218c09de9bb2fe70d2cfff4e21647fa`上的preflight attempt 12
  八组门全部通过；73个0600文件、0 symlink，manifest文件SHA-256为
  `06dd06441c1a737c7b999283d3e722f4fc4d4cf90093480d21ace0b8420f071e`。错误HEAD注入含11个
  0600文件、0 symlink，以`STOP/source_head_mismatch/window_entered=0/cleanup_ok=1`封存，
  manifest文件SHA-256为`5e055ef42949cdc408dbb5b2577721c65d69693c0c6de1799a0b64cec240388e`。
  两份清单、秘密扫描、阶段双scope凭据、固定输入、十项恢复测试和外部不变式通过。
- 授权与窗口前门：用户明确授权formal attempt 6。最终门确认源码/origin为同一治理HEAD、工作树
  干净、三份证据路径未使用、同一Python Worker和三个端点健康、Rust进程/容器/代理/监听为零、
  GPU0为0 MiB且无计算进程。GPU1由PID 1397808的`diffkv-paper fp16 mmlu [1/5]`占用73898 MiB，
  按D247只观察、不阻塞也不操作。
- 健康基线：精确停止Python Worker后，双代理和Rust Worker通过身份门。Model 31、Instance 46、
  ModelFile 25和容器`a9eab8be38788148a8f8e7dec4cfc1b2049249262da4a993a10cd97fda01b332`
  在GPU0、端口40000达到健康`RUNNING`。容器DeviceRequests只含GPU0 UUID，managed manifest同样
  只记录`host_index=0`和GPU0 UUID；served name为`m7e3-qwen25-05b-gpu0`，spec hash为
  `e898211fe911030fed6c53b42f2771635e6d275566301b98b4e7662ccafbef10`。
- Server连接故障：10:08:47停止唯一Server代理，故障持续70秒。即时、约40秒和约70秒的直连及
  Server-only models/chat/completion持续成功；实例保持`RUNNING`、restart count 0、last restart
  为空，同一容器、端口、manifest、spec、ownership和generation 0日志不变。10:10:20恢复门通过，
  10:10:25独立故障屏障通过。
- Docker连接故障：10:10:25停止唯一Docker代理，故障持续20秒；真实Docker和Server保持健康，
  本地runtime失败/ready降级得到记录，但直连和Server-only推理持续成功。10:10:48恢复门确认同一
  容器重新可见；完整runtime contract仍为实例46、`RUNNING`、restart count 0、端口40000。
- 后置与归属：ModelInstance watch只观测到`RUNNING`，连接故障区间Docker生命周期事件文件为0
  字节；三轮幂等协调均保持同一容器和runtime contract。GPU1进程在正式前后保持同一PID、进程名
  和73898 MiB显存，未被调度、停止或清理。
- 正式结论：formal结果为`PASS/server_and_docker_connection_outages_preserved_runtime_and_reconverged`，
  `server_outage_passed=1`、`docker_outage_passed=1`、`recovery_passed=1`、`cleanup_ok=1`。
  watchdog为`PASS/executor_exit=0/recovery_ok=1`；独立post-audit为
  `PASS/recovery_baseline=restored`。
- 证据与恢复：formal/watchdog/post-audit目录分别含280/8/27个0600文件、0 symlink，目录为0700，
  manifest文件SHA-256分别为
  `5107479bbee63b56a7e2f205ad1381bbb0723475c2146b76e2f1f0806330f4f3`、
  `8fdeddf319ad5f679a7301c840accd20641cc0915fdac8139ca848b398795462`和
  `3bc303086e1557188d25542914eecf1409d6b09905671f18f3461e060e32a208`。清单复算和秘密扫描通过；
  同一Python Worker ID恢复运行，Server/Worker/metrics均为200，测试Model/Instance/File、Rust
  容器/进程、代理/socket/监听和GPU0计算进程全部清空。
- 当前停止位置：`ready_for_review`。该正式结果已满足技术验收门，但尚未由用户接受，阶段凭据也
  尚未退役。下一步只允许用户审阅并接受或拒绝报告；接受后删除API Key ID 25、
  `m7e3-operator` Context和operator token文件，验证旧token为401，再把M7-E.3标记为`accepted`。
  M7-F仍未授权。

### 2026-11-04：M7-E.3阶段凭据退役并完成验收

- 用户验收：用户接受formal attempt 6报告，授权精确退役API Key ID 25、`m7e3-operator`
  Context和operator token文件；Cluster registration token、persisted Worker token、其他Context、
  服务和M7-F均不在本次删除授权范围。
- 删除前门禁：仓库HEAD/origin均为`728ddc7a8ebeda4bdd4afc5dec452616490e5990`且工作树干净；
  Key 25名称为`rust-worker-m7e3-operator-20261102`、scope为`management,inference`，Context为
  active且只引用预期0600单硬链接文件；old token删除前访问`/v2/workers/5`返回200。formal
  post-audit保持PASS，同一Python Worker和三个健康端点正常。
- 精确退役：`DELETE /v2/api-keys/25`返回200；内存中的原token随后访问同一Worker接口返回401。
  CLI只删除`m7e3-operator` Context，并在device/inode/mode/owner/link再次匹配后unlink精确token
  文件。保留的`rust-worker-demo` Context前后排序内容一致。
- 保留边界：Cluster registration token和persisted Worker token的device/inode/mode/owner/link/
  size/mtime及内容SHA-256前后完全一致。没有删除其他API Key、Context、模型文件、Server资源、
  容器或证据。
- 独立复核：证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m7e3-credential-retirement-attempt-1`
  为0700，含32个0600文件、0 symlink，manifest复算和精确/通用秘密扫描通过，manifest文件
  SHA-256为`22e1d453bc4d1a0dd1b43c129ef7b4af450cd92b2f4b8b11d6bd43ff0a2e5161`。
  Server、同一Python Worker和metrics均为200，Rust进程/容器/监听为零，GPU0为0 MiB；GPU1
  外部DiffKV保持同一PID并自然推进任务，本项目未操作。
- 当前停止位置：M7-E.3更新为`accepted`。下一步只允许讨论和冻结M7-F双GPU TP=2阶段；不得
  自动创建新凭据、停止Python Worker、切换maintenance、创建模型或容器、使用GPU或执行真实
  M7-F窗口。

### 2026-11-04：M7-F双GPU TP=2方案冻结并授权离线实现

- 用户决策：接受M7-F产品和验证方案，只授权M7-F.1离线实现；没有授权阶段凭据、90 preflight、
  停止Python Worker、maintenance变化、真实Server/Docker、容器或GPU操作。
- 代码现状：CLI ModelCreate已经允许1～2个不同`--gpu`并生成`gpus_per_replica`和
  `--tensor-parallel-size`，但Worker `WorkloadSpecV2::validate_request`、Managed planner和
  reconciler仍要求恰好一张GPU/TP=1，因此真实TP=2尚不可执行。
- 冻结契约：Managed支持1～2张严格递增GPU，TP必须等于GPU数；index逐个解析稳定UUID，首次启动
  逐卡空闲；完整有序列表进入spec hash、manifest、DeviceRequests和vLLM命令。Lab、单Worker、
  local Docker、vLLM、local_path、固定Runner及unknown容器fail-closed边界不变。
- 正式方法：固定Qwen2.5-0.5B、GPU0/GPU1、TP=2和既有vLLM参数，要求两卡活动可归因于唯一
  owned容器，并通过完整状态链、Server-only推理/日志、三轮幂等、删除零残留、watchdog和独立
  post-audit。结果不用于性能结论，M8仍须以容器化Worker重跑。
- 外部状态：方案讨论时Server、Python Worker和metrics为200，GPU0空闲；GPU1由PID 1397808的
  外部DiffKV占用约73898 MiB。本项目没有操作该进程；它不阻塞离线实现，但在自然结束前会让
  未来双GPU preflight安全STOP。
- 当前停止位置：`M7-F.0 accepted / M7-F.1 authorized_offline`。下一步实现和验证离线双GPU
  产品契约；M7-F.3凭据/preflight和M7-F.4真实窗口均未授权。

### 2026-11-04：M7-F.1双GPU产品实现与M7-F.2离线质量门完成

- 产品实现：提交`240a5409fee2abde1f8f798148edfe4856784e8f`泛化Managed workload为同一
  Worker的1～2张严格递增GPU。CLI先按index升序规范化ModelCreate；planner逐个解析Server
  assignment到稳定UUID并逐卡执行首次启动空闲门；显式TP必须与GPU数一致，缺省TP由GPU数推导。
- 身份与安全：完整有序GPU列表进入WorkloadSpec、spec hash、managed manifest、Docker
  DeviceRequests和vLLM命令。持久化spec再次执行同一GPU契约校验；重复UUID/index、逆序、TP不匹配、
  库存缺卡、任一选中GPU繁忙均fail closed。Lab继续严格限制为单GPU、TP=1，跨Worker边界不变。
- 状态机覆盖：调度前置条件接受规范化的1～2张本机GPU；fake runtime端到端证明双GPU assignment
  最终生成两个UUID和`--tensor-parallel-size 2`的ContainerSpec。既有接管、restart、删除和完整
  ownership/spec路径继续复用同一WorkloadSpec；格式提交为
  `5f0318d2b694b2c9491d823dcbddd670407cbea3`。
- 质量证据：90上`cargo fmt --all -- --check`通过；目标正反测试通过；
  `cargo test --workspace --all-targets --locked --offline`共223项、0失败；
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`和
  `cargo build --workspace --locked --offline`通过。没有新增依赖、API路由、迁移或秘密处理变化。
- 外部影响：测试只使用fake Server/runtime/GPU/filesystem；未访问真实Server或Docker socket，未
  创建凭据、停止服务、改变maintenance、创建模型/容器或读取/占用GPU0/GPU1。
- 当前停止位置：`M7-F.1/M7-F.2 ready_for_review`。用户接受详细实现报告后，下一步只能讨论并
  单独授权M7-F.3阶段凭据和只读preflight；M7-F.4真实双GPU维护窗口仍须之后再次明确授权。

### 2026-11-04：M7-F.1/M7-F.2离线阶段验收

- 用户验收：用户接受M7-F.1产品实现和M7-F.2离线质量报告，确认双GPU契约、223项workspace
  回归、Clippy和locked/offline build结果可作为离线阶段检查点。
- 阶段状态：M7-F.1与M7-F.2由`ready_for_review`更新为`accepted`；产品提交、格式提交和治理
  提交分别为`240a5409fee2abde1f8f798148edfe4856784e8f`、
  `5f0318d2b694b2c9491d823dcbddd670407cbea3`和
  `d080e1ee44f91c3c9b9ac6724e306ccf101e087e`。
- 授权边界：本次接受不授权创建M7-F阶段API Key/Context/token文件，不授权执行90只读preflight，
  也不授权停止Python Worker、切换maintenance、创建真实模型/容器或使用GPU0/GPU1。
- 当前停止位置：`M7-F.1/M7-F.2 accepted / M7-F.3 discussion_only`。下一步先冻结M7-F.3凭据、
  只读门、错误HEAD注入和证据结构；冻结后仍须用户单独明确授权才能实际执行。

### 2026-11-06：M7-F.3凭据完成，preflight因Python Worker基线安全停止

- 授权边界：用户授权创建最长7天的临时`management,inference` API Key、Context和受保护token
  文件，并运行只读preflight与错误HEAD无写注入；没有授权M7-F.4、服务停止、maintenance变化、
  模型/容器创建或GPU使用。
- 工具检查点：提交`bced313496ab1fe93525b7ff1e2a1e25d8618195`增加五个分责脚本。90上全部
  `bash -n`通过。错误HEAD独立注入以`source_head_mismatch`停止，`window_entered=0`，固定Python
  Worker状态、Rust managed容器集合和双GPU显存前后不变；证据清单文件SHA-256为
  `de6d790e8042464a2a729ce9b063d1da9d646d6d3d3db9db484bc6afa6b9f76a`。
- 阶段凭据：使用既有受保护管理凭据调用正式Server API，创建Key ID 26、名称
  `rust-worker-m7f-operator-20261106`、双scope、生命周期604,800秒。完整值只写入90的
  `/home/wujiaxing2/.config/gpustack-rust/m7f-operator-token`，mode 0600、owner
  `wujiaxing2:wujiaxing2`、单硬链接；active Context为`m7f-operator`。9个证据文件均为0600、
  0 symlink、秘密扫描通过，manifest文件SHA-256为
  `5a35aa8744e86125ddbf313b9a3500a8f71b8100e3beeba663bbd53942438e6a`。
- preflight attempt 1：源码、脚本、凭据和双scope门通过，在`before_snapshot`以STOP结束；Server
  health为200，Python Worker health与metrics均为000，injection目录未创建，也没有进入窗口。
- 根因诊断：固定Python Worker容器ID
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`仍声明
  `runtime=nvidia`，但2026-11-05 15:18:28 CST启动的Docker daemon只注册`runc`，容器错误为
  `unknown or invalid runtime name: nvidia`。`/etc/docker/daemon.json`只含三个registry mirror；
  `nvidia-ctk`、`nvidia-container-runtime`和`nvidia-container-cli` 1.20.0均存在，dry-run只需补回
  `runtimes.nvidia`，无需改变镜像源。
- 当前停止位置：`M7-F.3 baseline_repair_required / M7-F.4 not_authorized`。修改root拥有的Docker
  配置、reload daemon和启动固定Python Worker是新的系统写操作，须单独授权；修复后在新治理HEAD
  运行全新preflight attempt 2，不能复用attempt 1或自动进入formal窗口。

### 2026-11-09：Python Worker恢复与M7-F.3 preflight attempt 2通过

- sudo尝试：用户按说明以`wujiaxing2`执行root修复脚本，sudo在脚本启动前返回“不在sudoers”；
  repair证据目录和固定备份路径均未创建，Docker配置未由该脚本修改，因此该尝试不计为修复证据。
- 外部状态变化：后续只读复核发现Docker已注册`nvidia-container-runtime`，原固定Python Worker
  为`exited`且旧runtime错误已清空。该配置变化发生在本项目脚本之外，来源未知，本项目不作归因。
- 精确恢复：提交`525de611fd3bfecf4cc42cad45508931dd64b039`增加非root恢复脚本，只允许启动容器ID
  `68cd9a516eb2d002a97e5d645f84162125774cc86cc5fa00b6dcae47b87ae165`，并验证同一Server、
  `runtime=nvidia`和三个健康端点；失败只停止本次启动对象。恢复为PASS，13个0600文件、0 symlink、
  秘密扫描和清单复算通过，manifest文件SHA-256为
  `31049979d2c849f505ebae558b430935fa6b0d55ce402b6b26aa8e0394126958`。
- preflight attempt 2：治理HEAD`525de611fd3bfecf4cc42cad45508931dd64b039`上九组门全部通过，
  包含locked/offline workspace build、13个定向失败边界测试、固定Server/Runner/模型/Worker/
  Python Worker/双GPU身份、执行器静态审计和before/after不变式。preflight目录含65个0600文件、
  0 symlink，manifest文件SHA-256为
  `130d57bb216cb1f1ee5a8f0395ad46b61adf987b4fa61f7605284a2c100b110f`。
- 错误HEAD注入：attempt 2为`STOP/source_head_mismatch/window_entered=0/cleanup_ok=1`；10个0600
  文件、0 symlink，manifest文件SHA-256为
  `a8813c82ed7e542fe222b045e2f0473bc29f756bc48c7c4d49ad1054432e50a3`。
- 独立现场复核：三套manifest复算通过；Server、同一Python Worker和metrics均为200；无Rust进程、
  Rust managed容器或GPU计算进程；两张固定A100均为0 MiB。仓库HEAD/origin一致且工作树干净。
- 当前停止位置：记录本里程碑会生成新治理HEAD，attempt 2不能供该新HEAD的formal使用。下一步只
  运行全新只读preflight/injection attempt 3；通过后进入`ready_for_maintenance_authorization`。
  M7-F.4真实双GPU窗口仍未授权。

### 2026-11-09：M7-F.4授权后因GPU1外部任务在窗口前停止

- 授权：用户明确授权formal attempt 1，允许停止/恢复精确Python Worker、启动宿主机Rust Worker、
  临时解除并最终恢复maintenance、创建/删除唯一TP=2资源和owned容器、只使用GPU0+GPU1并由
  watchdog回滚。
- 证据identity修正：进入窗口前发现post-audit要求preflight和formal使用同一attempt编号，而当前
  preflight为3、formal应为1。提交`942ec5a8a17d7f07365f688858f02c7527c5fa6c`把
  `M7F_PREFLIGHT_ATTEMPT`和`M7F_FORMAL_ATTEMPT`分离；业务流程、模型、GPU、TP、watchdog、cleanup
  和验收标准均未改变。新HEAD五个formal脚本`bash -n`通过。
- preflight attempt 4：源码、凭据、三端点和完整只读外部基线通过，在`fixed_runtime_inputs`安全
  STOP。采样时GPU0为0 MiB；GPU1为42013 MiB、利用率61%，存在外部用户`jeff`的PID 2807639，
  进程`/home/jeff/miniconda3/envs/vllmcb/bin/python example/routekv_recompute.py`，使用约41996 MiB。
  后续只读复核中GPU1仍为约42 GiB和91%利用率。injection目录未创建，没有停止Python Worker、
  改变maintenance、启动Rust Worker、创建Server资源/容器或使用GPU。
- 判定：该STOP正确执行D255的双卡同时空闲门。外部进程不属于本项目，不得停止、发送信号、重新
  调度或计入实验活动；也不得把冻结目标改为单GPU。formal attempt 1的授权尚未消费。
- 当前停止位置：本记录生成新治理HEAD后，等待GPU1自然释放；随后运行全新preflight/injection，
  通过后可继续已授权的formal attempt 1。API Key ID 26于2026-11-13约09:39 CST到期，若届时仍
  未进入窗口，须重新走凭据生命周期门。

### 2026-11-09：M7-F.4 formal attempt 1通过并完成独立恢复审计

- 窗口前门：治理HEAD`c5ae5e3c52d1cae0c2da37cb8ca88841d4891e62`上的preflight attempt 5
  与错误HEAD injection attempt 5通过；manifest文件SHA-256分别为
  `d33b7d4f2bfd6335f7e5e096983fb9baaf9fabb0c153e5db7ccb226b5afec6a3`和
  `ee481ceb8f4ba4206cf8b910aead34bc841049aa7650c217bd2881471eac335b`。Server、固定Python
  Worker、Runner、模型、双A100、凭据、端口、恢复材料和源码无漂移，错误HEAD在窗口前无写停止。
- 正式结果：用户已授权的formal attempt 1完成唯一Model 33、ModelInstance 48、ModelFile 27、
  端口40000和Rust-owned容器
  `08f08af0f977165dffc130eff63d5e0e425a3a02fd9114d4e677c8d3a934bf1a`。状态链
  `pending -> analyzing -> scheduled -> initializing -> downloading -> starting -> running`完整；
  assignment、WorkloadSpec、manifest、Docker DeviceRequests和vLLM命令一致绑定GPU0后接GPU1、
  `tensor_parallel_size=2`。加载时两卡各约42.4 GiB且受控推理活动可归因于唯一容器。
- 用户路径与幂等：Server-only models、buffered/streaming chat、completion和current logs全部成功，
  错误模型被拒绝；三轮协调保持同一Model/Instance/File、容器、端口、spec和日志generation，未
  创建第二容器或发生状态回退。formal结果为
  `PASS/managed_runtime_inference_idempotency_and_cleanup_passed`，`state_chain_complete=1`、
  `inference_passed=1`、`idempotency_passed=1`、`cleanup_ok=1`。
- 正常恢复：唯一测试模型、实例、文件和owned容器删除；Rust进程、managed容器和20150/20151/
  40000-40063监听归零；maintenance恢复，同一固定Python Worker重新运行，Server/Worker/metrics
  均为200。formal和watchdog清单文件SHA-256分别为
  `e72d6dba97899ab1bc3dc1e801f10e4e2602ae3b5a68c6f31b98249fb92f177b`和
  `cbd4aa2988f891773b17487217558d07584ab3178b64c6b908252b2c0eef0ef7`，清单复算和秘密扫描通过。
- 独立审计判定：post-audit attempt 1在formal cleanup已证明双卡归零后，因外部用户`jeff`新进程
  占用GPU1而以`STOP/external_gpu1_compute_process`封存，manifest文件SHA-256为
  `4454383d60bae693d45b807c0ddf9d17716b9e856611335d21dcd34b860fd881`；该环境事件不改变formal
  PASS。attempt 2到达GPU归零门后暴露awk变量名`index`与内置函数冲突，保留为非评分工具失败。
  兼容修复只把局部变量改名为`gpu_index`，不改变验收逻辑，修复工具SHA-256为
  `da939f9aa3e6aad55ab432fed481d64ae8744c476b9811898929b0ad3ffcb9d0`。
- 最终post-audit：GPU1自然释放后，attempt 3以
  `PASS/recovery_baseline=restored`完成三段证据链、冻结HEAD/origin、干净工作树、同一Python Worker、
  三端点、目标模型缺席、Rust资源/端口零残留和双GPU 0 MiB/0进程复核。12项证据文件清单重新
  验签通过，manifest文件SHA-256为
  `7dbba49d28326f07219ac3474c5156cfa1712c44b47608e15ecc42604e6cb9ce`。
- 当前停止位置：`M7-F ready_for_review`，不是`accepted`。下一步只允许用户审阅详细报告；接受后
  精确删除API Key ID 26、`m7f-operator` Context和阶段token文件，验证旧token返回401并封存退役
  证据。凭据生命周期闭合前不得把M7-F标记为`accepted`，也不得自动进入M8。

### 2026-11-09：M7-F阶段凭据退役并完成验收

- 用户验收：用户接受formal attempt 1详细报告，授权按冻结生命周期只退役API Key ID 26、
  `m7f-operator` Context和受保护阶段token文件；管理token、Cluster registration token、persisted
  Worker token、其他Context、服务、模型文件、容器和外部GPU任务不在删除范围。
- 删除前门：仓库HEAD/origin均为`4399a9452af2a403dca71171fcd6613383eaba9c`且工作树干净；
  accepted post-audit manifest保持
  `7dbba49d28326f07219ac3474c5156cfa1712c44b47608e15ecc42604e6cb9ce`。Key 26名称为
  `rust-worker-m7f-operator-20261106`、scope为`management,inference`；Context active且精确指向
  预期0600、owner正确、单硬链接token文件。旧token删除前访问`/v2/workers/5`返回200。
- 精确退役：使用保留的管理凭据精确删除Key 26，Server再次查询目标ID/名称数量为0；内存中的旧
  M7-F token访问同一Worker接口返回401。CLI只删除`m7f-operator` Context，并在device/inode/
  mode/owner/link/size和内容SHA-256再次匹配后unlink目标token文件。保留的`rust-worker-demo`
  Context前后排序内容一致。
- 保留与运行基线：管理token、Cluster registration token和persisted Worker token的device/
  inode/mode/owner/link/size/mtime及内容SHA-256前后完全一致。Server、同一Python Worker和metrics
  均为200，Rust进程和Rust managed容器为零；本操作没有停止服务、修改模型资源、访问Docker
  lifecycle或调度/停止外部GPU任务。
- 证据：本次实际执行的一次性退役工具SHA-256为
  `7b91f780ae1e8a940b2175f82362fe1fe49347f6ba50b25cae4700cfcf6f81a7`。证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m7f-credential-retirement-attempt-1`
  为0700，含27个0600文件、0 symlink；manifest复算、精确/通用秘密扫描和独立Server/本地状态
  复核通过，manifest文件SHA-256为
  `75602c50d11aa578c6d7888654ec869f73996bafeac6b73295b406a0c96b7653`。
- 当前停止位置：M7-F更新为`accepted`，阶段凭据生命周期闭合。M7的宿主机Rust Worker验证阶段
  已完成；下一步只允许讨论和冻结M8容器化Rust Worker方案，不自动授权构建镜像、停止Python
  Worker、部署容器化Rust Worker、创建模型/容器或使用GPU。

## 未解决风险与待确认事项

- 固定 Runner v0.25.1 与 Qwen-7B 的不兼容失败继续保留；D084 选择的
  `Qwen2.5-0.5B-Instruct` 已完成固定 revision 下载、全文件完整性验证和真实 vLLM smoke。
- Lab cache ownership 与回滚重入已由 D085 修复，并在无 GPU Runner 探针和本次真实
  vLLM 正常 stop/remove 中通过；故障中断后的真实 GPU 回滚重入仍留给 M7 恢复阶段覆盖。
- Rust Worker API 与 metrics 已分别冻结为 `20150` 和 `20151`；Lab 自动 inference
  端口为 `42000-42063`，Managed 由 Worker 从 `40000-40063` 分配并写回 Server。分配时
  和启动容器前都须检查实际端口冲突。
- M4-D 已真实执行 `gpustack-worker` stop/start、失败 trap、独立 watchdog 和正常恢复；该证据只证明 M4 资源/API 维护切换，不替代后续 Docker/vLLM 工作负载阶段各自的 drain 与回滚门禁。
- Rust 容器最终 user/group 仍需在 M8 根据 Docker socket、NVML 与持久化目录要求验证；宿主机开发用户已确认具备 `docker` group 权限。
- 90 主机到 GitHub 的小规模 fetch/push 可用，但大对象传输吞吐过低；bootstrap 和发布 tag 增量 bundle 是当前已验证的补充路径。
- 90 主机 `127.0.0.1:17897` 与 `[::1]:17897` 曾存在未归因监听，M3-C 完成核验时已无监听；本项目没有停止它。未来复用或处置同端口监听前仍须确认所有者，自动化 SSH 命令继续显式使用 `ClearAllForwardings=yes`，避免自动创建额外转发。

### 2026-11-09：M8-0容器化Rust Worker方案冻结

- 用户决定：接受M8从简单到复杂的分段方案。Rust Worker使用独立多阶段小镜像，继续通过宿主
  Docker Engine管理同级固定vLLM Runner；Worker镜像不包含Python、CUDA、vLLM或模型，也不
  修改现有Python/Server `pack/Dockerfile`。
- 运行契约：host network、Docker socket、NVIDIA runtime/NVML、相同绝对路径mount、持久状态/
  日志和`unless-stopped`；首先采用宿主UID/GID加socket supplementary GID的非特权模式。
  Docker socket继续按宿主机高权限边界审计，NVML权限失败不得静默退回`--privileged`。
- 阶段门：M8-A离线Dockerfile/受保护脚本与测试；M8-B 90镜像和只读契约；M8-C maintenance
  控制面/资源语义；M8-D GPU0单卡Managed；M8-E三个独立恢复窗口；M8-F GPU0/GPU1 TP=2；
  M8-G镜像、性能、残留、Python回滚和凭据最终审计。M8-C～F分别要求精确授权。
- 固定输入：Server v2.2.3、固定Runner digest、Qwen2.5-0.5B本地模型、GPU0单卡和GPU0后接
  GPU1双卡不变；不增加Kubernetes、Podman、其他后端/GPU厂商或跨Worker分布式推理。
- 漂移审计：目标仍是用容器化Rust Worker形成R1 candidate；M7宿主机证据只作为对照，不被
  提升为发布证据。没有引入新产品能力、修改成功标准或用诊断结果替代正式门，结论为`aligned`。
- 当前停止位置：M8-0为`accepted`。下一步只允许在用户另行同意后执行M8-A离线实现；当前未
  授权90镜像构建、Python Worker停机、候选容器部署、Server写入、Runner/模型创建或GPU使用。

### 2026-11-10：M8-A生产启动收敛方案冻结

- 只读审计：当前公开`worker run`必须四选一使用`control-plane-only`、`resource-api-only`、
  `managed-file-only`或`managed-runtime`；前者单独位于`run.rs`，后三者共享`resource_run.rs`
  的surface supervisor。crate和identity/control/resources/API/managed/runtime/Lab领域边界总体
  合理，主要技术债集中在阶段模式、启动编排、生命周期/readiness和CLI分发。
- 用户决定：最终R1只保留普通`worker run`，并在容器化前一起完成启动/领域拆分、统一生命周期
  与readiness、首次注册/maintenance语义和最小CLI拆分；但不得用一次大提交同时替换所有行为。
- 防回归顺序：A.1先以特征测试固定M7不变量；A.2新增统一入口且旧路径仅作离线对照；A.3单独
  收敛身份和maintenance；A.4再切CLI；A.5最后删除旧编排并跑完整质量门；A.6才离线打包镜像。
- 保持不变：固定Server v2.2.3、状态所有权、WorkloadSpec/spec hash、Docker ownership、GPU/TP、
  reconciler、恢复/backoff、推理认证、日志代际、Lab与R1范围不因结构整理改变。历史runbook和
  冻结提交继续解释四种模式，不要求新二进制兼容旧实验命令。
- 漂移审计：原架构已把普通`worker run`列为最终目标，D152也明确未提前决定最终默认行为；
  本修订实现该预留接口且不扩大能力或提升旧证据，结论为`aligned`。
- 当前停止位置：M8-A方案修订为`accepted`，产品代码未修改。下一步只允许另获同意后执行
  M8-A.1离线特征测试；尚未授权A.2～A.6、90构建/运行、服务切换、Server写入、Docker或GPU。

### 2026-11-10：M8-A.1离线特征测试完成

- 实现范围：提交`580346b9c9946021f27b9544436fd132def6dae0`只新增
  `gpustack-worker`集成测试，没有修改产品源码、依赖或`Cargo.lock`，也没有访问真实Server、
  Docker、NVML或GPU。
- 冻结契约：单GPU与双GPU用例固定M7已验收Runner digest、Qwen2.5-0.5B本地路径、GPU顺序、
  tensor parallel、端口、宿主网络、非特权用户、安全选项和ownership labels；规范spec hash分别为
  `c22d8080422c02c03dd3ddc10e6531e0add4b819c61b6ae06c4bce7f36e1a8ea`和
  `8582284d89546a20ba3d4d96b4d9946eed1de105b897f3726983418f7b915b0f`。
- 失败边界：错误owner、缺失spec hash、GPU顺序反转和tensor parallel漂移均被拒绝，确保后续
  启动编排重构不能绕过容器归属或改变已验收WorkloadSpec。
- 质量门：90服务器上的定向测试3/3通过；workspace共226项测试通过；`cargo fmt --check`、
  全workspace/all-targets/all-features Clippy `-D warnings`和locked/offline build全部通过，源码工作树
  在提交后干净。
- 漂移审计：本阶段只建立重构前回归基线，不新增产品能力、不提升M7证据、不改变M8成功标准，
  结论为`aligned`。
- 当前停止位置：`M8-A.1 ready_for_review`，不是`accepted`。用户验收前不得进入M8-A.2，
  也不得执行90镜像构建、服务切换、Server写入、Docker生命周期操作或GPU使用。

### 2026-11-10：M8-A.1验收与M8-A.2统一生命周期实现完成

- 验收与范围：用户接受M8-A.1详细报告并授权A.2。提交
  `70ed6112a5062a07cc329f5983ea1a484ac2a9c5`只修改`gpustack-worker`，新增尚未接入CLI的
  `run_worker`统一入口；四个旧入口继续保留作离线对照，单次调用只组装一套协调器。
- Supervisor：关键API、metrics、控制面、Managed文件和runtime任务共用一个取消通道；任一关键
  任务意外结束会先触发全局取消，再在15秒硬期限内等待其余任务退出。正常信号先清空readiness，
  再执行同一有界优雅停止；健康owned Runner仍不在进程退出清理范围内。
- Readiness：新聚合器固定要求资源、Docker、Worker API、metrics、身份、首次权威full sync和首次
  runtime协调七个门全部通过。Docker可用、runtime已协调和旧模型级registry健康分别记录；单个
  模型失败不会决定统一Worker readiness。`/readyz`和`gpustack:rust_worker_ready`在新入口使用同一
  聚合结果，旧入口仍保持原registry/固定0行为。
- 兼容边界：首次注册和maintenance语义未在A.2提前修改；新入口仍继承已有持久身份且Server
  maintenance开启的前置条件。Server wire、WorkloadSpec/spec hash、ownership、GPU/TP、
  reconciler、推理数据面和CLI均未改变，`Cargo.lock`与依赖不变。
- 质量门：90服务器上workspace共230项测试通过；`cargo fmt --check`、全workspace/all-targets/
  all-features Clippy `-D warnings`和locked/offline build全部通过。实现没有连接真实Server、停止服务、
  访问Docker/NVML或使用GPU，漂移审计结论为`aligned`。
- 当前停止位置：`M8-A.2 ready_for_review`，不是`accepted`。下一步只允许用户审阅详细报告；
  接受后才可另行进入M8-A.3首次注册与maintenance收敛，A.4～A.6和真实环境操作仍未授权。

### 2026-11-10：M8-A.2验收与M8-A.3身份/maintenance语义收敛完成

- 验收与范围：用户接受M8-A.2详细报告并授权A.3。产品提交
  `62e87bb3bf2622f999b3d8eef7580f5b13c33b93`只修改`gpustack-worker`的统一surface编排和
  控制面状态循环；没有切换公开CLI、删除旧实验入口、修改依赖或`Cargo.lock`，也没有提前进入
  A.4～A.6。
- 身份引导：生产`run_worker`现在把受保护`token_file`中的Cluster registration token交给既有
  `IdentityBootstrap`。无本地身份时首次注册；identity record和per-Worker token同时存在时恢复；
  identity record存在但per-Worker token缺失时使用原name/UUID重新注册并校验同一Server ID；
  只有token而无identity record继续fail-closed，已持久token被Server拒绝时也不会静默创建第二个
  Worker。注册令牌同时保留为固定v2.2.3推理代理认证，持久per-Worker token仍只用于Worker控制面。
- maintenance所有权：生产注册请求只保留`implementation=rust`标签，发送
  `maintenance=null`，不再写入阶段`mode/stage`或要求Worker预先处于maintenance。首次注册、恢复
  和普通启动都只校验当前Server Worker与已建立ID/name一致；Server权威maintenance无论启用或
  关闭都被尊重且不由Worker修改。旧实验入口继续保留原maintenance保护，作为A.4前的离线对照。
- 调度屏障：生产入口在启动full sync前先显式上报非空
  `Rust Worker initialization is incomplete`状态消息；七个readiness门全部通过后才清空消息，任一
  full sync、Docker或runtime门退化又立即恢复非空消息。状态watch变化会立即触发上报，不再最多
  等待30秒周期tick，因此Web/API状态与`/readyz`、metrics使用同一聚合判定。
- 验证：新增生产profile、Server权威maintenance、registration token接线及状态watch即时上报
  回归测试。90服务器上`gpustack-worker`定向172项测试通过；workspace共234项测试通过；
  `cargo fmt --check`、全workspace/all-targets/all-features Clippy `-D warnings`和locked/offline
  build全部通过。没有连接真实Server、访问Docker/NVML、停止服务或使用GPU，秘密扫描无命中。
- 漂移审计：Server wire类型、WorkloadSpec/spec hash、ownership、GPU/TP、reconciler、恢复策略、
  推理数据面和Lab均未改变；本阶段只关闭冻结的首次注册、身份恢复、maintenance和初始化调度
  窗口，结论为`aligned`。
- 当前停止位置：`M8-A.3 ready_for_review`，不是`accepted`。下一步只允许用户审阅本阶段详细
  报告；接受后才可另行进入M8-A.4公开CLI切换与适度拆分。A.5/A.6、90镜像构建、服务切换、
  Server写入、Docker生命周期操作和GPU使用仍未授权。

### 2026-11-10：M8-A.3验收与M8-A.4公开CLI切换完成

- 验收与范围：用户接受M8-A.3详细报告并授权A.4。产品提交
  `edeaa4978dc8bb07b5f93c1f47163f549168c981`只修改`gpustack-cli`；没有删除Worker crate中的
  旧编排、修改依赖或`Cargo.lock`，也没有提前执行A.5/A.6。
- 公开入口：`gpustack-rs worker run`不再要求或接受`--control-plane-only`、
  `--resource-api-only`、`--managed-file-only`、`--managed-runtime`。无模式参数的普通run直接调用
  A.2/A.3形成的统一`run_worker`，因此产品CLI只会组装一套完整资源/API/metrics/控制面/
  Managed文件/runtime生命周期。四个旧Worker函数仍保留在crate内，作为A.5删除前的离线对照，
  但已不存在公开CLI调用路径。
- 适度拆分：新增`gpustack-cli/src/worker.rs`，机械承接Worker子命令语法、运行配置覆盖、Lab参数和
  枚举；crate根继续公开原类型，`lib.rs`保留全局分发、Context/Model/Inference、通用渲染和
  确认逻辑。未重写Context、Model、Inference、Lab或它们的稳定JSON/退出码。
- CLI契约：真实`worker run --help`只显示完整生产Worker生命周期和通用配置参数；旧
  `--managed-runtime`实测由Clap以退出码2拒绝。回归测试固定普通run可解析、四个旧模式参数均
  不可解析，同时完整Worker本地命令、Lab、Context、Model和Inference命令面继续通过。
- 验证：90服务器上CLI定向30项测试通过；workspace共231项测试通过；`cargo fmt --check`、
  全workspace/all-targets/all-features Clippy `-D warnings`和locked/offline build全部通过。测试数
  相比A.3减少3项，是三个旧模式必选/互斥测试被一个统一入口契约测试替代，不是产品能力测试
  缺失。没有连接真实Server、访问Docker/NVML、停止服务或使用GPU，秘密扫描无命中。
- 漂移审计：Server协议、身份/maintenance/readiness、WorkloadSpec/spec hash、ownership、
  GPU/TP、reconciler、恢复策略、数据面和Lab行为均未改变；本阶段只切换已冻结的公开调用入口并
  拆分CLI语法定义，结论为`aligned`。
- 当前停止位置：`M8-A.4 ready_for_review`，不是`accepted`。下一步只允许用户审阅本阶段详细
  报告；接受后才可另行进入M8-A.5删除旧编排和完整离线回归。A.6、90镜像构建、服务切换、
  Server写入、Docker生命周期操作和GPU使用仍未授权。

### 2026-11-10：M8-A.4验收与M8-A.5旧编排删除完成

- 验收与范围：用户接受M8-A.4详细报告并授权A.5。产品提交
  `ca768794c99ced09eab37fcc79ffc6a2622e163d`删除四个旧run函数、旧模式枚举/常量、阶段
  label/message和重复事件/摘要；没有修改依赖或`Cargo.lock`，也没有进入A.6。
- 唯一编排：删除独立`resource_run.rs`，由`gpustack-worker/src/run.rs`唯一拥有
  `run_worker`、`WorkerEvent`、`WorkerSummary`和`WorkerRunError`。启动无条件组装真实资源、
  Worker API、metrics、控制面、Managed文件和runtime；旧restricted/production分支、旧入口导出
  和旧maintenance检查不再存在。
- 身份与状态语义：统一入口始终把受保护Cluster registration token交给既有identity bootstrap，
  首次注册、完整恢复和缺token恢复继续使用A.3语义；注册只携带`implementation=rust`，不写
  `mode/stage`，也不修改或要求Server maintenance。事件记录真实identity source，最终摘要扁平
  合并文件/runtime/控制面计数，CLI table/JSON不再暴露阶段mode。
- 正式节点范围：删除“验证主机至少两张GPU”的阶段假设；完整身份字段仍fail-closed，但一张完整
  GPU即可启动，保持R1已验收的单GPU和双GPU范围。Worker API遗留的resource-only错误消息同步
  改为统一Worker表述，fixture和契约文档一起更新。
- 回归变化：删除五项只验证control-plane-only旧入口的测试；旧resource编排11项测试收敛为统一
  编排10项测试，并新增一项CLI统一摘要测试，所以workspace总数从A.4的231项回到A.1基线的226项。
  identity模块既有首次注册/恢复正反测试、M8-A.1三项单/双GPU特征测试及全部Managed/Lab测试继续
  执行，不是以减少测试绕过产品能力。
- 质量门：90服务器上workspace 226项all-targets/all-features locked/offline测试通过；
  `cargo fmt --check`、全workspace/all-targets/all-features Clippy `-D warnings`、locked/offline build
  和doc-tests通过；`git diff --check`、改动文件秘密扫描及新增关键注释审阅通过。90未安装
  ShellCheck，因此没有宣称该项通过；两个旧脚本只机械更新已移动测试的模块路径，shell逻辑未变。
- 漂移审计：Server协议、WorkloadSpec/spec hash、Docker ownership、GPU/TP planner、Managed
  reconciler、恢复/backoff、推理代理和Lab状态机均未修改；A.1特征测试全部通过，结论为
  `aligned`。本阶段没有连接真实Server、访问Docker/NVML、停止服务或使用GPU。
- 当前停止位置：`M8-A.5 ready_for_review`，不是`accepted`。下一步只允许用户审阅本阶段详细
  报告；接受后才可另行授权M8-A.6离线容器打包。90镜像构建/运行、服务切换、Server写入、
  Docker生命周期操作和GPU使用仍未授权。

### 2026-11-10：M8-A.5验收完成

- 用户验收：用户接受M8-A.5详细实现与验证报告。产品提交
  `ca768794c99ced09eab37fcc79ffc6a2622e163d`及治理提交
  `0a3c1810a784d516e6606105aad4a79e734113c9`支持该结论；本阶段没有阶段凭据或真实资源需要退役。
- 阶段状态：M8-A.1～A.5现均为`accepted`，统一`worker run`、生命周期/readiness、首次注册、
  maintenance语义、CLI切换和旧编排删除已经闭合。A.5验收不自动授权后续容器或真实环境操作。
- 当前停止位置：下一步只允许讨论并另行授权M8-A.6离线容器打包。A.6最多修改Dockerfile、
  构建上下文/校验脚本和离线测试；90镜像构建/运行属于M8-B，服务切换、Server写入、Docker
  生命周期操作和GPU使用仍须后续独立授权。

### 2026-11-10：M8-A.6离线容器打包完成

- 范围与提交：用户接受A.5后授权A.6。产品提交
  `420fb027592f9fef9e11c7561b8ebd9342d2df24`新增独立Worker Dockerfile、构建上下文排除规则、
  受保护build/run/stop/validator脚本和fake Docker集成测试；没有修改Rust依赖、`Cargo.lock`、
  Server协议、Managed协调器或Lab状态机。
- 镜像边界：builder固定`rust:1.99.1-slim-bookworm`索引摘要
  `sha256:f2c004e3d2d8b547e8cf7ffbc29205385f4e71d23e53e4e383065db5e9f822cd`，runtime固定
  `debian:bookworm-20261027-slim`的linux/amd64 manifest摘要
  `sha256:a3bba7dc7dbcc1f37c2856c51fc9a7fac96608f50cb87b1b4e4d8b8c85ae988e`。构建必须传入40位
  小写源码commit并执行`cargo build --release --locked`；运行层只复制`gpustack-rs`与CA证书，
  默认`USER 65532:65532`，entrypoint/CMD固定为`gpustack-rs worker run`。
- 启动契约：build脚本要求源码HEAD匹配且工作树干净，并在构建后校验完整image ID、revision、
  组件标签和entrypoint/CMD。run脚本要求完整image ID/commit，验证0600配置与token、0700持久
  目录、可读模型根和Unix socket；运行参数固定host network、`unless-stopped`、NVIDIA runtime、
  宿主UID/GID与socket supplementary GID、只读rootfs、tmpfs、drop all capabilities、
  no-new-privileges及配置/token/数据/日志/模型/socket的相同绝对路径mount。
- 停止与所有权：Worker容器只带`component=rust-worker`、`implementation=rust`、固定名称和
  revision标签，不携带Managed Runner的mode/worker UUID/model instance/spec hash。stop脚本
  只有在名称、完整image ID、revision和Worker标签全部匹配且四个Runner标签全部缺失时才执行
  30秒优雅停止与非强制删除；未知、Python、Lab、Runner或身份不完整的容器均fail closed。
- 离线验证：静态validator通过；6项fake Docker测试覆盖正常参数、错误image拒绝、精确停止和
  Runner标签拒绝。90服务器上workspace 232项all-targets/all-features locked/offline测试通过；
  `cargo fmt --check`、Clippy `-D warnings`、doc-tests和locked/offline workspace release build通过，
  `git diff --check`及改动文件秘密扫描通过。90未安装ShellCheck，因此没有宣称该项通过。
- 证据边界与漂移审计：本阶段没有调用真实Docker、拉取或构建镜像、连接Server、停止Python
  Worker、访问NVML或使用GPU；fake结果不证明真实镜像、socket/NVML、非root权限或注册链路。
  Server wire、WorkloadSpec/spec hash、ownership、GPU/TP、reconciler、恢复策略、推理数据面和
  Lab均未改变，结论为`aligned`。
- 当前停止位置：`M8-A.6 ready_for_review`，不是`accepted`。下一步只允许用户审阅本阶段详细
  报告；接受后才可讨论并另行授权M8-B在Python Worker保持运行时进行真实镜像构建和只读能力
  验证。候选Worker注册、服务切换、Server写入、Runner/模型创建和GPU计算仍未授权。

### 2026-11-10：M8-A.6验收与M8-A完成

- 用户验收：用户审阅M8-A.6详细实现、验证、限制及ShellCheck未安装说明后确认无问题。产品
  提交`420fb027592f9fef9e11c7561b8ebd9342d2df24`和治理提交
  `c80fa7cec144f0af34160b17a024d3867c61100d`支持该结论；本阶段没有真实资源或阶段凭据需要退役。
- 阶段状态：M8-A.1～A.6现均为`accepted`，普通`worker run`、统一生命周期/readiness、首次注册、
  maintenance语义、CLI收敛、旧编排删除和离线容器打包已经闭合，M8-A完成。
- 漂移审计：验收只覆盖离线代码、静态定义和fake边界证据，不把它提升为基础镜像拉取、真实
  image build、Docker socket/NVML、非root容器运行、Worker注册或资源上报证据，结论为`aligned`。
- 当前停止位置：下一步只允许讨论并冻结M8-B镜像与只读能力验证方案。用户本次验收不授权在
  90执行真实Docker build/run，也不授权注册候选Worker、停止Python Worker、修改Server、创建
  Runner/模型或使用GPU计算；任何真实操作均须在M8-B方案明确后另行授权。

### 2026-11-11：M8-API Worker接口文档方案冻结

- 用户决定：接受以OpenAPI 3.1为正式机器契约、`utoipa + utoipa-axum`同源生成、
  `/openapi.json`公开原始规范、`/docs`提供vendored Swagger UI，并以静态JSON和人工API指南
  支持离线使用的方案。Swagger UI不是第二份契约。
- 范围边界：生成规范覆盖当前Worker API listener上的probe、Worker认证资源接口和Managed推理
  代理；metrics因独立listener由人工指南说明。认证主体、header、错误和流式响应必须显式记录，
  规范、UI、测试和artifact不得包含真实凭据。
- 路线图修订：在已接受M8-A和未开始M8-B之间插入M8-API.0～API.3。该修订不重开M8-A、不改变
  Server协议、Worker业务行为或M8-B～G真实验收，但M8-B必须使用M8-API接受后的新HEAD。
- 漂移审计：新增的是R1公开接口的可消费契约和防漂移门，不扩大推理后端、部署环境、GPU范围或
  状态所有权；不会把离线文档证据提升为真实镜像证据，结论为`intentional change accepted`。
- 当前停止位置：`M8-API.0 accepted`。下一步允许执行M8-API.1/2离线实现、依赖锁定、静态artifact
  和完整质量门；90真实Docker build/run、服务切换、Server写入、Runner/模型和GPU仍未授权。

### 2026-11-11：M8-API.1/2离线实现完成

- 范围与提交：产品提交`019423f9f0c94c04ebc10c6d165e54bb645c1840`新增`utoipa 6.0.0`、
  `utoipa-axum 0.3.0`和vendored `utoipa-swagger-ui 10.0.2`，只修改Rust Worker接口文档、测试、
  静态artifact和人工指南；没有修改Python Server/Worker、数据库、调度器或Managed状态机。
- 同源路由与规范：Worker的public、protected和inference路由分别通过`OpenApiRouter`注册，实际
  Axum Router与OpenAPI从同一路由定义拆分生成。规范覆盖12条现有API路径；`/openapi.json`返回
  OpenAPI 3.1 JSON，`/docs`重定向到vendored Swagger UI。原认证中间件继续包裹受保护资源和
  推理路由，文档端点公开但不旁路业务认证。
- 契约内容：OpenAPI声明Bearer与`X-API-Key`两种认证传输、probe公开边界、文件/日志/配置接口、
  `x-gpustack-model-instance`必填header、推理JSON与SSE响应及主要错误码。独立20151 metrics
  listener不伪装成20150上的路径，由人工指南明确端口和调用场景。
- 离线artifact：提交`rust/docs/openapi/worker-managed.openapi.json`和中文
  `rust/docs/worker-api.md`。export example可从同一Rust定义重建规范；重建后逐字节一致，JSON
  SHA-256为`504afc6dda260e4beb566b3a67fe33f209edbba60aa3eb566a5a32d218f2bf4d`。
  `oas3 0.22.0`作为独立OpenAPI 3.1解析器用于测试，不依赖生成器自身反序列化。
- 防漂移测试：新增测试固定完整路径集合、认证方案、probe公开性、配置GET/PUT、推理JSON/SSE、
  metrics排除和秘密缺失；另一测试要求生成规范与版本化artifact逐字节一致并通过独立解析；路由
  测试验证`/openapi.json`、`/docs`可访问且未认证`/token-auth`仍返回401。
- 质量门：90服务器上235项workspace all-targets/all-features locked/offline测试通过；
  `cargo fmt --all --check`、Clippy `-D warnings`、doc-tests、locked/offline workspace release build、
  M8-A.6 package validator、`git diff --check`及范围秘密扫描通过。release二进制为18,857,704字节。
- 漂移与现场边界：Server wire、认证优先级、业务handler、WorkloadSpec/spec hash、Docker ownership、
  GPU/TP、reconciler、恢复策略、Lab和metrics listener均未改变，结论为`aligned`。本阶段没有执行
  真实Docker build/run、停止Python Worker、写Server、创建Runner/模型、访问NVML或使用GPU。
- 当前停止位置：`M8-API.1/2 ready_for_review`，不是`accepted`。下一步只允许用户审阅实现和验证
  报告；接受后才能记录M8-API.3验收并另行讨论M8-B。任何真实镜像、服务、Server或GPU操作仍须
  后续独立授权。

### 2026-11-11：M8-RS Rust Server联调方案冻结

- 用户决定：在实际容器化前，先让宿主机Rust Worker与另一实现者的Rust Server联调；双方均以
  原GPUStack v2.2.3源码、90 Python Server oracle和已接受fixture为标准，确认问题归属后修复
  对应一侧，不以“能互通”替代规范兼容。
- 初始只读观察：106 Server的health为200，version报告v2.2.3/`1cfcbbf`/rust/0.1.0，未认证
  workers list返回标准401。OpenAPI 3.0.3为634,702字节，SHA-256为
  `ea8c08f107d0a3ce7493711648d9e1c9ee460bc626347ecfb10e7add836e9635`；只执行GET，没有凭据或写入。
- 初始风险：文档中的Worker注册响应、heartbeat/status请求与204响应、`me`和`worker_id`过滤、
  ModelInstance/ModelFile完整PUT字段、watch事件编号、OpenAI路由及servers端口存在高风险差异。
  这些只标记为待验证文档差异，尚未判定Rust Server实现错误。
- 路线图修订：在当前M8-API和M8-B之间插入RS.0～RS.7。RS.0方案现为`accepted`，RS.1离线
  OpenAPI审计工具、synthetic fixture和回归测试已获授权；不联网、不读凭据、不注册Worker。
- 并行边界：M8-API.1/2仍保持`ready_for_review`，不会因本次方案确认自动验收。RS.1可独立实现；
  RS.2及以后真实联调必须等待M8-API和RS.1均被用户接受，再逐阶段取得凭据与外部写入授权。
- 当前停止位置：下一步只允许实现M8-RS.1离线工具并交付详细报告。106认证访问、Worker注册、
  Server写入、Docker/NVML、服务停止、Runner/模型和GPU均未授权，M8-B继续暂停。

### 2026-11-11：M8-RS.1离线契约审计实现完成

- 范围与提交：产品提交`69e812076b13a9333377ce66d890d66d483ed499`新增
  `gpustack-client`离线OpenAPI审计example、共享审计逻辑、5项集成测试、两份synthetic fixture
  和中文联调runbook；没有新增依赖、修改`Cargo.lock`或改变Worker/Server运行协议。
- 输入与输出边界：工具只接受单个本地普通JSON文件，拒绝symlink、非文件和超过16 MiB的输入，
  不接受URL、header或token。稳定JSON报告包含规范标题/版本、12项固定expected/actual摘要及
  文档/运行状态；不复制examples、request body或完整watch描述，运行状态在live wire验证前固定为
  `unverified`。兼容、契约差异和工具失败分别使用退出码0、2、1。
- 审计覆盖：RS-C001～RS-C012覆盖Worker注册请求/响应、`me`、heartbeat/status请求与204、
  Model/ModelInstance/ModelFile过滤与完整PUT、watch编号、三个显式OpenAI路由、标准错误和分页
  外形。正向fixture为12/12通过、退出码0；反向fixture仅RS-C011/RS-C012通过，其余10项失败、
  退出码2。fixture SHA-256分别为
  `6bfd46cf3ab9e9ae8a121a84da182bc7ee0f9b038959e114c0a5c779f77367ae`和
  `169a0a39350149d49eebc41ed4105b9bf31b80efd5594bc747cc9d8449fa0805`。
- 验证：90服务器上5项定向审计测试和240项workspace all-targets/all-features locked/offline测试
  通过；`cargo fmt --all --check`、全workspace Clippy `-D warnings`、doc-tests、locked/offline
  release build、M8-A.6 package validator、`git diff --check`及范围秘密扫描通过。报告脱敏测试同时
  覆盖OpenAPI example和watch描述中的敏感哨兵。
- 证据与漂移边界：本阶段只使用版本化synthetic fixture；没有重新访问106、使用认证凭据、注册
  Worker、写Server、调用Docker/NVML、停止Python Worker、创建Runner/模型或使用GPU。10项失败
  不能被提升为106运行缺陷，差异归属仍需RS.2以后对照原始oracle，漂移审计结论为`aligned`。
- 当前停止位置：`M8-RS.1 ready_for_review`，不是`accepted`；M8-API.1/2也保持
  `ready_for_review`。下一步只允许用户审阅两项离线实现。只有两者均被接受且RS.2另获明确授权后，
  才能准备106专用短期凭据并执行无创建、无更新、无删除的真实只读联调；M8-B继续暂停。

### 2026-11-11：M8-API与M8-RS.1验收

- 用户验收：用户审阅M8-API.1/2与M8-RS.1的详细实现、质量门、证据边界和已知限制后确认两者
  均无问题。M8-API产品提交`019423f9f0c94c04ebc10c6d165e54bb645c1840`、M8-RS.1产品提交
  `69e812076b13a9333377ce66d890d66d483ed499`及此前治理记录支持该结论。
- 阶段状态：M8-API.0～API.3和M8-RS.0～RS.1现均为`accepted`。验收不把OpenAPI或synthetic
  fixture提升为106运行证据，也不自动接受后续真实联调结果。
- 新执行约束：真实联调按单一接口或单一功能门推进。每门单独说明目标、请求、预期、证据和停止
  条件；执行后直接向用户解释结果并停下，不能将一次确认扩展为同阶段其他接口或写操作。
- 漂移审计：该约束只细化RS.2～RS.7的执行粒度，不改变v2.2.3兼容权威、差异归属、阶段边界或
  成功标准，结论为`aligned`。
- 当前停止位置：RS.2前置依赖已经满足，但尚未执行新的106请求。下一步只允许讨论并单独确认
  RS.2第一个最小门`GET /healthz`；该门只验证传输和健康响应，不使用凭据，不调用其他接口，
  不注册Worker、不写Server、不访问Docker/NVML且不使用GPU。RS.3～RS.7和M8-B继续暂停。

### 2026-11-11：M8-RS.2.1 healthz单接口联调完成

- 授权与输入：用户单独授权RS.2.1。90服务器在源码HEAD
  `f2869278547d554196e91350f06d83fae86bbf97`下，于2026-11-11 17:42:31 CST只发送一次无凭据
  `GET http://10.213.80.106:18091/healthz`；连接超时3秒、总超时10秒，没有重定向和重试。
- 实际wire：curl退出码0；源地址`10.213.80.90`，目标`10.213.80.106:18091`；HTTP 200，
  `content-type: application/json`，`content-length: 4`，总耗时0.009575秒。响应体4字节十六进制
  `226f6b22`，即JSON字符串`"ok"`，与冻结预期一致。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-healthz-20261111T094231Z-66313`
  模式0700，四个证据文件均为0600。body SHA-256为
  `c48b5b1a9776c84602de2306d7903a7241158a5077e7a8519af75c33441b8334`；独立离线postcheck验证
  curl退出码、状态码、目标地址/端口、长度、哈希和字节内容全部通过。
- 非评分诊断：第一次控制命令只启动等待stdin的空`bash -s`，在发送脚本前被终止，没有创建
  证据目录或访问106。正式请求完成并落盘后，PowerShell管道在脚本末行附加CRLF，使外层Bash
  `exit`解析为`0\r`并返回2；该包装器错误发生在curl退出码0和全部证据生成之后，没有重复请求，
  不改变HTTP结果，但保留为非接口诊断。
- 边界与判定：RS.2.1为`ready_for_review`。本门没有调用`/version`或其他接口，没有使用凭据、
  注册Worker、写Server、调用Docker/NVML、停止服务或使用GPU。证据只证明当前时刻从90到106
  的基础传输和health响应符合预期，不证明认证、分页、watch或Worker控制面兼容。
- 当前停止位置：下一步只允许用户审阅RS.2.1。接受后再单独讨论并授权RS.2.2
  `GET /version`；在此之前不得执行新的106请求。

### 2026-11-11：M8-RS.2.1验收

- 用户验收：用户审阅healthz的真实wire、受保护证据、CRLF包装器诊断和能力边界后确认无问题；
  RS.2.1更新为`accepted`。检查点提交`b80c58ce6c86bd1b9f3f4559aa767fbe4c98b67f`及原始证据目录
  支持该结论。
- 执行方式：下一门RS.2.2改由用户在90服务器的Bash会话中按分组命令手工执行；仍只允许一次
  无凭据`GET http://10.213.80.106:18091/version`，不自动进入后续认证或分页接口。
- 当前停止位置：RS.2.2尚未执行。下一步只允许向用户交付并解释预检、单次请求和离线复核命令；
  待用户返回完整输出后再判定结果。RS.3～RS.7和M8-B继续暂停。

### 2026-11-11：M8-RS.2.2 version单接口联调完成

- 执行方式修订：用户最新决定由代理继续执行真实联调，并要求每个接口完成后固定说明接口作用、
  请求输入和实际响应。该决定只替代上一里程碑中的手工执行方式，不改变单接口停止门或权限边界。
- 接口作用：`GET /version`供Worker和运维方识别Server发布版本与源码commit，原Python Worker仅
  读取`version`和`git_commit`并据此给出版本兼容告警；本接口不创建、更新或删除资源。
- 请求输入：90服务器在源码HEAD`368ff0bd1e3afa525e91a45f998498a02ddd8933`下，于
  2026-11-11 17:53:58 CST只发送一次无凭据
  `GET http://10.213.80.106:18091/version`。请求无query、无body、无Authorization；连接超时3秒、
  总超时10秒、响应上限65,536字节，禁用重定向和重试。
- 实际响应：curl退出码0；源地址`10.213.80.90`，目标`10.213.80.106:18091`；HTTP 200，
  `content-type: application/json`，91字节，总耗时0.002082秒。JSON为
  `{"version":"v2.2.3","git_commit":"1cfcbbf","implementation":"rust","build_version":"0.1.0"}`。
- oracle对照：原v2.2.3 route与已接受fixture固定核心字段`version=v2.2.3`和
  `git_commit=1cfcbbf`，106完全一致。`implementation=rust`与`build_version=0.1.0`是附加身份字段；
  原Python Worker按dict只读取两个核心字段，故当前证据表明该扩展向后兼容，不构成协议差异。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-version-20261111T095358Z-108323`
  为0700，四个文件均为0600。response body SHA-256为
  `0c82cbc69ce033a84a1c1e07066aaaaddd2b3c24039de82c25cb3964c5eccc7b`；离线postcheck验证curl、
  状态码、目标、四个身份字段和权限全部通过。
- 边界与判定：RS.2.2为`ready_for_review`。本门没有调用其他接口，没有使用凭据、注册Worker、
  写Server、调用Docker/NVML、停止服务或使用GPU；只证明当前Server身份，不证明认证、分页、
  watch或控制面兼容。
- 当前停止位置：下一步只允许用户审阅RS.2.2。接受后再单独讨论并授权RS.2.3：对一个受保护的
  list接口发送一次无凭据请求，只验证401认证边界和错误外形；不得同时执行认证请求。

### 2026-11-11：M8-RS.2.2验收

- 用户验收：用户审阅version接口的作用、请求输入、实际响应、原v2.2.3 oracle对照、证据与边界
  后确认无问题；RS.2.2更新为`accepted`。检查点提交
  `700155764d3af863117116b9c806288826f73569`及原始证据目录支持该结论。
- 下一门冻结：RS.2.3选择有效只读查询
  `GET /v2/workers?page=1&perPage=1`，不携带Bearer、`X-API-Key`、cookie或其他凭据。期望在业务
  查询前返回HTTP 401及标准`code/reason/message`错误，不将非法分页参数混入本门。
- 当前停止位置：RS.2.3尚未执行。下一步只允许一次上述无凭据请求并离线对照
  `rust/fixtures/server-v2.2.3/unauthenticated.response.json`；不得同时发送认证请求或调用其他接口。

### 2026-11-11：M8-RS.2.3 workers list无凭据认证边界联调完成

- 接口作用：`GET /v2/workers`是受保护的Worker列表读取接口。本门只验证认证在业务分页处理前
  生效，并且无凭据调用返回原GPUStack标准401错误；不读取实际Worker数据。
- 请求输入：90服务器在源码HEAD`70bd556023e8105afd5c1ba4860c3909d3cc1a80`下，于
  2026-11-11 19:03:30 CST只发送一次
  `GET http://10.213.80.106:18091/v2/workers?page=1&perPage=1`。query使用有效的`page=1`和
  `perPage=1`以隔离认证变量；请求无body、无Bearer、无`X-API-Key`、无cookie，连接超时3秒、
  总超时10秒、响应上限65,536字节，禁用重定向和重试。
- 实际wire：trace固定请求行为`GET /v2/workers?page=1&perPage=1 HTTP/1.1`及默认Host、
  curl User-Agent和`Accept: */*`。curl退出码0；HTTP 401，`content-type: application/json`，
  83字节，总耗时0.003182秒。响应JSON为
  `{"code":401,"reason":"Unauthorized","message":"Invalid authentication credentials"}`。
- oracle对照：实际响应与
  `rust/fixtures/server-v2.2.3/unauthenticated.response.json`规范化后逐字段一致；离线trace扫描确认
  不含Authorization、`X-API-Key`或Cookie。当前证据表明无凭据认证边界和错误外形与原v2.2.3
  完全兼容，没有发现需归属Worker或Server的差异。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-workers-unauth-20261111T110330Z-374667`
  为0700，五个文件均为0600。response body SHA-256为
  `d09ea1578e30419168ee56f7075b45a495f1ff059ed1dedb78583919aa72e738`，wire trace SHA-256为
  `903797f85b3ab8f18a6dbfc7f22bbaad0683dea7d99713f89177ec5e2aa18a2f`；离线postcheck全部通过。
- 边界与判定：RS.2.3为`ready_for_review`。本门没有发送认证请求、读取Worker列表、调用其他
  接口、注册Worker、写Server、调用Docker/NVML、停止服务或使用GPU；401通过不能证明有效凭据、
  权限范围、分页或数据隔离正确。
- 当前停止位置：下一步只允许用户审阅RS.2.3。接受后再单独讨论RS.2.4所需106短期只读凭据，
  并仅对同一workers list发送一次认证请求；凭据准备与请求不得在未说明来源和权限前执行。

### 2026-11-11：M8-RS.2.3验收与RS.2.4凭据边界

- 用户验收：用户审阅workers list接口作用、无凭据请求、401响应、oracle逐字段对照、trace秘密
  扫描和能力边界后确认无问题；RS.2.3更新为`accepted`。检查点提交
  `ff9abf6fb06dfaa957012d9ffa6c00c00b7ce385`及原始证据目录支持该结论。
- 权限事实：原v2.2.3 API Key只提供`management`、`inference`和`*`三种粗粒度scope，源码注释中的
  `management.readonly`尚未实现。workers list需要`management`；因此无法声称凭据自身为只读，
  只能创建106专用、短期、`management` scope密钥，并由执行协议把使用限制为一个GET。
- 传输与秘密边界：RS.2.4使用Rust Client实际采用的`Authorization: Bearer`，密钥只允许直接写入
  90服务器0600受保护文件，不进入聊天、shell参数、命令历史、Git、证据或trace。请求工具从文件
  读取并在输出前脱敏；阶段完成后必须按精确身份退役并验证旧密钥401。
- 当前停止位置：RS.2.4尚未授权执行。下一步需要用户确认能否登录106管理界面并创建最长7天、
  `management` scope、106专用密钥；只在密钥安全落入90且元数据校验通过后，才能另行确认一次
  `GET /v2/workers?page=1&perPage=1`认证请求。不得复用90 Python Server密钥或使用`*`scope。

### 2026-11-12：M8-RS.2.4 workers list认证分页联调完成

- 接口作用：`GET /v2/workers`供已认证管理方分页读取Worker公开信息。本门验证106接受Rust Client
  使用的Bearer传输方式、有效`management` API Key可以通过认证，以及最小分页查询返回原GPUStack
  的`items`/`pagination`外形；不验证写权限、租户隔离、复杂过滤或翻页稳定性。
- 凭据边界：原v2.2.3没有真正的只读管理scope。本次使用用户在106创建、最长7天有效、专用于联调的
  `management`密钥，并由协议把其能力限制为单次GET。密钥只存在90服务器0600文件中，未进入聊天、
  Git、命令参数、证据或trace，也未输出或计算/记录密钥哈希。该凭据保留给后续逐项授权的RS.2只读
  查询，并须在RS.7或确认不再需要时按精确身份退役和验证失效。
- 请求输入：90服务器在源码HEAD`287b933514e0d39738115a2f815700574ac0b494`下，于
  2026-11-12 10:20:08 CST只发送一次
  `GET http://10.213.80.106:18091/v2/workers?page=1&perPage=1`。请求无body；认证头从受保护临时文件
  读取并记为`Authorization: Bearer [REDACTED]`；连接超时3秒、总超时10秒、响应上限1 MiB，禁用
  重定向和重试。为避免凭据进入调试输出，本门明确禁用wire trace，请求后立即删除临时认证头文件。
- 实际响应：curl退出码0；源地址`10.213.80.90`，目标`10.213.80.106:18091`；HTTP 200，
  `content-type: application/json`，6,530字节，总耗时0.779561秒。顶层只含`items`和`pagination`；
  本页返回1项，分页为`page=1`、`perPage=1`、`total=3`、`totalPage=3`。首项包含Worker身份、网络、
  标签、维护、状态、资源状态、版本、创建更新时间及所属关系等公开字段，未出现凭据字段。
- oracle与客户端对照：分页值满足`items.length <= perPage`、`total >= items.length`和
  `totalPage=ceil(total/perPage)`。原Python `WorkerPublic`明确对列表排除`worker_uuid`和`machine_id`，
  因此响应未返回两者是规范行为；Rust `WorkerPublic`强类型读取`id`、`cluster_id`、`name`、`labels`、
  `maintenance`、`me`、`worker_version`和`status`，并用flattened extensions保留其他公开字段，实际
  响应与该兼容策略一致。当前未发现需归属Rust Worker或Rust Server的协议差异。
- 证据与安全复核：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-workers-auth-20261112T022008Z-3160387`
  为0700，四个证据文件均为0600。metadata、response headers、response body和transfer的SHA-256
  依次为`9e6bc2596eb4bdf503ba2707eeb90e0826d294970ba41428dfd8a7af9d1ea8ce`、
  `3dd3706085116ca2bf686056ab0245b57367dc3a457009abc9c4b8c31554226c`、
  `6246f4e389fb891ee8f4489d74671414147429c52ffdc4a372978b536d5cf7f6`和
  `e37523829bd7b52a96df86959495f07cd86d32fa4082a57d17f6db3c11ddd72e`。离线postcheck确认分页外形、
  响应敏感字段扫描、凭据对证据逐字扫描及临时文件清理全部通过。
- 边界与判定：RS.2.4为`ready_for_review`，不是`accepted`。本门没有调用其他接口、创建或更新
  Worker、测试错误分页、执行第二页查询、调用Docker/NVML、停止服务或使用GPU。一个成功页面只证明
  当前认证传输和该页响应外形，不证明过滤、完整分页、watch、注册或控制面写入兼容。
- 当前停止位置：下一步只允许用户审阅RS.2.4。用户接受后，再单独讨论一个分页或过滤查询及其
  原版oracle；本次结果不会自动授权新的106请求、Server写操作或后续RS.3～RS.7阶段。

### 2026-11-12：M8-RS.2.4验收与RS.2.5第二页查询冻结

- 用户验收：用户审阅RS.2.4的接口作用、请求输入、实际200响应、逐字段含义、原v2.2.3 schema
  对照、秘密边界与证据后确认无问题；RS.2.4更新为`accepted`。检查点提交
  `d1434e3879d0fac7d2a5b22b44972dd79be9d91a`及受保护证据目录支持该结论。
- 下一门冻结：RS.2.5只发送一次认证
  `GET /v2/workers?page=2&perPage=1`。它复用RS.2.4相同106专用短期`management`密钥、目标、
  超时、响应上限、无trace和临时认证头清理规则；只验证第二页偏移、分页元数据一致性以及与
  RS.2.4第一页的资源ID不重复。不得调用第三页、过滤、watch、详情或任何写接口。
- 验收门：HTTP 200、`items.length=1`、`page=2`、`perPage=1`、`total=3`、`totalPage=3`，且第二页
  Worker ID不同于已冻结第一页。若列表总量在请求前发生变化，本门不得硬套旧总数，应停止并把
  结果标记为环境漂移，不能通过追加请求修正。
- 当前停止位置：RS.2.5尚未执行。下一步只允许完成凭据/源码/第一页证据预检后发送上述单次GET，
  随后离线复核并停止；RS.2.6以后、Server写操作、Docker/NVML和GPU继续暂停。

### 2026-11-12：M8-RS.2.5 workers list第二页联调完成

- 接口作用：继续验证`GET /v2/workers`的offset分页语义。本门只读取第二页，用冻结的第一页证据
  检查总量、分页元数据、跨页重复和默认顺序；不测试过滤、watch、详情或写入。
- 请求输入：90服务器在源码HEAD`a3adb485299546ccf8a094e64abc3d597969888a`下，于
  2026-11-12 11:08:08 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/workers?page=2&perPage=1`。请求无body；Bearer从受保护临时
  header文件读取，证据中只记`[REDACTED]`；连接超时3秒、总超时10秒、响应上限1 MiB，禁用重定向、
  重试和wire trace，请求后立即删除临时header。
- 实际响应：curl退出码0；源地址`10.213.80.90`，目标`10.213.80.106:18091`；HTTP 200，
  `content-type: application/json`，6,495字节，总耗时0.476994秒。顶层仍为`items`和`pagination`；
  本页返回1项，分页为`page=2`、`perPage=1`、`total=3`、`totalPage=3`。第一页和第二页总数相同，
  Worker ID分别为13和14，未发生重复，两个item字段集合完全一致。
- 通过项：分页公式、第二页offset外形、跨页ID去重、响应字段安全扫描、凭据对证据逐字扫描、证据
  权限和临时header清理均通过。请求与响应没有发现Rust Worker客户端编码问题。
- oracle差异：精确原版v2.2.3 commit `1cfcbbf`的`paginated_by_query`在未提供`sortBy`时明确使用
  `created_at DESC`。RS.2.4第一页ID 13的`created_at`为`2026-11-04T08:53:43.314279Z`，本门第二页
  ID 14为`2026-11-05T02:05:27.006722Z`，观察到的先后顺序与原版默认降序相反。这是106 Rust Server
  默认排序差异的候选证据；但两页在不同时间请求，`total=3`保持不变仍不能排除其他主体在间隔内
  等量替换数据，因此当前不把候选差异提升为已确认Server缺陷。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-workers-page2-20261112T030808Z-3340013`
  为0700，四个文件均为0600。metadata、response headers、response body和transfer的SHA-256依次为
  `0a38b460410cbdd0d6fca8bcc10aa56209a99754f06d4ffa969d67e35604e429`、
  `838443d3e9470356b9c8166ca29ee144ea9b11b1c12a52ec7a227f33908e053f`、
  `760bec47bd346f724246408d2d05c53a0cc6a61b34020ec60134772ffd7ceb9b`和
  `8ab61ae3b540525e58e0bd6f802c5169b29d24b96c1588868fbd6ebca77137a6`。
- 边界与判定：RS.2.5为`ready_for_review_with_difference`，不是`accepted`。分页数值与跨页去重通过，
  默认顺序只形成候选差异；本门没有额外HTTP、Server写入、Docker/NVML、服务停止或GPU使用。两次
  本地封装诊断在SSH前因模板变量/编码函数不可用而停止，不计接口尝试；正式请求仍只有一次。
- 当前停止位置：下一步只允许用户审阅RS.2.5。接受该观察后，可单独冻结一次
  `GET /v2/workers?page=1&perPage=3`，在单一响应快照内检查完整`created_at DESC`顺序；只有再次复现
  逆序，才将差异明确归属106 Rust Server并进入修复协调。

### 2026-11-12：M8-RS.2.5验收、排序偏差裁决与RS.2.6冻结

- 用户裁决：用户接受RS.2.5的分页数值、第二页offset外形和跨页去重证据，并明确决定不继续追踪
  默认排序候选差异；RS.2.5更新为`accepted_with_known_non_blocking_difference`。该裁决取消此前建议的
  `perPage=3`追加确认，不删除或改写已观察到的`created_at`逆序事实。
- 影响范围：原v2.2.3默认`created_at DESC`与106观察顺序的候选差异仍保留为已知非阻塞项，但不作为
  当前Rust Worker联调的P0/P1阻塞。Rust Worker控制循环按资源ID、过滤和事件处理，不依赖无显式
  `sortBy`时的列表次序；本裁决不能被解释为106该行为已与原版一致。
- 下一门冻结：RS.2.6只发送一次认证
  `GET /v2/workers?page=abc&perPage=1`，用于验证类型错误在进入数据库分页前返回原v2.2.3标准422。
  预期顶层为`code/reason/message`，其中`code=422`、`reason=Invalid`，message说明一个page整数解析
  错误；Pydantic/FastAPI补丁版本造成的诊断措辞差异只作兼容性解释，不要求逐字一致。
- 权限与停止门：复用106专用短期`management`密钥和RS.2既有秘密保护、超时、响应上限、无trace、
  无重试规则。只允许该单次GET，不得同时测试`page=0`、其他非法参数、watch或任何写接口；完成后
  离线对照精确v2.2.3 commit `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`并停止。

### 2026-11-12：M8-RS.2.6 workers list非法page联调完成

- 接口作用：验证认证成功后，非法分页类型是否在数据库查询前按原GPUStack标准返回结构化422错误；
  本门不读取有效Worker页面，也不测试数值边界或其他参数。
- 请求输入：90服务器在源码HEAD`b63e1ca33dd382f9b9daa2481e623eb77f1b92ec`下，于
  2026-11-12 17:15:25 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/workers?page=abc&perPage=1`。请求无body；Bearer只从0600临时
  header文件读取；连接超时3秒、总超时10秒、响应上限65,536字节，禁用重定向、重试和wire trace。
- 实际响应：curl退出码0，源地址`10.213.80.90`，目标`10.213.80.106:18091`；106返回HTTP 400、
  `content-type: text/plain; charset=utf-8`和71字节正文
  `Failed to deserialize query string: page: invalid digit found in string`。响应接收后，预期JSON的离线
  jq门以退出码5停止；没有重试HTTP，trap已删除临时认证header。
- 原版oracle：精确v2.2.3 commit `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`通过FastAPI
  `RequestValidationError` handler返回HTTP 422和JSON `code/reason/message`，其中`code=422`、
  `reason=Invalid`，message列出page整数解析错误。106的状态码、媒体类型和响应schema三项均不一致，
  这是已确认的Rust Server query rejection映射差异，不是Rust Worker请求编码问题。
- 客户端影响：Rust Client能把原版JSON错误解析为`ClientError::Api`；对106这份纯文本400只能产生
  已脱敏、长度受限的`ClientError::UnknownResponse`。正常Worker控制循环只构造类型正确的分页参数，
  因此该差异不阻塞正常控制面运行，但会降低非法参数和运维诊断的API兼容性。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-workers-invalid-page-20261112T091525Z-280578`
  为0700，四个文件均为0600。metadata、response headers、response body和transfer的SHA-256依次为
  `72e4f261310c4aef901d9cf13c36d24499aa618c2caa207ececb39a561222154`、
  `b3e5a3aa92d61821e98d627b30cda85831e24d934ed50df3b865403348ad8f1a`、
  `358875d825ed4506ab116109ccbb9b1ab7416ef430d9ef96e25e4401f184c65c`和
  `e4cbd831246c228ecdf970afbaa5b8d105e3120da7f33ee2080e7952accb945f`；凭据扫描通过且无临时header残留。
- 边界与判定：RS.2.6为`ready_for_review_with_confirmed_server_difference`，不是`accepted`。本门没有
  第二次HTTP、其他非法query、watch、Server写入、Docker/NVML、服务停止或GPU使用。
- 当前停止位置：下一步只允许用户审阅RS.2.6并决定该错误兼容差异是否作为非阻塞项继续保留，或
  交由106 Rust Server修复。未作裁决前不进入RS.2 watch，也不把本门差异迁就到Rust Worker。

### 2026-11-12：M8-RS.2.6验收与live probe深度调整

- 用户裁决：用户接受RS.2.6证据，并决定暂不处理非法query的400纯文本与原版422 JSON差异；该门
  更新为`accepted_with_known_non_blocking_difference`。差异仍明确归属106 Rust Server并保留到
  RS.7复核，Rust Worker不增加兼容分支，也不把106当前行为记为与原版一致。
- 方法调整：后续单接口live probe优先覆盖Rust Worker真实工作流中的有效请求及正确返回值，不再
  单独测试非法参数、输入校验失败、边缘错误外形或默认排序。该调整减少低收益边缘探测，但不改变
  原v2.2.3的最终规范权威，也不放宽认证、注册、身份恢复、`me`、heartbeat/status、full sync、
  watch、完整PUT、状态所有权、推理和清理等核心路径。
- 漂移判定：这是用户明确批准的阶段性方法收敛，属于intentional change；此前分页逆序候选和本次
  400/422已确认差异均保留为已知非阻塞项，不因停止追踪而消失。RS.2不再执行其他非法query。
- 当前停止位置：RS.2有效分页门结束。下一步只允许讨论并冻结首个只读watch门，优先
  `GET /v2/models?watch=true`；该门只观察已有事件或keepalive，不创建Model、Instance或File，其他
  watch资源仍须逐门推进。

### 2026-11-12：M8-RS.2.7 Model watch只读门冻结

- 接口作用：验证Rust Worker真实使用的`GET /v2/models?watch=true`能建立长连接，并返回客户端可
  解析的Model事件或空keepalive；只关注有效请求和值，不测试非法query或错误响应。
- 原版预期：精确v2.2.3在`text/event-stream`响应中先将可见已有Model回放为每行一个JSON envelope，
  `type=1`表示CREATED，envelope还包含`data`和`id`；无资源变化时约每15秒输出空行keepalive。
  Rust Client按相同JSON行协议解析，忽略空行，并要求Model核心字段可反序列化。
- 输入与安全：只发送一次认证`GET http://10.213.80.106:18091/v2/models?watch=true`，使用现有106
  专用短期`management`密钥、`Accept: text/event-stream`、无body、无重试和无重定向。观察窗口固定
  为20秒，正常由客户端超时结束；凭据只经0600临时header传入，不记录wire trace。
- 通过门：HTTP 200、媒体类型`text/event-stream`，且捕获到至少一个结构正确的Model JSON事件，或
  在无可见Model时捕获keepalive。若有事件，核对数字事件类型、envelope ID和Model核心字段；本门
  不创建事件、不验证后续增删改实时推送，也不证明Worker system principal的可见范围。
- 当前停止位置：RS.2.7尚未执行。下一步只允许完成源码、凭据和证据路径预检后发出上述一次watch，
  离线复核后停止；ModelInstance/ModelFile watch、RS.3写路径、Docker和GPU仍暂停。

### 2026-11-12：M8-RS.2.7 Model watch只读联调完成

- 接口作用：验证Rust Worker真实使用的Model watch能够建立，并返回可由现有JSON-line解码器消费的
  初始Model事件和keepalive；本门不制造增删改事件，也不验证Worker principal的租户/Cluster范围。
- 请求输入：90服务器在源码HEAD`dbcdc191c38e814cffebc4d5e02c69c52061cd41`下，于
  2026-11-12 21:21:39 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/models?watch=true`，携带`Accept: text/event-stream`、无body。
  Bearer从0600临时header读取；禁用重试、重定向和wire trace，观察20秒后由客户端超时断开。
- 实际响应：HTTP 200，`content-type: text/event-stream`、`cache-control: no-cache`和chunked传输；
  源地址`10.213.80.90`、目标`10.213.80.106:18091`。20.002038秒内接收3,133字节，curl退出28是
  预定观察窗口结束，不是Server失败。
- 返回值：捕获3条非空JSON事件，均为`type=1` CREATED，envelope ID和`data.id`逐条一致为1、2、3。
  三条Model都包含Rust `ModelPublic`必需的数值`id`、字符串`name`和字符串`source`；其余公开字段
  集合一致，可由flattened extensions保留。原始流共8个换行，除3条事件及其空行分隔外还包含空行
  keepalive；该格式与原v2.2.3 `_format_event(...)+"\n\n"`和15秒空keepalive一致。
- 兼容结论：106的状态码、媒体类型、初始CREATED回放、数字事件类型、envelope/data ID和Model核心值
  均满足Rust Worker当前解码路径；本门没有发现Worker或Server差异。使用的是management API Key，
  因而只证明协议和值可用，Worker system principal可见范围留到RS.3身份门验证。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-model-watch-20261112T132139Z-1320637`
  为0700，文件均为0600。metadata、headers、原始stream、transfer和非空events的SHA-256依次为
  `5d7730795acb23ffc0eabf7c534d2fc874d47976ffac2969002bbe71eb42f931`、
  `e2af07dd6de38f2df8aa9f1ae6dacad368114cb4a19a15cf9d066b26624364c3`、
  `7bc05790e4b5ace452df4413e9771f4d967665134d94b97299b3c56a874e440d`、
  `05b2fe0c87da5bcad351f92299b67fbbd7ffc4bf127eb7a16b49ef986127d115`和
  `af7e87ab55a84b8553043629824ac07c68d09877bcd537a862eff765770a86fd`；凭据扫描和临时header清理通过。
- 非评分诊断：正式HTTP完成后，首次jq汇总因数组上下文中错误引用`.type`而退出5；原始证据未受影响，
  随后只修正离线表达式并成功解析，没有重复请求。
- 边界与判定：RS.2.7为`ready_for_review`，不是`accepted`。本门没有Model写入、其他watch、Docker、
  NVML、服务停止或GPU使用。
- 当前停止位置：下一步只允许用户审阅RS.2.7。接受后再单独执行有效
  `GET /v2/model-instances?watch=true`；ModelFile watch和RS.3继续暂停。

### 2026-11-12：M8-RS.2.7验收与RS.2.8 ModelInstance watch冻结

- 用户验收：用户审阅Model watch的作用、有效请求、3条CREATED回放、keepalive、Rust类型兼容和
  凭据边界后确认无问题；RS.2.7更新为`accepted`。提交
  `7770ca451763285dc24844bf8225b0223d6c0235`和受保护证据目录支持该结论。
- 下一门作用：RS.2.8只验证Rust Worker真实使用的
  `GET /v2/model-instances?watch=true`能建立`text/event-stream`并返回可解析的现有实例事件或
  keepalive；不创建、更新或删除ModelInstance，不测试错误参数。
- 输入与通过门：复用106专用短期management密钥、`Accept: text/event-stream`和20秒单次观察窗口，
  禁用重试、重定向和wire trace。若存在事件，要求数字事件类型、envelope/data ID一致，并具备Rust
  `ModelInstancePublic`真实控制路径所需的实例/模型身份、状态、来源和Worker归属字段；没有可见实例时
  空keepalive即可通过传输门。
- 边界：management主体可能看见全部实例，因此本门只验证wire和值可消费；Worker system principal的
  cluster范围、仅接管`worker_id`等于自身的实例以及实时更新/删除仍留到RS.3～RS.5。
- 当前停止位置：RS.2.8尚未执行。下一步只允许发出上述一次有效watch并离线复核后停止；ModelFile
  watch、任何Server写入、Docker/NVML、服务停止和GPU操作继续暂停。

### 2026-11-12：M8-RS.2.8 ModelInstance watch只读联调完成

- 接口作用：验证Rust Worker真实使用的ModelInstance watch能建立并维持空闲连接；当前106没有
  management主体可见的实例，因此本门不声称验证了实例事件字段或Worker归属过滤。
- 请求输入：90服务器在源码HEAD`9168762f066f3f9a0b4aa931a2aa50516ef4c7da`下，于
  2026-11-12 21:56:47 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/model-instances?watch=true`，携带
  `Accept: text/event-stream`、无body；使用0600临时Bearer header，禁用重试、重定向和wire trace，
  观察20秒后由客户端超时断开。
- 实际响应：HTTP 200，`content-type: text/event-stream`、`cache-control: no-cache`和chunked传输；
  源地址`10.213.80.90`、目标`10.213.80.106:18091`。20.001742秒内接收2字节，原始十六进制
  `0a0a`即`\n\n`空行keepalive；curl退出28是预定观察窗口结束。没有非空事件，符合当前无可见实例
  的空闲watch语义。
- 兼容结论：状态码、媒体类型和约15秒空行keepalive均与原v2.2.3一致，Rust WatchLineDecoder会忽略
  空行并保持连接，本门没有发现协议差异。因为没有CREATED/UPDATED/DELETED事件，实例核心字段、
  ID-only delete和system principal的Cluster范围仍必须在RS.5隔离资源阶段验证。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-instance-watch-20261112T135647Z-1452656`
  为0700，文件均为0600。metadata、headers、原始stream、transfer和空events的SHA-256依次为
  `4022f95945d050e746ffdc6859f391e86365bb4b0b387b197baf3536d40b9fc3`、
  `9afa090fa52ee106a391a926659ad19a13f69c36278ef286f04397930f567e14`、
  `75a11da44c802486bc6f65640aa48a730f0f684c5c07a42ba3cd1735eb3fb070`、
  `8e054cd07b1f3eecf94139e5e49e27d0641f8e026f46790a2728990b324ed91f`和
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`；凭据扫描和临时header清理通过。
- 边界与判定：RS.2.8为`ready_for_review`，不是`accepted`。本门没有实例或其他资源写入、其他watch、
  Docker、NVML、服务停止或GPU使用。
- 当前停止位置：下一步只允许用户审阅RS.2.8。接受后再讨论ModelFile watch；该接口需要有效
  `worker_id`过滤，必须先选定不造成写入或跨Cluster误读的验证输入。

### 2026-11-13：M8-RS.2.8验收与RS.2.9 ModelFile watch冻结

- 用户验收：用户审阅ModelInstance watch的有效请求、HTTP 200、SSE媒体类型、20秒观察窗口内的
  空行keepalive及未覆盖边界后确认无问题；RS.2.8更新为`accepted`。提交
  `aee9603e518d1ec81baf939655000d6b6410819a`和对应受保护证据目录支持该结论。
- 下一门作用：RS.2.9只验证Rust Worker真实使用的
  `GET /v2/model-files?watch=true&worker_id=13`能建立`text/event-stream`，并返回该Worker现有
  ModelFile事件或空keepalive；不创建、下载、更新或删除ModelFile。
- 过滤输入：`worker_id=13`来自RS.2.4已保存的认证Worker列表证据，对应106现有Worker `.106`；该
  正整数与Rust Client在注册后传入自身Worker ID的请求形状一致。management主体权限较宽，因此精确
  过滤只限制本次请求结果，不能替代后续Worker system principal的Cluster范围验证。
- 输入与通过门：复用106专用短期management密钥、`Accept: text/event-stream`和20秒单次观察窗口，
  禁用重试、重定向和wire trace。若存在事件，要求数字事件类型、envelope/data ID一致、
  `data.worker_id=13`，并具备Rust `ModelFilePublic`需要的身份、来源、状态、路径和进度字段；没有可见
  文件时，HTTP 200、SSE媒体类型及空keepalive即可通过传输门。
- 边界：空闲流不能证明ModelFile事件字段、ID-only delete、实时更新、完整PUT或状态所有权；这些仍在
  RS.5隔离资源阶段验证。本门不访问Docker/NVML，不停止服务，不使用GPU。
- 当前停止位置：RS.2.9尚未执行。下一步只允许完成凭据、源码和证据目录预检后发出上述一次有效
  watch并离线复核；其他接口和全部写操作继续暂停。

### 2026-11-13：M8-RS.2.9 ModelFile watch联调发现Server过滤差异

- 接口作用：验证Rust Worker按自身Worker ID订阅ModelFile时，106是否只回放归属于该Worker的文件
  事件；该过滤决定Worker收到的文件准备任务范围，是有效工作流的核心值校验。
- 请求输入：90服务器在源码HEAD`dfaf4ffc9552d0634f663dec538374ed299f12d6`下，于
  2026-11-13 09:23:36 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/model-files?watch=true&worker_id=13`，携带
  `Accept: text/event-stream`、无body。Bearer只从0600临时header读取；禁用重试、重定向和wire
  trace，观察20秒后由客户端超时断开。
- 实际响应：HTTP 200，`content-type: text/event-stream`、`cache-control: no-cache`和chunked传输；
  源地址`10.213.80.90`、目标`10.213.80.106:18091`。20.000548秒内收到1,598字节，curl退出28是
  预定观察窗口结束。流包含3条结构正确的`type=1` CREATED事件，envelope/data ID逐条一致为1、2、3，
  必需的时间、LoRA、路径数组、来源和状态字段均可供Rust `ModelFilePublic`解码。
- 过滤失败：请求值为`worker_id=13`，但3条事件的`data.worker_id`分别为13、14、15；仅1条匹配，
  另外2条违反精确过滤条件。对应状态为`ready`、`ready`、`downloading`，表明106执行了未按
  `worker_id`收窄的现有ModelFile回放。
- 原版oracle与归因：精确v2.2.3的`get_model_files`将非空`worker_id`构造成
  `fields={"worker_id": worker_id}`并传给`ModelFile.streaming`；Rust Client也正确生成相同query。
  management主体权限较宽不能解释忽略显式资源过滤，因此差异归属106 Rust Server的ModelFile
  watch查询/初始回放实现，Rust Worker不应删除query或迁就该行为。
- Worker影响与防线：当前Rust Worker在full sync和CREATED/UPDATED事件应用时都会再次核对
  `model_file.worker_id == self.worker_id`，异属文件不会进入期望状态。离线执行
  `control::tests::model_file_events_remove_assignments_moved_to_another_worker`和
  `control::tests::full_sync_filters_unscoped_model_files_and_rejects_partial_refresh`均为1 passed。
  因而当前不会误处理14/15的文件，但仍会接收不必要事件、增加revision变更，并暴露同Cluster其他
  Worker的文件元数据；Server过滤必须按原版修复。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs2-model-file-watch-20261113T012336Z-3805096`
  为0700，文件均为0600。metadata、headers、原始stream、transfer、events和summary的SHA-256依次为
  `732fd784e621d0a6aba970fc1958f8a4691faa3de2ec77368e84c975dcda75f6`、
  `38b64d8ec518bec599093d4ecb2839c433c4830761e65990ceff1430347d60b4`、
  `ffcd8c88936e710bf40eca6e965d80ab2ad69f8a177b8848fba00f1657d5cc66`、
  `5e939887e8b32a95bf3d6642e4fe1ee75b2a3a4f90c8328ba2cae21774184240`、
  `74d7aede1160d102223d205c0804d5b2cca7ccb25d15c61cbe3e250ad8f57c0d`和
  `e26ba962c5af65c915315c5e5aea0404de947cdfd84483c987a352138fc7d8fe`；凭据扫描通过，临时header已删除。
- 非评分诊断：正式HTTP后，证据脚本按冻结条件在发现14/15事件时立即退出1，未打印摘要；随后只对
  已保存原始响应做离线结构校验和封存，没有重复HTTP。该退出是正确的过滤门失败，不是网络或接口
  可用性失败。
- 边界与判定：RS.2.9为`ready_for_review_with_confirmed_server_difference`，不是`accepted`。
  本门没有ModelFile写入、下载或删除，没有访问Docker/NVML、停止服务或使用GPU。
- 当前停止位置：下一步只允许用户审阅该差异，并决定先交由106 Rust Server按原版修复后复测，或
  作为已知核心差异暂存并继续下一有效只读接口；在明确裁决前不把RS.2.9记为通过。

### 2026-11-13：M8-RS.2.9证据验收与RS.3隔离准备入口

- 用户裁决：用户接受RS.2.9的请求、响应、归因、Worker二次归属防线和修复建议。该门更新为
  `accepted_with_known_server_difference_pending_fix`：证据和问题归因已接受，但106忽略
  `worker_id`过滤的行为仍不兼容，必须由Rust Server修复并在RS.7前复测闭环，Rust Worker不增加
  迁就分支。
- 阶段状态：RS.2只读联调更新为`complete_with_open_server_differences`。分页默认顺序候选、
  非法query错误外形和ModelFile watch过滤差异均保留；前两项按用户策略为非阻塞诊断，最后一项属于
  有效Worker主路径，依靠Worker防线可继续联调，但不能进入最终兼容验收。
- 漂移审计：继续RS.3仍服务于原定双Rust控制面联调目标；v2.2.3 oracle、独立身份、单门推进、秘密
  保护、无Docker/GPU和不触碰90 Python Worker等约束不变。把已知Server差异保留到闭环而不修改
  Worker wire属于aligned，不是放宽协议。
- 下一最小门：RS.3.0A只发送一次认证
  `GET /v2/clusters?page=-1`，盘点106现有Cluster的ID、名称、provider、state和Worker数量，用于
  证明后续隔离测试Cluster名称未占用且不借用他人Cluster。使用现有短期management密钥，只读、不
  获取registration token，不创建或删除任何资源。
- 通过与停止条件：HTTP 200并得到可解析的Cluster列表即可；结果只用于选择唯一测试名称，不把
  Cluster管理接口算作Worker协议兼容结论。完成后停止，下一门若需`POST /v2/clusters`创建唯一测试
  Cluster，必须先向用户报告清单并取得明确写入授权。

### 2026-11-13：M8-RS.3.0A Cluster只读清单完成

- 接口作用：盘点106已有Cluster并检查RS.3唯一测试名称前缀是否冲突；该接口只服务于隔离环境准备，
  不属于Rust Worker运行时协议评分。
- 请求输入：90服务器在源码HEAD`54a4aa72dcea5cf51190168d0a6bbe2dd7e107cc`下，于
  2026-11-13 09:42:37 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/clusters?page=-1`，携带`Accept: application/json`、无body；
  使用0600临时Bearer header，禁用重试、重定向和wire trace，总超时10秒。
- 实际响应：curl退出0，HTTP 200，`content-type: application/json`，0.479683秒接收971字节；
  pagination为`page=-1/perPage=10/total=2/totalPage=1`。返回Cluster 1“Default Cluster”和
  Cluster 2“default-cluster2”，两者均为`provider=Docker`、`state=ready`；不存在以
  `rust-worker-rs3-`开头的名称。
- 原版差异：106两条Cluster对象都省略了原v2.2.3 `ClusterPublic`公开的`workers`、
  `ready_workers`、`gpus`和`models`汇总字段。初始脚本因此按冻结字段门退出1；随后只对同一份
  原始响应离线收敛，没有重复HTTP。该管理接口schema差异不影响名称冲突判断，但意味着不能由本次
  响应证明现有Cluster为空。
- 隔离结论：不复用Cluster 1或2，也不推断它们为空；RS.3仍应创建一个独立且可精确清理的Docker
  测试Cluster。建议名称固定为`rust-worker-rs3-90-20261113`，避免触碰既有资源。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-cluster-inventory-20261113T014237Z-3873540`
  为0700，文件均为0600。metadata、headers、body、transfer和summary的SHA-256依次为
  `d6f04b703136cb1ebcffb86148cbd0b324d6c54ee1e1bc4f95ebda76acc5bd3e`、
  `0fbb0b6d172d3e97cff1c725901dc49dcddfe8c58147435a3f1604bccbd3be0a`、
  `2a3827796b74dcc3d08b7ea018ba10bceb8144f64af3cd93551e161d2e081557`、
  `6fae56ca3f7a7a229e653508773ca2d3bf55af6d05898f772f2e21d9ced2a278`和
  `3680475a9c610ffe0870a39fcefea0221b3c35eac45ff1638f5240e85e2014ac`；凭据扫描通过，临时文件已删除。
- 边界与判定：RS.3.0A为`ready_for_review_with_non_blocking_server_schema_difference`。没有读取
  registration token，没有创建、更新或删除Cluster/Worker，没有访问Docker/NVML、停止服务或使用GPU。
- 当前停止位置：下一步只允许用户审阅清单。接受后，RS.3.0B建议仅以management密钥发送一次
  `POST /v2/clusters`，body固定为名称、隔离用途说明、`provider="Docker"`且无worker pool；只创建
  唯一测试Cluster并验证响应，不获取registration token、不注册Worker。该写入必须单独明确授权。

### 2026-11-13：M8-RS.3.0B隔离测试Cluster创建门冻结

- 用户授权：用户在审阅RS.3.0A的两个现有Cluster、名称零冲突、缺失汇总字段和独立Cluster建议后
  明确同意继续。本授权仅允许在106创建唯一`rust-worker-rs3-90-20261113`测试Cluster。
- 请求冻结：只发送一次认证`POST http://10.213.80.106:18091/v2/clusters`，body固定为
  `{"name":"rust-worker-rs3-90-20261113","description":"Isolated Rust Worker RS.3 integration cluster","provider":"Docker"}`。
  使用现有0600短期management密钥；无重试、无重定向、无wire trace。
- 通过门：HTTP 200，返回正整数ID、精确名称、`provider=Docker`和`state=ready`；响应不得暴露
  registration token。创建后的Cluster ID作为后续精确token获取、Worker注册和最终删除边界。
- 失败与停止：非2xx、名称冲突、响应身份不一致或秘密字段外泄都立即停止且不重试。成功后同样停止；
  本门不调用registration-token接口、不注册Worker、不访问Docker/NVML、不停止服务、不使用GPU，
  也不删除刚创建的Cluster。后续每个写入或秘密读取继续单独授权。
- 漂移审计：本动作只建立RS.3已冻结的隔离Cluster，不复用现有资源、不扩大GPU或服务权限，兼容
  oracle和差异归属规则不变；结论为aligned。

### 2026-11-13：M8-RS.3.0B隔离测试Cluster创建完成

- 接口作用：为后续registration token、Worker注册、`me`和状态协议提供不承载既有任务的唯一隔离
  Cluster；本门本身不验证Worker运行时协议。
- 请求输入：90服务器在源码HEAD`9316337c80ce0b729e2299a54d095ac26379bb48`下，于
  2026-11-13 09:50:33 CST只发送一次认证`POST http://10.213.80.106:18091/v2/clusters`。JSON
  body只含名称`rust-worker-rs3-90-20261113`、隔离用途说明和`provider="Docker"`；使用0600
  management header，无重试、重定向和wire trace。
- 实际响应：curl退出0，HTTP 200、`content-type: application/json`。106创建Cluster ID 3，名称和
  description逐字一致，`provider=Docker`、`state=ready`、`is_default=false`、
  `owner_principal_id=1`、`system_principal_id=21`；创建/更新时间为
  `2026-11-13T01:50:34Z`。响应没有`token`或`registration_token`字段。
- 原版对照：原v2.2.3同一路由创建Docker Cluster、对应SYSTEM principal和注册凭据，但
  `ClusterPublic`响应不返回注册秘密。106的核心创建语义、状态和秘密边界与原版一致；RS.3.0A已知
  的Cluster汇总字段缺失不影响本门身份和回滚边界。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-create-cluster-20261113T015033Z-3903013`
  为0700，文件均为0600。request、metadata、headers、body、transfer和summary的SHA-256依次为
  `7dd86216cdf9e6176f8b2d39b265c67d256ed14581666a8db5fb13233badab75`、
  `9ebd3ff338801465c7f54866b38e3016b414c5cf6f9ede1688e2341389e080c6`、
  `d8f9a9246e70b6d53b71257e2e6badbba7ce7cc3d53917370185bf47e1752234`、
  `22a249f7ebab78b42a33cd173ca2cda9390b097e5ba3f29652e53c92ca13d36a`、
  `faa178d8fa2086bdf979c1e9e05f160d6e15fa64c714054980a27ad9ab1b55b4`和
  `6c9ff4848685be49c6051933df93b27cf7d0892e5d2729b82b7b94a54c5523ad`；凭据扫描通过，临时header已删除。
- 边界与判定：RS.3.0B为`ready_for_review`。只新增Cluster 3及Server内部配套SYSTEM principal/
  API key；没有读取registration token、创建Worker、访问Docker/NVML、停止服务或使用GPU。Cluster 3
  是后续唯一允许使用和最终精确删除的RS.3测试Cluster。
- 当前停止位置：下一步只允许用户审阅创建结果。接受后，RS.3.0C建议只调用一次
  `GET /v2/clusters/3/registration-token`，将返回token直接原子保存到90服务器0600受保护文件；
  原始含密响应不进入Git、聊天或长期证据，不注册Worker。该秘密读取仍需单独明确授权。

### 2026-11-13：M8-RS.3.0C registration token读取门冻结

- 用户授权：用户审阅Cluster 3的创建响应、秘密边界、证据和下一步文件路径后明确同意继续。本授权
  仅允许读取Cluster 3的registration token并保存到90受保护文件，不允许注册Worker。
- 请求冻结：只发送一次认证`GET http://10.213.80.106:18091/v2/clusters/3/registration-token`，
  使用现有0600 management密钥、无body、无重试、无重定向和无wire trace。响应先进入同一受保护
  配置目录内的0600临时文件。
- 秘密处理：只将非空`token`值原子发布到
  `/home/wujiaxing2/.config/gpustack-rust/m8rs3-cluster-3-registration-token`，固定0600、owner
  `wujiaxing2:wujiaxing2`、单链接；含密原始响应和临时认证header随后立即删除。聊天、Git和长期
  证据只记录token存在、文件元数据、server URL、image、env键名和args数量，不记录token值、hash、
  env值或原始body。
- 通过与停止：HTTP 200，响应包含非空token及类型正确的`server_url/image/env/args`，目标文件保护
  和秘密扫描全部通过。任一失败立即清理临时含密文件并停止，不重试。成功后也停止；不调用
  `POST /v2/workers`，不访问Docker/NVML、不停止服务、不使用GPU。
- 漂移审计：只获取已授权隔离Cluster的注册凭据，未扩展资源或运行权限；秘密保护强于普通wire证据
  留存，仍能用安全元数据证明门结果。结论为aligned。

### 2026-11-13：M8-RS.3.0C registration token安全落盘完成

- 接口作用：取得Cluster 3的注册凭据，供后续Rust Client只注册唯一测试Worker；本门不使用该凭据
  调用Worker接口。
- 请求输入：90服务器在源码HEAD`3ebc0eea9322ab9c335443fa0b57e9929e44f857`下，于
  2026-11-13 09:57:13 CST只发送一次认证
  `GET http://10.213.80.106:18091/v2/clusters/3/registration-token`，无body，使用0600
  management header，无重试、重定向和wire trace。
- 实际响应：curl退出0，HTTP 200、`content-type: application/json`。脱敏解析确认
  `server_url=http://10.213.80.106:18091`、`image=gpustack/gpustack:v2.2.3`、env键只有
  `GPUSTACK_TOKEN`、args数量为0且token非空；env值和token值均未输出。
- 秘密结果：token已原子保存到
  `/home/wujiaxing2/.config/gpustack-rust/m8rs3-cluster-3-registration-token`，文件为0600、
  owner `wujiaxing2:wujiaxing2`、单链接。含密原始响应、临时token文件和认证header均已删除；
  管理密钥和registration token对长期证据的逐值扫描均通过，未记录秘密hash。
- 原版对照：原v2.2.3 `ClusterRegistrationTokenPublic`同样返回`token/server_url/image/env/args`；
  106的字段和值类型以及v2.2.3镜像身份满足后续Rust Worker配置输入，本门未发现协议差异。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-registration-token-20261113T015713Z-3928437`
  为0700，文件均为0600且不含原始body。metadata、headers、transfer和脱敏summary的SHA-256依次为
  `6c4490cb7ded8dac9dc842642357716a0c9f1d5d6e672622c7ceed8984ffca72`、
  `f40a0f8aa20b935a22c20ade4c31048f39db36368a15cb26699cdefd1833e468`、
  `556e63a73beee65bc6fc960dc2eac0eaffe3b7273f20044afbcc1b5812fe1057`和
  `29558cd0fb85e74edf83a239fd03d6219ea594ce7ed3215991dbce94677a5c9b`。
- 边界与判定：RS.3.0C为`ready_for_review`。没有注册Worker、调用`me`/heartbeat/status、访问
  Docker/NVML、停止服务或使用GPU。
- 当前停止位置：下一步只允许用户审阅秘密处理结果。接受后，RS.3.1建议以实际Rust
  `ServerClient::register`发送一次`POST /v2/workers`，在Cluster 3创建唯一
  `rust-rs3-worker-90-20261113`，并用生产`CredentialStore/IdentityRecordStore`把返回Worker token
  和Server权威身份原子保存到隔离data dir；不调用后续`me`。该资源写入仍需单独明确授权。

### 2026-11-13：M8-RS.3.1唯一Worker注册门冻结

- 用户授权：用户审阅Cluster 3 registration token的安全落盘、原版对照和下一步资源边界后明确同意
  创建唯一`rust-rs3-worker-90-20261113`并保存其Worker token和身份。
- 真实实现路径：临时非产品probe只负责装配输入和输出脱敏摘要；网络请求必须调用实际Rust
  `ServerClient::register`，registration token必须由生产`CredentialStore::load`读取，返回的Server
  权威身份与Worker token按生产顺序分别由`IdentityRecordStore::persist_new`和
  `CredentialStore::persist_new`原子发布。probe源码随证据保存并在仓库中删除，不新增产品命令。
- 请求冻结：只发送一次`POST http://10.213.80.106:18091/v2/workers`。typed `WorkerCreate`基于已接受
  v2.2.3注册fixture，固定name`rust-rs3-worker-90-20261113`、hostname`r760xa`、IP
  `10.213.80.90`、ifname`eno8403`、port`21150`、metrics_port`21151`、候选UUID
  `5f3c1f2a-6b65-4d79-8f90-3a7c1e2b4d60`、`worker_version=v2.2.3`、空GPU状态和
  `labels={"implementation":"rust"}`；`cluster_id=null`，由注册主体推导Cluster 3。
- 本地边界：隔离data dir固定为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/m8rs3`，执行前必须完全不存在；成功后只允许
  `managed/worker-identity.json`与`managed/worker-token`两个生产身份文件，均0600。Worker token值
  和hash不得进入聊天、Git、进程参数或证据。
- 通过门：Rust typed response得到正整数ID、精确名称、非空且不同于候选值的Server权威UUID、非空
  token；两个身份文件能由生产store重新读取并与响应身份一致。脱敏摘要只报告ID/name/UUID、
  worker_version、worker_config是否存在和文件元数据。
- 失败与停止：任何Server、decode或持久化失败都立即停止且不重试；保留唯一Worker名称作为精确恢复/
  清理锚点，不自动发其他HTTP。成功后同样停止，不调用`me`、heartbeat、status、watch、Docker/NVML
  或GPU。
- 漂移审计：本门使用实际Rust Client和生产秘密存储，只把完整Worker生命周期拆到单接口粒度；未用
  curl替代Worker wire，也未启动完整Worker。结论为aligned。

### 2026-11-13：M8-RS.3.1唯一Worker注册完成

- 接口作用：用Cluster 3的注册主体在106创建唯一Rust测试Worker，并取得后续Worker自身认证所需的
  Server签发token和权威身份；这是首次写入Worker资源，但尚未启动完整Worker生命周期。
- 请求输入：90服务器在冻结源码HEAD`0b48ad704c64494bbdb3b0c3325e791865737396`下，通过实际Rust
  `ServerClient::register`只发送一次`POST http://10.213.80.106:18091/v2/workers`。请求为完整
  typed `WorkerCreate`：name`rust-rs3-worker-90-20261113`、hostname`r760xa`、IP
  `10.213.80.90`、ifname`eno8403`、port`21150`、metrics_port`21151`、候选UUID
  `5f3c1f2a-6b65-4d79-8f90-3a7c1e2b4d60`、`worker_version=v2.2.3`、空GPU状态、
  `labels={"implementation":"rust"}`、`cluster_id=null`。registration token由生产
  `CredentialStore::load`读取，值未进入参数、日志或证据。
- 实际响应：HTTP 200；106创建Worker ID 16，name精确一致，归属`cluster_id=3`，返回hostname
  `r760xa`、IP`10.213.80.90`、port`21150`、labels精确一致、state`ready`、
  `worker_version=v2.2.3`，`worker_config`不存在。Server忽略新建请求的候选UUID并签发权威UUID
  `7fa8e157-cc3e-4b10-958a-c338a3a65a7d`，同时返回非空Worker token；token值和hash均未输出。
- 生产持久化：按`IdentityBootstrap::register_new`相同顺序，先由`IdentityRecordStore::persist_new`
  发布identity，再由`CredentialStore::persist_new`发布token。隔离目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/m8rs3/managed`只含
  `worker-identity.json`和`worker-token`，两者均0600、owner`wujiaxing2:wujiaxing2`、单链接；生产
  store重新读取后，identity和token均与typed响应完全匹配。
- 原版对照：精确v2.2.3的新Worker路径同样忽略新建请求报告的UUID、生成唯一Server UUID、建立Worker
  SYSTEM principal/API key、返回`WorkerRegistrationPublic`的token/worker_uuid/worker_config，并从
  Cluster注册主体推导缺省cluster_id。106本门的核心注册、身份签发、Cluster归属和秘密响应语义与
  原版一致，未发现阻塞差异。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-register-20261113T021848Z-4011293`
  为0700，文件均为0600。request、脱敏response summary、probe源码和离线审计的SHA-256依次为
  `b9ed895d7b0e6d657c26100244469703cc0b8053c71b298cca9f77e069b1886e`、
  `c6afca748019d2de1006c3e78681588728d3dedb88f288c96674df2abc91394d`、
  `48b65b0ed5045d28901e29342e977e6c95e22fac092f9fb108765261573b0383`和
  `efd166d1e885654abe4614d6de040c75705a98981b45a71dc2c7e748f27d7c38`；registration token与Worker
  token的逐值证据扫描均通过，`probe.stderr`为空。
- 证据门诊断：网络调用、typed校验和生产持久化全部成功后，runner最终退出1，因为被保存的
  `runner.sh`自身含有待查找文本`Authorization:`，导致授权头正则自匹配。随后只对既有文件做离线
  复核，没有重复HTTP；唯一匹配文件确认为`runner.sh`，两个真实凭据逐值扫描均为PASS。该假阳性及
  `network_probe_exit=0`、`runner_exit=1`和`formal_http_retried=false`已写入
  `post-run-audit.txt`，不改变功能门结果。
- 边界与判定：RS.3.1为`ready_for_review`。本门没有调用`GET /v2/workers?me=true`、heartbeat、
  status、watch、Docker/NVML或GPU，也未启动监听端口。Worker 16与其私有身份保留给后续RS.3门；
  不清理Cluster 3。
- 当前停止位置：下一步只允许用户审阅注册结果。接受后，RS.3.2建议使用刚持久化的Worker token和
  实际Rust `ServerClient::me`只发送一次`GET /v2/workers?me=true`，验证token绑定到Worker 16且
  返回name/UUID/Cluster身份一致；不发送heartbeat或状态更新。

### 2026-11-13：M8-RS.3.2 Worker token身份恢复门冻结

- 用户授权：用户审阅RS.3.1的请求、响应、生产身份持久化、证据假阳性诊断和下一接口边界后明确
  同意继续。本授权只允许验证已保存Worker token对应的当前Worker身份。
- 真实实现路径：临时非产品probe只负责读取本地期望身份并输出脱敏摘要；Worker token必须由生产
  `CredentialStore::load`读取，持久身份必须由生产`IdentityRecordStore::load_optional`读取，网络
  请求必须调用实际Rust `ServerClient::me`和`ReqwestTransport`。probe源码随证据保存并从仓库删除。
- 请求冻结：只发送一次认证
  `GET http://10.213.80.106:18091/v2/workers?me=true`，Bearer为RS.3.1保存的Worker token，无body、
  无重试、无重定向和wire trace。不得使用Cluster registration token或management密钥。
- 通过门：HTTP 200且typed client从分页响应中解析出恰好一个Worker；返回ID 16、name
  `rust-rs3-worker-90-20261113`、cluster_id 3、`me=true`和Server UUID
  `7fa8e157-cc3e-4b10-958a-c338a3a65a7d`，并与生产identity record逐项一致；labels仍为
  `{"implementation":"rust"}`。token值和hash不得进入聊天、Git、进程参数或证据。
- 失败与停止：任何认证、decode、分页基数或身份不一致都立即停止且不重试；保留Worker 16和现有
  身份文件供精确诊断。成功后同样停止，不发送heartbeat/status/watch，不改Worker，不访问
  Docker/NVML或GPU，不启动端口。
- 漂移审计：该门直接验证RS.3.1签发token与Worker身份的绑定，是原版Worker启动恢复路径的下一步；
  单接口拆分、v2.2.3 oracle、秘密保护和隔离边界均未改变。结论为aligned。

### 2026-11-13：M8-RS.3.2执行前oracle纠偏

- 发现：在正式HTTP前复核精确v2.2.3 `workers-me.response.json`、`WorkerPublic` schema和Rust生产
  `IdentityBootstrap::restore`，确认`GET /v2/workers?me=true`不返回`worker_uuid`；生产恢复路径按
  `me=true`、ID和名称验证token绑定。前一冻结条目要求响应UUID与identity record一致，超出了原版
  接口契约。
- 处理：该UUID条件判定为执行前意外漂移并撤销，没有据此修改Server或Worker。通过门恢复为HTTP
  200、typed分页恰好一项、ID 16、精确名称、cluster_id 3、`me=true`、labels和worker_version
  正确；本地identity record仍须安全加载且ID/名称与响应一致，持久UUID只作为后续注册恢复锚点，
  不要求本接口回传。
- 证据状态：纠偏发生在任何106请求之前，没有产生非评分响应或重复调用；单请求、凭据、无写入和
  停止边界均不变。恢复权威v2.2.3 oracle后结论为aligned。

### 2026-11-13：M8-RS.3.2 Worker token身份恢复完成

- 接口作用：验证RS.3.1由106签发并由生产Store保存的Worker token，能否在不重新注册的情况下唯一
  恢复当前Worker身份；这是Worker重启/恢复路径进入后续心跳与状态同步前的认证门。
- 请求输入：90服务器在源码HEAD`3f5b88fcfdfcbb7af36f81314d017a75aee9de8d`下，通过实际Rust
  `ServerClient::me`只发送一次
  `GET http://10.213.80.106:18091/v2/workers?me=true`，无body。Bearer由生产
  `CredentialStore::load`从隔离data dir读取，期望身份由生产`IdentityRecordStore::load_optional`
  读取；没有重试、其他HTTP或秘密输出。
- 实际响应：HTTP 200、`content-type=application/json`，typed client从分页响应解析出恰好一项：
  ID 16、name`rust-rs3-worker-90-20261113`、cluster_id 3、`me=true`、hostname`r760xa`、ifname
  `eno8403`、IP`10.213.80.90`、port`21150`、metrics_port`21151`、provider`Docker`、labels仅为
  `{"implementation":"rust"}`、worker_version`v2.2.3`、maintenance为空、status存在且GPU数量为0。
  ID和名称与持久identity完全一致。
- 状态解释：响应state为`not_ready`，state_message明确为自`2026-11-13 02:18:52`起heartbeat lost。
  这是预期控制面状态：RS.3.1只注册了资源，本阶段又禁止发送heartbeat，所以不能把该Worker解释为
  正在运行；该状态不影响token身份绑定通过。
- 原版对照：精确v2.2.3在`me=true`且认证主体关联Worker时，将查询强制收窄到该Worker ID并在公开
  对象设置`me=true`；`WorkerPublic`不公开`worker_uuid`。106同样只返回一项并省略UUID，核心认证、
  查询收窄、Cluster归属和公开字段语义与原版一致。执行前撤销UUID响应要求因此得到实证支持。
- 只读与秘密审计：`worker-identity.json`和`worker-token`执行前后inode、大小、权限、mtime、链接数
  和owner完全不变；证据目录对Worker token逐值扫描通过，`probe.stderr`为空，没有记录token值或
  hash。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-me-20261113T023338Z-4072677`
  为0700，文件均为0600。request描述、脱敏summary、probe源码和持久化审计的SHA-256依次为
  `19c739dd4f00bd81971ef418493dade01f6c79fd6c24e2db6f3148e25b689109`、
  `51152916de542d7adb5ce78887531da5439c4c04dc81c0ed227d110130faf31d`、
  `65f20d8ca7d8058739ecf87e44f1c08345678c34c67550b728b65ae96efb3edb`和
  `2a66edd535e23b113fa86a94cb617ce2cb617c6e3d5ed26a09c2242cb0dd4f42`。
- 边界与判定：RS.3.2为`ready_for_review`。没有发送heartbeat/status/watch，没有更新或删除Worker，
  没有访问Docker/NVML/GPU或启动端口。Worker 16、Cluster 3和两个生产身份文件继续保留。
- 当前停止位置：下一步只允许用户审阅身份恢复结果。接受后，RS.3.3建议使用同一Worker token只发送
  一次`POST /v2/worker-heartbeat`，验证204和Server心跳语义；状态重新计算是否即时发生应按原版
  异步刷新机制解释，不在同一门追加GET。

### 2026-11-13：M8-RS.3.3 Worker heartbeat门冻结

- 用户授权：用户审阅RS.3.2的token身份绑定、原版公开字段对照、`not_ready`原因和下一接口边界后
  明确同意继续。本授权只允许Worker 16发送一次heartbeat。
- 真实实现路径：临时非产品probe只捕获脱敏HTTP元数据；Worker token必须由生产
  `CredentialStore::load`读取，请求必须调用实际Rust `ServerClient::heartbeat`和
  `ReqwestTransport`。probe源码随证据保存并从仓库删除。
- 请求冻结：只发送一次认证`POST http://10.213.80.106:18091/v2/worker-heartbeat`，body为Rust
  Client固定生成的`{}`、`Content-Type: application/json`。不使用registration/management凭据，
  不重试，不发送`me`、status或任何后续GET。
- 通过门：Server返回HTTP 204且响应body为空，Rust `expect_no_content`成功；生产identity/token文件
  执行前后不变，证据不含Worker token。204只证明认证主体已被接受且heartbeat已进入Server处理，
  不宣称Worker state已同步转为ready。
- 原版语义：精确v2.2.3先要求认证主体关联Worker，把Worker ID加入异步
  `heartbeat_flush_buffer`后立即返回204；因此本门不追加查询，也不以数据库刷新时点作为成败条件。
- 失败与停止：非204、非空body、认证或transport失败立即停止且不重试。成功后同样停止；不发送完整
  status/watch，不更新其他Worker字段，不访问Docker/NVML/GPU或启动端口。
- 漂移审计：该门直接验证原版Worker主循环的heartbeat协议，使用生产Rust Client并保持单接口、秘密
  保护和隔离资源边界；没有把异步状态诊断提升为通过条件。结论为aligned。

### 2026-11-13：M8-RS.3.3 Worker heartbeat完成

- 接口作用：验证RS.3.2确认的Worker token能通过生产Rust Client向106提交一次心跳，并满足原版
  Worker主循环所依赖的204空响应契约。
- 请求输入：90服务器在源码HEAD`940dd3d1a5592df634ef5a4cfe73b4ba940bec0e`下，通过实际Rust
  `ServerClient::heartbeat`只发送一次认证
  `POST http://10.213.80.106:18091/v2/worker-heartbeat`。记录到的方法为POST、路径无额外query、body
  精确为`{}`；Worker token由生产`CredentialStore::load`读取，未调用其他接口。
- 实际响应：HTTP 204、无Content-Type、响应body为0字节；Rust `expect_no_content`完整通过。probe
  退出0，stderr为空，没有重试或heartbeat后的GET。
- 原版对照：精确v2.2.3要求认证主体关联Worker，把对应Worker ID加入异步
  `heartbeat_flush_buffer`后返回204。106的认证、请求外形和空响应与原版一致；由于本门刻意不查询
  异步刷新结果，只能证明heartbeat已被Server接受，不能据此宣称Worker已变为ready。
- 只读与秘密审计：`worker-identity.json`和`worker-token`执行前后inode、大小、权限、mtime、链接数
  和owner完全不变；证据目录对Worker token逐值扫描通过，未记录token值或hash。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-heartbeat-20261113T024320Z-4111360`
  为0700，文件均为0600。脱敏heartbeat summary、probe源码、run identity和持久化审计的SHA-256
  依次为`2944ccc5839c2ddcfd677b8b11426798fc02800101caf8dfe63ce8d734ad56ce`、
  `a2218ef7392330d68cc1fd04f64edceb92d6ccd5f90cca7c3606201fb5e93366`、
  `ab95e5da6267b46f27a476f8c0b3fed32fc2a3d6ce0a00ecb759a7781392e125`和
  `2a66edd535e23b113fa86a94cb617ce2cb617c6e3d5ed26a09c2242cb0dd4f42`。
- 边界与判定：RS.3.3为`ready_for_review`。本门没有发送Worker status/watch，没有更新本地身份，
  没有访问Docker/NVML/GPU或启动端口；Server端仅发生原版heartbeat缓冲写入。
- 当前停止位置：下一步只允许用户审阅heartbeat结果。接受后，RS.3.4建议用同一Worker token和实际
  `ServerClient::report_status`发送一次完整但无GPU的`WorkerStatusReport`，验证`POST
  /v2/worker-status`的204契约和关键状态字段；不在同一门追加GET。

### 2026-11-13：M8-RS.3.4完整无GPU Worker status门冻结

- 用户授权：用户以“继续”接受RS.3.3的204空响应、原版异步heartbeat解释和证据结果，并授权进入
  下一接口。本授权只允许Worker 16发送一次完整但无GPU的状态报告。
- 真实实现路径：临时非产品probe只读取冻结JSON、用typed `WorkerStatusReport`反序列化/再序列化并
  捕获脱敏HTTP元数据；Worker token由生产`CredentialStore::load`读取，请求调用实际Rust
  `ServerClient::report_status`和`ReqwestTransport`。probe源码随证据保存后从仓库删除。
- 请求冻结：只发送一次认证`POST http://10.213.80.106:18091/v2/worker-status`。输入基于已接受的
  v2.2.3 `worker-status.request.json`，固定hostname`r760xa`、ifname`eno8403`、IP
  `10.213.80.90`、port`21150`、metrics_port`21151`、proxy_mode`worker`、Server UUID
  `7fa8e157-cc3e-4b10-958a-c338a3a65a7d`；advertise/gateway/machine/state_message和
  system_reserved为空。status完整包含cpu/filesystem/gpu_devices/kernel/memory/os/rpc_servers/swap/
  uptime，其中GPU数组和filesystem为空，其余为空资源fixture的零值或空字符串。
- 输入解释：这是验证完整wire schema和状态入口的隔离协议输入，不是90真实资源采集结果；不得以该
  请求证明NVML、磁盘、CPU或内存采集正确。真实资源采集及两张A100状态在后续专门门验证。
- 通过门：typed请求字段和值与冻结JSON逐项一致，Server返回HTTP 204且body为空，Rust
  `expect_no_content`成功；生产identity/token文件不变，证据不含Worker token。原版Server会将显式
  字段和新的heartbeat_time加入异步`worker_status_flush_buffer`，故本门不追加GET检查刷新时点。
- 失败与停止：encode、认证、transport、非204或非空body任一失败立即停止且不重试。成功后同样
  停止；不发送`me`/heartbeat/watch，不访问Docker/NVML/GPU，不启动端口。
- 漂移审计：该门验证原版Worker主循环的完整状态上报协议，同时明确合成零资源输入的证据边界，未将
  其提升为资源采集结论；单接口、oracle、秘密保护和隔离边界不变。结论为aligned。

### 2026-11-13：M8-RS.3.4完整无GPU Worker status完成

- 接口作用：验证生产Rust Client能把完整`WorkerStatusReport`编码并通过Worker token提交给106，且
  满足原版Worker控制循环依赖的204空响应契约。
- 请求输入：90服务器在源码HEAD`bdf51bdba06a399c7612ee3f4b73f11ba48868f0`下，通过实际Rust
  `ServerClient::report_status`只发送一次认证
  `POST http://10.213.80.106:18091/v2/worker-status`。typed body与冻结JSON完全一致：hostname
  `r760xa`、ifname`eno8403`、IP`10.213.80.90`、port`21150`、metrics_port`21151`、
  proxy_mode`worker`和Server UUID`7fa8e157-cc3e-4b10-958a-c338a3a65a7d`；status的cpu、
  filesystem、gpu_devices、kernel、memory、os、rpc_servers、swap、uptime九个键全部存在，GPU与
  filesystem数组为空。
- 实际响应：HTTP 204、无Content-Type、响应body为0字节；Rust `expect_no_content`完整通过，probe
  退出0且stderr为空。没有重试、后续GET、单独heartbeat或其他接口调用。
- 原版对照：精确v2.2.3验证Worker认证主体后，把请求中显式字段连同新的heartbeat_time写入异步
  `worker_status_flush_buffer`并立即返回204。106的认证、完整请求接收和空响应语义与原版一致；本门
  不以异步数据库刷新时间或后续state值作为成败条件。
- 输入边界：该状态是v2.2.3 fixture派生的合成空资源协议输入，只证明完整wire schema可用；它不证明
  90的真实CPU、内存、磁盘、NVML、两张A100或资源采集实现正确，也不作为后续调度容量证据。
- 只读与秘密审计：`worker-identity.json`和`worker-token`执行前后inode、大小、权限、mtime、链接数
  和owner完全不变；证据目录对Worker token逐值扫描通过，未记录token值或hash。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-status-20261113T025030Z-4140632`
  为0700，文件均为0600。request、脱敏summary、probe源码、run identity和持久化审计的SHA-256
  依次为`d229bd32ed4d64d102d443ed36d5e467e65033081d7a77a83c70bd0f3a0e56ef`、
  `08d09235bda120e0497110f35d5f78f19ab2f92737705807beeac84d87eb1db0`、
  `bd739ad2b8631f0d8255a41bfd1ff515c6756244c270ff4f51577565d1ec8a48`、
  `6e573dffce89f3f6d106aa0b409fd1216c55d49a83dd20d5c18b0646a4fcd6ca`和
  `2a66edd535e23b113fa86a94cb617ce2cb617c6e3d5ed26a09c2242cb0dd4f42`。
- 边界与判定：RS.3.4为`ready_for_review`。Server端仅发生原版状态缓冲写入；没有启动完整Worker、
  watch、Docker、NVML、GPU或监听端口。Worker 16、Cluster 3和生产身份继续保留。
- 当前停止位置：RS.3仍剩重复Worker防护/注册恢复语义。用户接受本门后，RS.3.5建议用Cluster 3
  registration token和持久Server UUID只发送一次恢复式`POST /v2/workers`，在独立恢复目录保存
  返回凭据；必须仍返回Worker 16且Server清单不产生第二条同名/同UUID Worker。为保持单接口粒度，
  本门先验证POST响应身份；重复行清单在后续独立只读门验证。

### 2026-11-13：M8-RS.3.3/3.4补充交付与验收

- 用户指出RS.3.3在界面中缺少单独最终交付。只读复核确认正式heartbeat probe、204空响应、证据、
  秘密扫描、临时文件清理、结果提交`ec13984417d96e326bec4b4e3f91eff4c01c22a7`及90同步均已完成；
  中断只发生在聊天最终总结发送前，未重发heartbeat。
- 用户随后接受补交的RS.3.3说明，并明确表示RS.3.4结果没有问题。RS.3.3和RS.3.4更新为
  `accepted`，继续RS.3.5；既有证据、接口次数和解释边界不变。

### 2026-11-13：M8-RS.3.5A恢复式注册响应门冻结

- 用户授权：用户接受RS.3.3/3.4后明确同意继续。本门只允许用Cluster 3 registration token对
  Worker 16发出一次恢复式注册，不允许追加Worker清单或`me`查询。
- 原版语义：精确v2.2.3按同一Cluster内非空`worker_uuid`查找现有Worker；命中后更新现有行，复用
  已有SYSTEM principal/API key和Worker token，并返回同一ID/name/UUID。Rust生产恢复路径也要求
  这三项身份逐项一致后才持久化响应token。
- 真实实现路径：临时非产品probe使用生产`IdentityRecordStore`从主data dir读取身份，并在初始完全
  不存在的独立恢复目录原子发布同一identity；使用生产`CredentialStore`读取Cluster registration
  token和当前Worker token，调用实际`ServerClient::register`，再用生产`CredentialStore`把响应token
  原子发布到恢复目录并重新读取。probe源码随证据保存后从仓库删除。
- 请求冻结：只发送一次`POST http://10.213.80.106:18091/v2/workers`。完整`WorkerCreate`沿用RS.3.1
  空资源输入，但name和worker_uuid强制来自持久身份，即`rust-rs3-worker-90-20261113`和
  `7fa8e157-cc3e-4b10-958a-c338a3a65a7d`；hostname`r760xa`、IP`10.213.80.90`、ifname
  `eno8403`、port`21150`、metrics_port`21151`、version`v2.2.3`、空GPU、labels仅
  `implementation=rust`、cluster_id为空并由注册主体推导Cluster 3。
- 通过门：HTTP 200；typed响应必须为ID 16、精确name和相同Server UUID，cluster_id为3，返回token
  非空并与当前生产Worker token相同；恢复目录的identity/token能由生产Store重读并匹配。主data dir
  两个身份文件元数据不变。成功后仅逐文件unlink恢复目录中的两个已知文件并逐级rmdir，不留额外
  token副本；失败则不重试、不清理恢复目录，以保存唯一可用的新凭据和诊断锚点。
- 秘密与证据：token值/hash不得进入聊天、Git、参数或证据；证据逐值扫描Cluster registration
  token、当前Worker token和响应token。只输出响应身份、token等值布尔值、文件元数据和哈希。
- 停止边界：本门不调用version、Worker list、`me`、heartbeat/status/watch，不访问Docker/NVML/GPU
  或启动端口。POST通过仍只能证明响应复用了Worker 16；“Server中恰好一条匹配记录”留到RS.3.5B
  独立只读清单门。
- 漂移审计：该门直接覆盖RS.3冻结的身份恢复/重复Worker防护，使用原版UUID匹配和Rust生产Store，
  不放宽身份等值或合并后续清单验证。结论为aligned。

### 2026-11-13：M8-RS.3.5A恢复式注册响应完成

- 接口作用：模拟“持久identity存在但Worker token缺失”的崩溃恢复窗口，验证Cluster 3注册凭据和
  Server UUID能重新取得Worker 16的现有身份与凭据，而不是创建新Worker或轮换token。
- 请求输入：90服务器在源码HEAD`d76b3332a3fd57826ad9bad043bfdb8d79325ddf`下，通过实际Rust
  `ServerClient::register`只发送一次
  `POST http://10.213.80.106:18091/v2/workers`。完整请求固定name
  `rust-rs3-worker-90-20261113`、Server UUID`7fa8e157-cc3e-4b10-958a-c338a3a65a7d`、Cluster 3
  注册主体、节点地址/21150/21151端口、v2.2.3版本、空GPU和`implementation=rust`；没有其他HTTP。
- 实际响应：HTTP 200、`content-type=application/json`、body 1611字节；typed响应仍为ID 16、同名、
  cluster_id 3、同一Server UUID和v2.2.3，worker_config不存在。返回Worker token非空且与RS.3.1
  生产token完全相同；即时state为`ready`，这是恢复式注册更新后的计算结果，不证明持续在线。
- 生产Store验证：主identity由生产`IdentityRecordStore`加载；独立恢复目录先以生产Store原子发布
  identity，收到响应后再以生产`CredentialStore`发布token，二者重读均与主身份/响应一致。主data
  dir两个文件元数据完全不变。成功审计后只对恢复目录两个已知0600文件逐项unlink并逐级rmdir，未
  留额外token副本。
- 原版对照：精确v2.2.3以同Cluster内非空UUID命中现有Worker，更新同一行并复用已有SYSTEM
  principal/API key；Rust生产恢复路径要求响应ID/name/UUID完全一致。106本门同时满足同ID、同name、
  同UUID、同token和同Cluster，恢复响应语义与原版一致。
- 秘密审计：Cluster registration token、主Worker token和恢复token对证据目录的逐值扫描均通过，
  没有记录秘密值或hash；probe stderr为空，恢复目录已不存在。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-recovery-20261113T030212Z-5246`
  为0700，文件均为0600。request、脱敏summary、probe源码、run identity和持久化审计的SHA-256
  依次为`0b44c8124d253d512ac8d0fa0e481771f2f2f01e1344b2d58726b4fc10a40fa2`、
  `a7941bdf1aa8c95ae5c71a03b7f25852ea090a2a9b9a6b4819755ffb13610c95`、
  `1b25cea0ad33271401835c50aa3eb28ce3e519119aa44f78279da07dbd36ec9d`、
  `15e3879c19d54961dc393dc75395847ec95893eb204f382a1daf5825cc57b732`和
  `a4475d9d86efa86ce6b3996ae137b95c0719411efbc9c49984e7b24489ab0d4f`。
- 边界与判定：RS.3.5A为`ready_for_review`。本门证明POST响应复用了Worker 16，但没有查询Server
  清单，不能单凭响应排除额外残留行；没有启动完整Worker、Docker、NVML、GPU或监听端口。
- 当前停止位置：用户接受后，RS.3.5B只发送一次认证Worker清单GET，以精确name和cluster_id统计
  匹配项；必须恰好一项且ID为16。该只读门通过后RS.3可完成，随后再单独讨论/授权RS.4宿主机统一
  `worker run`空载联调。

### 2026-11-13：M8-RS.3.5B重复Worker只读清单门冻结

- 用户授权：用户审阅RS.3.5A的同ID/name/UUID/token恢复响应、生产Store和秘密清理结果后明确同意
  继续；RS.3.5A更新为`accepted`。本门只允许一次认证Worker清单GET，不再注册或修改资源。
- 查询与凭据：使用生产Rust `ServerClient::list_workers_by_name`和106专用短期0600 management密钥，
  只发送一次
  `GET http://10.213.80.106:18091/v2/workers?page=-1&name=rust-rs3-worker-90-20261113`，无body、无重试、
  无后续GET。不得使用Cluster registration token或Worker token。
- 原版语义：精确v2.2.3把非空`name`放入exact `fields`，只有`search`才是模糊过滤；同时Worker创建
  对名称执行全局冲突检查。`WorkerPublic`按规范不公开UUID，因此本门以精确name结果数、ID和
  cluster_id验证重复行，UUID复用继续由RS.3.5A typed注册响应证明。
- 通过门：HTTP 200且typed `Paginated<WorkerPublic>`的items恰好一项、pagination.total为1；唯一项
  name精确一致、ID 16、cluster_id 3、labels仅`implementation=rust`、version`v2.2.3`，公开对象
  不含token/secret/password字段。state只作观察，不作为空载在线结论。
- 秘密与证据：management密钥由生产`CredentialStore::load`读取，值/hash不得进入参数、聊天、Git
  或证据；逐值证据扫描必须通过，密钥文件元数据执行前后不变。
- 失败与停止：认证、decode、响应数量、pagination或身份不一致立即停止且不重试。成功后同样停止，
  不调用`me`/heartbeat/status/watch，不删除Worker/Cluster/凭据，不访问Docker/NVML/GPU或启动端口。
- 阶段判定：本门通过并经用户审阅后，RS.3的注册、`me`、heartbeat/status、凭据恢复和重复Worker
  防护全部完成；进入RS.4宿主机统一`worker run`前必须另行讨论运行时长、maintenance、真实资源、
  端口、readiness、full sync/watch和安全停止方案。
- 漂移审计：该门只补齐RS.3.5A刻意拆出的只读唯一性证明，沿用原版精确过滤和短期管理凭据，不把
  公开列表缺少UUID误判为缺陷，也不提前启动RS.4。结论为aligned。

### 2026-11-13：M8-RS.3.5B发现Worker name过滤差异

- 接口作用：用精确name过滤确认RS.3.5A恢复注册后Server中只有一条对应Worker记录；本门只读，
  不修改Worker或凭据。
- 请求输入：90服务器在源码HEAD`033b9eded7fd1f40cb1991c08ec0d50610716f91`下，通过实际Rust
  `ServerClient::list_workers_by_name`只发送一次认证
  `GET http://10.213.80.106:18091/v2/workers?page=-1&name=rust-rs3-worker-90-20261113`，无body，
  使用106专用短期management密钥；没有重试或后续HTTP。
- 实际响应：认证和typed `Paginated<WorkerPublic>`解码成功，但返回`items.len=4`、
  `pagination.total=4`，未满足冻结的1项门；probe按约定退出1，summary为空，stderr只含
  `expected one Worker, got items=4 total=4`。结合RS.2.4创建测试Worker前总数为3，本次4项与当前全部
  可见Worker数量一致，推断106没有应用显式name过滤。
- 原版对照与归因：精确v2.2.3 `_build_worker_list_filters`把非空name放入exact `fields`，只有search
  才进入fuzzy过滤；Rust Client也通过固定实现生成了`page=-1&name=...`。因此差异归属106 Rust
  Server Worker list过滤实现，不应由Rust Worker删除query或迁就错误语义。
- 结论边界：本次响应没有落盘原始四项，只在内存完成typed decode后因数量失败退出；因此不能由本次
  证据离线计算四项中的同名/同Cluster数量。`4`不能解释为已经发现四个重复Worker，也不能把
  RS.3.5A的同ID/name/UUID/token响应判为无效。RS.3唯一性证明尚未完成。
- 证据与安全：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-uniqueness-20261113T031045Z-48093`
  为0700，文件均为0600。probe源码、stderr、run identity和runner的SHA-256依次为
  `49165e3831e21351efe1a8466fdda49b86b5e0ab3335d6965427124decbfb31a`、
  `5926bf0e2816996d9a27b8160449b41672eff5a060392d036e03e9a83f173965`、
  `eac82e19630570e591fb6a5db5b719b2995e7db3eb027133c34db43d67adc571`和
  `5f3ec547ab4d03b671dce086ff95dc4231fe030780ed5a81ac44a132cd05e8ef`；management密钥文件元数据
  正常且逐值证据扫描通过。
- 边界与判定：RS.3.5B为`ready_for_review_with_confirmed_server_difference`，不是通过或accepted。
  本门没有再次注册、更新、删除或启动Worker，也未访问Docker/NVML/GPU。
- 当前停止位置：下一步建议RS.3.5C只发送一次有效的
  `GET /v2/workers?page=-1`，用同一management密钥和typed Rust Client取得完整可见清单后，在内存
  以name+cluster_id精确计数；必须恰好一项且ID为16。该门可补齐重复Worker防护证据，但106忽略
  name过滤的差异仍须保留到RS.7修复/复测，不能因fallback而关闭。

### 2026-11-13：Rust Server联调模型部署pending插入诊断

- 现象与输入：宿主机Rust Worker以名称`jiaxingHaoyuNB`、Worker API端口20150、metrics端口
  20151、真实双A100资源和独立`liantiao`数据目录接入106，Server恢复持久身份Worker 15。CLI创建
  Model 5 `demo-qwen25-05b-new2`，固定本地Qwen2.5-0.5B-Instruct路径、Runner digest、GPU0、TP=1、
  max length 2048、GPU memory utilization 0.5、dtype auto和eager，并等待ModelInstance 8。
- Server权威状态：认证GET确认Instance 8持续为`pending`，`worker_id`、`worker_name`和`worker_ip`
  均为空，`gpu_indexes=[]`，状态消息为`No suitable workers`及`no ready worker with available GPU`。
  因此Server没有完成调度，实例从未进入Rust Worker只接管的`scheduled`状态。
- Worker与资源排除项：Worker 15为`ready`、非maintenance、非unreachable，Cluster 1与Model/Instance
  的Cluster 1一致，心跳持续更新；Worker `/healthz`和`/readyz`均为200，models、model_instances和
  model_files三条watch全部连接且重连计数为0。Server保存的GPU0为A100 80 GiB、used=0，宿主
  `nvidia-smi`同样为空闲；GPU资源wire与v2.2.3冻结fixture一致。现场没有为Instance 8创建容器。
- 直接冲突：Model 5的`worker_selector`要求`worker-name=jiaxingHaoyuNB`，GPU selector要求
  `jiaxingHaoyuNB:cuda:0`；但Server保存的Worker 15 labels只有`implementation=rust`，缺少
  `worker-name`。原v2.2.3 `LabelMatchingFilter`会严格剔除缺少该标签的Worker，且原Python Worker
  注册时主动发送该内建标签，原Python Server创建Worker时还会以最终名称强制写入该标签。
- 归因：故障发生在Server调度阶段而非Worker容器运行阶段；协议偏差同时存在于双方。Rust Worker
  `WorkerProfile::registration_request`只发送`implementation=rust`，未对齐原Python Worker内建
  `worker-name`标签；106 Rust Server注册实现也没有像原Server那样补齐最终`worker-name`。任一侧
  单独补齐可解除当前selector冲突，但为保持与原版一致且覆盖Server重命名场景，双方都应修复并各自
  增加回归测试。当前结论不把106的概括性状态消息解释为GPU采集失败。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs-deploy-pending-20261113T072736Z-1160864`
  为0700，五个JSON文件均为0600，management密钥逐值扫描无命中。Instance 8、Worker 15、全量
  instances、models和model-files响应SHA-256依次为
  `80af59d29426466c95e9eb5b4f61a855abd624d6fef337a77e6ca5925d1082e3`、
  `2316e5f071d9d260b9ea5ad3fda020e3c8c08361768a9952c3f40b68f275e16b`、
  `3d639d3e5219db4aaa716683bc508d9f178135ed11ba76394350e01cde931b18`、
  `ccc9b4a1cfe981ec9967380799ed5777a93dc9c1f2b8460c1280242e5d259643`和
  `5a45236cda21fb6d83e3913ad72c769ca56bb39f77839765b2593acd4641e8e7`。
- 边界与停止：本诊断只执行健康、metrics、Docker/GPU现场和Server GET；没有更新Worker标签、重启
  Worker、重新部署/删除模型、创建/停止容器或占用GPU。修复方案与现有Instance 8的安全复测步骤须经
  用户确认后另行实施，RS.3.5C在此期间保持暂停。

### 2026-11-13：Rust Worker内建worker-name注册标签修复

- 目的与范围：用户接受pending根因诊断后，先修复本项目可控的Rust Worker新注册wire，不混入106
  Server实现、现存Worker 15数据修复、Worker重启或Instance 8复测。兼容权威继续为原GPUStack
  v2.2.3，未修改身份恢复、状态机、readiness、watch、Managed runtime或容器契约。
- 实现：`WorkerProfile::registration_request`保留`implementation=rust`，并从同一冻结
  `worker_name`配置生成内建`worker-name=<name>`标签。既有资源/readiness单测更新为同时断言
  `implementation=rust`和`worker-name=rust-worker`，未加入与逻辑无关的注释或重构。
- 原版对照：原Python Worker在注册时通过`_ensure_builtin_labels`发送`worker-name`；CLI
  `model deploy --worker`生成相同键的worker selector。修复后新Worker注册请求可直接满足原版严格
  `LabelMatchingFilter`，不再依赖Server补偿才能匹配显式Worker选择。
- 验证：90服务器在提交`2737515153c26006d67245d64b712dd0a902b0f9`上使用Rust 1.99.1和
  `--locked --offline`执行。精确目标单测实际运行1项并通过；完整workspace共237项测试全部通过，
  rustfmt check、全workspace/all-targets Clippy `-D warnings`和locked/offline build通过。
  `run.rs` SHA-256为`28ff79fa6f97568833c8370ec1af1111540cf1f1d7ac0f72a8b69d1ab0ec5e92`。
- 限制与归因：已持久identity和Worker token的正常启动走`IdentityBootstrap::restore`，只调用`me`
  验证身份，不重新发送`WorkerCreate`。因此当前运行中的Worker 15不会因源码修复自动获得标签，
  Instance 8也不能据此记为恢复；106仍需按原Server行为在注册端强制写入最终`worker-name`，以覆盖
  Server重命名和非规范客户端。
- 状态与下一步：Rust Worker产品修复为`ready_for_review`。下一步须单独冻结现有Worker 15的最小
  标签修复和复测方案；任何106 PUT、重新注册、重启Worker、重新调度、容器或GPU操作均未由本次离线
  实现授权。RS.3.5C继续暂停。

### 2026-11-13：Worker 15标签修复与Model 5真实闭环

- 授权与边界：用户审阅离线修复后同意更新106上的Worker 15，并允许既有目标模型在GPU0继续部署。
  操作只允许保留Worker名称、原标签和maintenance后增加
  `worker-name=jiaxingHaoyuNB`，不停止Worker/Python Worker、不操作GPU1、不创建第二个验证模型。
- 前置门变化：首次只读快照发现Instance 8已返回404，Model 5在15:33:56+08被外部更新为
  `replicas=0`；因此原Instance 8门在任何写入前安全停止。随后只对Worker 15执行一次完整
  `PUT /v2/workers/15`，请求保留name、`implementation=rust`和disabled maintenance并增加规范
  worker-name；HTTP 200和即时GET均确认标签正确，且当时没有Model 5实例、容器或GPU0占用。
- 并发状态与复现：之后Model 5又被外部更新为`replicas=1`并生成Instance 10，但一次观察发现Worker
  标签再次只剩`implementation=rust`，Instance 10仍pending。该标签消失的写入来源无法由现有证据
  归因；不能把它记为Worker周期status覆盖，因为受控第二次同值PUT后的41轮轮询跨越多次heartbeat，
  标签始终保持。第二次PUT后状态按时间线从07:55:57Z pending、07:56:00Z scheduled、07:56:03Z
  initializing、07:56:06Z starting推进到07:57:25Z running，worker_id=15且gpu_indexes固定为`[0]`。
- 运行时结果：最终Worker 15为ready、非maintenance且保留两项标签；Model 5
  `demo-qwen25-05b-new2`为replicas=1、ready_replicas=1；Instance 10
  `demo-qwen25-05b-new2-t6pmk`为running、Worker IP`10.213.80.90`、端口40001。唯一owned容器
  `gpustack-rs-managed-10`使用固定Runner digest和GPU0 UUID
  `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3`，vLLM命令保持本地Qwen2.5-0.5B路径、TP=1、
  max length 2048、memory utilization 0.5、dtype auto和eager。
- 推理闭环：实际Rust CLI经106 Server执行chat completion成功，Worker 20150受保护代理使用
  Worker token和`X-GPUStack-Model-Instance: model-5-10.static`直连同样返回HTTP 200；两条路径的
  model均为`demo-qwen25-05b-new2`、finish_reason为stop、内容为`OK.`、总token数37。
- 独立Server差异：Rust CLI `model status`调用
  `GET /v2/model-instances?page=-1&model_id=5`时同时收到Model 4的Instance 9和Model 5的Instance 10，
  说明106与先前name过滤相同，未应用该有效`model_id`过滤。Instance 10的精确GET及推理闭环不受
  影响；该差异保留给RS.7，不阻断本次模型部署结论。
- 资源与安全：GPU0最终使用约41,575 MiB；GPU1先前约41 GiB的外部任务在实验期间自行结束，最终为
  4 MiB，本项目未停止或调度GPU1任务。management、Worker和registration三类token逐值扫描证据
  均无命中，21个证据文件均为0600。受保护证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs-worker15-label-repair-20261113T075247Z-1262023`，
  `sha256sums.txt`自身SHA-256为
  `b6dbfe575af4cc5da3fa3b596f7f1f5bf5d4de7baeffe5a252a0146b5d659192`。
- 判定与停止：缺少`worker-name`是本次pending的直接阻断条件；标签修复后同一Model选择器完成
  Server调度、Rust Worker状态机、Docker/vLLM、GPU0和双路径推理闭环，结果为`ready_for_review`。
  模型按用户原始部署意图保持running，没有执行清理。106注册端仍应补齐最终Worker名称标签，Rust
  Worker产品修复则保证新注册请求主动携带该标签；RS.3.5C继续暂停到用户审阅本结果。

### 2026-11-13：M8-RS.3.5C重复Worker本地精确计数完成

- 目的与接口：补齐RS.3.5A恢复式注册后的重复Worker防护证明。实际协议请求为一次认证
  `GET /v2/workers?page=-1`，取得management主体可见的完整typed `Paginated<WorkerPublic>`后，
  只在Rust进程内按`name == rust-rs3-worker-90-20261113 && cluster_id == 3`精确过滤；必须恰好一项
  且ID为16。本门不再依赖106已确认有缺陷的`name` query过滤。
- 产品修正：提交`bf457505e9ffa237d36701c4f0fb5a5493f4af0e`为生产`ServerClient`新增无过滤
  `list_workers`；提交`bc7ef1ad`把CLI名称解析改为完整列表上的本地精确匹配；提交`3e8db039`在同一
  typed响应中加入非目标Worker回归，并锁定请求不携带`name`参数。不存在、歧义和数字ID解析语义
  保持不变，`list_workers_by_name`仍保留给原版兼容场景。
- 尝试边界：第一次CLI调用在HTTP前因直接混用Worker runtime配置被本地参数门以退出码10拒绝，
  未访问106。第二次通过临时非活动Context成功执行一次完整列表GET并唯一解析到ID 16，但CLI安全
  投影没有`cluster_id`，因此只证明名称唯一性，未提升为正式通过；临时Context随后删除。两个尝试
  目录均已收紧为0700/0600，且管理密钥逐值扫描无命中。
- 正式响应：在源码HEAD`d164f070`上构建的临时审计程序直接复用生产
  `ReqwestTransport`、`load_context_token`和`ServerClient::list_workers`，只发送一次上述GET。
  106返回`items.len=4`、`pagination.total=4`；本地name+cluster精确匹配数为1，结果为
  `id=16`、`cluster_id=3`、目标名称、`implementation=rust`、`maintenance=null`和
  `worker_version=v2.2.3`。审计程序退出0，正式判定为PASS；临时源码已复制进证据后从产品树删除。
- 证据与安全：正式证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs3-worker-uniqueness-formal-20261113T082016Z`
  为0700，九个文件均为0600，清单内八项哈希独立复核全部通过，`SHA256SUMS`自身SHA-256为
  `23358d7cffeca7089701c5d935360b204778bd464ca609f862ddb7a8d685b394`。证据未包含管理密钥，临时
  Context不存在。后置只读快照显示GPU0空闲、GPU1约41,575 MiB；本门未创建、启动、停止或删除
  容器，也未改变Worker、模型、GPU或Server资源。
- 最终质量门：临时审计源码删除后的产品HEAD
  `ba312ee17e84121c6cb51ed6173f8d3e41621a04`通过rustfmt、全workspace/all-targets Clippy
  `-D warnings`、完整workspace locked/offline测试和locked/offline构建；90工作树与GitHub同步。
- 结论与已知差异：RS.3.5C为`ready_for_review`，重复Worker防护证据已经闭合。106忽略
  `name`过滤的差异仍归属Rust Server并保留到RS.7修复/复测；本地fallback只保证当前Rust CLI在
  该差异下仍能正确解析，不把Server偏差标记为已修复。用户接受本结果后，RS.3可标记为
  `accepted`，下一步只讨论并冻结RS.4宿主机统一`worker run`联调，不自动授权新的HTTP写入、服务
  停止或GPU操作。

### 2026-11-13：M8-RS.3验收

- 用户验收：用户审阅RS.3.5C的完整Worker清单请求、name+cluster本地精确计数、Worker 16唯一
  结果、产品兼容修正、质量门和受保护证据后确认没有问题。RS.3.5C及RS.3整体更新为`accepted`。
- 完成范围：RS.3已经在隔离Cluster 3中完成唯一Worker注册、Worker token身份恢复、heartbeat、
  完整无GPUstatus、缺失token场景的恢复式注册和重复Worker防护；没有把RS.2.9的ModelFile过滤、
  Worker name过滤或model_id过滤差异错误提升为兼容通过。
- 漂移审计：验收只推进既有状态，不修改原GPUStack v2.2.3兼容权威、单功能门粒度、秘密保护或
  资源隔离规则。106已知过滤差异继续归属Rust Server并保留到RS.7。结论为aligned。
- 当前停止位置：RS.4尚未冻结或执行。下一步只允许讨论并冻结宿主机统一`worker run`空载联调的
  Worker身份、端口、maintenance、运行时长、full sync/watch、readiness、停止方法和证据门；本次
  验收不授权启动Worker、发送新的控制面写入、操作现有模型/容器/GPU或停止任何服务。

### 2026-11-13：M8-RS.4.0宿主机统一Worker只读预检门冻结

- 用户决定：用户接受RS.4按“只读预检、安全运行边界、统一Worker启动、空载稳定性、优雅停止与
  事后审计”顺序推进，并明确同意先执行RS.4.0。本门只授权只读检查，不授权后续maintenance写入
  或Worker启动。
- 固定身份：目标继续使用Cluster 3、Worker ID 16、名称`rust-rs3-worker-90-20261113`、Server
  `http://10.213.80.106:18091/`、宿主机`r760xa/10.213.80.90/eno8403`和端口21150/21151。生产身份
  目录固定为`/home/wujiaxing2/.local/state/gpustack-rust-worker/m8rs3/managed`，Cluster注册凭据固定
  为`/home/wujiaxing2/.config/gpustack-rust/m8rs3-cluster-3-registration-token`；不得输出任何token值。
- 允许动作：核对本地、GitHub和90源码HEAD/工作树及Rust工具链；只读检查身份/凭据文件元数据和
  非秘密字段；检查目标端口/进程、Docker socket、现有容器和GPU快照；读取106 health/version、
  完整Worker/Model/ModelInstance/ModelFile清单后在本地按Cluster 3或Worker 16过滤。由于106已确认
  忽略部分过滤query，任何Server端过滤响应都不能代替本地精确计数。
- 通过门：三方Git同步且90工作树干净；身份和两个凭据文件均为0600、单链接、普通文件且owner正确；
  持久identity精确指向Worker 16/Cluster 3/权威UUID；21150/21151无监听且没有目标Worker进程；106
  health/version正确且完整清单中目标Worker恰好一项；Cluster 3不存在Model/ModelInstance，Worker
  16不存在ModelFile；Docker socket可读写访问但不调用生命周期操作；现有Python Worker、Worker 15
  和其他任务保持在线。GPU活动只记录，不作为空载Worker预检失败门，因为RS.4不部署模型或取得GPU
  排他权。
- 证据门：所有原始响应和现场快照进入90服务器唯一0700证据目录，文件0600；管理、registration和
  persisted Worker token逐值扫描不得命中；只输出安全摘要、文件元数据、哈希和本地过滤计数。
- 停止条件：任一身份、资源、端口、清单、服务或秘密门失败即以`STOP`结束，且不重试写操作。通过后
  同样停止并提交`ready_for_review`结果；不得顺带启用maintenance、创建日志目录、启动Worker、访问
  Worker本地端点或进入RS.4.1。
- 漂移审计：该门只为RS.4真实启动确认可归因基线，沿用原v2.2.3权威、隔离Cluster、单功能门和既有
  身份；GPU活动降为只观测符合空载阶段范围，不放宽后续RS.6 GPU0排他门。结论为aligned。

### 2026-11-13：M8-RS.4.0只读预检attempt 1因Server版本漂移停止

- 执行与结果：90服务器在冻结HEAD`a6600ba1b92324ccee0406f00e867a458f31fa06`执行只读attempt 1。
  本地/GitHub/90源码同步且工作树干净，Rust 1.99.1、四个身份/凭据文件、持久Worker 16身份、预留
  日志路径、21150/21151空闲、无目标进程、Docker socket、双GPU枚举、Python Server/Worker、106
  health及全部认证清单读取均通过。
- 资源基线：完整清单本地过滤确认Worker 16在Cluster 3恰好一项，Worker 15恰好一项；Cluster 3的
  Model、ModelInstance和Worker 16 ModelFile均为0。Worker 16保持`not_ready`、maintenance为空、
  最后heartbeat为既有历史值；GPU0空闲，GPU1约使用41,575 MiB。没有启动Worker、创建日志目录、
  更新maintenance或执行容器/GPU生命周期操作。
- harness诊断：attempt脚本错误地以`127.0.0.1:20150/20151`检查Worker 15，三个curl返回000；已有
  `ss`证据和补充只读检查确认进程PID 1113114实际绑定冻结Worker IP
  `10.213.80.90:20150/20151`，health、ready和metrics均为200，106 heartbeat新鲜且状态ready。
  因此该项是预检地址输入错误，不是Worker 15或产品故障；后续脚本必须使用冻结Worker IP。
- 实际阻断：106 `/version`仍返回`version=v2.2.3`、`implementation=rust`和
  `build_version=0.1.0`，但`git_commit`已从此前目标`1cfcbbf`变化为`b51893c`。该外部Server源码
  身份漂移尚未获得用户确认，不能在观察结果后静默改写冻结输入；attempt固定为非评分`STOP`，不以
  其他门通过覆盖版本阻断。
- 证据与安全：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs4-preflight-20261113T085040Z`为0700，
  文件均为0600，清单复核通过，三个token逐值扫描无命中；`SHA256SUMS`自身SHA-256为
  `a4e717bf803c313eb4f7c3b6c878e760d896ac967dbec7fdb6c39eff3ec26d97`。补充post-audit只访问Worker
  15的正确本地地址，没有重复106请求或外部写入。
- 当前停止位置：RS.4.0未通过。下一步必须由用户确认是否把106 commit`b51893c`冻结为RS.4目标，
  并把Worker 15健康地址纠正为`10.213.80.90`；确认后先更新门，再运行全新只读attempt 2。不得直接
  进入RS.4.1、maintenance写入或Worker启动。

### 2026-11-13：M8-RS目标Server版本门修订

- 用户决定：用户认为后续注册和联调不应硬性要求106的Git commit等于旧值，只需校验协议版本号；
  经讨论后确认采用该规则，并同意据此重跑RS.4.0 attempt 2。
- 修订规则：目标Server硬门固定为`version=v2.2.3`和`implementation=rust`，Worker注册请求的
  `worker_version`固定为`v2.2.3`。106实际`git_commit`和`build_version`只作为证据记录，不因阶段
  间commit变化自动失败；但同一正式attempt开始与结束读取的commit必须一致，运行中变化则该attempt
  因无法归因而停止或作废。
- 权威边界：原GPUStack commit`1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`仍是接口、状态机和行为
  oracle，不要求Rust Server报告同一commit。版本门修订不放宽注册身份、认证、完整PUT、过滤、状态
  所有权、readiness或推理结果验证；任何实际wire差异仍按原版归因并记录。
- 历史处理：attempt 1保留为旧规则下的非评分`STOP`，不追溯改判。其Worker 15检查地址错误也保留
  为harness诊断；attempt 2固定使用`10.213.80.90:20150/20151`。
- 漂移审计：该修改适应持续开发的Rust Server，同时用单次运行commit稳定门保持结果可归因；不改变
  RS.4空载范围或后续RS.6 GPU排他条件。结论为`intentional_change_accepted`。
- 当前停止位置：下一步只允许在本修订形成的新治理HEAD上运行全新RS.4.0只读attempt 2；通过后先
  交付用户审阅，不自动启用maintenance或启动Worker。

### 2026-11-13：M8-RS.4.0只读预检attempt 2完成

- 执行输入：90服务器在修订后的冻结HEAD`def54ab411993bb32ed908cde0aee82ad5110878`执行全新
  只读attempt 2；Worker 15健康检查使用其真实绑定IP`10.213.80.90`，目标Worker仍为Cluster 3的
  ID 16和21150/21151端口。没有复用attempt 1的Server响应或资源结论。
- 源码与身份：本地/GitHub/90源码同步且90工作树干净，Rust 1.99.1正确；identity、persisted
  Worker token、Cluster registration token和management key均为0600普通单链接文件，identity精确
  为Worker 16、目标名称和权威UUID。预留RS.4日志目录未占用，目标端口无监听且无目标进程。
- 服务与资源：Python Server、Python Worker及metrics均为200；Worker 15的health、ready和metrics
  均为200，106清单中其heartbeat新鲜、状态ready。Docker socket和只读容器清单正常；GPU0空闲，
  GPU1约使用41,575 MiB，仅记录不作为空载门失败条件。
- Server与清单：attempt开始和结束的`/version`均为`v2.2.3`、`implementation=rust`、commit
  `b51893c`，满足协议版本门和单次运行commit稳定门。完整清单在本地过滤确认Worker 16恰好一项、
  Worker 15恰好一项、Cluster 3的Model/ModelInstance均为0且Worker 16的ModelFile为0；Worker 16
  保持历史`not_ready`且maintenance为空，符合尚未启动的基线。
- harness边界：全部功能门已写出PASS、结果文件没有STOP且最后一行为`preflight=PASS`，证据和首版
  manifest生成后，SSH管道传输的临时脚本尾部返回分支被截断，Bash报告`unexpected end of file`并使
  外层退出1。随后只对既有文件执行独立离线post-audit，没有重发任何HTTP；前后commit、全部计数、
  本地服务状态、权限、哈希和秘密扫描均复核通过。因此功能预检为PASS，包装器退出记为
  `NON_SCORING_FAILURE`，不提升为产品或Server问题。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs4-preflight-attempt2-20261113T090054Z`
  为0700，文件均为0600，三个token逐值扫描无命中，最终`SHA256SUMS`自身SHA-256为
  `cf3bc02097aa624fadaacadac80157ef7ff0ee58ef974f9b8422e236c078c283`。
- 判定与停止：RS.4.0为`ready_for_review`。本门没有创建日志目录、启用maintenance、启动Worker、
  写入106、操作容器或分配GPU。用户接受后才能冻结RS.4.1的maintenance安全边界；不得直接启动
  Worker或进入RS.4.2。

### 2026-11-13：Worker统一Server版本兼容门实现完成

- 用户最终决定：把先前`version + implementation`的目标Server门进一步收敛为只校验`version`。
  该决定是Worker产品级统一规则，不只针对RS.4或106联调；目标版本固定为`v2.2.3`，注册请求中的
  `worker_version`保持`v2.2.3`。
- 统一入口：`IdentityBootstrap::establish`在首次注册、持久身份恢复和缺失Worker token后的恢复式
  注册分支之前只调用一次`GET /version`并执行版本比较。`v2.3.0`等不支持版本在任何注册写入和本地
  identity/token落盘前fail closed；`v2.2.3`即使没有`git_commit`，或commit、implementation、
  build version不同，也允许继续。
- 诊断信息：bootstrap把实际`ServerVersion`连同Worker identity交给统一运行编排。最终
  `WorkerSummary`报告Server真实version和实际commit；响应没有commit时稳定显示`unknown`，不再把
  原版commit伪装成当前Server身份。Worker自身`GET /version`的`server_baseline`及同源OpenAPI只公开
  唯一兼容条件`version`。
- 测试：新增版本唯一判定回归，覆盖不同commit、缺失commit和错误版本；新增bootstrap错误版本在
  注册前停止且不落盘回归，并更新身份恢复、首次注册、Worker version端点及静态OpenAPI漂移测试。
  90服务器在HEAD`5f62ac4b7e89bbadee6ad42dfbf718c3a6e2bdcf`上通过rustfmt、全workspace/all-targets
  Clippy `-D warnings`、完整workspace locked/offline测试和locked/offline构建。实际测试共239项通过，
  0项失败。
- 提交链：产品逻辑提交`eed47a79`、格式提交`0e11e3b6`、注册版本常量修正`72486576`和OpenAPI
  artifact同步`5f62ac4b`已推送GitHub并同步90工作树。变更未新增依赖、未访问106、未启动Worker、
  未写Server、未操作Docker/GPU，也未改变RS.4.0 attempt 2的历史判定。
- 状态与停止：统一版本门实现为`ready_for_review`。RS.4.0仍为`ready_for_review`；用户接受本实现和
  既有预检结果前，不进入RS.4.1 maintenance讨论或任何真实Worker启动。

### 2026-11-13：Worker版本门与M8-RS.4.0验收

- 用户验收：用户审阅只校验`version=v2.2.3`的统一产品实现、首次注册/持久恢复/恢复式注册三条路径、
  错误版本在写Server和本地落盘前停止、实际Server诊断字段传递、OpenAPI契约同步、239项完整测试
  以及本地/GitHub/90三方同步状态后确认没有问题。
- 状态更新：统一版本兼容门实现由`ready_for_review`更新为`accepted`；RS.4.0只读预检attempt 2也由
  `ready_for_review`更新为`accepted`。attempt 1的旧规则STOP、包装器非评分失败和历史原始证据均
  保持原判，不追溯改写。
- 漂移审计：最终产品行为与D277一致；原GPUStack v2.2.3仍是协议和状态机oracle，只有运行时兼容
  硬门收敛为版本号。验收过程中没有发送HTTP、启动Worker、创建日志目录、写maintenance、调用
  Docker/NVML或使用GPU，结论为aligned。
- 当前停止位置：下一步只允许讨论并冻结RS.4.1的maintenance安全边界、写入对象、前后快照、回滚和
  停止条件。该验收本身不授权更新106、启动宿主机Worker或进入RS.4.2。

### 2026-11-13：M8-RS.4.1 maintenance安全屏障方案冻结

- 目的：在统一`worker run`开始上报真实资源和ready状态前，为Cluster 3的Worker 16建立明确的
  Server调度隔离；`not_ready`历史状态不代替长期maintenance屏障。
- 固定目标：唯一写入对象为Worker ID 16、name`rust-rs3-worker-90-20261113`、Cluster 3。写入前
  重新确认该身份唯一、21150/21151空闲、无目标进程、Cluster 3无Model/ModelInstance且Worker 16无
  ModelFile；Python Worker、Worker 15和其他任务保持在线，GPU活动只记录。
- 请求契约：只发送一次完整`PUT /v2/workers/16`。请求从即时Worker快照生成，原样保留name和全部
  labels，只将maintenance设为`enabled=true`，message固定为
  `M8-RS.4 empty-run safety barrier`。本门不补写缺失的`worker-name`标签，避免把独立兼容问题混入
  maintenance验证。
- 通过门：响应和随后GET均保持ID、Cluster、name及labels不变，maintenance精确启用；隔离资源仍为
  零，现有服务、进程、端口、容器和GPU workload无新增。本阶段成功后保留maintenance，供RS.4.2
  启动Worker时继续作为安全屏障。
- 失败与回滚：超时或响应不明确时先GET判定实际状态，禁止盲重试；身份、name或labels发生并发变化
  即停止。已经生效的maintenance默认保留；仅在能证明本次写入所有权且恢复不会覆盖并发修改时才
  允许恢复写入前maintenance。证据继续使用唯一0700目录、0600文件和secret逐值无命中门。
- 漂移审计：该方案服务于RS.4空载联调，不改变v2.2.3 oracle、Worker 16身份、现有服务或后续GPU
  排他规则；将maintenance写入与Worker启动分开授权，结论为aligned。
- 状态与停止：RS.4.1为`frozen_not_executed`。本次用户确认只冻结方案，不授权真实PUT、启动Worker、
  停止Python Worker、调用Docker/NVML或进入RS.4.2；下一步须单独取得RS.4.1执行授权。

### 2026-11-13：M8-RS.4.1 maintenance安全屏障正式执行

- 授权与输入：用户在冻结方案和精确执行边界后确认执行。90服务器源码HEAD固定为
  `8276e95830fb62b6308c2644e6e4380fef927a26`；目标固定为106 Server、Cluster 3、Worker ID 16、
  name`rust-rs3-worker-90-20261113`。复用受保护106 management密钥，不输出或记录token值。
- 写前门：Worker 16在完整清单中精确匹配1项且maintenance为空；Cluster 3的Model和ModelInstance
  均为0，Worker 16的ModelFile为0；21150/21151无监听且无目标进程。Python Server、Python Worker、
  metrics以及既有Worker 15本地health/metrics均健康。没有停止服务或调用生命周期操作。
- 接口作用与请求：`PUT /v2/workers/16`用于完整更新指定Worker的管理字段。本次只发送一次，请求为
  `name=rust-rs3-worker-90-20261113`、原样保留的labels
  `{"implementation":"rust"}`以及maintenance
  `{"enabled":true,"message":"M8-RS.4 empty-run safety barrier"}`；没有补写`worker-name`或改变其他
  Server资源。
- 实际响应：curl退出0、HTTP 200。响应保持ID 16、Cluster 3、name、labels、worker version和
  `unreachable=false`，并立即返回目标maintenance；该响应中的派生state仍为历史`not_ready`。随后
  独立GET在`2026-11-13T14:32:40.879536Z`确认Server控制器已把state和state message收敛为
  `maintenance`及固定message，期间没有第二次PUT或Worker heartbeat。
- 事后门：完整清单本地过滤仍为Worker精确1项、Cluster 3 Model/ModelInstance各0、Worker 16
  ModelFile 0；name和labels前后排序比较一致，目标端口继续空闲且目标进程不存在。Python Server、
  Python Worker、metrics和既有Worker 15端点继续健康；没有启动Rust Worker、创建容器或GPU workload。
- 证据与安全：证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs4-maintenance-formal`为0700，共43个
  0600普通文件、无symlink；management、Cluster registration和persisted Worker三类token逐值扫描
  均无命中。`SHA256SUMS`自身SHA-256为
  `bfec60171b994fce7c06a7a6b437edbb2b736bdfe250662b14498d39cb67a716`，清单复核通过。
- 判定与停止：RS.4.1正式结果为`ready_for_review`，maintenance按D279保留启用。用户接受前不讨论或
  执行RS.4.2，不启动Worker、不关闭maintenance，也不停止Python Worker或操作Docker/GPU。

### 2026-11-13：M8-RS.4.1验收

- 用户验收：用户审阅RS.4.1唯一完整PUT、实际请求与响应、Server异步state收敛、完整字段保留、
  隔离资源零计数、现有服务连续性及43个受保护证据文件后确认没有问题。
- 状态更新：RS.4.1由`ready_for_review`更新为`accepted`。Worker 16继续保持
  `maintenance.enabled=true`和固定message，未执行恢复写入。
- 当前停止位置：下一步只允许讨论并冻结RS.4.2统一`worker run`空载启动的源码/二进制身份、命令
  参数、运行时长、health/metrics/readiness、full sync/watch、heartbeat、优雅停止、证据和失败回滚。
  本次验收不授权启动Worker、关闭maintenance、停止Python Worker或操作Docker/GPU。

### 2026-11-13：M8-RS.4.2统一Worker空载运行方案冻结

- 固定入口与身份：只使用普通生产`worker run`，不恢复任何阶段模式。目标继续为106、Cluster 3、
  Worker 16、`rust-rs3-worker-90-20261113`、`r760xa/10.213.80.90/eno8403`和21150/21151；token、
  data、log、model root和Docker socket路径按RS.4既有约束固定。
- 构建门：执行前在同步且干净的冻结HEAD上用Rust 1.99.1、`Cargo.lock`及offline依赖运行完整质量门并
  重新构建精确debug二进制，记录内嵌commit、binary/Cargo.lock SHA-256。若内嵌commit不匹配则停止，
  只允许清理该package构建产物后重建，不能使用PATH中的未知旧二进制。
- 前置门：Worker 16须唯一、maintenance及message精确保持；Cluster 3 Model/ModelInstance和Worker
  16 ModelFile仍为0；目标端口/进程不存在，现有Python Server/Worker和Worker 15端点健康。GPU仅
  观测，不以空闲为门；Worker生产runtime会连接Docker socket并查询daemon，但不得调用容器生命周期。
- 运行门：固定约130秒，覆盖至少四轮heartbeat/status、初始和多轮周期full sync、两个watch idle
  边界和多轮资源刷新。本地health、version、token auth、无凭据401、metrics及最终`readyz=200`通过；
  metrics的ready/heartbeat/status和三类watch均为1。Server侧须保持同一Worker、maintenance、
  `unreachable=false`，heartbeat前进并上报两张A100及metrics port 21151。
- 空载与本地写边界：desired Model/ModelInstance/ModelFile始终为0，文件和runtime reconciliation均
  不得发生，Docker容器集合不得变化。允许首次创建`lab/lab.lock`、`managed/managed.lock`、空
  `managed/manifests`、空`managed/cache`和`m8rs4/logs/serve`；不得出现manifest、实例cache或模型日志。
- 停止与失败：到时只向精确PID发送SIGINT，15秒内退出0并输出identity persisted、三类desired为0、
  全部reconciliation为0、heartbeat/status/full-sync/watch成功且reconnect为0的JSON总结。任何门失败
  先停止精确PID，必要时才升级同一PID信号；maintenance保持，不删除身份/数据、不操作现有容器/GPU，
  不自动重试。
- 标签边界：Worker 16历史标签仍只有`implementation=rust`。RS.4.2不依赖调度且不得顺带补写
  `worker-name`；进入后续模型调度前另设小门处理。
- 漂移审计：统一生产入口、既有隔离身份、v2.2.3权威和空载非GPU目标均未改变；显式披露Docker
  daemon只读初始化及预期私有目录写入，结论为aligned。
- 状态与停止：RS.4.2为`frozen_not_executed`。本次确认只冻结方案，不授权构建、启动Worker、停止
  Python Worker、关闭maintenance或执行Docker/GPU生命周期；下一步须取得单独正式执行授权。

### 2026-11-13：M8-RS.4.2 formal attempt 1发现跨Cluster可见性差异

- 构建与前置门：90服务器在冻结HEAD
  `5f00536b29a6319b7381269b876c537051be0252`上通过rustfmt、全workspace/all-targets Clippy
  `-D warnings`、239项locked/offline测试及locked/offline构建。二进制内嵌commit`5f00536b29a6`，
  SHA-256为`77791d07e4c7439abe3ba7d0160be438f61175669783f38e9185df87bb0ca0c2`；Cargo.lock
  SHA-256为`3573ec9493671ebe67590500f841e0b7cbe1625241eb95250f36741d9f2e6599`。Worker 16
  maintenance、零隔离资源、端口/进程、现有服务、Docker socket和预留runtime路径门全部通过。
- 运行事实：普通生产`worker run`从`2026-11-13T22:50:30+08:00`运行至22:52:40，共130秒；事件
  依次为listening、persisted identity 16、running with 2 GPUs和SIGINT stopping。首次现场观测中
  health/ready/metrics/token-auth均为200，无凭据config为401，Server state保持maintenance、
  unreachable=false、两张A100、三类watch连接且Docker容器集合不变。
- 成功能力：timeout守护发送SIGINT后进程退出0；总结中Server version v2.2.3/commit b51893c、
  identity persisted、heartbeat/status/full sync/watch均true、reconnect 0，ModelInstance和ModelFile
  desired均0，文件/runtime reconciliation及所有启动/运行/错误/删除/失败计数均0。端口关闭、进程
  消失、容器集合不变，manifests/cache/serve logs为空；只留下允许的0700目录和0600锁文件。
- 冻结门失败：同一总结的`desired_models=5`不满足空Cluster期望。独立Worker token GET复现106返回
  Model ID 1～5，全部`cluster_id=1`，而Worker 16属于Cluster 3且management完整清单确认Cluster 3
  Model为0。相同主体还看到Worker 13～15的4个ModelFile；Rust Worker本地worker_id二次过滤使
  desired ModelFile仍为0。ModelInstance响应为0，因此没有触发任何Managed动作。
- oracle与归因：原GPUStack v2.2.3固定commit中的`cluster_scoped_system`、
  `tenant_list_conditions`、Model watch filter和ModelFile visibility filter要求Cluster绑定SYSTEM主体
  只看到本Cluster或`cluster_id=NULL`资源。106未应用该隔离，属于Rust Server的数据可见性缺口；
  Rust Worker的Instance/File所有权防线工作正常，不增加迁就分支，也不把无副作用等同于协议通过。
- 清理与证据：Worker 16继续保持固定maintenance，Cluster 3 Model/ModelInstance和Worker 16
  ModelFile均为0；Python Server/Worker和Worker 15端点健康，未操作GPU任务。证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs4-empty-run-formal-attempt1`为0700，
  共62个0600普通文件，三类token逐值扫描无命中；`SHA256SUMS`自身SHA-256为
  `f3d7e75223fc724ffe9cf7b2d2c305d2f013830e3ba4afd7bce1bc8dadb74273`。
- 判定与停止：formal attempt 1为`FAIL/unexpected_desired_models`，cleanup为PASS，不能更新为
  `ready_for_review`或accepted。下一步须先由用户审阅归因，再推动106按原版修复Model和ModelFile的
  Cluster SYSTEM list/watch隔离；修复部署并通过只读复测后，RS.4.2需要新的正式执行授权和全新证据
  目录。不得自动重跑、关闭maintenance或进入RS.4.3/RS.5。

### 2026-11-14：Rust Server跨Cluster可见性缺陷完成脱敏转交记录

- 目标：把RS.4.2 formal attempt 1已经确认的Server差异整理为可直接交给Rust Server开发者的
  独立问题报告，不改变失败判定、测试范围或现场状态。
- 产物：新增`rust/docs/rust-server-cross-cluster-visibility-issue.md`，记录环境与身份、前置条件、
  三个只读请求、实际越界资源、130秒Worker表现、原始v2.2.3 list/watch语义、疑似排查位置、建议
  修复范围、回归用例和修复后复测顺序。
- 安全边界：报告只使用`<WORKER_16_SYSTEM_TOKEN>`占位符和脱敏资源摘要，不包含真实Cluster、
  Worker、operator或API key值；正式证据继续只保存在90服务器0700目录中。
- 治理判定：本次是对D283既有证据的转交整理，没有新增实验变量，也没有把失败attempt提升为
  通过，漂移审计结论为aligned。
- 当前停止位置：等待Rust Server修复并部署；修复后先执行三个只读list范围复测，再单独验证watch。
  未获得新授权前不得重跑RS.4.2、关闭Worker 16 maintenance或进入RS.5。

### 2026-11-15：M8-RS.4差异暂存并允许继续RS.5

- 用户裁决：Rust Server开发者尚未完成修复；用户要求记录并暂时跳过该Bug，继续后续任务，修复
  完成后再通知本项目复测。
- 状态解释：RS.4.2 formal attempt 1继续保持`FAIL/unexpected_desired_models`，D283的问题归因、
  证据和脱敏转交报告均不变。RS.4阶段只更新为
  `complete_with_open_server_difference`，不称为`accepted`或完全兼容。
- 临时推进边界：RS.5只能逐门操作管理主体精确创建在Cluster 3且显式绑定Worker 16的唯一资源；
  不得使用Worker Token返回的其他Cluster Model或其他Worker ModelFile构造写请求。Worker 16继续
  保持maintenance，本地ModelInstance/ModelFile所有权检查保持fail-closed，每门前后核对资源归属、
  容器集合和reconciliation计数。
- 最终门：该Bug继续阻断RS.7最终兼容验收。收到Rust Server修复通知后，必须先复测Model和
  ModelFile list，再分别复测watch，最后用新证据目录重跑RS.4.2；旧失败attempt不得重分类。
- 漂移审计：用户显式授权改变“修复后才能进入RS.5”的顺序门；兼容oracle、失败结论、资源归属、
  maintenance和最终验收标准未改变。结论为intentional change accepted。
- 当前停止位置：允许进入RS.5的第一个单一功能门。下一步先执行只读RS.5.0基线复核并冻结唯一
  测试资源命名与写入边界；该裁决本身不授权创建、更新或删除Server资源，也不授权启动Worker、
  操作Docker或使用GPU。

### 2026-11-15：M8-RS.5.0只读基线复核完成

- 目的与范围：在不创建、更新或删除106资源，不启动目标Worker且不操作Docker/GPU的条件下，复核
  进入RS.5隔离资源阶段所需的Server身份、Worker 16安全屏障、资源空集、预留名称、端口、现有服务
  和宿主机工作负载。
- Server与源码：90工作树位于干净治理HEAD
  `53a4714c41be1955367e60b87f6ce5304cbf69e8`；106的health/version、Worker、Model、ModelInstance和
  ModelFile六个GET均为HTTP 200。106仍为`version=v2.2.3`和`implementation=rust`，诊断commit已从
  上次的`b51893c`更新为`fba334c`，build version仍为`0.1.0`。版本硬门满足；commit变化只作为本门
  外部身份记录，后续正式写入须绑定当前即时身份。
- 隔离身份：Worker ID 16以name`rust-rs3-worker-90-20261113`、cluster_id 3精确唯一，state为
  `maintenance`、unreachable=false，maintenance message仍为`M8-RS.4 empty-run safety barrier`，
  labels和worker_version未变。
- 资源与名称：Cluster 3 Model为0，Worker 16 ModelInstance为0，经本地`worker_id==16`过滤后的
  ModelFile为0；建议的唯一Model名称`rust-rs5-scope-90-20261115`未占用。已知Server差异仍可复现：
  `GET /v2/model-files?page=-1&worker_id=16`原始响应仍返回4条其他Worker资源，本门未将其用于任何
  后续请求。
- 宿主机隔离：21150/21151空闲。另有用户此前手工启动的`jiaxingHaoyuNB`进程PID 1113114，自
  2026-11-13运行并监听20150/20151；它不属于RS.5，后续不得停止、重启、读取其秘密或复用其目录。
  Python Server、Worker health和metrics均为200；现有5个容器只做快照，未发生变化。
- GPU观察：GPU0和GPU1均为A100 80GB，现场快照均为0 MiB显存和0%利用率。本门不把空闲状态视为
  后续GPU授权；RS.5仍以非推理控制面验证为目标。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-baseline-20261115T120335Z`
  为0700，文件为0600；management key、Cluster registration token、Worker token逐值扫描及通用
  凭据模式扫描全部通过。`SHA256SUMS`自身SHA-256为
  `5f9e4f4d509558244fc6181b358442ad956e864de2d6ed41a5ef431bd1a34055`，全量校验通过。
- 判定：RS.5.0为`ready_for_review`。只读前置门通过且D284临时推进约束未被违反；Server commit变化
  与独立20150 Worker均已显式纳入控制变量，不需要操作它们。
- 当前停止位置：下一步建议冻结RS.5.1“唯一停止态Model创建”门：只在Cluster 3创建一个
  `replicas=0`的Model，不启动Worker、不创建ModelInstance/ModelFile、不触发调度或GPU；请求不明确
  时只GET判定且禁止盲重试。该写入尚未授权，必须先向用户说明完整请求字段、保留/清理策略和停止条件。

### 2026-11-15：M8-RS.5.1唯一停止态Model创建方案冻结

- 用户授权：用户审阅RS.5.0结果以及“Cluster 3唯一停止态Model、replicas 0、无Worker/Instance/File/
  Docker/GPU动作”的下一步说明后明确表示没有问题，授权执行该单一Model创建门。
- 唯一请求：管理主体只发送一次`POST /v2/models`。body固定name
  `rust-rs5-scope-90-20261115`、description`M8-RS.5 isolated stopped model; no scheduling`、
  source`local_path`、local_path
  `/home/wujiaxing2/flowscale-system-validation/models/Qwen2.5-0.5B-Instruct`、replicas 0、
  placement`spread`、cluster_id 3、backend`vLLM`、固定Runner digest、restart_on_error false、
  distributed inference false、worker selector只含Worker 16名称、gpu_selector null，以及固定TP=1、
  max len 2048、memory utilization 0.5、dtype auto、enforce eager参数。
- 通过门：请求前重新通过RS.5.0最小基线；POST只接受200/201且响应含精确name、cluster_id 3、
  replicas 0、ready_replicas 0和正ID。独立管理GET及Worker SYSTEM GET必须各有唯一精确目标，目标
  ModelInstance为0、Worker 16 ModelFile为0、21150/21151为空、目标Worker未启动、容器/GPU不变。
- 不明确与失败处理：curl连接或响应不明确时只按精确name GET，禁止第二次POST。若资源已经存在但
  字段或后置门失败，保留该资源、记录ID并停止，不自动删除。
- 漂移审计：本门服务于RS.5资源范围和状态所有权验证；D284已知Server差异、v2.2.3 oracle、
  maintenance、独立20150 Worker以及非GPU边界均未改变。结论为aligned。
- 当前停止位置：RS.5.1为`authorized_pending_execution`。下一步只允许在包含D285的干净治理HEAD
  上建立全新证据目录，执行上述一次POST及只读后置审计。

### 2026-11-15：M8-RS.5.1唯一停止态Model创建完成

- 冻结身份与前置门：90服务器在干净且三方同步的治理HEAD
  `515c1d774f482ddb83734b352c33c9e6ce684c53`执行。106仍为v2.2.3、commit`fba334c`；Worker 16
  精确唯一、Cluster 3、maintenance且reachable，目标名称和Cluster 3资源为空，Qwen2.5-0.5B本地
  目录存在，21150/21151空闲，目标Worker进程为0，现有服务健康。独立`jiaxingHaoyuNB` PID 1113114
  和20150/20151只做前后快照。
- 接口作用：`POST /v2/models`创建Server托管Model定义。本门用replicas 0证明Rust Server可创建并
  保存Cluster 3停止态资源，而不进入scheduler、ModelInstance、ModelFile、Runner或GPU路径。
- 请求输入：只发送一次认证POST；body为name`rust-rs5-scope-90-20261115`、cluster_id 3、
  replicas 0、source`local_path`及固定Qwen路径、backend`vLLM`、固定Runner digest、Worker 16名称
  selector、gpu_selector null、restart_on_error false、distributed inference false，以及TP=1、max len
  2048、GPU memory utilization 0.5、dtype auto和enforce eager参数。未启用curl重试或重定向。
- 实际响应：curl退出0、HTTP 200、JSON有效；Server创建Model ID 6。响应精确返回name、cluster_id 3、
  replicas 0、ready_replicas 0、local_path、vLLM、固定image、Worker selector、gpu_selector null、
  restart_on_error false和distributed inference false。
- 后置范围：管理完整清单中目标name和ID均唯一；`GET /v2/models/6`字段一致。Worker SYSTEM Token
  也恰好看到一次Model 6，但其完整Model列表总数为6，另外5条仍是已记录的跨Cluster Server差异，
  未用于任何写请求。Model 6的ModelInstance为0，Worker 16归属ModelFile为0；已知错误的原始
  ModelFile查询仍返回4条其他Worker资源。
- 副作用审计：Worker 16继续maintenance，目标进程0且21150/21151空闲；Docker前后快照完全一致，
  两张A100前后均为0 MiB、0%，独立PID 1113114及其命令完全一致。Python Server/Worker/metrics健康。
  本门未启动Worker、未创建容器、未执行reconciliation，也未使用GPU。
- 执行器诊断：PowerShell经SSH标准输入在两个脚本的最后追加了CR-only行，分别在唯一POST完成后产生
  `exit: 0\r: numeric argument required`，在全部后置结果和哈希完成后产生`$'\r': command not found`。
  这是请求完成后的非评分harness换行问题；POST transport文件明确curl exit 0/HTTP 200，未发送第二次
  POST，独立GET和全量后置审计均通过。该输出保留但不改变wire或资源结论。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-stopped-model-create-20261115T121906Z`
  为0700，全部文件0600；management key、Cluster registration token、Worker token逐值扫描和通用
  模式扫描全部通过，临时header/checksum文件均已删除。`SHA256SUMS`自身SHA-256为
  `39de0fa890b4381921c15835cc5c08987c9ef33002849d271d2cf39105ae5dfe`，逐文件校验通过。
- 判定与保留：RS.5.1为`ready_for_review`，Model 6按D285保留为唯一RS.5测试资源，不自动删除。
- 当前停止位置：用户接受后，建议RS.5.2只验证Model有效watch：先用Worker 16 Token建立watch，再对
  Model 6发送一次完整PUT，仅改变description且保持replicas 0和所有调度字段，要求收到该ID的UPDATED
  事件并证明无Instance/File/Docker/GPU副作用。该下一门尚未授权。

### 2026-11-15：M8-RS.5.2 Model完整PUT与UPDATED watch方案冻结

- 用户授权：用户审阅RS.5.1接口、请求、HTTP 200/Model 6响应、范围与副作用审计后明确表示没有
  问题，同意执行“Worker watch加一次完整PUT description更新”的下一门。
- watch输入：Worker 16 SYSTEM Token只建立一次
  `GET /v2/models?watch=true`，`Accept: text/event-stream`，无body；收到初始type=1回放且精确包含
  Model 6后才允许PUT。其他Cluster初始事件按D284已知差异记录，不作为写入输入。
- PUT输入：管理主体只发送一次`PUT /v2/models/6`。请求从即时GET响应按Rust Server ModelsCreate
  可写字段白名单构造；只把description设为`M8-RS.5 watch update verified; still stopped`，其余
  Cluster 3、replicas 0、source/local path、vLLM参数、Worker selector、gpu_selector null、restart和
  distributed字段保持。
- oracle细节：原v2.2.3 `update_model`会在非Custom backend且现存image/run command时把
  `image_name`、`run_command`置null；这两字段单独记录，不纳入普通字段保留失败。其他归属、调度和
  停止态字段必须精确保留。
- 通过门：PUT HTTP 200且独立GET为新description；同一watch恰好一个type=2、ID 6事件且data字段
  与GET一致。Model 6 Instance为0、Worker 16 File为0、maintenance/端口/进程/容器/GPU和独立
  PID 1113114不变。结果不明确时只GET，不发送第二次PUT，也不回滚或删除Model。
- 漂移审计：目标仍为RS.5有效工作流wire与字段所有权，单一停止态Model、D284隔离、v2.2.3 oracle
  和非GPU边界均未改变；结论为aligned。
- 当前停止位置：RS.5.2为`authorized_pending_execution`。下一步只允许在包含D286的干净治理HEAD
  上建立全新证据，执行一次watch、一次PUT及只读后置审计。

### 2026-11-15：M8-RS.5.2发现Model PUT忽略description

- 冻结身份与预检：90在干净且三方同步的HEAD
  `c021b19689c9563aa446a1f058d600d2c2f79ffb`执行；106仍为v2.2.3 commit`fba334c`。Model 6
  description为创建值，Cluster 3、replicas 0、零Instance/File、Worker 16 maintenance、目标进程/
  端口为空及Docker/GPU/独立PID基线全部通过。完整PUT的硬字段与即时快照完全一致。
- watch请求：Worker 16 Token建立一次`GET /v2/models?watch=true`，HTTP 200和SSE headers正确；
  初始回放精确包含一次Model 6 type=1事件。其他5个Cluster 1初始事件属于D284已知Server差异。
- PUT请求：管理主体只发送一次`PUT /v2/models/6`，curl退出0、HTTP 200；请求description为
  `M8-RS.5 watch update verified; still stopped`，其余可写字段来自白名单完整即时快照。没有重试。
- 错误表现：PUT响应仍返回旧description`M8-RS.5 isolated stopped model; no scheduling`；独立GET
  同样为旧值。watch收到恰好一条Model 6 type=2事件，但data.description仍为旧值且
  `changed_fields={}`；只有`updated_at`从12:19:37.519531Z推进到12:54:14.491985Z。Server接受请求、
  更新时间戳并发布空UPDATED事件，却没有应用description。
- oracle与归因：原v2.2.3 `update_model(ModelUpdate)`通过ModelService持久化请求提供的可写字段并
  返回提交后Model；因此问题归属Rust Server的PUT DTO/字段映射或update实现，不是Rust Worker、Token、
  watch解析或请求丢失。当前OpenAPI的PUT requestBody还引用不存在的`ModelCreate`，实际schema名为
  `ModelsCreate`，作为独立文档差异一并记录。
- 字段与副作用：Cluster、replicas、source/path、backend参数、selectors等硬字段全部保持；Rust
  Server也保留了image_name，而原版非Custom update会把image/run command置null，该次级差异单独
  记录。Model 6仍无Instance，Worker 16 File为0且maintenance不变；Docker、双GPU、端口、目标进程
  和独立PID 1113114前后完全一致。
- 证据：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-model-watch-update-20261115T125249Z`
  为0700、文件0600；三种凭据逐值和通用模式扫描通过，无临时header、checksum或curl残留。
  `SHA256SUMS`自身SHA-256为
  `cc28aa021b59c3a2fbfd76cc6ddc8b7019434badaa1be71adb6bac194212d9af`，全量校验通过。
- 判定：RS.5.2为`FAIL/update_ignored_description`、副作用审计PASS。Model 6保留原description和停止态，
  未重试、未回滚、未删除。独立缺陷报告为
  `rust/docs/rust-server-model-update-ignored-fields-issue.md`。
- 当前停止位置：需要用户审阅并决定该差异是等待Rust Server修复后复测，还是像D284一样记录为
  RS.7前必须闭环的已知差异并继续下一个隔离资源门；在裁决前不发送新的Server写请求。

### 2026-11-15：M8-RS.5.2差异暂存与RS.5.3方案冻结

- 用户裁决：用户接受RS.5.2的单次PUT、HTTP 200但字段未应用、空UPDATED事件、问题归因及零副作用
  审计，同意按D284相同策略记录并暂时跳过；该门保持失败，Rust Server修复和回归仍为RS.7硬门。
- 原版与106契约：原v2.2.3存在`POST /v2/model-instances`及完整ModelInstanceCreate；106当前
  OpenAPI的`/v2/model-instances`只列GET，虽提供`ModelInstancesCreate` schema和单资源GET/PUT/
  DELETE。OpenAPI缺失先记录为文档观察，运行时须由一次真实合法POST判定。
- 唯一请求：管理主体只发送一次`POST /v2/model-instances`，body固定name
  `rust-rs5-instance-90-20261115`、source/local path、state pending、model_id 6/model name、cluster_id
  3、worker_id 16及Worker name/IP/ifname/advertise address、backend vLLM；port/pid null，ports、
  gpu_indexes和gpu_addresses为空，distributed/draft/LoRA字段为空。
- 安全语义：Rust Worker只为自身`state=scheduled`实例执行初始化；pending实例不会触发端口分配或
  runtime。目标Worker保持停止和maintenance，本门也不启动它。Model 6继续replicas 0。
- 通过与失败门：HTTP 200/201且正ID、字段精确一致；管理和Worker Token列表各唯一命中，Model/File/
  maintenance/进程/端口/容器/GPU不变。若运行时404/405或其他错误，记录Server差异并停止；连接结果
  不明确时只按精确name GET，禁止第二次POST，不改数据库、不扩容Model。
- 漂移审计：RS.5隔离资源、原版接口权威、D284/D287待修差异和非GPU边界均未改变；OpenAPI缺失是
  已披露输入差异，真实POST为冻结判定方法。结论为aligned。
- 当前停止位置：RS.5.3为`authorized_pending_execution`。下一步只允许在包含D287-D288的干净治理
  HEAD上建立全新证据，执行一次POST及只读后置审计。

### 2026-11-15：M8-RS.5.3确认ModelInstance创建接口缺失

- 冻结输入：本地、GitHub和90在治理HEAD
  `2fca247fcb858a372117b9c0df56e97a1f27aa35`一致，90工作树干净；106前后均为`v2.2.3`、commit
  `fba334c`、implementation rust、build 0.1.0。management key、Worker 16 Token和Cluster 3
  registration token均为0600普通单链接文件。
- 前置门：Worker 16精确为Cluster 3的`rust-rs3-worker-90-20261113`并处于maintenance；Model 6精确
  为Cluster 3的`rust-rs5-scope-90-20261115`且replicas 0。目标实例名未占用，Model 6、Worker 16
  的Instance均为0，Worker 16 ModelFile为0；目标进程/21150/21151为0。用户独立Worker PID 1113114
  在线且不在操作范围内，Docker与两张A100为空载基线。
- 接口作用：原版`POST /v2/model-instances`创建Model副本控制面记录，携带Model/Cluster/Worker、
  source/backend、端口、GPU、分布式拓扑和状态；Rust Worker只消费Server分配，不负责该路由。
- 唯一请求：管理主体只发送一次POST，创建`rust-rs5-instance-90-20261115`；固定Model 6、Cluster 3、
  Worker 16、本地Qwen2.5-0.5B路径和vLLM，state pending，port/pid null，ports、GPU indexes/
  addresses为空，distributed/draft/LoRA字段为空。全部字段均存在于106的`ModelInstancesCreate`。
- 实际响应：curl退出0、HTTP 405、响应体为空，且没有重试。106 OpenAPI同样只为集合路径列GET，
  虽有Create schema和单资源GET/PUT/DELETE；结合运行结果判定不是单纯文档漏项，而是POST路由缺失。
- 后置结果：管理主体和Worker 16 SYSTEM主体目标实例计数均为0；Model 6 Instance、Worker 16
  Instance/ModelFile仍为0。Server commit稳定，Model 6 replicas 0和Worker 16 maintenance保持；目标
  进程/端口仍为0，PID 1113114仍在线，Docker身份集合与GPU快照不变。
- 证据：
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-pending-instance-create-20261115T131358Z`
  为0700、文件均0600；三类token逐值扫描和通用凭据扫描PASS，`SHA256SUMS`自身SHA-256为
  `28996677671f4b46c6e4dab89203f19a29e4701edc27ea02f55928d3903d1e17`。
- 判定：RS.5.3为`FAIL/missing_model_instance_create`，问题归属Rust Server，副作用审计PASS。未发送
  第二次POST，未通过数据库、Model扩容或其他Cluster资源绕过。详细报告为
  `rust/docs/rust-server-model-instance-create-missing-issue.md`。
- 漂移审计：执行严格遵守D288的单次请求和停止门，v2.2.3 oracle、D284隔离、maintenance及非GPU
  边界未改变；失败证据没有提升为通过。结论为aligned。
- 当前停止位置：RS.5.3为`ready_for_review`。ModelInstance依赖的watch/完整PUT链暂不能继续；用户
  审阅后决定等待Rust Server修复并复测，或把本差异暂存为RS.7硬门后转向不依赖该创建路由的下一门。

### 2026-11-15：M8-RS.5.3验收与RS.5.4真实部署前半链冻结

- 用户裁决：用户确认理解成功模型部署与直接ModelInstance POST属于两条链路，同意继续。D289保持
  Rust Server缺陷和RS.7硬门，不因正常部署曾成功而改判，也不等待该路由修复才验证真实主链。
- 链路依据：Rust CLI `model deploy`精确解析Worker后调用`POST /v2/models`；只有`--wait`才预先建立
  ModelInstance watch。原Server ModelController的`sync_replicas`根据Model replicas构造
  `ModelInstanceCreate`并直接调用内部service持久化，不经过外部`POST /v2/model-instances`。
- 资源选择：Model 6继续保持Cluster 3、replicas 0和原description，保存RS.5.1/5.2证据。新增唯一
  `rust-rs5-server-driven-qwen25-05b-gpu0`，固定replicas 1、Worker 16名称selector、GPU0 selector、
  本地Qwen2.5-0.5B、Runner digest、TP=1、max length 2048、memory utilization 0.5、dtype auto、
  eager和禁止跨Worker分布式推理。新增第二Model是避免已知有问题PUT的受控范围扩展。
- Context与调用：创建本地非active Context `m8rs-rs5-control`，引用既有106 management key；用户当前
  active Context保持不变。当前HEAD二进制需用Rust 1.99.1 locked/offline重建后，只执行一次不带
  `--wait`的CLI deploy；不明确时只按精确name GET，禁止重试POST。
- 安全门：只读复核确认106仍为v2.2.3 commit `fba334c`；Worker 16为Cluster 3 maintenance，labels
  只有`implementation=rust`，目标进程/21150/21151为0；Model 6 replicas 0，Worker 16 Instance/File
  均为0，预留Model名未占用，两张GPU为空闲。缺少`worker-name`标签与maintenance共同阻止调度，但
  本门只以Server内部创建pending实例为目标，不在本门修复标签。
- 通过门：CLI Model响应和独立GET字段正确，60秒内新Model恰好一个pending Instance；实例不得进入
  scheduled，worker/port/GPU assignment为空，Worker 16 ModelFile、进程、端口、容器和GPU不变。
  成功资源保留；失败也不自动删除或重试。
- 漂移审计：正常部署主链属于RS.5/RS.6既定目标；新增隔离Model是用户接受的有意变化，未修改v2.2.3
  oracle、已知失败、Worker状态所有权、maintenance或GPU边界。结论为`intentional_change_accepted`。
- 当前停止位置：RS.5.4为`authorized_pending_execution`。下一步只允许在包含D290的干净治理HEAD上
  建立新证据、创建非active Context、执行一次CLI deploy并做60秒只读后审；不得启动Worker或修改
  maintenance/labels。

### 2026-11-15：M8-RS.5.4 Server驱动pending实例生成通过

- 源码与二进制：本地、GitHub和90冻结HEAD为
  `29deb51605b14d080bb230cf62f7466d99454ebf`，90工作树干净；Rust 1.99.1 locked/offline重建的
  `gpustack-rs`报告commit `29deb51605b1`，SHA-256为
  `b7ac2d18ce17ae405744ccc37293d23dec728c43a6bbede8601cab901cb6ad9d`。
- 非评分attempt 1：受保护目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-server-driven-instance-20261115T134010Z`
  在宿主机隔离检查处停止。原因是harness启用`pipefail`后把`pgrep`的“零匹配”退出1在进入`wc`
  前当作失败；该结果本应是安全门通过。停止发生在Context add与Model deploy之前，复核Context和
  目标Model均为0，`model_post_sent=false`，因此只记`NON_SCORING_FAILURE`。其`SHA256SUMS`自身
  SHA-256为`80edab55cfae13911495465d2da449bb47a3fad74c72d7daf40152654207b98d`。
- attempt 2准备：全新0700证据目录中重新验证HEAD、二进制、三类0600凭据、Server v2.2.3 commit
  `fba334c`、Worker 16 Cluster 3 maintenance、Model 6 replicas 0、目标名称未占用、Worker 16
  Instance/File为0、进程/21150/21151为0和双GPU空闲。新增非active Context
  `m8rs-rs5-control`仅引用既有management key；用户active Context前后均为`liantiao-demo-new`。
- 接口作用与输入：CLI `model deploy`先本地精确解析Worker，然后只调用一次`POST /v2/models`；不
  调用缺失的ModelInstance POST。本次无`--wait`，Model名
  `rust-rs5-server-driven-qwen25-05b-gpu0`，Worker 16、GPU0、本地Qwen2.5-0.5B、固定Runner digest、
  TP=1、max length 2048、memory utilization 0.5、dtype auto、eager和禁止跨Worker分布式推理。
- Model响应：CLI退出0，返回Model ID 7、Cluster 3、replicas 1、ready replicas 0、完整本地路径、
  vLLM、Runner、`worker-name=rust-rs3-worker-90-20261113` selector、唯一GPU ID
  `rust-rs3-worker-90-20261113:cuda:0`和全部冻结backend parameters；没有重试POST。
- Server内部实例：第一次与第二次轮询为0，约5秒后的第三次轮询精确出现Instance ID 14、名称
  `rust-rs5-server-driven-qwen25-05b-gpu0-hr0a0`、Cluster 3、Model 7、state pending。状态消息为
  `No suitable workers / no ready worker with available GPU`；worker identity、port和GPU assignment
  均为空。该资源由Server controller内部生成，证明正常部署链不依赖外部Instance POST。
- 可见性与副作用：管理主体和Worker 16 SYSTEM主体各精确看到一个目标Instance；Worker 16
  ModelFile仍为0。Model 6保持replicas 0，Worker 16保持maintenance，目标进程/端口为0，用户独立
  PID 1113114仍在线，Docker身份集合不变，两张A100前后均为0 MiB/0%。Server commit稳定。
- 正式判定：RS.5.4为`PASS/server_created_pending_instance`，model、instance、isolation三门和Worker
  可见性全部通过。正式证据目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-server-driven-instance-attempt2-20261115T134243Z`
  为0700、文件均0600，三类token逐值和通用秘密扫描PASS；`SHA256SUMS`自身SHA-256为
  `54956e841703b9646c1cbc9bf4c299100fa4208c796463f78c6e0f9fe2ab66a2`。
- 解释边界：本门证明Server内部Model controller创建实例的真实主链可用，不改变RS.5.3外部POST
  缺失的失败结论，也不证明调度或runtime。Instance 14预期保持pending，因为Worker 16同时停止、
  maintenance且缺少`worker-name`标签。
- 当前停止位置：RS.5.4为`ready_for_review`。Model 7与Instance 14保留。下一步建议RS.5.5只读验证
  `GET /v2/model-instances/14`、Model 7状态查询和ModelInstance watch初始回放；不得修改Instance、
  Worker labels/maintenance或启动Worker。通过后再单独冻结RS.6调度前置修复和维护窗口。

### 2026-11-15：M8-RS.5.4验收与RS.5.5只读wire门冻结

- 用户裁决：用户接受Model 7、Server内部Instance 14、pending安全终点和零副作用证据，同意继续
  RS.5.5。RS.5.3缺失POST、D284跨Cluster可见性和RS.5.2 Model PUT字段丢失均保持原判。
- 当前输入：只读复核确认Model 7仍为Cluster 3、replicas 1、ready replicas 0；Instance 14仍为
  Model 7/Cluster 3、pending、worker/port/GPU assignment为空。Model和Instance身份固定，不接受
  调度或并发变更后继续沿用本门。
- 请求：management主体分别执行一次`GET /v2/models/7`与
  `GET /v2/model-instances/14`；Worker 16 SYSTEM Token连接一次
  `GET /v2/model-instances?watch=true`。watch固定短时观察初始回放，结束时curl 28视为预期终点。
- 通过门：两个GET为200且冻结字段一致；watch HTTP 200/SSE，Instance 14在type=1初始事件中恰好
  出现一次，字段与GET一致。其他Cluster事件只计数并继续归入D284，不用于写入或目标判定。
- 副作用门：Server commit、Model 6/7、Instance 14、Worker 16 maintenance、ModelFile、目标进程/
  端口、用户独立Worker、active Context、Docker和GPU前后不变；禁止所有POST/PUT/DELETE和Worker/
  Docker生命周期操作。
- 漂移审计：目标仍为RS.5资源wire和Worker消费兼容性；精确ID本地过滤不修饰或关闭D284，watch超时
  只定义观察终点，不放宽事件字段门。结论为aligned。
- 当前停止位置：RS.5.5为`authorized_pending_execution`。下一步只允许在包含D291的干净治理HEAD
  上执行上述三次只读请求及前后审计，生成独立0700证据；不得进入RS.6调度或启动Worker。

### 2026-11-15：M8-RS.5.5精确GET与ModelInstance watch通过

- 冻结输入：本地、GitHub和90源码HEAD为
  `58d9a3b6ab99fcd26f1331797d9634b448de666b`，90工作树干净；106前后均为v2.2.3 commit
  `fba334c`。Model 7仍为Cluster 3、replicas 1/ready 0；Instance 14仍为Model 7/Cluster 3 pending，
  worker/port/GPU assignment为空。Worker 16保持maintenance且无ModelFile、进程或目标端口。
- 接口与响应：management主体的`GET /v2/models/7`和`GET /v2/model-instances/14`均为curl 0、
  HTTP 200并返回冻结字段。Worker 16 SYSTEM Token的唯一
  `GET /v2/model-instances?watch=true`为HTTP 200、Content-Type `text/event-stream`；12秒观察窗口按
  预期以curl 28结束，共1106字节、一个合法JSON事件。
- watch内容：唯一事件为type 1、顶层和data ID均为14，name
  `rust-rs5-server-driven-qwen25-05b-gpu0-hr0a0`、state pending、model_id 7、cluster_id 3，
  worker/port为空、GPU indexes为空、changed fields为空；目标初始事件恰好1，其他Cluster事件0。
- 原始分类：GET和watch门均true，但原脚本用整个Instance JSON执行字节级cmp，因而把isolation gate
  判false并输出`FAIL/gate_mismatch`。只读diff证明唯一变化字段是`updated_at`，从
  `2026-11-15T14:00:16.553516Z`推进至`2026-11-15T14:00:31.477374Z`；Model、状态消息、归属、
  assignment和所有其他字段完全相同。原v2.2.3 scheduler在候选为空时也调用Instance update。
- 离线裁决：不重发任何GET/watch，在独立证据目录删除`updated_at`后对完整对象排序比较，结果
  `stable_fields_equal=true`、changed fields只有updated_at；重新核对既有GET/watch、maintenance、
  Model 6、ModelFile、进程/端口、PID 1113114、active Context、Docker、GPU和Server commit均通过。
  原始FAIL及manifest不修改，作为`NON_SCORING_FAILURE`保留；RS.5.5正式判定
  `PASS/exact_get_and_initial_watch_replay`。
- 正式证据：原始目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-instance-read-watch-20261115T140019Z`
  为0700、文件0600、秘密扫描PASS，`SHA256SUMS`自身SHA-256为
  `96cf5fc53f23ca39b9c6f0918d7f5cf332f8fb398d37c6933d8d980db97072a6`。离线裁决目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs5-instance-read-watch-adjudication-20261115T140346Z`
  同样为0700/0600，未发网络请求，`SHA256SUMS`自身SHA-256为
  `a2cef9615eb4cdf2a30d9d9846e01cade07baec83f1170c74ae5942819e85cef`。
- 漂移审计：D292没有删除失败证据或放宽业务字段门，只纠正未冻结的时间戳字节比较；原版行为提供
  oracle依据，结果仍可归因。结论为aligned。
- 当前停止位置：RS.5.5为`ready_for_review`，Model 7与Instance 14继续保留pending。下一步必须先
  讨论并冻结RS.6调度/运行前置：Worker 16的规范`worker-name`标签、maintenance解除与回滚、宿主机
  Worker启动、GPU0排他和完整watch/状态链；本验收不授权任何这些写入或运行操作。

### 2026-11-15：M8-RS.5.5验收与RS.6总体方案接受

- 用户验收：用户接受RS.5.5精确GET、单一type=1 watch回放、更新时间戳离线裁决、零副作用及正式
  PASS；Model 7和Instance 14继续作为RS.6唯一资源。RS.5.2/5.3和D284差异仍为RS.7硬门。
- 现场重建：106仍为v2.2.3 commit `fba334c`；Worker 16为Cluster 3 maintenance、unreachable false，
  但heartbeat停在2026-11-13且labels只有`implementation=rust`。Model 7 replicas 1/ready 0并固定
  Worker 16/GPU0 selector；Instance 14 pending、未分配Worker/port/GPU，Worker 16 ModelFile为0。
  21150/21151空闲、无目标进程；用户PID 1113114在线。当前两张A100均0 MiB/0%且无计算进程，但
  GPU1只观察，后续即使出现外部任务也不得操作。
- 接受顺序：RS.6拆为只读预检；maintenance下启动统一Worker；maintenance下修复规范worker-name；
  watchdog和观察器保护下解除maintenance并等待完整状态链；Server/Worker推理与日志；恢复
  maintenance并精确清理。每段单独验收和授权，不把总体接受扩展为立即启动或Server写入。
- 状态与资源门：Instance 14必须分配给Worker 16、GPU indexes严格`[0]`和唯一40000～40063端口；
  ModelFile属于Worker 16并完成local path；唯一Rust容器固定Runner且只暴露GPU0 UUID。vLLM健康先于
  running，restart count 0，无重复容器/File或GPU1进程。
- 回滚：解除maintenance前必须有watchdog；失败先恢复maintenance，再停止精确Worker PID和匹配完整
  ownership的唯一容器，保留Model/Instance证据。Server不可达仍执行本地安全回滚；Python Worker、
  用户Worker和GPU1始终禁止操作。
- 漂移审计：RS.6是既定Qwen2.5-0.5B/GPU0端到端目标，复用已接受资源并增加分阶段/回滚约束没有
  放宽v2.2.3 oracle或已知差异；当前GPU1空闲只是快照，不成为隐含依赖。结论为aligned。

### 2026-11-15：M8-RS.6.0只读正式预检方案冻结

- 输入门：源码/远端/90必须在包含D293～D295的同一干净HEAD；用Rust 1.99.1 locked/offline重建CLI，
  记录二进制和Cargo.lock SHA-256。三类token、Context和m8rs3 identity必须为0600普通单链接文件，
  不记录秘密值。
- Server门：health/version、commit单次稳定；Worker 16、Model 6/7、Instance 14和Worker 16 ModelFile
  精确符合接受快照。`worker-name`缺失在本门是已知待修输入，不得提前修复。Context
  `m8rs-rs5-control`存在但非active，用户active Context保持`liantiao-demo-new`。
- 宿主机门：21150/21151及40000～40063无监听，无目标Worker或Instance 14 owned container；Docker
  socket可用、nvidia runtime存在、固定Runner digest本地可检查且禁止pull；Qwen模型路径canonical且
  可读。GPU0必须无计算进程，GPU1只记录。Python Server/Worker和用户Worker health/metrics、PID及
  容器身份保持；RS.6日志路径未占用。
- 权限边界：只允许HTTP GET、Git/文件元数据、Docker/NVML只读查询、locked/offline build和0700
  Git外证据；禁止任何POST/PUT/DELETE、Worker启动、容器操作、maintenance/label修改、镜像拉取和
  GPU计算。用户已授权执行该只读门。
- 当前停止位置：RS.6.0为`authorized_pending_execution`。下一步在新治理HEAD上执行一次正式预检并
  交付审阅；通过只允许冻结RS.6.1启动方案，不自动启动Worker。

### 2026-11-15：M8-RS.6.0只读正式预检通过

- 冻结身份：本地、GitHub和90源码HEAD均为`0ba5d54eae72bbaeafdca924a352b743c375620a`，90工作树
  干净；Rust 1.99.1 locked/offline构建通过。二进制SHA-256为
  `e9fe6184f0307168e574775970e775967fef6beef2d91bbcbe3a14f81ed13905`，Cargo.lock SHA-256为
  `3573ec9493671ebe67590500f841e0b7cbe1625241eb95250f36741d9f2e6599`。
- Server与资源：106 health为200，版本前后均为v2.2.3 commit `fba334c`。Worker 16保持Cluster 3、
  maintenance、unreachable false和仅`implementation=rust`标签；Model 6 replicas 0，Model 7
  replicas 1/ready 0且selector仍精确指向Worker 16/GPU0；Instance 14保持pending，worker、port和
  GPU indexes均空；管理主体与Worker SYSTEM主体读取一致，Worker 16 ModelFile为0。
- 本地运行前提：固定Runner digest
  `f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`已在本地，Docker nvidia
  runtime存在。Qwen2.5-0.5B路径规范、可读，10个文件共999,604,126字节。21150/21151和
  40000～40063空闲，无目标Worker进程和Instance 14容器；预留日志路径未占用。
- GPU与既有服务：GPU0 UUID为`GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3`，显存/利用率为0且无
  计算进程；GPU1仅记录。Python Server/Worker和用户Worker health/metrics全部200，PID 1113114、
  20150/20151及两个Python容器身份和restart count保持。
- harness证据：attempt 1错误用loopback检查仅绑定`10.213.80.90`的用户Worker；attempt 2使用错误
  版本路径；attempt 3在离线构建替换inode后把`/proc/PID/exe`的`(deleted)`后缀误判为错误，第一次
  continuation又有`jq`优先级错误。所有原始未完成/STOP证据保留；最终裁决使用PID、`comm`、argv0、
  端口和health确认用户Worker，并用加括号谓词验证Context，引用输入逐文件SHA-256且没有重放写操作。
- 证据：attempt 3和最终裁决目录均为0700、文件均0600，精确token和通用API key扫描PASS。最终目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-readonly-preflight-final-adjudication-20261115T143519Z`，
  `SHA256SUMS`文件自身SHA-256为
  `4bed82da8955a862846e65239fa771c5b5587d4efb70b3ea827c50079c04ab27`。
- 结果与边界：正式结论为`PASS/readonly_preflight_ready_composite`。本门没有POST/PUT/DELETE、
  Worker启动、maintenance/label修改、容器操作、镜像拉取或GPU任务；D284及RS.5.2/5.3差异不变。
- 漂移审计：目标、资源ID、Server oracle、GPU0排他和隔离边界均与D293～D295一致；D296只修正本地
  分类器，不放宽业务门。结论为aligned。
- 当前停止位置：RS.6.0为`ready_for_review`。下一步只允许讨论并冻结RS.6.1在maintenance下启动
  Worker 16和验证空载readiness的具体命令、超时、证据及本地回滚；尚未授权启动Worker。

### 2026-11-15：M8-RS.6.0验收与RS.6.1空载启动门冻结

- 用户裁决：用户接受RS.6.0组合证据、harness裁决、零业务写入和环境就绪结论，并授权继续RS.6.1。
  授权只覆盖maintenance下启动统一Worker及空载readiness，不覆盖补`worker-name`、关闭maintenance、
  调度Instance 14、创建vLLM容器或执行推理。
- 即时漂移复核：本地/GitHub/90源码均为`b77dc956b0b644ce1f88a28f2b74cbcccf7646e5`且90干净；
  Worker 16仍maintenance、labels仅`implementation=rust`。Model 7和Instance 14保持冻结状态，Worker
  16 ModelFile为0，21150/21151和运行端口池空闲，无目标进程。GPU0为0 MiB/0%且无计算进程；GPU1
  出现外部PID 1100412、约46 GB显存和93%利用率，只记录且不操作。结论为aligned。
- 固定命令：使用当前仓库debug二进制的普通`gpustack-rs worker ... run`，Server/Worker/宿主身份、
  Cluster注册token、m8rs3 data目录、m8rs6 log/control目录、Qwen model root、Docker socket和
  21150/21151全部显式传入；token只以0600文件路径引用。
- 启动与观察门：在包含D297的干净HEAD上locked/offline重建后启动精确PID，观察至少90秒。本地
  health/ready/metrics必须200，Server heartbeat前进且maintenance/unreachable/身份不变；Model 7
  ready仍0，Instance 14仍pending未分配，Worker 16 ModelFile、目标容器、运行端口、GPU0计算和
  managed reconciliation均为0。D284跨Cluster资源只记录，禁止转化为动作。
- watchdog与回滚：观察期每秒检查maintenance和Instance 14。若隔离屏障丢失，先恢复maintenance再
  SIGINT精确PID；普通失败只停止精确PID。仅在Instance 14、Worker UUID、component和ownership标签
  全部匹配时才允许处理目标容器。Python Worker、用户PID 1113114及GPU1始终禁止操作。
- 成功终态：Worker PID、control和日志保留，maintenance继续启用，供RS.6.2使用；通过不自动授权
  标签PUT。失败保留Model 7/Instance 14和证据，不自动重试。
- 当前停止位置：RS.6.1为`authorized_pending_execution`。下一步只允许提交并同步本冻结记录后，
  执行上述一次启动、watchdog和空载验收；不得进入RS.6.2。

### 2026-11-15：M8-RS.6.1 formal attempt 1因瞬时GPU0进程失败并完成回滚

- 冻结输入：包含D297的本地、GitHub和90源码HEAD为
  `49ae9f1ca91f1031d773d1db4e8f62a353d6e336`，90工作树干净。Rust 1.99.1 locked/offline构建通过，
  二进制SHA-256为`50dde1c4264e81eca623f4b5e5882efc20babc4598cecd5b58de7478bc1ddb08`。
  启动前Worker 16 maintenance、Model 7/Instance 14、ModelFile、端口、容器和GPU0门全部通过。
- 启动与正常证据：普通生产`worker run`创建精确PID 1148891，4秒内
  `healthz/readyz/metrics=200`，监听21150/21151并从持久identity恢复Worker 16。Server heartbeat
  连续前进，maintenance保持true；Instance 14始终pending且worker/port/GPU为空，目标容器和
  40000～40063监听为0。
- 失败触发：watchdog第1～15秒记录GPU0 compute count为0，第16秒变为1，随即触发
  `FAIL/gpu0_compute_appeared`。触发前maintenance、Instance、容器和端口门仍正常。原watchdog只记录
  计数，没有在触发分支落盘GPU UUID/PID/process name，因此不能确定瞬时进程身份。
- Worker停止摘要：SIGINT优雅停止后报告Server v2.2.3 commit `fba334c`、identity persisted、
  heartbeat/status/full sync/watch均成功、reconnect 0、desired ModelInstance/File均0；file/runtime
  reconciliation以及starting/running/errored/deleted/failure计数全部0。`desired_models=7`继续属于
  D284已知跨Cluster可见性，不产生动作。
- 环境线索：启动前GPU1 compute PID为1100412，回滚后变为1152850，均为同一外部Python路径；GPU1
  负载在观察期重启，可能初始化时短暂探测GPU0。该时间相关性不足以证明因果，正式结果不改判。
- 回滚：PID 1148891已退出，21150/21151和40000～40063无监听；Worker 16继续maintenance且
  unreachable false，Model 7 ready 0，Instance 14 pending未分配，Worker 16 ModelFile和目标容器为0，
  GPU0回到0 MiB/0%且无计算进程。Python Server/Worker和用户PID 1113114 health/metrics均200。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-maintenance-start-20261115T144604Z`
  为0700、文件0600，精确token和通用API key扫描PASS；`SHA256SUMS`自身SHA-256为
  `8269904d6bc9e99bb2aa9ef302a5c9bc720bfc03820c3eb30876f755bc52236b`。
- 判定与漂移审计：attempt 1为正式`FAIL/gpu0_compute_appeared`，cleanup为PASS。D297的GPU0硬门按
  设计工作，没有把控制面成功提升为阶段通过；结论为aligned。
- 当前停止位置：RS.6.1仍未通过，Worker已停止，maintenance和Model/Instance保留。下一步须单独接受
  attempt 2：先做GPU0稳定观察，再用能在触发前保存完整compute-app身份的watchdog重新启动；不得
  自动重试或进入RS.6.2。

### 2026-11-16：M8-RS.6.1 attempt 2授权与增强取证门冻结

- 用户裁决：用户接受attempt 1正式失败、完整回滚和未证明的外部GPU1任务归因，明确授权attempt 2。
  授权仍只覆盖maintenance下空载启动，不覆盖标签PUT、解除maintenance、模型调度或推理。
- 恢复现场：本地/GitHub/90为干净同步HEAD
  `9e898042271bf81bcadc24cca3eac258d93c79d7`；106仍为v2.2.3 commit `fba334c`。Worker 16
  maintenance且目标进程/端口为空，Model 7 ready 0、Instance 14 pending未分配。GPU0为0 MiB/0%
  且无计算进程；GPU1外部Python PID 1628716使用约67 GB，仅观察。结论为aligned。
- 稳定窗口：使用全新attempt2证据目录，启动前连续90秒每秒写入GPU总览和完整compute-app CSV；
  GPU0 UUID任一命中即`STOP/gpu0_not_stable`且不启动。GPU1负载和PID变化只进入证据。
- 运行watchdog：每次循环及任何触发分支先原子写入完整GPU UUID、PID、process name和used memory，
  再检查maintenance、Instance 14、目标容器、40000～40063及GPU0。发生失败时沿用D297精确回滚，
  不再只记录GPU0进程计数。
- 目录与可归因性：attempt 1的control/log/evidence原样保留；attempt 2使用独立control/log子目录。
  在包含D299的新干净HEAD上重新locked/offline构建并记录二进制身份，运行观察仍至少90秒。
- 成功与停止：通过时唯一Worker PID继续运行、maintenance保持，等待RS.6.2单独验收；STOP/FAIL时
  不自动再次重试。当前状态为`authorized_pending_execution`。

### 2026-11-16：M8-RS.6.1 attempt 2在启动前因外部GPU0任务停止

- 冻结身份：包含D299的本地、GitHub和90源码HEAD为
  `b0d0a447587ba6f8fb00f2c63185bbfd4d4c1034`，90工作树干净。Rust 1.99.1 locked/offline构建和
  二进制内嵌commit门通过；106仍为v2.2.3 commit `fba334c`，Worker/Model/Instance/ModelFile、
  端口和既有服务前置门通过。
- 稳定窗口结果：正式Worker启动前开始90秒逐秒GPU取证，第一次采样即发现GPU0 UUID
  `GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3`存在PID 3547519，进程路径为
  `/home/ckpt/anaconda3/envs/ckpt/bin/python`，owner为`ckpt`，触发时占用4,626 MiB。随后只读复核显示
  GPU0约36 GiB、100%利用率，证明它不是Rust Worker产生的瞬时NVML假象。
- GPU1观察：GPU1继续由用户`jeff`的PID 1628716使用约67 GiB；两个外部进程均未停止、暂停、发送
  信号或读取秘密。本门只保存nvidia-smi身份和非敏感进程元数据。
- 停止与零副作用：结果为`STOP/external_gpu0_occupied`，`worker_started=false`；未创建目标PID、
  21150/21151监听、运行端口、容器、ModelFile或attempt2 control/log目录。Worker 16继续maintenance，
  Model 7 ready 0，Instance 14 pending未分配；Python Server/Worker和用户Worker health/metrics均200。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-maintenance-start-attempt2-20261116T020628Z`
  为0700、文件0600，精确token和通用API key扫描PASS；`SHA256SUMS`自身SHA-256为
  `15b4751cf7a928fc9e59a6c7610e284648353ee1c9b61a4b6c6db61236618cac`。
- 解释与漂移审计：D299增强取证成功识别真实外部GPU0任务，fail-closed停止符合GPU0排他和他人任务
  隔离；没有把STOP改判或归因到Worker。结论为aligned。
- 当前停止位置：RS.6.1仍未通过且Worker未运行。等待用户确认GPU0空闲；此后须单独授权全新尝试并
  重新执行完整90秒稳定窗口，不能从本次中途续跑，也不得进入RS.6.2。

### 2026-11-16：M8-RS.6.1 attempt 3前检发现Server资源外部漂移

- 用户输入与GPU：用户通知GPU0已空闲；即时NVML确认GPU0为0 MiB/0%且无compute-app。GPU1仍有
  用户`jeff`的PID 1628716并只观察。该输入按约定授权全新attempt 3，但不授权改变Server资源。
- 源码与Worker：本地/GitHub/90仍为干净同步HEAD
  `b530fb9fc07bda0222392127b2cb75e5b33c7de3`；106仍为v2.2.3 commit `fba334c`。Worker 16
  maintenance、unreachable false、labels仅`implementation=rust`，目标进程、21150/21151及运行端口
  均为空。
- 资源漂移：Model 7仍存在但replicas已从冻结值1变为0，`updated_at`为
  `2026-11-16T07:21:37.573620Z`；Instance 14精确GET返回404。完整实例清单只有Cluster 1的Instance
  18，Cluster 3实例数为0；Worker 16 ModelFile仍为0。该变化不来自本流程，执行记录中没有对应写入。
- 停止判定：结果为`STOP/external_server_resource_drift`，发生在90秒GPU稳定窗口和Worker启动前。
  `worker_started=false`，没有创建attempt3 runtime目录、监听、容器、ModelFile或GPU任务。
- 方法影响：D297要求真实pending Instance在maintenance下保持未分配；在Instance缺失时做普通空载
  启动会弱化实验且不能为后续RS.6.3提供资源。已知RS.5.2又证明106的Model PUT存在字段保留缺陷，
  因此不能擅自把Model 7 replicas改回1。
- 建议恢复：保留Model 7 replicas 0，通过已验证的CLI deploy创建全新唯一RS.6 Model，冻结相同
  Cluster 3、Worker 16/GPU0、Qwen、Runner和vLLM参数，由Server内部生成新pending Instance；只读
  验收新ID后再重启attempt 3。该写入是有意协议修订，必须用户单独授权。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-attempt3-drift-precheck-20261116T075434Z`
  为0700、文件0600，秘密扫描PASS；`SHA256SUMS`自身SHA-256为
  `7aee667ca4ec91b79c04f5788ad82071e882e41faa555e851b9536f0939eac57`。
- 漂移审计：资源输入与D293/D297不一致，继续执行会成为accidental drift；已在任何运行写入前停止。
- 当前停止位置：等待用户选择并授权资源恢复方案。未授权前不得创建/更新Model、启动Worker或进入
  RS.6.2。

### 2026-11-16：M8-RS.6替代Model恢复方案接受

- 用户裁决：用户同意推荐方案，授权创建唯一替代Model并在新pending Instance只读验收后继续
  RS.6.1 attempt 3。授权不包括修改/删除Model 7、启动Worker之前的其他写入或进入RS.6.2。
- 唯一请求：在包含D301的干净HEAD上locked/offline重建CLI，使用非active Context
  `m8rs-rs5-control`执行一次不带`--wait`的`model deploy`。名称固定为
  `rust-rs6-server-driven-qwen25-05b-gpu0-attempt3`，Cluster 3、Worker 16、GPU0、本地Qwen路径、
  Runner digest及TP=1/max len 2048/memory utilization 0.5/dtype auto/enforce eager均与Model 7一致。
- 幂等与失败：写前精确名称必须不存在；连接或响应不明确时只GET，禁止第二次POST。字段不符、没有
  恰好一个Server生成的pending实例或出现调度/runtime副作用时保留资源和证据并停止。
- 通过门：新Model replicas 1/ready 0且字段精确；唯一新Instance pending，worker/port/GPU为空。
  Worker 16仍maintenance，Model 7仍replicas 0，Worker 16 ModelFile、进程、端口、容器和GPU0不变。
- 漂移审计：这是用户接受的intentional change；Server版本、Worker、GPU、模型和参数未变，只替代
  被外部删除的控制面资源ID。通过后必须记录新ID并更新余下RS.6引用。
- 当前停止位置：替代资源创建门为`authorized_pending_execution`；不得在新资源通过前启动Worker。

### 2026-11-16：M8-RS.6替代Model 9与Instance 19创建通过

- 源码与执行器：包含D301的本地/GitHub/90源码HEAD为
  `b5c3c3fffc789b63229936dea5f04ef269e2dc8a`。第一次执行在90的`git fetch`卡住，只有空fetch stderr，
  精确GET确认名称不存在后中断；通过本地小bundle快进90。第二次执行在POST前检测到用户`ckpt`的
  新PID 879389占用GPU0，`model_post_sent=false`并停止。
- 门修正：Model创建是纯Server控制面写入，目标Worker停止、maintenance启用且缺少`worker-name`
  标签，不会运行容器或GPU；因此第三次执行只记录外部GPU基线，不把GPU0空闲作为POST前提。该修正
  不影响后续Worker启动的完整90秒GPU0稳定硬门。
- 唯一请求：非active Context `m8rs-rs5-control`只执行一次CLI deploy，exit 0。名称
  `rust-rs6-server-driven-qwen25-05b-gpu0-attempt3`，Cluster 3、Worker 16、GPU0、Qwen路径、Runner
  digest和五项vLLM参数与冻结输入完全一致，没有`--wait`或第二次POST。
- 实际资源：创建Model ID 9，replicas 1/ready 0；约2秒后Server内部生成唯一Instance ID 19，状态
  pending，worker_id/port/GPU indexes为空。Worker 16继续maintenance、labels不变；旧Model 7保持
  replicas 0，Worker 16 ModelFile、目标进程、21150/21151、40000～40063和目标容器均为0。
- 证据：正式目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-replacement-model-attempt3-20261116T082021Z`
  为0700、文件0600，秘密扫描PASS；`SHA256SUMS`自身SHA-256为
  `3d515db96fe857b06c7ee1d7cf1e3c0332a2cb1480210d10a46a09468b031aac`。
- 判定：替代资源恢复为`PASS`。Model 9/Instance 19正式替代Model 7/Instance 14进入余下RS.6，旧资源
  保留到最终清理。漂移审计结论为intentional change accepted并已落实。
- 当前停止位置：RS.6.1 attempt 3尚未启动。GPU0外部任务已恢复运行，必须再次由用户确认空闲并通过
  90秒逐秒稳定窗口；未满足前不得启动Worker或进入RS.6.2。

### 2026-11-17：M8-RS.6 Worker 16外部删除与同名恢复冲突

- 漂移确认：用户指出被删除的是Rust测试Worker而非Python Worker。管理主体精确GET Worker 16返回
  404，Worker列表中`rust-rs3-worker-90-20261113`匹配数为0；Worker token调用
  `GET /v2/workers?me=true`为HTTP 200但items为空。90仍保存Worker 16的0600身份和token，因此该
  本地身份已陈旧，直接`worker run`会在持久身份恢复门失败，不会自动创建第二个Worker。
- 关联资源：Model 9仍存在但已被外部改为replicas 0/ready 0，Instance 19返回404；Cluster 3没有
  活跃Model或Instance。目标Rust进程和20150/20151、21150/21151监听均为0，没有容器或GPU动作。
  删除诊断证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-worker16-deletion-diagnosis-20261117T071919Z`，
  `SHA256SUMS`自身SHA-256为
  `fc4e673b9464266b93583228de9e951452592d5e2ec66e6a8079d4bab52804e7`，秘密扫描PASS。
- 用户授权与恢复方案：用户接受备份旧身份、使用Cluster 3注册凭据同名重建、注册时直接启用
  maintenance并验证新ID/UUID/token的方案。正式前检确认同名Worker为0、Cluster 3活动资源为0、
  Model 9为零副本、凭据权限正确且目标进程/端口为空。两个预检harness分别因`jq`括号和
  `pipefail`把零进程误判为失败，均发生在POST和身份移动之前，属于非评分本地工具失败。
- 唯一注册结果：恢复执行器将旧身份临时移入0700 retired目录后，只发送一次
  `POST /v2/workers`。请求固定原名称、r760xa/10.213.80.90/eno8403、21150/21151、v2.2.3、
  `implementation=rust`与规范`worker-name`标签，并携带`maintenance.enabled=true`。106返回
  HTTP 409；没有创建同名Worker，执行器自动把旧身份和token原子恢复到原路径，未重试POST。
- 原版对照与归因：原版v2.2.3对`external_id=None`的Worker执行硬删除，同名注册应可重新创建；106
  列表和精确GET均隐藏旧记录，OpenAPI又没有已删除Worker恢复接口，但同名注册仍冲突。当前最强归因
  是Rust Server删除/唯一性语义差异，具体是残留名称、UUID还是关联主体约束仍需Server侧日志或数据库
  证据确认，Rust Worker不应为该差异增加静默兼容。
- 正式失败证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-worker16-recovery-20261117T073720Z`
  保存无秘密请求、HTTP 409、失败阶段、恢复后审计和执行器，`SHA256SUMS`自身SHA-256为
  `4ed76c6131f76a15c1961d4d1a0ccb37d4141b80f59ad188063659587f484582`，秘密扫描PASS。
- 判定与停止位置：本次同名恢复为`STOP/server_worker_name_conflict_after_delete`，不是Worker实现失败；
  Server写入仅有一次失败POST，当前同名Worker仍不存在，旧身份已恢复但继续视为陈旧。RS.6.1
  attempt 3继续停止，不得直接启动Worker或重试同名POST。下一步需用户接受以下其一：由Rust Server
  修复删除语义后重试原名，或使用新名称注册新Worker并显式修订Model selector与后续RS.6资源基线。

### 2026-11-17：M8-RS.6 replacement Worker方案接受

- 用户裁决：用户接受使用新名称恢复推进。replacement名称固定为
  `rust-rs3-worker-90-20261113-r2`，身份固定写入全新data dir
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/m8rs6/replacement-worker-r2`；Worker 16的旧身份、
  Model 9和HTTP 409证据均保留且不再用作可运行输入。
- 唯一注册边界：使用Cluster 3 registration token只发送一次`POST /v2/workers`；请求直接启用
  maintenance，携带`implementation=rust`和新名称对应的规范`worker-name`，继续使用
  r760xa/10.213.80.90/eno8403、21150/21151和v2.2.3。成功后保存Server签发的新ID、UUID和Worker
  token，并以管理GET和`me=true`验证；不得启动Worker、容器、GPU任务或创建Model/Instance。
- 下游修订：Model 9的旧名称/GPU selector保持历史原样。replacement Worker通过后，余下RS.6必须
  单独冻结并创建绑定新名称和GPU0的新Model/Instance；不得通过已知有差异的Model PUT修改Model 9。
- 漂移审计：Worker名称、身份目录及后续控制面资源ID属于用户接受的有意变化；Qwen模型、Runner、
  vLLM参数、GPU0排他、GPU1只观察、maintenance分段和原版兼容标准均未改变。
- 当前停止位置：replacement注册为`authorized_pending_execution`。下一步只允许提交并同步本冻结
  记录后执行一次注册与零runtime后审；通过不自动授权启动Worker或创建replacement Model。

### 2026-11-17：M8-RS.6 replacement Worker 23注册通过

- 治理与执行器：包含D303的本地、GitHub和90源码HEAD为
  `0f843b2bde9a3cf78860cf8556ff929954f7c3bb`。注册执行器先在90通过`bash -n`，SHA-256为
  `3b93018de6977d555eb335644c79041d1eeb33057ece64bf290d347d403b33f9`；脚本不含凭据，只引用0600
  受保护文件。
- 前置门：replacement名称和data dir均未使用，Cluster 3活动Model和Instance为0，Model 9保持
  replicas 0/ready 0，21150/21151空闲。第一次进程门因用户已运行的独立`worker-90` PID 3498814
  停止在POST前；复核确认它是Cluster 1的Worker 22、使用20150/20151和独立data dir，因此将硬门
  收窄为replacement名称、目录和端口精确隔离。该进程全程未停止、修改或读取秘密。
- 唯一请求与响应：Cluster 3 registration token只发送一次`POST /v2/workers`，HTTP 200。Server创建
  Worker ID 23、name`rust-rs3-worker-90-20261113-r2`、UUID
  `2283a603-b6f8-4542-813f-acdcdafc0542`、cluster_id 3；maintenance enabled且state为maintenance，
  labels精确为`implementation=rust`和规范`worker-name`，地址和端口为
  r760xa/10.213.80.90/eno8403及21150/21151，版本v2.2.3。
- 身份与接口后审：新identity和Worker token写入
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/m8rs6/replacement-worker-r2/managed`，均为0600、
  owner`wujiaxing2:wujiaxing2`、单链接。管理精确GET和新token的`me=true`均HTTP 200，后者恰好返回
  Worker 23且`me=true`。Cluster 3活动Model/Instance仍为0，replacement进程和21150/21151监听为0；
  没有容器或GPU动作，用户Worker PID 3498814仍存活。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-replacement-worker-r2-20261117T075448Z`
  保存无秘密请求、脱敏响应、`me`/管理GET、身份元数据、零runtime后审、执行器和后续环境事件；最终
  `SHA256SUMS`自身SHA-256为
  `dcd778a8f44af27fa9ab1e9447e1d8d160578ba9b364f177e77ece7ff4ec07ec`，秘密扫描PASS。
- 后续环境事件：完成上述注册和独立GET后，106的`/version`连续10次连接被拒绝，发生时间晚于
  Worker 23的两项200验证。该事件不改判已完成的注册门，但使当前Server状态再次可变；证据追加时的
  本地`jq`摘要格式错误只产生三行非评分HTTP摘要，已单独裁决并纳入最终清单，没有重放注册请求。
- Server恢复复核：106随后恢复，`/version`返回v2.2.3 commit `fba334c`；Worker 23管理GET和新token
  `me=true`再次为HTTP 200，ID/name/Cluster/maintenance/state/labels/端口全部保持，Cluster 3活动
  Model和Instance仍为0。恢复后脱敏JSON已加入同一证据目录并重新生成最终清单。
- 判定与停止位置：replacement身份门为`PASS/registered_in_maintenance`且Server恢复复核PASS。
  Worker 23尚未运行，Model 9仍为历史零副本资源。下一步只允许讨论并冻结绑定Worker 23、新名称和
  GPU0的replacement Model创建门；通过本阶段不自动创建Model、启动Worker或使用GPU。

### 2026-11-17：M8-RS.6 Worker 23 replacement Model创建门冻结

- 用户裁决：用户接受创建唯一`rust-rs6-worker23-qwen25-05b-gpu0`。资源固定属于Cluster 3，worker
  selector只匹配`rust-rs3-worker-90-20261113-r2`，GPU selector只匹配该名称的cuda:0；Model 9保持
  replicas 0且不修改。
- 冻结输入：继续使用本地Qwen2.5-0.5B-Instruct、Runner digest
  `sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`、vLLM、TP=1、
  max model len 2048、GPU memory utilization 0.5、dtype auto和enforce eager，不支持分布式或GPU1。
- 唯一动作：在包含D304的干净HEAD上使用非active管理Context执行一次不带`--wait`的
  `model deploy`。响应不明确时只能按精确名称GET，禁止第二次POST。控制面创建不要求GPU0空闲，
  但必须记录基线且不得操作用户Worker 22、其进程或GPU任务。
- 通过门：Worker 23始终maintenance且replacement进程/21150/21151为空；新Model replicas 1/
  ready 0且全部字段精确，Server只生成一个pending Instance，worker_id/worker_name/port/GPU indexes
  为空；Cluster 3不得出现其他新活动资源，目标容器和运行端口保持0。
- 当前停止位置：replacement Model创建为`authorized_pending_execution`。下一步只允许提交并同步
  D304后执行一次控制面创建及零runtime后审；通过不自动授权启动Worker、解除maintenance或使用GPU。

### 2026-11-17：M8-RS.6 Worker 23 replacement Model 14创建通过

- 冻结执行身份：包含D304的本地、GitHub和90源码HEAD为
  `851cace7861015b4875b65d2251af3d5b9b28f50`。为避免替换用户Worker 22正在执行的旧binary，使用
  独立target dir locked/offline构建CLI；内嵌commit为`851cace78610`，binary SHA-256为
  `91df8e5284690c49bc4538d3daa6c7508cb539e96005896812436f41529874c9`，Cargo.lock SHA-256为
  `3573ec9493671ebe67590500f841e0b7cbe1625241eb95250f36741d9f2e6599`。正式执行器通过`bash -n`，
  SHA-256为`dbce29c8ed08ee9926d28067b0e5bc11e7a747d8d76e2e7798354af56d56cf33`。
- 前置门：106为v2.2.3 commit `fba334c`；Worker 23处于maintenance且停止，21150/21151为空；
  replacement名称不存在，Cluster 3活动Model/Instance为0，Model 9保持replicas 0/ready 0；本地模型
  路径为999,604,126字节，Runner digest存在。GPU0当时有外部负载约50 GiB/96%，按D304只记录且
  不操作；本门不能产生runtime，后续启动前的90秒GPU0独占门不变。
- 唯一请求与资源：非active Context `m8rs-rs5-control`只执行一次无`--wait`的`model deploy`，CLI
  exit 0且没有重试POST。创建Model ID 14、name`rust-rs6-worker23-qwen25-05b-gpu0`、Cluster 3、
  replicas 1/ready 0；local path、vLLM、五项backend参数、固定Runner、Worker 23名称selector和唯一
  `rust-rs3-worker-90-20261113-r2:cuda:0` selector全部精确。Server异步生成唯一Instance ID 29，
  state pending，worker_id/worker_name/port/pid为空，state message为没有可用ready Worker。
- 原始停止与裁决：原执行器要求`gpu_indexes=null`，实际返回空数组，因此保留原始
  `STOP/instance_gate_mismatch`。原版`gpustack/schemas/models.py`中对应字段虽为Optional list但默认
  `[]`；空数组同样表示未分配任何GPU。离线规则规范化为null或空数组，并以独立GET再次确认Model 14、
  Instance 29和Worker 23，得到`PASS/replacement_model_and_pending_instance_created`，没有重放写请求。
- 零runtime后审：Worker 23保持maintenance，replacement进程、21150/21151和目标容器均为0；Model 9
  不变，用户Worker PID 3498814仍存活且未操作。后审时双GPU均为0 MiB/0%，该外部变化只记录，不归因
  于本次控制面创建。
- 证据：目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-worker23-model-20261117T090624Z`
  保存原始STOP、脱敏CLI输出、Model/Instance/Worker、离线裁决和独立GET；最终`SHA256SUMS`自身
  SHA-256为`b6db9bf24edc49a9b60e853c9c6fcdf4dc0c0a6e95426d0c1570e50a6d67e0fd`，秘密扫描PASS。
- 判定与停止位置：replacement Model门最终PASS，余下RS.6正式使用Worker 23、Model 14和Instance 29；
  Model 9保持历史零副本。原RS.6.2补`worker-name`步骤因Worker 23注册时已具备规范标签而取消。
  下一步只允许讨论并冻结Worker 23在maintenance下的统一`worker run`启动和GPU0稳定窗口，不自动
  启动Worker、解除maintenance、调度Instance 29或使用GPU。

### 2026-11-20：M8-RS.6 Worker 23 maintenance空载启动门冻结

- 用户裁决：接受D306，只启动replacement Worker 23，不解除maintenance、不调度Instance 29、
  不启动vLLM。成功后保留精确Worker进程和maintenance，真实调度另行讨论和授权。
- 恢复与漂移审计：本地和90均为干净治理HEAD
  `e8973bafe36a24224e41e32d70540b704e0e026d`；106 `/version`为v2.2.3 commit `fba334c`。
  Worker 23持久Token的`me=true`返回唯一ID 23、Cluster 3和maintenance；Model 14仍为replicas 1/
  ready 0且本地Qwen路径、vLLM参数、Runner image_name、Worker名称selector和唯一GPU0 selector均未
  漂移。Instance 29仍pending，worker/port/pid为空且`gpu_indexes=[]`；只有Server调度器刷新了
  `updated_at`，未发生语义状态变化。
- 运行基线：replacement进程、21150/21151、目标容器和40000-40063监听均为0；独立用户
  `worker-90`为PID 1198182并正常监听20150/20151。GPU0为0 MiB/0%且无compute-app；GPU1存在外部
  Python任务约37.7 GiB，只记录且不得操作。
- 凭据边界：旧的106临时管理密钥返回401，Worker 23持久Token仍可200读取自身、Model 14和
  Instance 29。本门没有Server写入，不依赖管理密钥；若maintenance、Instance归属或runtime发生
  任何漂移，立即停止本次精确PID并判STOP，不通过额外Server写入掩盖结果。
- 冻结动作：提交并同步本记录后，在独立Cargo target以locked/offline方式构建冻结HEAD；启动前
  连续90秒逐秒保存完整GPU compute-app快照，GPU0任一命中即不启动。通过后使用普通
  `gpustack-rs worker ... run`、replacement data dir、Cluster 3 registration token、21150/21151、
  Qwen model root和Docker socket启动唯一PID，并以短周期watchdog观察至少120秒。
- 通过门：Worker健康、metrics、持久身份和心跳正常且maintenance保持；Model 14/Instance 29继续
  pending未分配，无目标容器、无runtime端口、GPU0无compute-app，`worker-90`和GPU1任务不变。
  失败时只停止本次精确PID，目标容器只有完整Model 14/Instance 29/Worker 23 ownership匹配才允许
  处理。
- 当前停止位置：`authorized_pending_execution`。下一步只允许提交和同步D306、执行当天只读门禁、
  隔离构建、90秒GPU0稳定窗口和maintenance空载启动；通过不自动授权解除maintenance或模型运行。

### 2026-11-20：M8-RS.6 Worker 23 maintenance空载启动通过

- 冻结身份与构建：包含D306的本地、GitHub和90治理HEAD为
  `4078aa8e6b0336d4594bb9cd3f580df63198604e`。独立target中的binary内嵌commit
  `4078aa8e6b03`、Rust 1.99.1，SHA-256为
  `a30bc65e96aa1712150966b941f808f23143f86db22c5cdef7f71a5253f4cba6`；Cargo.lock SHA-256为
  `3573ec9493671ebe67590500f841e0b7cbe1625241eb95250f36741d9f2e6599`。正式构建没有替换运行中的
  `worker-90`进程inode。
- 非评分构建诊断：正式执行前查看CLI帮助时误用默认Cargo target，更新了磁盘上的默认binary；
  `worker-90`仍运行原独立inode并维持PID 1198182、20150/20151和全部服务状态。正式二进制随后只在
  独立target构建，本偏差没有进入正式输入或改变现有进程，但作为D306隔离要求的诊断偏差保留。
- attempt 1：当天只读门、隔离构建和90秒GPU0稳定窗口均PASS，Worker 23以精确PID 3655062建立
  persisted身份、心跳、状态、全量同步和三类watch；没有desired ModelInstance、容器、runtime端口或
  GPU0任务。watchdog错误访问`127.0.0.1:21150/21151`，而Worker按冻结配置只监听
  `10.213.80.90:21150/21151`，因此在30秒门判`STOP/worker_health_not_200`。自动回滚以SIGINT停止
  精确PID并确认maintenance、Instance 29、零runtime和`worker-90`全部保持，按D307判非评分harness
  失败。
- attempt 2修正：只把健康和metrics探针改为冻结Worker IP，使用同一binary但全新证据、log和control
  目录；重新复核Worker/Model/Instance/端口/容器及binary身份，并重新完成90个逐秒GPU0稳定样本，
  没有跳过失败后的稳定门。
- 正式结果：Worker 23以PID 3689884启动，观察122秒并得到
  `PASS/worker23_running_in_maintenance_no_runtime`。health和metrics均为200；
  `rust_worker_ready`、heartbeat和status为1，models/model_instances/model_files三类watch连接为1且
  reconnect为0。Worker 23全程及后审均为maintenance；Model 14保持replicas 1/ready 0，Instance 29
  保持pending且worker/port/pid为空、`gpu_indexes=[]`。
- 隔离与后审：21150/21151由唯一正式PID监听；Instance 29标签容器和40000-40063监听均为0，GPU0
  无compute-app。`worker-90` PID 1198182和20150/20151保持；GPU1外部任务在后审前已自行结束，只
  记录且不归因于本阶段。独立后审再次验证process inode、health、Server资源、容器、端口和GPU，
  得到PASS；两类受保护token的逐值秘密扫描均未命中证据。
- 证据：attempt 1目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-worker23-maintenance-start-20261120T014804Z`
  的最终manifest SHA-256为
  `d2147d51d3eb07c754afb18ffff8387a1cd473fcfce0e15156e7480f70725b65`；正式attempt 2目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-worker23-maintenance-start-attempt2-20261120T015642Z`
  的最终manifest SHA-256为
  `4bc8e203644aece632568f9480e5926ab947f666863938f96a15e0aca97dd990`。全部证据文件为0600。
- 判定与停止位置：D308更新为`ready_for_review`。Worker 23 PID 3689884保持运行且maintenance启用；
  本阶段没有解除maintenance或运行模型。下一步只能讨论并冻结Server调度Model 14/Instance 29、
  GPU0 vLLM完整状态链和回滚门，不能自动进入该阶段。

### 2026-11-20：M8-RS.6 Worker 23 maintenance空载启动验收

- 用户验收：用户审阅阶段报告后明确回复“没问题”，D308由`ready_for_review`更新为`accepted`。
- 验收时现场复核：PID 3689884仍存活，health/metrics均为200；Worker 23保持maintenance，
  Instance 29保持pending且未分配Worker、端口、PID或GPU。目标容器和40000-40063监听均为0，
  双GPU无compute-app，独立`worker-90`仍存活。
- 当前停止位置：maintenance空载启动阶段已经接受。下一步只允许讨论并冻结解除maintenance后的
  Server调度、GPU0 vLLM状态链、推理验证和失败回滚；执行前须准备新的短期管理凭据并重新完成
  现场漂移及GPU0稳定门，本验收不自动授权任何Server写入、容器或GPU动作。

### 2026-11-20：M8-RS.6 Worker 23调度与GPU0 vLLM状态链冻结

- 用户裁决：接受D309，将下一阶段限制为单次解除Worker 23 maintenance及Model 14/Instance 29的
  Server调度、ModelFile、本地vLLM容器和GPU0完整状态链；推理、日志、正常删除和最终清理继续单独
  验收。
- 固定输入：沿用Worker 23/PID 3689884、Model 14、Instance 29、Qwen2.5-0.5B本地路径、固定Runner
  digest、TP=1、max model len 2048、GPU memory utilization 0.5、dtype auto和enforce eager。
  Worker selector只匹配replacement名称，GPU selector只允许该名称的cuda:0；GPU1、`worker-90`和
  Python Worker均不在操作范围。
- 凭据与写入：新建7天平台管理API Key，保存到独立0600文件并建立非active Context；旧过期密钥不
  复用。完整漂移门和90秒GPU0稳定窗口通过、独立watchdog已运行后，只发送一次精确maintenance
  disable。响应不明确时只读复核，禁止盲目重复写入。
- 状态与runtime通过门：watch必须保存`pending -> analyzing -> pending -> scheduled -> initializing ->
  downloading -> starting -> running`子序列；Instance唯一绑定Worker 23、GPU0和40000-40063端口。
  ModelFile须为既有local path、999604126 bytes、100%且cleanup null/false。唯一Rust容器须使用固定
  Runner和完整ownership，设备只含GPU0；vLLM健康不晚于running写回，restart count为0，无重复容器、
  ModelFile或GPU1进程。
- 回滚与成功终态：任一失败先恢复maintenance，再停止精确PID并只清理完整ownership匹配的目标容器；
  Server不可达也执行本地安全回滚，Model 14/Instance 29保留取证。通过则保留running模型、Worker
  进程和maintenance disabled，供下一独立推理/日志阶段使用；不在本门推理或正常清理。
- 当前停止位置：`credential_pending`。下一步只允许创建和验证新的短期管理凭据；凭据就绪不自动
  授权解除maintenance，正式运行前仍须提交同步本冻结记录并通过当天漂移、GPU和watchdog门。

### 2026-11-23：M8-RS.6.3短期管理凭据就绪

- 用户在106 Web界面创建7天平台管理API Key，并按隔离约定直接保存到90受保护文件
  `/home/wujiaxing2/.config/gpustack-rust/m8rs6-rs63-management-api-key`，没有在对话、命令行参数或
  证据中回显密钥值。文件为0600、所有者`wujiaxing2:wujiaxing2`、硬链接数1，父目录为0700。
- Server确认该密钥为唯一ID 32、名称`rust-worker-m8rs6-rs63-operator-20261120`、所有者主体ID 4，
  创建时间`2026-11-23T06:36:02.589913Z`，到期时间`2026-11-30T06:36:02.589062`。
  106把Web界面的“平台管理”规范化为wire `scope=["*"]`；`is_custom=false`不是权限否定字段。
- 密钥分别读取API Key列表、Worker 23、Model 14和Instance 29，四个管理GET均为HTTP 200。Worker 23
  仍为maintenance，Model 14为replicas 1/ready 0，Instance 29仍pending且未分配Worker、GPU或端口。
- 验收工具裁决：先后把平台管理错误限定为`scope=["management"]`和`is_custom=true`，随后又把保存
  证据路径的普通指针文件当作目录、并用loopback探测只绑定宿主IP的Worker端口；这些均为非评分
  harness错误。修正后直接解析指针值并探测`10.213.80.90:21150/21151`，PID 3689884、health和
  metrics全部正常。三次停止均没有Server写入、容器、runtime端口或GPU副作用。
- 正式就绪证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-rs63-credential-readiness-20261123T065122Z`，
  `SHA256SUMS`文件的SHA-256为
  `78ea4bb81ea716d0ee8b7b9b89447c33bb8f16f7f47587afe770fedde4938f78`；证据只保存安全元数据，
  不包含密钥值。
- 当前停止位置：`credential_ready`。本结果只解除D309的凭据前置条件；尚未解除maintenance、启动
  watchdog、执行90秒GPU0稳定门或调度模型。正式RS.6.3仍须用户明确授权一次维护窗口写入。

### 2026-11-23：M8-RS.6.3 attempt 1在GPU0稳定门停止

- 用户在凭据就绪报告后明确回复“没问题”，授权按D309执行正式RS.6.3。执行器先创建隔离
  `GPUSTACK_RS_CONTEXTS_FILE`，只引用既有0600密钥文件；该隔离store中的Context可被显式
  `--context`选择，不修改用户默认Context文件。
- 写入前门确认治理HEAD为`5a49322aae1be3786d8ba91196a09091f7faecf7`，Worker 23仍为
  maintenance，Model 14为replicas 1/ready 0，Instance 29仍pending未分配；Worker 23和独立
  `worker-90`的health/metrics均为200，目标容器和40000-40063监听均为0。
- 90秒GPU0稳定门在第1个样本捕获GPU0使用19,481 MiB及compute PID 644337，立即判定
  `STOP/gpu0_memory_sample_1`，未进入maintenance写入或watchdog阶段。只读归属审计显示该任务属于
  用户`sco`，父进程链为宿主机vLLM基准脚本，compute进程名`VLLM::EngineCore`，不在Docker cgroup，
  与Worker 23及Instance 29没有ownership关系；不得停止、暂停或修改。
- 停止后复核Worker 23仍为maintenance，Instance 29仍pending且Worker/GPU/端口为空，目标容器为0，
  因而本尝试没有Server写入、调度、容器或本项目GPU副作用。
- 原始预检目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-rs63-preflight-20261123T070015Z`
  的业务结论有效，但脚本在生成manifest后又由`tee`追加最终路径到`executor-output.txt`，原
  `SHA256SUMS`因此标记为无效且不得作为封存manifest。原目录保持不改；独立裁决目录
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8rs6-rs63-preflight-attempt1-adjudication-20261123T070321Z`
  对其最终静态内容重新哈希并保存后置安全状态，裁决manifest SHA-256为
  `83224a6f904a6a2295bbca6a90078c3fee383ae76b33f3b82e3231b9c64ee3ca`。下一尝试的执行器已调整为
  在封存前输出路径，封存后不再写证据文件。
- 当前停止位置：`external_gpu0_occupied`。不得轮询后自动续跑；等待用户确认GPU0空闲并重新授权后，
  attempt 2须从全新证据目录重新完成完整90秒稳定门，不能复用本次即时门结果。

### 2026-11-23：Rust Server联调实验迁移到106

- 用户修正范围并明确接受：90继续作为Rust Worker主开发、Git管理和常规部署验证环境；只把
  “Rust Worker与Rust Server联调计划”的实验执行迁移到独占的106，不迁移整个项目，也不改变
  其他测试的默认环境。90上的Worker 23、Model 14、Instance 29和既有证据保留为历史输入，不搬迁、
  不删除；D309及D311保留原结论，但不再等待90的GPU0继续该次执行。
- 106只读基线：Rust Server为`10.213.80.106:18091`，`/healthz`为200，版本v2.2.3、
  implementation rust；现有Rust Worker为ID 17、名称`jiaxingHaoyuNB-106`、Cluster 1，绑定
  `10.213.80.106:20150/20151`，state ready、unreachable false、heartbeat正常，三类watch连接和
  Worker health/metrics均正常。
- Worker进程来自106仓库`/home/wujiaxing/gpustack`的干净`codex/rust-worker`分支，二进制内嵌
  commit `b530fb9fc07b`。该commit是当前治理HEAD
  `e43f36300cd3ab5f4e5535dad7de2672a1956782`的祖先；两者之间只有实验文档提交，Rust crate、
  Cargo manifest、lockfile和toolchain均无差异，因此本迁移不要求仅为commit字符串重启现有Worker。
- 106资源：只有一张NVIDIA GeForce RTX 5090 32 GB，UUID
  `GPU-be80b448-dd25-a523-676f-a279bf5c9c9c`、host index 0；审计时显存基线约102 MiB且无
  compute-app。后续门以“无compute-app及稳定基线”判断空闲，不错误要求RTX驱动基线显存为0。
  本地Qwen路径为`/home/wujiaxing/models/Qwen2.5-0.5B-Instruct`，固定Runner digest已经存在，
  Docker NVIDIA runtime和GPU0透传可用。
- 调度冲突审计：Worker 17当前没有任何ModelInstance归属、没有GPUStack/vLLM运行容器、没有
  40000段监听。Worker Token可见的Instance 59和69分别归属Worker 22和24，均不在操作范围；
  Worker 17仅有历史ModelFile 5（local path ready）和6（ModelScope downloading），后续资源必须用
  全新名称、精确Worker 17和GPU0 ownership，不复用或清理这些历史对象。Worker Token仍能看到其他
  Cluster/Worker资源，D283的Server可见性缺口继续保留，执行器必须按目标ID和ownership本地过滤。
- 审计偏差：Docker GPU透传探针因CUDA基础镜像本地缺失而拉取了该公开镜像，并运行一个`--rm`
  临时容器；临时容器已删除、无compute-app，但镜像缓存属于实际磁盘写入。随后一次过宽的历史容器
  列表在临时SSH终端显示了已停止旧容器的完整命令，其中包含历史token参数；值没有写入实验文件或
  本记录，后续只允许按精确label/ID保存安全字段，仍有效的旧token应在联调收尾时轮换。
- 当前停止位置：`rs6_106_environment_baseline_ready`。下一步只允许冻结106专用资源名称、maintenance
  屏障、RTX 5090稳定门、凭据和回滚方案；本记录不授权启用maintenance、创建Model或启动容器。

### 2026-11-23：106联调管理凭据就绪

- 用户明确同意把90上既有RS.6.3七天平台管理API Key安全复制到106。复制通过106到90的直接SCP
  完成，密钥不经过本地磁盘、命令参数或终端输出；先写入独立临时路径，只在正式目标不存在时落位。
- 106目标文件为
  `/home/wujiaxing/.config/gpustack-rust/m8rs6-rs63-management-api-key`，模式0600、所有者
  `wujiaxing:wujiaxing`、硬链接数1、文件大小58字节，父目录0700。迁移后临时文件已不存在。
- 只读授权验证确认唯一Key ID 32、名称`rust-worker-m8rs6-rs63-operator-20261120`、wire
  `scope=["*"]`、所有者主体ID 4，到期时间`2026-11-30T06:36:02.589062`；读取Worker 17和API Key
  列表均为HTTP 200。Worker 17仍为ready且maintenance为null，本步骤没有Server写入。
- 106证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-credential-readiness-20261123T090553Z`，
  `SHA256SUMS`文件SHA-256为
  `2152a7c69327ab4562ff4452c99a6ac54bc3e2af1123808a603186c7b1135687`；精确秘密扫描PASS，证据只含
  安全元数据和Worker 17只读响应。
- 当前停止位置：`rs6_106_credential_ready`。下一步只允许讨论并冻结Worker 17 maintenance屏障、
  新Model名称、RTX 5090稳定门和rollback；凭据就绪不自动授权任何Server写入。

### 2026-11-23：106 Worker 17 maintenance屏障冻结

- 用户在比较ready直跑与maintenance分段方案后接受maintenance安全屏障。maintenance只把Worker 17
  暂时移出Server调度候选，不停止Worker进程、heartbeat、watch、health或metrics；本阶段不创建
  Model、Instance、ModelFile、容器或GPU任务。
- 写入前门：106 Rust Server和Worker 17健康；Worker必须为ID 17、名称`jiaxingHaoyuNB-106`、
  Cluster 1、state ready、maintenance null/false且标签保持`implementation=rust`及规范worker-name；
  没有归属Worker 17的Instance、Rust managed运行容器、40000段监听或GPU compute-app。Worker 22/24
  的Instance及Worker 17历史ModelFile 5/6只记录且不得操作。
- 接口动作：使用106独立0600管理密钥和隔离Context，只发送一次Worker maintenance enable。语义请求
  从即时Worker快照构造，完整保留name和labels，只把maintenance设置为`enabled=true`，message固定为
  `M8-RS.6 106 integration scheduling barrier`。响应不明确时只读GET裁决，禁止盲目重复写入。
- 通过门：独立GET收敛为maintenance enabled及固定message，state为maintenance，name、labels、IP、
  20150/20151和进程身份不变；仍无Worker 17 Instance、目标容器、40000段监听或compute-app。成功后
  保留maintenance供下一独立Model控制面创建门使用，不在本阶段关闭。
- 失败边界：写入前任一门失败则零写入STOP；写入后异常优先保留已生效maintenance，不通过disable
  掩盖结果，也不停止Worker或操作Docker/GPU。本阶段不需要90秒GPU稳定窗口，因为唯一动作只会减少
  调度资格且不能启动runtime；完整稳定窗口留到后续解除maintenance前执行。
- 当前停止位置：`authorized_pending_execution`。下一步只允许提交同步本冻结记录并执行上述唯一
  maintenance enable门；通过不自动授权创建Model。

### 2026-11-23：106 Worker 17 maintenance attempt 1写入前停止

- 包含D314的治理HEAD`2c56e4752f5847f61e391997c3ef51ea021aec5c`已提交、推送并同步90；
  106现有Worker二进制和代码保持不变。正式脚本SHA-256为
  `b0e071cee15c9ea342fdc0ce7032e230b785734e68aaa01bad51e4be285ec305`。
- 写入前即时Server快照发现Worker 17已有Instance 71归属，门禁立即停止。Model 12
  `Qwen2.5-0.5B1`为replicas 1，Instance 71状态running、绑定Worker 17/GPU0/端口40000；Rust managed
  容器`gpustack-rs-managed-71`运行，RTX 5090约使用30.9 GiB且存在vLLM compute-app。该资源在
  2026-11-23T09:08:41Z已running，晚于此前08:53只读基线，属于联调期间的外部动态调度漂移。
- 本尝试在创建隔离Context和maintenance CLI调用之前停止；Worker 17仍为ready且maintenance null，
  `maintenance-enable-response.json`不存在，`write_attempted=0`。未创建本项目Model、Instance、容器或
  GPU任务，也没有停止或修改Model 12/Instance 71。
- 原始目录
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-worker17-maintenance-20261123T092153Z`
  因Python断言由`errexit`直接退出而未进入统一seal，固定为`UNSEALED_STOP`且不得作为正式manifest。
  独立裁决目录
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-worker17-maintenance-attempt1-adjudication-20261123T092423Z`
  保存原目录最终哈希、Worker/Model/Instance、精确安全容器字段和GPU/端口状态；manifest SHA-256为
  `fd5c2dbfeaea59f991ca714e5501f92ca799922536e4b7165965e67fe6b40dc7`，秘密扫描PASS。
- harness修正：所有Python契约断言必须显式转入`fail`和统一seal，不能依赖全局`errexit`。下一尝试
  必须使用新证据目录和新脚本identity，不复用未封存目录。
- 当前停止位置：`external_model_running_on_worker17`。maintenance不会停止既有运行实例，且单张5090
  已无足够显存；在用户明确确认Model 12/Instance 71可停止或删除前，不得继续本联调写入。

### 2026-11-23：106 Worker 17 maintenance attempt 2调度竞态

- 用户确认既有模型已经停止；只读释放门随后验证Model 12 replicas 0、Instance 71为404、Worker 17
  无归属Instance、无Rust managed运行容器、无40000段监听和无compute-app，RTX 5090回到约102 MiB
  驱动基线。Worker 17仍为ready且maintenance null。
- attempt 2使用修正方向的新脚本SHA-256
  `fd1c4cc90d9808202251b776ee3eb1088b3e7575de31c56db2826251c1b01901`和全新证据目录。脚本中的
  heredoc断言保护仍有语法位置错误，Python把`fail`行读为代码并产生`IndentationError`；该harness
  偏差没有调用Server写入，后续已改为显式`if ! python ...; then fail; fi`结构。
- 即使跳过该Python断言，下一独立本地门发现Worker 17已有Rust managed运行容器并以
  `STOP/owned_container_before`封存。后审确认新的Model 8 `demo-qwen25-05bbbbb`在释放检查后把
  Instance 76调度到Worker 17/GPU0/端口40000，状态running；容器`gpustack-rs-managed-76`运行，
  RTX 5090约使用17.3 GiB并存在vLLM compute-app。Worker 17仍为ready且maintenance null。
- 本尝试`write_attempted=0`，隔离Context、maintenance CLI和本项目Model均未创建；没有操作Model 8、
  Instance 76或其容器。封存证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-worker17-maintenance-20261123T093850Z`，
  manifest SHA-256为
  `1075bcf4ccda8dcddb28be0d86e0ea965aecba705d33c517c4beccc7dd07f642`。
- 结论：在Worker 17保持ready时，逐个停止既有模型与“零Instance后再启用maintenance”之间存在可复现
  竞态，队列中的其他replicas 1 Model会重新占用唯一GPU。建议把顺序修订为先对ready Worker启用
  maintenance以封住新调度，但不停止当前Instance；随后由资源所有者停止Model 8，再验证空载并创建
  本项目资源。该修订改变D314的写入前零Instance条件，须用户明确接受后才能执行。
- 当前停止位置：`maintenance_order_revision_pending`。

### 2026-11-23：106 maintenance屏障顺序修订

- 用户接受因连续调度竞态提出的顺序修订：允许在外部Model 8/Instance 76仍running时先对Worker 17
  执行一次maintenance enable。maintenance只封住后续新调度，不应停止、重启或修改既有Instance、
  容器、端口或GPU进程；本阶段仍不创建本项目Model。
- 写入前固定外部基线：Model 8 `demo-qwen25-05bbbbb`、Instance 76、Worker 17、GPU0和端口40000；
  保存精确容器ID、spec/ownership安全字段、进程、端口和GPU compute身份。若该基线在写入前消失或
  换代，停止并重新裁决，不把陈旧快照用于通过判定。
- 唯一写入仍使用即时Worker快照完整保留name和labels，只设置maintenance enabled及D314固定message。
  独立GET须收敛为state maintenance；Instance 76的ID/state/worker/GPU/port、容器ID、restart count、
  运行状态及GPU compute必须与写入前一致。不得调用Model、Instance或Docker写操作。
- 成功终态保留Worker 17 maintenance和原Instance 76运行；随后停止并报告接口请求/响应。只有用户在
  maintenance已确认后自行停止Model 8，或另行明确授权控制面停止，才进入空载复核与本项目Model创建。
  结果不明确时只GET、不重复enable；失败也优先保留已生效maintenance。
- 当前停止位置：`authorized_pending_execution`。下一步只允许提交同步本修订并执行唯一maintenance
  enable，不授权停止Instance 76。

### 2026-11-23：106 Worker 17 maintenance屏障通过

- attempt 3使用脚本SHA-256
  `1130a8e6451566bcbcfee239d9f61c242256d8bd10274462c81826e311382f08`固定Model 8/Instance 76
  运行基线；执行时用户已把Model 8降为replicas 0且Instance 76消失，故写入前以
  `STOP/external_runtime_preflight_gate`停止。`write_attempted=0`、Context未创建、maintenance仍为null；
  证据目录
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-worker17-maintenance-running-20261123T110501Z`
  的manifest SHA-256为
  `1774406747b36c63865c59476dcc556f3ca3c4a6ac5679c96140cf675653d9c9`。
- attempt 4重新采用空载门并使用已修正所有Python断言封存路径的脚本，SHA-256为
  `c9f48f9a3f777f856236650c43a7c75f2590b12eea654ccbe98db6135beb939f`。写入前确认Worker 17
  ready/maintenance null、无归属Instance、无Rust managed运行容器、无40000段监听和无compute-app，
  RTX 5090处于约102 MiB驱动基线。
- 接口作用与输入：CLI通过隔离Context调用一次Worker maintenance enable，底层对Worker 17执行完整
  更新；语义请求保留`name=jiaxingHaoyuNB-106`及labels
  `implementation=rust, worker-name=jiaxingHaoyuNB-106`，只设置
  `maintenance={enabled:true,message:"M8-RS.6 106 integration scheduling barrier"}`。
- CLI响应为`worker_id=17`、`worker_name=jiaxingHaoyuNB-106`、`before=null`、
  `after={enabled:true,message:<固定值>}`；`before=null`准确表示写入前Worker没有maintenance对象。
  maintenance CLI退出码为0，没有重试。
- 独立GET确认Worker 17收敛为state maintenance，maintenance enabled及message正确；name、labels、IP、
  20150/20151、unreachable false和进程身份均保持。health/metrics为200，Worker 17归属Instance、Rust
  managed运行容器、40000段监听和compute-app均为0。
- 正式证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-worker17-maintenance-20261123T110851Z`，
  manifest SHA-256为
  `deda62ac01c17ca2ae960541453f99d3699b99a7cc8159f2f120a82b88b3bf2a`；manifest自校验和秘密扫描
  均PASS。
- 当前停止位置：`ready_for_review`。maintenance屏障保持；本阶段没有创建Model或启动runtime，验收前
  不进入下一控制面资源创建门。

### 2026-11-24：106 pending控制面创建门写入前漂移停止

- 用户接受下一独立阶段只创建并验证pending控制面资源：目标Model固定为
  `rust-rs6-106-qwen25-05b-gpu0`；前提是Worker 17保持maintenance、目标名称未使用、无Worker 17
  Instance、无Rust managed运行容器、无40000段监听和无GPU compute-app。该阶段不得解除maintenance、
  启动vLLM或占用GPU，任一前提不满足必须零写入停止。
- 2026-11-24写入前即时GET发现Worker 17已从已验证的maintenance漂移为ready，maintenance为
  `{enabled:false,message:""}`；目标Model名称仍未使用，但Worker 17已有Instance 85
  `Qwen2.5-0.5B1-bp6jn`归属。该Instance属于既有Model 12 `Qwen2.5-0.5B1`，状态running、GPU0、
  端口40000，对应容器`gpustack-rs-managed-85`且restart count为0；RTX 5090约使用30.9 GiB并存在
  `VLLM::EngineCore` compute-app。
- 本尝试在任何Server写入前以
  `STOP/maintenance_disabled_and_external_model_running_on_worker17`结束，`write_attempted=0`；没有
  创建目标Model或Instance，没有修改Worker、Model 12、Instance 85、容器、端口或GPU进程。API只能
  证明maintenance当前已关闭，不能可靠归因关闭动作的操作者或流程，故不作推断。
- 封存证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-pending-control-preflight-20261124T014218Z`，
  manifest SHA-256为
  `2da63ae6a65fbf907ae0c3a9fb8c5d6046d952b0d1160cd4cd8e3556b81bc2b5`；秘密扫描PASS。
- 当前停止位置：`maintenance_barrier_lost_external_model_running`。不得直接创建目标Model，也不得擅自
  停止Model 12或其runtime。下一步须重新讨论并授权恢复maintenance屏障；推荐复用D316顺序，先在
  完整保存Instance 85运行基线的情况下只启用maintenance且验证既有runtime完全不变，再由资源所有者
  停止Model 12，最后从全新证据目录重跑pending控制面创建门。

### 2026-11-24：106 pending控制面资源创建门通过

- 用户报告已停止既有模型并把Worker 17置于维护模式。写入前释放门独立确认Worker 17为maintenance、
  maintenance enabled、目标名称`rust-rs6-106-qwen25-05b-gpu0`未使用、Worker 17归属Instance为0、
  Rust managed运行容器为0、40000至40063监听为0、GPU compute-app为0；RTX 5090处于约102 MiB
  驱动基线。本地Qwen2.5-0.5B-Instruct路径和固定Runner digest均存在。
- 接口作用与输入：通过隔离Context只调用一次`model deploy`，创建Server托管的local-path vLLM Model；
  精确Worker为`jiaxingHaoyuNB-106`、local path为
  `/home/wujiaxing/models/Qwen2.5-0.5B-Instruct`、固定Runner digest、GPU0、TP 1、max model length
  2048、GPU memory utilization 0.5、dtype auto及enforce eager。不使用`--wait`，不解除maintenance。
- CLI退出码为0并返回Model 21：名称、source local_path、backend vLLM、backend parameters、
  worker selector、`gpu_ids=["jiaxingHaoyuNB-106:cuda:0"]`、replicas 1和ready replicas 0均符合输入。
  创建响应当下`instances=[]`；执行器在2秒后GET仍未看到Instance，按严格即时门写出STOP后因
  `errexit`在封存前退出。该原始目录
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-pending-control-create-20261124T014919Z`
  固定为`UNSEALED_EARLY_SNAPSHOT`，不得作为正式失败manifest，也没有触发重试。
- 独立只读裁决确认Instance 87在Model创建约5秒后出现；两个间隔快照均为pending，worker ID/name为
  null、GPU indexes为空、port为null。Worker 17持续maintenance，Model 21持续replicas 1/ready 0，
  Rust managed运行容器、40000段监听和GPU compute-app均为0，RTX 5090保持约102 MiB基线。
- 正式裁决目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-pending-control-create-adjudication-20261124T015136Z`，
  manifest SHA-256为
  `e3d9340e3f06008f11f93b601f7a38a26bbcdc00d347f2f053fa94f5c0ddffda`；manifest自校验和秘密扫描
  均PASS。正式结论为PASS，`write_attempted=1`、`write_retried=0`。
- 当前停止位置：`ready_for_review`。本阶段只证明Rust CLI到Rust Server的Model创建、异步Instance
  生成以及maintenance下pending隔离正确；尚未解除maintenance、调度Instance 87、启动vLLM或发起推理。
  后续创建类门应以有限时间的GET最终一致性裁决为准，不能因创建响应暂未附带Instance而重复POST。

### 2026-11-24：106真实调度运行门通过

- 用户接受只解除Worker 17 maintenance并允许Model 21/Instance 87在GPU0启动；异常回滚严格限定为
  恢复Worker 17 maintenance和删除本次Model 21，不得操作其他Model、Instance或容器。本阶段只验证
  调度、容器启动和running，不发起生成请求。
- 写入前门确认Worker 17仍为maintenance，Model 21为replicas 1/ready 0，Instance 87为pending且
  Worker/GPU/port未分配；Rust managed运行容器和40000段监听为0。本地模型和固定Runner digest存在。
  90秒GPU0稳定门取得10个间隔10秒的样本，全部为约102 MiB驱动基线且compute-app为0；写入前即时
  快照再次通过相同控制面、容器、端口和GPU门。
- 回滚watchdog脚本SHA-256为
  `70f12f871dce138ec63e9f95d1884ac24a0b992d718afe004b6c731878d46f00`，独立进程PID 3433623在写入前
  armed。其作用域固定为Worker 17、Model 21和Instance 87；超时或显式触发时先恢复maintenance，再
  验证Model身份后删除Model 21，并只在控制面清理失败时停止精确容器`gpustack-rs-managed-87`。
- 接口作用与响应：CLI只调用一次`worker maintenance disable 17 --yes`，使精确Worker重新可调度；
  返回`worker_id=17`、`worker_name=jiaxingHaoyuNB-106`、before enabled true、after enabled false，
  退出码0且没有重试。
- Instance 87随后绑定Worker 17、GPU0和端口40000，于`2026-11-24T02:02:14Z`观察为starting，
  于`2026-11-24T02:05:01Z`收敛为running。最终两个间隔快照均确认Worker 17为ready且maintenance
  disabled、Model 21为replicas 1/ready 1、Instance 87为running且分配身份不变。
- 运行面验收：唯一Rust managed运行容器为`gpustack-rs-managed-87`，状态running、restart count 0、
  镜像为冻结Runner digest；唯一40000段监听为`10.213.80.106:40000`，GPU0只有目标
  `VLLM::EngineCore` compute-app。Worker health、Worker metrics、vLLM `/health`和vLLM `/v1/models`
  均返回HTTP 200，`/v1/models`包含至少一个模型条目。
- 全部门通过后watchdog于`2026-11-24T02:06:45Z`正常disarm并退出，未生成trigger、未执行回滚。
  正式证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-runtime-release-20261124T015657Z`，
  manifest SHA-256为
  `cb1874483601561dcae673af16b42fb9c43c1434423e98ce869db5ca3b7c8dd4`；manifest自校验和秘密扫描
  均PASS。
- 当前停止位置：`ready_for_review`。成功终态保留Model 21/Instance 87 running、Worker 17 ready和
  maintenance disabled，供下一独立推理与日志门使用；本阶段没有调用chat/completion，也没有清理模型。

### 2026-11-24：106推理通过、CLI日志因Rust Server过滤契约停止

- 用户接受对running的Model 21执行独立推理与日志门，不改变replicas、maintenance、容器或GPU配置。
  正式输入固定为Model `rust-rs6-106-qwen25-05b-gpu0`、prompt
  `Reply with exactly RUST_WORKER_OK.`、max tokens 16、非stream；日志请求固定为Model 21、tail 80。
- `inference models`退出码0并包含目标模型；`inference chat`退出码0，返回非空content
  `Rust worker process is successfully started.`，usage为prompt 38、completion 9、total 47。模型未逐字
  遵循prompt不影响本门链路判定；请求前后Model 21/Instance 87均running、容器ID不变且restart count 0，
  vLLM health为200。
- CLI `model logs 21 --tail 80`退出码30且没有日志正文，错误为该Model有3个ModelInstance而R1日志要求
  恰好1个。原始目录
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-inference-logs-20261124T021214Z`
  在严格日志门返回STOP后因`errexit`于封存前退出，固定为`UNSEALED_PARTIAL_RESULT`；其中推理结果有效，
  但该目录不得作为正式manifest。
- 接口对照确认Rust Server的`GET /v2/model-instances?page=-1&model_id=21`等价查询忽略`model_id`，返回
  全局Instance 83、87和90；其OpenAPI也只声明page、perPage和watch。原始Python GPUStack同一路由明确
  支持model_id过滤，Rust CLI的Model status/logs及deploy wait均依赖该契约，因此Rust Server当前实现
  不符合原始接口。Rust Server的`GET /v2/models/21/instances`正确只返回Instance 87。
- 直接调用`GET /v2/model-instances/87/logs?tail=80&follow=false`返回HTTP 200和7194字节真实vLLM日志，
  证明Rust Server到Rust Worker的精确Instance日志传输链可用；CLI诊断重试仍因被忽略的model_id过滤
  看到3个全局Instance并退出30。该失败不是Worker日志采集、vLLM容器或日志内容失败。
- 诊断期间曾观察18091短暂拒绝连接，随后出现启动于`2026-11-24 10:15:20 +08:00`的新
  `gpustack-server`进程并恢复Server、Worker和vLLM health 200。直接日志请求在拒绝连接后才准备执行，
  现有证据不能证明日志请求导致重启，故因果固定为undetermined，不作推断。重启后Model 21/Instance 87
  持续running、Worker 17 ready、容器restart count 0且GPU0仅有目标compute进程。
- 正式裁决目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8rs6-106-inference-logs-adjudication-20261124T021651Z`，
  manifest SHA-256为
  `021533c45521e4088b170867a62bdea09e4941b3727ad6938d692a9bec1cbd97`；manifest自校验和秘密扫描均
  PASS。
- 当前停止位置：`server_model_id_filter_compatibility_bug`。推理子门PASS，CLI日志子门STOP；不得把直接
  Instance日志PASS冒充CLI日志PASS。下一步须决定双轨修正：Rust Server补齐原始GPUStack的model_id
  过滤契约，同时Rust CLI可改用双方均已实现的规范`/v2/models/{id}/instances`端点进行兼容加固；修改后
  必须补回归测试并在106重跑`model status`、`model logs`，无需重建或重启当前vLLM模型。

### 2026-11-24：Rust Worker模型根目录约束移除并完成90只读验证

- 用户接受按原Python Worker语义修订本地路径：删除CLI `--model-root`、YAML `model_roots`和
  `GPUSTACK_RS_MODEL_ROOTS`。旧CLI参数由Clap拒绝，旧YAML字段由严格反序列化拒绝；正常
  `validate-config`输出不再包含模型根目录。
- Managed ModelFile resolver、Managed planner、Worker文件API和Lab均改为接受Worker进程可见的
  现存绝对路径并解析canonical target。保留相对路径/`..`拒绝、目标存在与类型、分片完整性、递归
  大小与溢出、配置basename与16 MiB限制、GPU门和vLLM只读bind mount。`file-exists`仍可对尚不
  存在的绝对目标返回false。
- 受检入OpenAPI由同一Rust路由定义重新生成。格式检查、`cargo clippy --locked --offline`的
  `-D warnings`门、Worker/CLI全套212项测试以及Rust workspace全套241项测试通过；其中新增旧
  YAML拒绝、旧CLI参数拒绝、任意可见绝对路径、symlink canonicalization和只读模型mount回归。
  仓库`make lint`已尝试，但90缺少`uv`，在pre-commit执行前以`uv: command not found`停止；该环境
  限制未被误记为lint通过，且未修改工作树。
- 产品实现提交为`0b5e7a6a`（`refactor(worker): remove model root requirement`）。提交只包含Rust
  Worker/CLI源码和生成的OpenAPI，不包含凭据、运行证据目录或本地`output/`。
- 90上使用新debug二进制执行无`model_root`的`worker validate-config`，结果`valid=true`且未创建
  data/log路径。公开Worker帮助中`--model-root`已不存在。该命令未注册Worker、未启动listener、
  未连接调度、未创建容器且未占用GPU。
- 真实问题路径`/opt/models/Qwen--Qwen3.8-27B-FP8`解析后保持同一canonical path，运行用户可读；
  目录属主为`dell:dell`、模式`0775`，`config.json`为51350字节，顶层识别到66个权重文件。该门
  只证明路径可见性与新准入契约，不把只读检查冒充vLLM部署成功。
- 用户指定退役的`rust-rs3-worker-90-20261113-r2`已在改动前完成精确清理：PID 3689884优雅停止，
  21150/21151释放，Server记录已不存在，没有归属Managed容器；其data/log目录保留供审计。Python
  Server、Python Worker和其他Rust Worker未被停止或删除。
- 当前停止位置：`implementation_checkpoint_complete`。后续使用
  `/opt/models/Qwen--Qwen3.8-27B-FP8`做真实部署时需单独执行运行验证；本检查点没有把只读路径
  验证冒充端到端部署通过。

### 2026-11-24：90真实模型路径部署与推理验证通过

- 运行门首先确认90仓库位于文档提交`791901fe`且工作树干净；106 Rust Server为v2.2.3，既有
  `worker-90`是Worker 22。旧PID 1017089仍执行提交`4078aa8e6b03`的已删除inode，启动参数包含
  `--model-root /home/wujiaxing2/flowscale-system-validation/models`，因此Instance 91对
  `/opt/models/Qwen--Qwen3.8-27B-FP8`真实返回
  `local model path escapes the configured model roots`。Model 20和ready ModelFile 18均已存在。
- 两个历史平台管理Key均返回401。没有请求新高权限凭据，而是通过临时非active Context引用Worker
  22持久系统token；106只允许该主体维护自身。一次maintenance enable成功，临时Context立即删除。
  该最小权限路径没有修改其他Worker、Model或Instance。
- 停止旧进程前保存其可执行inode和完整argv。新PID 2508470使用相同Worker身份、token、data/log、
  20150/20151和Docker socket启动提交`791901fe`，唯一删除启动参数`--model-root`。health、ready和
  metrics均为200，Server仍识别Worker 22且maintenance保持；自动接管Instance 91后路径错误消失。
- 新的真实阻塞为`unsupported backend parameter --kv-cache-dtype`。Model 20实际参数为
  `--gpu-memory-utilization=0.90`、`--max-model-len=32768`、`--kv-cache-dtype=fp8`、
  `--max-num-seqs=1`、`--dtype=auto`和`--enable-prefix-caching`。实现只新增后三项受控解析与argv
  传递，未开放任意参数；非法dtype、零序列数、重复参数和Worker控制参数继续拒绝。
- 产品提交`b323bbfa`（`feat(worker): support common vllm cache parameters`）已推送。90上
  `cargo fmt --check`、Managed runtime 12项测试、Rust workspace全套241项测试、另9项包/特征测试
  及Clippy `-D warnings`全部通过。因90直连GitHub超时，提交通过仅含一个新提交的1491字节Git bundle
  传输并快进；bundle和临时stash随后删除，90 HEAD、origin跟踪引用和工作树一致。
- 从冻结HEAD构建的二进制报告commit`b323bbfa7983`，SHA-256为
  `9145a5a5c283e267cf352671e0cc2b2513d2048790256e7ff4a53e73caad5df5`。当前版回滚件先保存，再把
  Worker热替换为PID 2562596；health、ready、metrics和持久Worker 22身份均通过，未触发回滚。
- 调度输入固定为Instance 91、Worker 22、GPU indexes `[0]`、端口40000、固定Runner digest和
  `/opt/models/Qwen--Qwen3.8-27B-FP8`。模型顶层约28.77 GiB、66个权重分片。GPU0执行前为0 MiB且
  无compute-app；GPU1只观察，不参与运行。
- Instance 91从error进入starting并创建唯一容器`gpustack-rs-managed-91`。容器命令准确包含三项
  新参数，模型架构解析为`Qwen3_5ForConditionalGeneration`，66/66分片加载完成；Instance最终于
  16:19:42收敛为running，vLLM health为200，GPU0约使用71.6 GiB，GPU1保持0 MiB。
- 推理通过Rust Worker的`POST /v1/chat/completions`代理执行，路由头只指向model 20/instance 91，
  bearer值未记录。正式请求为模型`Qwen--Qwen3.8-27B-FP8`、用户消息
  `Reply with exactly: OK`、`max_tokens=16`、temperature 0、stream false并关闭thinking模板；响应
  HTTP 200、model名称一致、`finish_reason=stop`、assistant content为`OK`。
- 临时maintenance disable成功；顶层Worker state在下一次heartbeat由短暂maintenance收敛为ready，
  maintenance disabled。临时Context已删除。Model 20、ModelFile 18、Instance 91和目标vLLM容器
  作为用户原部署继续运行，未被测试清理；Python Server/Worker、其他Rust资源和GPU1均未操作。
- 运行证据位于
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/d318-model-path-20261124T160347`和
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/d318-vllm-params-b323bbfa`，包含两代受保护
  回滚二进制、PID、构建哈希及Worker stdout；目录和文件不进入Git，未记录secret值。
- 当前停止位置：`ready_for_review`。该门证明路径兼容、Server控制面、ModelFile、Docker/vLLM、GPU0
  和Worker推理代理完整闭环；尚未把宿主机进程证据提升为M8容器化Worker证据，也不自动授权下一
  容器化阶段。

### 2026-11-24：vLLM参数安全透传实现与无重建接管验证

- 用户接受D320分层方案：TP、最大模型长度、显存比例、dtype、remote code、eager及D319三项继续
  由Rust结构化解析；其他合法vLLM argv保序透传。模型/监听/GPU与并行所有权、下载目录、凭据、TLS、
  配置文件和对应下划线别名保持保护，畸形引用、NUL、孤立值及非法flag继续拒绝。
- 产品实现为`VllmOptions.extra_argv`增加空值不序列化的通用argv层，使用`shlex`并对齐Python
  Worker的列表拼接、粘贴命令、引号、内联JSON和行继续符语义。既有三项常用参数仍生成原
  `extra_args`形状，因此当前实例的spec hash不变；CLI/Lab构造显式初始化空通用argv。
- 新增回归覆盖顺序、重复、多值、空格/等号结构化参数、内联JSON、尾随行继续符、保护参数横线/
  下划线别名、孤立值和旧manifest序列化形状。90上Rustfmt、全workspace离线测试及
  all-targets Clippy `-D warnings`全部通过；Worker crate为178项单测、3项特征测试和6项包契约测试。
  第一次最终门因文件上传到错误的`src/runtime.rs`而未覆盖`managed/runtime.rs`最后补丁，判为无效；
  误传文件删除并按正确路径重跑完整门后通过，没有修改运行服务。
- 产品提交`c0ee0c1ab6b88aa1ae97a58962de6f3d6f1dd410`（
  `refactor(worker): pass through safe vllm parameters`）已推送。90弱网同步使用5,556字节Git bundle，
  精确stash七个同内容文件后fast-forward；stash、远端bundle和本地bundle均删除，90工作树干净。
- 从该提交构建的二进制报告commit`c0ee0c1ab6b8`，SHA-256为
  `9977d7bc9c48203351effd7fcc5b810af3d723ab69924946e691638889d31aa7`。构建成功后的第一次身份命令
  错用`version --json`，仅CLI参数解析失败；改用受支持的`--output json version`后身份门通过。
- 正式窗口前发现用户侧运行基线已从Instance 91变化为Instance 95；旧名字容器不存在的预检因此
  STOP且没有写入。重新只读冻结Model 20唯一Instance 95、Worker 22、GPU0和容器
  `gpustack-rs-managed-95`后继续；GPU1的外部任务始终只观察。升级前直连vLLM返回HTTP 200及非空
  生成内容，模型因`max_tokens=8`输出思考文本并以length结束，未把非字面`OK`误判为接口失败。
- 临时非active self Context只引用Worker 22的0600持久系统token。旧PID 2562596运行
  `b323bbfa7983`；其inode先保存为回滚件。启用maintenance后精确停止旧PID，以原argv启动新PID
  3178404。新进程health/metrics、Server心跳和maintenance门通过后观察15秒，再恢复ready。
- 升级前后保持同一Instance 95、端口40000和容器ID
  `f59cb3341115e0059b587f7fd3a1a1873182511bec46f2c2fb77dba649aec072`；容器启动时间仍为
  `2026-11-24T08:33:48.380816276Z`、restart count为0、spec hash仍为
  `f9afcc651007bfaa5e55f050c104f94d041d2b256924ea0780531e4dea9054c4`。升级后及独立后审推理均
  HTTP 200且返回非空内容，证明Worker接管没有重建或重启vLLM。
- 最终Worker 22为ready、unreachable false、maintenance disabled；Model 20的Instance 95仍running
  且绑定GPU0。GPU0 vLLM约使用71.66 GiB；GPU1后审时是外部Python进程约78.998 GiB，本阶段没有
  操作GPU1。临时Context和约178 MiB回滚二进制已删除，持久registration token原文件保持0600、
  单硬链接且未输出内容。
- 证据目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/vllm-parameter-passthrough`：52个文件、
  876,636字节、全部0600、无symlink、秘密扫描0命中；`manifest.sha256`自身SHA-256为
  `2078452196e6885c77067f31459b718acbbb237eac3620575814fbdfdb301228`。原始日志不进入Git。
- 当前停止位置：`ready_for_review`。产品实现、离线兼容门和现有vLLM无重建接管均已完成；通用
  passthrough的真实新参数样本留待后续Server下发时补充。本结果不等同于Worker容器化验证，下一步
  只能由用户审阅并决定是否接受，再继续M8容器化。

### 2026-11-25：vLLM参数安全透传阶段验收

- 用户明确接受D320的产品实现、保护边界、测试结果、90无重建接管、推理和清理报告；阶段状态由
  `ready_for_review`更新为`accepted`。支持提交为产品`c0ee0c1a`和治理`981594fa`，运行证据清单
  SHA-256仍为`2078452196e6885c77067f31459b718acbbb237eac3620575814fbdfdb301228`。
- 本次验收不新增代码、测试或运行操作。未来由Server真实下发新通用vLLM参数时可补充端到端样本，
  但该增量证据不是本阶段阻塞项，也不改变已接受的安全透传契约。
- 当前停止位置：`accepted_and_paused_before_m8`。按用户要求不继续Worker容器化；下一许可动作是先
  讨论用户提出的其他独立问题，必要时再决定是否形成新的计划或修改边界。

### 2026-11-24：M8-EMB文本embedding方案冻结

- 目的与用户决定：用户要求在继续Worker镜像构建前先实现embedding接口，并在审阅完整方案后确认
  按该计划推进。M8-EMB作为M8-B前的横切阶段，不重开M8-A；公开启动保持唯一普通
  `worker run`，不存在或恢复`Managed Runtime`启动模式。
- 最新基线复核：本地与`origin/codex/rust-worker`均为
  `981594fa9ae6d9f4bdd64eb3104c151010a87ed3`，除既有未跟踪`output/`外无工作树改动。当前Worker
  只代理`/v1/chat/completions`和`/v1/completions`，client/CLI没有embeddings，Model类型没有显式
  categories；Python实现已通过通用OpenAI路由和embedding category支持`/v1/embeddings`。
- 漂移裁决：上一轮只读审计的HEAD为`791901fe`，其后产品提交`c0ee0c1a`已经实现安全通用vLLM
  argv透传并由`981594fa`记录。正式方案因此不再为`--runner=pooling`新增专用allowlist或字段，而是
  复用`extra_argv`并验证spec hash、manifest和最终命令。该调整不改变用户接受的能力范围或接口。
- 冻结门禁：EMB.1 Model categories/部署CLI；EMB.2 pooling argv回归；EMB.3 Worker路由与OpenAPI；
  EMB.4 Server client/CLI；EMB.5离线质量门；EMB.6另行授权的90 Python Server/GPU0兼容验证；
  EMB.7另行授权的106 Rust Server审计和端到端验证。真实阶段必须独立preflight、watchdog、cleanup
  和post-audit，GPU1只观察。
- 非目标与授权边界：本检查点没有修改产品代码、连接真实Server、启动Worker/vLLM、创建或删除
  Server资源、操作Docker或使用GPU。rerank、私有pooling、多模态/稀疏embedding、token ID输入、
  跨Worker、embedding Lab及其他后端不属于首版。
- 当前停止位置：`M8-EMB.0 accepted`，`M8-EMB.1 ready_to_implement`。下一步只实现categories和
  `model deploy --category embedding`及离线测试；完成后先交付详细实现报告，用户接受后才进入
  EMB.2。M8-B继续暂停。

### 2026-11-24：M8-EMB.1 Model category与部署CLI实现完成

- 产品实现：提交`6f90926baa251063829b732883cf2b9ed46ce4c7`（
  `feat(cli): support embedding model category`）只修改四个Rust源码/测试文件。`ModelPublic`把
  `categories`提升为默认空数组的类型化字符串列表，既兼容字段缺失，也保留未知未来category；
  `ModelCreate`仅在非空时序列化categories，避免改变未指定category的既有LLM POST形状。
- CLI契约：`model deploy`新增可选`--category`，首版唯一允许值为`embedding`。显式选择后创建请求
  携带`categories=["embedding"]`；未选择时字段完全省略。Worker、local path、Runner、GPU、TP和
  其他参数的既有校验及Server托管创建流程未改变。本门没有提前注入`--runner=pooling`，该行为仍
  属于EMB.2。
- 回归覆盖：client固定fixture继续读取空categories；新增未知值`future-category`保留和字段缺失
  回退测试。CLI mock transport验证embedding请求的精确JSON，并新增默认部署不含categories的回归。
  Worker reconciler测试fixture只补空列表以适配公共类型，没有生产行为修改。
- 90离线证据：Rustfmt和`git diff --check`通过；client v2.2.3契约8项、CLI deploy定向4项、Rust
  workspace全套248项测试全部通过；all-targets Clippy `-D warnings`及workspace locked/offline
  build通过。真实`model deploy --help`只新增可选category且
  possible values为embedding，`worker run --help`中四个历史模式参数仍全部不存在。
- 环境与外部边界：验证使用90既有Rust 1.99.1/Cargo 1.99.1和离线依赖缓存，未连接业务Server、
  未启动Worker或vLLM、未创建/修改Server资源、未操作Docker或占用GPU。90到GitHub push无进度后
  中断，使用SHA-256为`013b77c7372694e9fcc48d7bdf9b3ed779c5565ad8faafed1473533e984a57da`的
  2.3 KiB单提交bundle传回本机并由本机推送；bundle和源码传输包均已从90删除，本地/GitHub/90
  最终源码提交一致，90及两端已跟踪文件均干净；本地既有未跟踪`output/`未进入提交。
- 当前停止位置：`M8-EMB.1 ready_for_review`。用户接受本阶段详细报告后才允许进入EMB.2，验证
  `--runner=pooling`经现有安全`extra_argv`贯穿spec hash、manifest和最终命令；M8-B及所有真实
  Server/Docker/GPU阶段继续暂停。

### 2026-11-24：M8-EMB.1验收与runner语义修订

- 用户验收：用户接受M8-EMB.1的字段、CLI、兼容性和248项workspace回归报告，产品提交
  `6f90926b`及治理提交`25cf7b2c`保持有效，M8-EMB.1标记为`accepted`。
- 语义澄清：Model category是GPUStack控制面元数据，vLLM runner是数据面执行方式。原catalog既有
  显式`--runner=pooling`的模型，也有依赖vLLM自动识别的embedding模型，因此不能从
  `category=embedding`暗中强制runner。
- 用户决定：EMB.2新增独立`--runner auto|pooling`，默认auto且不下发runner参数；只有显式pooling
  才生成`--runner=pooling`并进入D320安全`extra_argv`。正式实验命令必须显示选择，其他runner值由
  CLI拒绝。该修订不改变categories、Worker API、Server路由或后续真实环境边界。
- 当前停止位置：`M8-EMB.2 ready_to_implement`。下一步只实现CLI runner选择和离线贯穿回归，
  不连接Server、不启动Worker/vLLM、不操作Docker或GPU；完成后仍须先交付详细报告和用户验收。

### 2026-11-24：M8-EMB.2显式vLLM runner选择实现完成

- 产品实现：提交`a20abc39919b21cfa052db37135e987bc81dce67`（
  `feat(cli): select vllm runner explicitly`）只修改CLI部署编排与Worker运行时测试两个Rust文件。
  `model deploy`新增`--runner auto|pooling`，默认auto不下发runner参数；显式pooling才把
  `--runner=pooling`追加到Model创建请求的`backend_parameters`。category和runner继续保持正交。
- 贯穿契约：Worker沿用D320通用`extra_argv`，没有新增专用解析器或第二套运行路径。新回归以同一
  fixture比较auto与pooling，验证pooling参数进入`WorkloadSpec`、改变spec hash、同步进入容器label、
  通过manifest校验和序列化，并保序到达最终`vllm_command()`。CLI精确JSON回归同时验证TP、runner、
  max-model-len和enforce-eager的顺序；默认请求仍只有既有TP参数，未知runner在解析期被拒绝。
- 90离线证据：Rustfmt和`git diff --check`通过；CLI deploy定向5项、Worker贯穿定向1项以及Rust
  workspace全套250项测试全部通过；all-targets Clippy `-D warnings`与workspace locked/offline
  build通过。真实CLI help显示默认auto及唯一值auto、pooling，`worker run`中四个历史模式参数仍
  全部不存在。
- 环境与同步：验证使用90既有Rust 1.99.1/Cargo 1.99.1及离线依赖缓存。2.1 KiB产品bundle仅作
  回退传输件；90直接push成功后已连同前序docs bundle、源码传输包和临时测试日志精确删除。
  90、GitHub和本地源码HEAD均为`a20abc39`，90工作树干净，本地只保留用户既有未跟踪`output/`。
- 外部边界与停止位置：本门没有发起业务Server请求、启动或重启Worker/vLLM、创建Server资源、
  操作Docker或占用GPU。当前为`M8-EMB.2 ready_for_review`；只有用户接受本阶段详细报告后才允许
  实现M8-EMB.3生产`POST /v1/embeddings`路由，M8-B及真实环境门继续暂停。

### 2026-11-24：M8-EMB.2验收与M8-EMB.3启动门

- 用户验收：用户接受M8-EMB.2的CLI语义、D320贯穿实现、250项workspace回归与外部零影响报告。
  产品提交`a20abc39`和治理提交`78c4c592`标记为`accepted`。
- 漂移审计：当前分支、GitHub和90已验证基线均为`78c4c592`；唯一公开入口仍为普通
  `worker run`，七项全局readiness、同一健康route table及既有认证边界未变。EMB.3不引入新依赖、
  新状态或第二套代理，只把冻结的embedding路径接入现有推理router，因此结论为`aligned`。
- 当前停止位置：`M8-EMB.3 ready_to_implement`。下一步只实现生产`POST /v1/embeddings`路由、
  同源OpenAPI、静态artifact、人工指南和离线回归；不连接业务Server、不启动Worker/vLLM、不操作
  Docker或GPU。完成后先交付详细实现报告和用户验收，再进入EMB.4。

### 2026-11-24：M8-EMB.3 Worker embedding接口实现完成

- 产品实现：提交`0214c8717bd25b887cf9ca48cb05a27de42d9880`（
  `feat(worker): proxy embedding inference`）在既有生产`inference_routes`注册
  `POST /v1/embeddings`。handler只把固定路径交给共享`proxy_managed_inference`，因此继续复用
  Worker/Cluster双凭据认证、严格destination解析、内部健康route table、16 MiB请求上限、敏感与
  hop-by-hop header清理以及上游状态、header和body透传；未增加请求schema拦截、向量计算或变换。
- 接口与文档：同一Rust路由定义生成运行时OpenAPI和静态
  `rust/docs/openapi/worker-managed.openapi.json`。规范保持OpenAPI 3.1.0，embedding操作只声明
  `application/json`请求/200响应、两种security scheme及`200/400/401/404/413/500/502`状态。
  Worker API指南、架构和当前协议同步为三条推理路径；历史决策与旧实验记录未改写。
- 回归覆盖：合法字符串数组输入与float响应逐字节透传到精确的本机
  `http://10.213.80.90:40000/v1/embeddings`；Cluster token被Worker消费，Authorization与内部
  destination header不会到达vLLM，响应中的Authorization也被删除。独立回归证明未认证请求返回
  401、缺失destination返回400、未知实例返回404、超过16 MiB返回413，四类请求均不会调用上游。
- 离线质量门：90固定Rust 1.99.1/Cargo 1.99.1下Rustfmt和`git diff --check`通过；embedding路由
  定向2项、OpenAPI路由与静态漂移定向门通过，workspace 252项测试全部通过；all-targets Clippy
  `-D warnings`及workspace locked/offline build通过。CLI审计确认四个历史Worker模式参数仍不存在。
- 无效非计分尝试：第一次从`rust/`工作目录生成静态规范时错误使用`../docs/...`，`install`因目标
  不存在而失败，未覆盖任何仓库文件，随后漂移测试按预期失败。改用正确的`docs/openapi/...`后由
  同一生成器重新输出，JSON解析和逐字节漂移测试通过；失败尝试不计入验收证据。
- 安全与外部边界：新路由只位于既有inference认证层，未增加租户查询或记录秘密；OpenAPI秘密
  扫描回归继续通过。本阶段未连接业务Server、未启动或重启Worker/vLLM、未创建Server资源、未操作
  Docker或占用GPU。90到GitHub push超时后使用SHA-256为
  `5c0b0aeec4991642acfd414b2c6a0388e5a6604e809238da6848e2838e7f15c0`的2.8 KiB单提交
  bundle回传本机并推送；全部传输件和测试日志已精确删除，90工作树干净，本地仅保留用户既有
  `output/`。
- 当前停止位置：`M8-EMB.3 ready_for_review`。用户接受详细报告后才允许进入M8-EMB.4，增加
  Server `/v1/embeddings` client与非流式CLI；M8-B和真实Server/Docker/GPU门继续暂停。

### 2026-11-25：M8-EMB.3验收与M8-EMB.4启动门

- 用户验收：用户接受M8-EMB.3的生产路由、共享代理实现、安全边界、OpenAPI和252项workspace
  回归报告。产品提交`0214c871`与治理提交`5a4c750a`标记为`accepted`。
- 漂移审计：本地、GitHub和90基线均为`5a4c750a`；唯一公开入口、Worker route table、Server权威
  模型流程和真实阶段授权边界未变。EMB.4只扩展现有Server client和CLI命令树，不增加依赖、直连
  Worker路径、流式协议或运行时状态，结论为`aligned`。
- 当前停止位置：`M8-EMB.4 ready_to_implement`。下一步实现非流式embeddings client、重复input与
  可选encoding-format请求、完整JSON和有限table摘要，并补URL/认证/请求、float/base64响应、错误
  脱敏和chat/completion无回归测试；不连接真实Server、不操作Worker、Docker或GPU。

### 2026-11-25：M8-EMB.4 Server client与CLI实现完成

- 产品实现：提交`92184388070f961e8bbc1fbed4a3ec3c84691829`（
  `feat(cli): invoke embedding inference`）为既有`ServerClient`增加带操作员token的非流式
  `POST v1/embeddings`，复用统一URL拼接、JSON编码、超时、错误解码和secret脱敏；没有新增传输层
  或Worker直连入口。
- CLI契约：新增
  `inference embeddings --model --input [--input ...] [--encoding-format float|base64]`。单个input
  保持OpenAI兼容字符串，多次input按原顺序生成数组，省略encoding-format时请求中也省略该字段；
  空模型、缺失或空input及未知编码在传输前拒绝。命令始终使用active Context指向的Server。
- 输出契约：JSON模式对Server完整响应做语义等价输出，不删除向量或usage字段。table模式验证响应
  结构后输出model、prompt/total tokens、每项index、dimension、encoding及有限preview；float维度
  使用数组长度，base64只接受标准字符与padding并按解码后的float32字节数计算维度。非法响应在
  人类可读模式按client contract错误失败，不猜测或截断为成功结果。
- 回归证据：client测试验证精确URL`/base/v1/embeddings`、POST、JSON accept、请求body、超时和
  401正文中的操作员token脱敏；CLI测试验证单/多输入请求、字段省略、float完整JSON、float/base64
  table摘要、预览上限及参数fail closed。固定fixture只包含合成模型和向量，不依赖网络、数据库或
  GPU。
- 90离线质量门：固定Rust 1.99.1/Cargo 1.99.1下Rustfmt与`git diff --check`通过；client定向1项、
  CLI embedding定向3项和workspace全套256项测试通过；all-targets Clippy `-D warnings`及workspace
  locked/offline build通过。第一次Clippy只报告可用`is_multiple_of`替代手写取模，修正两处后重新
  执行定向测试、Clippy、完整256项测试和最终构建，全部退出0；前次结果不作为最终计分证据。
- 同步与外部边界：本地和90的六个实现/fixture文件在提交前逐项SHA-256一致。90生成单提交Git
  bundle并由本机fast-forward后推送GitHub；用户既有未跟踪`output/`未暂存或修改。本阶段未连接
  业务Server、未启动或重启Worker/vLLM、未创建或修改Server资源、未操作Docker或占用GPU。
- 当前停止位置：`M8-EMB.4 ready_for_review`。下一步只允许用户审阅实现与验证报告；接受后才能
  标记EMB.4为`accepted`并进入M8-EMB.5聚合离线质量门。M8-B及EMB.6/EMB.7真实环境验证均未授权。

### 2026-11-25：M8-EMB.4验收与M8-EMB.5聚合门冻结

- 用户验收：用户接受M8-EMB.4的Server client、CLI单/多输入与编码契约、完整JSON/有限table输出、
  secret脱敏和256项workspace回归。产品提交`92184388`与治理提交`6d7841cd`标记为`accepted`。
- 漂移审计：本机和GitHub基线均为`6d7841cd`，本地仅有用户既有未跟踪`output/`。EMB.5不修改
  产品代码、接口、依赖、验收解释或真实环境，只在同一HEAD复验EMB.1至EMB.4及既有推理能力，
  结论为`aligned`。
- 固定聚合门：执行workspace Rustfmt、`git diff --check`、locked/offline workspace test与build、
  all-targets Clippy `-D warnings`和OpenAPI漂移测试；同时确认category部署、显式pooling贯穿、Worker
  embeddings认证/路由、Server client/CLI float与base64、错误/header边界以及chat/completion回归
  均由当前测试集覆盖。任何失败均保持EMB.5未通过，不以分阶段旧结果替代本次聚合结果。
- 授权边界与停止位置：`M8-EMB.5 ready_to_run`。本门只允许90上的离线编译、测试与静态审计，不
  连接业务Server、不启动Worker/vLLM、不创建或修改Server资源、不操作Docker或GPU。通过后状态
  只能进入`ready_for_review`；M8-EMB.6 Python Server/GPU0真实兼容门仍须另行讨论和授权。

### 2026-11-25：M8-EMB.5聚合离线质量门完成

- 固定输入：治理HEAD及90的origin跟踪引用均为
  `6cbb082e818debbbfa818ea98b924c28ee8fc4d9`，Rust/Cargo均为1.99.1，工作树干净，Cargo.lock在
  `CARGO_NET_OFFLINE=true`下可解析。本地仅有用户既有未跟踪`output/`，未进入同步或质量门。
- 格式与测试：workspace Rustfmt和`git diff --check`通过；
  `cargo test --workspace --locked --offline`共256项通过、0失败。各测试二进制通过数为
  36、7、5、5、8、5、181、3和6，doc-test为0项，合计与前一阶段基线一致。
- 契约覆盖：本次完整日志明确包含默认LLM部署不发送category、CLI embedding参数/float/base64、
  Server client路径与token脱敏、pooling runner贯穿spec hash/manifest/最终命令、Worker embeddings
  认证/路由/body上限、OpenAPI artifact漂移，以及既有chat/completion和stream chunks回归。
- 静态与构建：`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`通过且无
  warning；`cargo build --workspace --locked --offline`通过。构建二进制报告commit
  `6cbb082e818d`、target `x86_64-unknown-linux-gnu`和toolchain 1.99.1。
- CLI与漂移后审：真实`inference embeddings --help`显示必需model/input、可重复input和可选
  float/base64编码；`worker run --help`继续不含`control-plane-only`、`resource-api-only`、
  `managed-file-only`或`managed-runtime`。测试和构建后HEAD未变，工作树及`git diff --check`通过。
- 外部边界：本门没有修改产品代码，没有连接业务Server、启动或重启Worker/vLLM、创建或修改
  Server资源、调用Docker或占用GPU；只使用90既有Rust工具链和本地依赖缓存。
- 当前停止位置：`M8-EMB.5 ready_for_review`。下一步只允许用户审阅聚合质量报告；接受后才把
  EMB.5标记为`accepted`并讨论、冻结EMB.6 Python Server/GPU0兼容门。EMB.6真实运行与维护窗口
  均未授权，M8-B继续暂停。

### 2026-11-25：M8-EMB.5验收与M8-EMB.6现场差异审计

- 用户验收：用户接受M8-EMB.5在固定HEAD`6cbb082e`上的256项workspace测试、OpenAPI漂移、
  all-targets Clippy、locked/offline build和外部零影响报告；记录提交`c07b841f`保持有效，EMB.5
  标记为`accepted`。
- 只读现场：90本机Python Server和Python Worker health均为200；统一Rust `worker run`当前连接
  106 Rust Server而非本机Python Server，并管理容器`gpustack-rs-managed-95`。GPU0约占72.4 GiB，
  GPU1外部任务约占80.7 GiB，本地未发现BGE/E5/GTE embedding缓存。
- Runner身份：现有不可变镜像为
  `quay.io/gpustack/runner@sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`，
  标签报告vLLM 0.25.1；Instance 95容器ID和restart count只读记录，未执行stop/start/rename。
- 候选但未冻结：建议使用`BAAI/bge-small-zh-v1.5`，其safetensors约95.8 MB、中文向量维度512，
  以固定revision和逐文件SHA-256下载到独立绝对路径，并显式选择`category=embedding`与
  `runner=pooling`。revision、下载方式和最终目录身份须在用户接受方案后由预检冻结。
- 漂移裁决：原EMB.6只描述90 Python Server/GPU0门；临时释放GPU0现在会影响106 Worker及其
  workload，属于`intentional change pending`。不得在未讨论恢复语义和取得维护授权时停止现有
  Worker/容器、删除或修改Instance 95，也不得改用GPU1绕过固定边界。
- 当前停止位置：`M8-EMB.6 discussion_pending`。下一步向用户提交隔离、维护、恢复、正式验收和
  失败回滚方案，并明确选择“等待GPU0自然释放”或“授权临时暂停并原样恢复106 workload”。本条
  只记录只读事实，不构成下载、凭据、Server写入、Docker或GPU授权。

### 2026-11-25：M8-EMB.6方案接受与EMB.6A准备

- 用户接受D325的独立Python Server Worker、固定GPU0、106 workload停止但不删除、精确恢复、
  watchdog、cleanup和post-audit方案；本次只授权EMB.6A模型与工具准备，真实维护窗口未授权。
- 固定模型revision为`7999e1d3359715c523056ef9478215996d62a620`。选择11个运行文件，合计
  96,378,336字节；`model.safetensors`为95,827,648字节，SHA-256为
  `354763b9b1357bc9c44f62c6be2276321081ed2567773608c0d0785b61d5a026`。fixture同时固定完整
  文件manifest、512维、最大长度512和CLS pooling。
- 工具实现按统一生命周期拆为共享identity门、模型原子安装、只读preflight、一次性授权executor、
  30分钟watchdog、精确cleanup、独立post-audit和无授权拒绝self-test。脚本只通过受保护文件和curl
  配置FD读取凭据，正式动作由固定HEAD、preflight manifest和一次性nonce共同解锁。
- 模型已安装到90的固定只读目录；首次安装和幂等复验均通过，目录模式0555、11个文件模式0444。
  安装后本机Python Server、Python Worker和106 Server health均为200；只读GPU观察仍只看到既有
  GPU0/GPU1进程，本阶段没有启动Worker/vLLM、创建Server资源、调用Docker写操作或使用GPU。
- 当前等待把工具固定为Git提交并在该HEAD重跑语法、自测、模型身份、服务/GPU无影响检查及证据
  封存。完成后M8-EMB.6A进入`ready_for_review`，不会自动进入凭据或维护阶段。

### 2026-11-25：M8-EMB.6A固定复验与现场漂移

- 工具提交：`b01a7829099fe771e0729a758600be0b39796680`（
  `test(worker): prepare embedding compatibility gate`）。90到GitHub直接push无进度后中断，改用SHA-256为
  `a8f00b9eda0cd76376491b5735af04ba2bfe566c71d4b745a5a2cb648eab600d`的单提交bundle传回本机，
  校验目标tree完全一致后fast-forward并推送。
- 清理回归：清除下载stage时发现GNU `unlink`每次只接受一个路径，而helper的批量`-exec ... +`
  会失败。修复提交`01162a57a10def01f14d467aa7533ee83bf20980`改为逐文件unlink，并新增含两个
  文件、嵌套目录和symlink的回归；首次失败未删除任何正式模型、证据或服务资源，修复后精确stage
  清理通过。该提交也经校验bundle同步，本地、GitHub和90源码一致且90工作树干净；本地只保留用户
  既有未跟踪`output/`。
- 固定HEAD复验：全部8个脚本通过`bash -n`；self-test的语法、禁止宽泛操作/GPU1设备请求、进程
  identity正反门、无维护授权拒绝、模型身份、证据可执行副本权限六组检查全部通过。90未安装
  shellcheck，因此该可选静态工具未计入通过门。
- 模型结果：11个文件、96,378,336字节、revision
  `7999e1d3359715c523056ef9478215996d62a620`和逐文件SHA-256再次通过；模型目录0555、文件0444，
  第二次安装返回`already_valid`，证明幂等且未改写模型。
- 外部零影响门：Python Server、Python Worker、Python metrics和106 Rust Server均返回200；实验
  端口20250/20251空闲，实验Worker进程为0。`b01a7829`的初始证据保留为修复前记录；最终计分证据
  在`01162a57`重新生成，目录为
  `/home/wujiaxing2/.local/state/gpustack-rust-worker/evidence/m8emb6/emb6a-01162a57`，manifest文件
  SHA-256为`dc40494b5c860d776b463d199549f7d9d07c0e980c0857191f16f704983b749f`，完整校验和秘密扫描通过。
- 后置只读漂移：GPU0现在由宿主机外部`/home/ckpt/.../python`任务占用约80.7 GiB；GPU1由106
  Rust Server管理的Instance 101容器占用约71.7 GiB，容器ID为
  `044dc48a27b434bc7765556ac900014a7ea53481f65519c2a6a06b3bc0eb0318`、restart count 0。原
  `gpustack-rs-managed-95`已不存在，90上的普通Rust Worker仍连接106并运行。没有停止、修改或
  重启上述任何进程、容器或Server资源。
- 裁决：M8-EMB.6A为`ready_for_review`；外部漂移不影响模型/工具准备结论，但使D325基于Instance
  95/GPU0的恢复协议失效。M8-EMB.6B为`intentional_change_pending`，必须先讨论新隔离方案；现有
  executor不得执行，GPU0外部任务和GPU1 Instance 101均不在当前操作授权内。

### 2026-11-25：M8-EMB.6迁移106并直接更新Worker

- 用户修订：真实embedding验证改在106运行Rust Worker，但仍连接90既有Python Server，以保留
  Python控制面兼容目标。106直接更新最新二进制，不在独立target构建，也不恢复旧可执行文件；实验
  结束只要求恢复原模型实例和Worker稳定身份，并让原Worker由最新二进制接管。
- 106只读基线：主机只有一张RTX 5090，GPU0 UUID为
  `GPU-be80b448-dd25-a523-676f-a279bf5c9c9c`。Worker 17（`jiaxingHaoyuNB-106`）连接106 Rust
  Server，管理Model 21、Instance 87和容器`gpustack-rs-managed-87`；模型健康端口为40000。原
  Worker data、token、identity和manifest均存在，容器restart count为0。
- 源码与构建：106仓库从`b530fb9f`fast-forward到治理HEAD`f0345bb6`，在既有
  `rust/target`执行locked/offline workspace build成功；新二进制SHA-256为
  `5cfa315f3342a62b675048e596eaa2bb4da788c3d369172aa939ed39aa6656eb`并报告commit
  `f0345bb6b7fd`。旧Worker进程仍持有已删除inode并保持health/ready/metrics 200，未发生重启；
  Model 21和端口40000仍健康。
- 网络与Server门：106可以访问90 Python Server及Python Worker；90也可以访问106预留Worker端口
  和现有模型端口。90当前副本数大于0的两个Model都精确绑定`rust-m3d-r760xa`及其GPU ID，因而
  不会调度到唯一实验名`rust-m8emb6-106`。正式preflight仍须重新执行同一fail-closed检查。
- 治理裁决：D326取代D325的执行主机和旧二进制恢复细节。旧90脚本禁止正式执行；下一步实现106
  专用普通用户工具、准备只读BGE模型和受保护凭据，再执行无写入preflight。当前停止位置为
  `M8-EMB.6B-106 tooling_in_progress`，没有停止Worker/容器、修改Server资源或启动新GPU任务。

### 2026-11-25：M8-EMB.6B-106工具、模型和只读preflight完成

- 工具提交：`f39b231b`建立106专用runbook、标准库JSON校验器、模型/Context准备和只读preflight；
  `f844c5ba`修正非交互shell在检查Cargo前未加载固定Rust环境；`674bff44`把恢复UUID权威来源改为
  原data目录的`managed/worker-identity.json`并与容器label交叉验证；`7c0769df`增加一次性授权
  executor、幂等cleanup、30分钟watchdog和独立post-audit。旧90工具明确标记为历史方案。
- 凭据与模型：90的Python operator token和Cluster registration token通过双密钥`scp -3`流式
  传到106，没有在本机落盘或输出内容；目标文件均为0600、单硬链接。隔离Context文件同时固定90
  Python Server和106 Rust Server。BGE stage精确为11个文件、96,378,336字节，经revision及逐文件
  SHA-256验证后原子安装到固定路径，目录0555、文件0444。
- 自测：最终工具7组全部通过，包括Shell/Python语法、非交互Cargo、已删除可执行文件身份正反门、
  仅删除废弃`--model-root`的恢复argv、缺失授权拒绝、宽泛破坏命令扫描和模型/证据manifest。
  runtime Python无超过88字符的行，仓库`git diff --check`和工作树检查通过。
- 非计分失败：第一次preflight在创建证据前发现非交互PATH没有Cargo，前移环境加载后修复；第二次
  在原资源门发现Rust Server Worker响应不含`uuid`，改为本地identity与容器label双重固定。两次
  都发生在maintenance、进程停止和Docker写操作之前；第二次STOP证据已封存，不作为通过依据。
  一次拒绝测试收尾误把两个文件传给GNU `unlink`，两份无秘密临时日志随后逐个删除，不影响拒绝门。
- 通过证据：`674bff44`开发preflight先通过；加入正式工具后，`7c0769df`重新构建最新二进制并完成
  7步只读preflight，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8emb6-106/preflight-7c0769df-formal`，
  manifest SHA-256为`069a59b9c913caf1adb480c4d2622b9103b1d0781ea1202c2dfc591378e2a950`。
  真实executor使用不存在的授权文件退出1且没有创建formal/cleanup目录。
- 当前停止位置：记录提交后要在最终HEAD再跑一次只读preflight，使授权绑定最终治理提交。之后状态
  为`ready_for_maintenance_authorization`；尚未改变maintenance、停止Worker/容器、创建实验Server
  资源或启动BGE，正式窗口必须由用户明确授权。

### 2026-11-25：M8-EMB.6C-106正式embedding兼容门完成

- 授权与边界：用户在审阅维护范围和模型位置后明确继续。每次正式执行均使用0600一次性JSON绑定
  当次HEAD、preflight manifest和随机nonce；每次工具修正都使旧授权失效并重新运行7组自测及
  7步只读preflight。所有窗口只操作106 Worker 17、原Instance 87容器、唯一实验身份和GPU0，
  没有删除原Model、Instance或容器。
- 非计分attempt 1：`e0a765d6`的watchdog直接执行0644 `executor.sh`而返回126，formal/cleanup目录
  均未创建，Worker和模型保持200。`a5b7e349`改为显式`bash`调用executor/cleanup并增加完整wrapper
  拒绝测试；旧授权删除。
- 非计分attempt 2：Model 37、Instance 57完成全部embedding业务门，但cleanup把已终止、尚未由
  父executor回收的实验Worker僵尸进程误判为存活。首轮cleanup保留FAIL，watchdog第二次幂等cleanup
  PASS，独立post-audit manifest为
  `ecbc4fc6b63a09b51ea5d15fc6bc8eeacc365bfe46e3373d355304bd8ee4527e`并证明完整恢复。
  `4008a0ec`增加`/proc`状态识别、`waitpid`回收及真实僵尸回归。
- 非计分attempt 3：Model 38、Instance 58到达running，Worker与vLLM健康，但第一条Server float
  请求在Python Server/Higress ingress更新窗口内建立并于120秒后返回传输失败。cleanup和独立
  post-audit均PASS，后者manifest为
  `fd6295b0651d3e34c8d8604f47c508a6b2bdf9ac1eb6f3f4743eaee94dea0c43`。90 Server日志证明ingress
  创建与running实例更新相差约4分钟；`668bf92b`增加20秒单次、最多12次、间隔5秒的Server路由
  就绪探针，并以第一次退出30、第二次返回JSON的真实子进程回归验证重试契约。
- 最终attempt 4：最终preflight目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8emb6-106/preflight-668bf92b-final`，
  manifest SHA-256为`6a88d29d767778477d055dbb9be3ad9b6b78d94e5a49882fa47aec0646cd2380`。
  Model 39、Instance 59、容器
  `60aed8a11913d78b6a516bc3f69b4a448a3823514d92372b910c7f5ea234ed5c`和spec hash
  `adaacdf64717b0057d5e176bdc4b082cdb52c1b9940ed193e25977acf6830995`被精确固定；restart count为0。
- 业务证据：状态序列包含`pending -> analyzing -> scheduled -> initializing -> downloading -> starting
  -> running`；Model categories为`["embedding"]`，Runner命令含pooling且DeviceRequest只含106
  GPU0。双输入float均512维，base64解码为2,048字节，table与Worker直连均报告512维；三次重复
  推理均512维且容器ID、spec hash和restart count不变。
- 正式结果：formal为PASS（`smoke_passed=true`、`cleanup_ok=true`），manifest SHA-256为
  `ee00c7229f2b2e855fc7c705f39332c07fa7a16348fef05d72c33b534bc01a92`；cleanup为PASS，manifest为
  `b099715581429068b3fc4c50493c268134015510512ea90f25eb40aba13627c9`；独立post-audit为PASS，
  manifest为`53a4ec02e43c742f275051dc8a9fe8afdaf943ec001981b2426054b34de21f25`。四个证据目录均逐文件
  SHA-256复核通过。
- 恢复结果：实验Worker、Model、Instance、ModelFile、容器、manifest、端口、data/log全部归零；
  原Worker ID 17/UUID、Model 21、Instance 87、容器ID、Runner镜像、spec hash、GPU UUID和
  maintenance=false恢复。恢复Worker运行`668bf92b`最新二进制；90 Python Server、106 Rust Server、
  Worker health/ready/metrics和原Qwen模型均返回200，106工作树与origin跟踪引用一致。
- 当前停止位置：`M8-EMB.6 ready_for_review`。短期operator Context/API key、registration token和
  固定模型暂保留；用户接受详细报告后执行凭据退役并标记`accepted`，不得自动进入EMB.7或M8-B。

### 2026-11-25：M8-EMB.6验收与106实验凭据退役

- 用户验收：用户审阅最终attempt 4的部署、两条推理路径、float/base64、重复请求、完整cleanup、
  独立post-audit和原现场恢复报告后明确同意收口，M8-EMB.6更新为`accepted`。
- 退役范围：精确删除106上的`m8emb6-106-python-operator-token`、
  `m8emb6-106-registration-token`、`m8emb6-106-contexts.json`和已使用的一次性授权输入；四个路径
  均复核为不存在。没有删除固定BGE模型、证据目录或106日常代码维护SSH密钥。
- 共享凭据边界：本阶段复用90既有operator和Cluster registration凭据并只在106建立副本，没有
  新建独立Server API Key。90的两个原始文件继续为0600、单硬链接且owner不变，未读取内容、未撤销
  或删除，避免影响现有Worker及其他实验。
- 退役后复核：106 Worker health/ready/metrics、原Qwen模型和Rust Server均返回200；90 Python
  Server health及Python Worker health/metrics均返回200。106固定BGE目录保持0555、11个文件、
  96,378,336字节，原`gpustack-rs-managed-87`容器继续运行。
- 当前停止位置：`M8-EMB.6 accepted`。固定模型与证据链作为可复验资产保留；下一步只允许讨论并
  冻结M8-EMB.7，不因本次验收自动授权新的Server写入、维护窗口、Docker或GPU操作，M8-B仍暂停。

### 2026-11-25：M8-EMB.7只读基线与外部开发等待门

- 只读识别：106运行的是独立`/home/lenovo/rust-server`构建的`gpustack-server`，版本响应为
  v2.2.3、Rust实现、commit `2190f6d`。Worker重写仓库不包含该Server源码，当前`wujiaxing`账号
  也不能读取Server工作树；本阶段不得在Worker仓库伪造Server实现或让CLI绕过Server。
- 临时接口基线：无凭据`GET /v1/models`进入认证并返回401；当时的OpenAPI未声明
  `/v1/chat/completions`、`/v1/completions`或`/v1/embeddings`，对应POST返回404。审计期间Server
  进程发生一次重启并恢复health 200，说明现场正有开发或部署漂移；这些结果只用于说明必须重新
  冻结版本，不能判定待交付的新embedding接口失败。
- 用户裁决：Rust Server开发方正在实现新的embedding接口，等待其开发和部署完成后再测试。
  M8-EMB.7更新为`waiting_on_rust_server_embedding_interface`，不继续认证请求、CLI推理或源码修改。
- 恢复门：开发方提供已部署commit/版本后，先执行无凭据只读OpenAPI、认证顺序和路由基线，再单独
  讨论现有Qwen无回归及BGE端到端门。当前不准备凭据、不改变Worker/Model/Instance/maintenance，
  不操作Docker或GPU；M8-B继续暂停。

### 2026-11-25：M8-EMB.7 Rust Server新接口验证与最终链安全停止

- 部署识别：开发方确认新接口已部署且只保留一个Server进程。项目按用户修订以实际行为而非未提交
  的Git commit作为身份门；进程在短观察窗口中唯一且health连续200。动态`POST /v1/embeddings`
  虽未出现在OpenAPI，但业务404正文证明路由已注册。
- 非阻塞差异：无凭据请求已存在模型返回401，不存在模型先返回404，存在模型名枚举差异；OpenAPI
  也未声明embedding路径。用户明确决定这两项不影响本次功能测试，保留为Rust Server差异但不作为
  EMB.7当前阻断门。
- Server功能链：使用现成Model 17 `Qwen3-VL-Embedding-2B-new`、Instance 98和Worker 24验证新
  接口。float和base64均返回2048维；双输入返回两个2048维向量；三次重复float请求均成功且Instance
  保持running、restart count 1。不存在模型的已认证CLI请求按预期返回404。该证据只证明Rust
  Server解析、目标选择和转发，不冒充106 Rust Worker最终链。
- 最终链预检：Worker 17 ready且非maintenance；Model 21 ready，精确GET确认Instance 87在Worker
  17/GPU0/端口40000 running；原容器`3233adac6f2a`、Qwen健康和约17.3 GiB显存基线稳定。固定BGE
  目录为0555、11个文件、96,378,336字节。使用既有0600管理凭据引用创建独立Context，未复制或
  输出secret；30分钟watchdog只允许按唯一名称删除实验Model。
- 唯一部署请求：CLI创建Model 23 `m8emb7-bge-small-zh-gpu0`，固定Cluster 1、Worker 17、GPU0、
  `categories=["embedding"]`、`--runner=pooling`、max length 512、显存比例0.1、eager、固定Runner
  digest和固定BGE路径。Server正确持久化全部字段，但CLI等待超过3分钟、随后10个间隔10秒的样本
  始终显示目标ModelInstance为0；没有创建容器、端口或新增GPU进程。
- 裁决与恢复：结果为`STOP/server_did_not_create_model_instance`，归属Rust Server的Model副本
  控制面。项目没有手工POST ModelInstance、没有直连Worker部署，也没有停止原Qwen来绕过问题。
  Model 23精确删除后目标资源为0；watchdog disarm并删除，隔离Context删除，管理凭据保留。精确
  Instance 87、同一原容器、Server/Worker/ready/Qwen健康和GPU基线全部恢复或保持。
- 当前停止位置：`M8-EMB.7 waiting_on_rust_server_instance_creation`。Rust Server修复后应使用新
  模型名重跑同一最终链；M8-B继续暂停，本结果不能标记为accepted。

### 2026-11-26：M8-EMB.7副本归因修正与独立复核

- 开发者复核：隔离环境中的普通Model和embedding Model均能自动生成实例；使用现场数据执行副本
  对账可为Model 23生成pending实例；106线上创建诊断embedding Model 24后约1.2秒生成Instance
  111，随后已清理。这三条证据否定“embedding副本控制器未运行”的一般性结论。
- 租户归属：管理员创建Model时使用Cluster owner principal 1，ModelInstance继承owner 1；现场
  管理Key（包括operator Key 32）属于个人principal 4，实例list和watch按Key主体过滤。开发者使用
  等效Key确认数据库有1个实例、Key列表为0、Key watch无事件，而无租户限制的管理员会话可见1个。
  `page=-1`只取消分页，不取消该权限过滤。
- 项目复验：使用新名称`m8emb7-bge-small-zh-gpu0-r2`创建Model 25。PostgreSQL约0.96秒后出现
  owner 1、Cluster 1的Instance 112；同一管理Key的list仍返回0且CLI watch未收到事件。这是本项目
  对租户可见性假阴性的独立实证，原Model 23的
  `STOP/server_did_not_create_model_instance`归因撤销并改为
  `inconclusive_due_to_tenant_visibility`。
- Worker边界：Instance 112继续被调度到Worker 17/GPU0/port 40001并到达Worker，最终因
  `GPU index 0 has active compute processes`进入error。原Instance 87的Qwen仍在GPU0运行；
  `gpu-memory-utilization=0.1`不会绕过Worker的计算进程排他保护。这证明当前剩余阻断不是副本创建，
  而是最终链需要受控释放唯一GPU0。
- 回滚：Model 25及Instance 112精确删除；部署等待进程终止；watchdog disarm并删除；隔离Context
  删除。原Model 21、Instance 87、容器、Rust Server、Worker health/ready和Qwen均保持200，管理
  Key文件和固定BGE目录保留，没有实验容器、端口、进程或Server资源残留。
- 部署核验：106只有PID 578553这一个Rust Server进程，owner为`lenovo`，启动时间为
  2026-11-25 22:56:24；它早于本次修复说明，且项目登录账号`wujiaxing`无权安全替开发者重启。
  Worker health/ready/metrics、Qwen、原容器和Rust Server均健康，Instance 111/112已清零。
- 当前停止位置：`M8-EMB.7 waiting_on_rust_server_visibility_fix_deployment`。开发者构建并重启新
  Server进程后，先执行不释放GPU的list/watch可见性门；通过后再把M8-EMB.6-106工具参数化为Rust
  Server隔离Worker场景并申请维护授权。实际启用maintenance、停止原Worker或容器必须取得新的
  明确授权，M8-B继续暂停。

### 2026-11-26：M8-EMB.7修复部署后的组织授权403

- 新进程确认：106只有PID 1186032一个Rust Server进程，由`lenovo`于11:03:23启动。Server、Worker
  health/ready/metrics、原Qwen和Instance 87容器全部健康，证明本次测试使用的是开发者重启后的
  新进程而不是旧PID 578553。
- 无GPU门：建立唯一0600 Context和10分钟精确删除watchdog，先打开管理Key的ModelInstance watch，
  再尝试创建`m8emb7-visibility-fix-20261126`。CLI在POST阶段退出30，Server返回HTTP 403：所选
  Cluster不属于当前organization。请求未创建Model或Instance，未到达list/watch评分阶段。
- 归属核对：Default Cluster owner为ORG principal 1；7天平台管理Key 32 owner为admin USER
  principal 4，`is_admin=true`、scope `[*]`；数据库`principal_memberships`和`cluster_access`均为空。
  新Server不再允许跨组织错误创建，但尚未让平台admin合法管理Default Cluster。
- 替代主体检查：Cluster registration token与原Worker SYSTEM token读取Model均为200，但读取
  ModelInstance均为401，不能用来完成操作员CLI链，也不能把它们的结果冒充管理Key兼容证据。
- 回滚与证据：目标Model/Instance均为0，Context和watchdog归零，Server/Worker/Qwen保持200。首次
  回滚遗留的watchdog目标名文件已核对内容后精确删除；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8emb7-visibility-fix-20261126`，秘密扫描
  PASS，manifest SHA-256为`cfd8cf81fac52d7be0a3e325346ec8b4fbe5461b205aa1897e1c609e5c2d4c3b`。
- 当前停止位置：`M8-EMB.7 waiting_on_rust_server_admin_cluster_authorization`。不得直接修改数据库
  membership绕过；Server明确并部署admin/ORG/cluster_access语义后重跑同一无GPU门，通过前不申请
  GPU0维护窗口，M8-B继续暂停。

### 2026-11-26：M8-EMB.7管理员session绕过获批与缺陷转交准备

- 用户决定：在Rust Server修复平台管理Key的Default Cluster授权前，先使用无租户限制的短期管理员
  Web session继续Worker/embedding运行时诊断，同时要求交付完整Bug说明给Server开发者。
- 安全边界：不修改`principal_memberships`或`cluster_access`，不复用Cluster registration或Worker
  SYSTEM token冒充操作员。session cookie/JWT只保存在106的0600单链接文件，禁止进入命令参数、
  Git、证据和聊天；实验结束精确删除。
- 工具：新增`rust/scripts/m8emb7_106/prepare-admin-session.sh`。脚本在终端隐藏读取密码，通过
  curl配置FD提交登录表单，保存cookie前验证管理员cookie能读取Model和ModelInstance；同时探测
  Rust Server是否接受session JWT Bearer。只有Bearer两接口均200才生成CLI token文件，否则后续
  仅使用cookie HTTP控制面。
- 转交文档：新增`rust-server-admin-cluster-authorization-issue.md`，包含403复现、principal/Cluster
  数据证据、与旧可见性Bug的关系、三种修复语义、安全要求、自动化测试、验收标准和临时绕过边界。
- 当前停止位置：等待在106执行一次隐藏登录并返回cookie/Bearer兼容结果。该准备不创建Model、
  Instance、容器或GPU任务；M8-EMB.7正式状态仍为
  `waiting_on_rust_server_admin_cluster_authorization`，GPU维护窗口尚未授权。

### 2026-11-26：M8-EMB.7 cookie可见性门与运行时工具检查点

- 鉴权结果：管理员隐藏登录成功；受保护cookie对Model和ModelInstance list均返回200，同session
  JWT作为Bearer访问两接口均返回401。后续诊断固定为cookie HTTP控制面，不把JWT写入Rust CLI
  Context，也不把Cluster或Worker SYSTEM token冒充操作员。
- 无GPU诊断attempt 1：创建Model 26、Instance 113；cookie list计数1、watch收到6个目标事件；
  数据库快照在异步拒绝边界观察到`scheduled`和GPU0已有计算进程消息。实验Model/Instance清零；
  证据目录`m8emb7-cookie-visibility-20261126`的manifest SHA-256为
  `fdc52bfa1e98f4687315a29615294c7c31a9ba3ecab82b1b53a617fd7e41eaea`。
- 无GPU诊断attempt 2：创建Model 27、Instance 114；cookie list计数1、watch收到5个目标事件；
  快照到达`error`并带同一GPU0占用消息。实验资源再次清零；证据目录
  `m8emb7-cookie-visibility-20261126-attempt2`的manifest SHA-256为
  `328e731fe66d8f82cf78df12d315ee02f0e1e28bdb203fd932418f55b7f6fce4`。
- 离线裁决：两次结果共同证明cookie create/list/watch可见性；`scheduled+拒绝消息`和随后`error`
  是同一异步状态变化，不升级为GPU运行时证据。裁决目录
  `m8emb7-cookie-visibility-20261126-adjudication`的manifest SHA-256为
  `4e0900c08be267df80ba0ea7a158b574c10eb74d09e4f1a54b5ef8949ba06ca3`。
- 工具实现：提交`89abc73620cf391977f28cccf2c523cd74eff401`新增cookie版preflight、正式执行、
  watchdog、精确cleanup、独立post-audit、自测及运行手册；旧M8-EMB.6生命周期只把阶段标签
  提取为默认值完全相同的模块常量。新工具直接POST与Rust CLI相同的ModelCreate字段，要求完整
  七状态链、固定容器/GPU/image/spec/pooling身份、Server float/base64、Worker直连和三次幂等。
- 验证与同步：临时目录中的旧7组回归和新5组self-test均通过；临时包/目录清零。提交已推送
  GitHub并以校验过的20,117字节增量bundle fast-forward到106，106 HEAD、origin跟踪引用均为
  `89abc736`且工作树干净；106原位再次通过两套self-test。`output/`保持未跟踪且未改动。
- 当前停止位置：`tooling_verified / final_preflight_pending`。下一步只允许在记录本检查点后的最终
  HEAD运行只读preflight；它可离线构建最新二进制并读取现场，但不得切换maintenance、停止进程/
  容器、创建Server资源或使用GPU。preflight通过仍须用户另行授权cookie运行时维护窗口；D332和
  API Key正式兼容保持`waiting_on_rust_server_admin_cluster_authorization`。

### 2026-11-26：M8-EMB.7只读preflight attempt 1安全停止

- attempt 1在治理HEAD`f5b4398abc0cbdced1ae06c97831294246e1ace9`开始，管理员cookie对Model和
  ModelInstance仍均为200，目标证据路径此前未占用。工具进入第1组`protected_inputs`后，在执行
  固定模型校验前因复用的`Evidence.run`缺少`M8EMB6106_REPO`键而STOP。
- 影响边界：失败发生在Cargo构建、服务/控制面现场探测、恢复计划生成和全部维护操作之前；没有
  切换maintenance、停止进程/容器、创建Model/Instance、执行Docker写入或使用GPU。STOP证据目录
  为`m8emb7-106/preflight-f5b4398a-attempt1`，manifest SHA-256为
  `921faacbe1f50367804b306577c2a8c011e75425d1d155ef6bcd97a5cf472736`，保留为无评分失败证据。
- 修复：提交`dc0d7991`只把新模块的固定repo路径写入旧Evidence runner已接受的环境键，并在
  M8-EMB.7 self-test中断言该绑定；不重新引入可覆盖授权阶段的环境变量。临时目录中旧7组和新5组
  self-test再次全部通过，临时压缩包与目录已清零。
- 当前停止位置：`retry_preflight_pending`。记录并同步本修复后的最终HEAD后，只允许用全新证据
  目录运行attempt 2；真实maintenance、原Worker/容器停止、Server资源创建和GPU0仍未授权。

### 2026-11-26：M8-EMB.7只读preflight attempt 2通过

- 输入身份：本地、GitHub和106均为治理HEAD`d706c32c1789f568073f3a44e57bba698f7e36ef`，106
  工作树干净；旧M8-EMB.6-106 7组回归和新M8-EMB.7-106 5组self-test在该HEAD再次全部通过。
- 七组门：管理员cookie、Cluster token、原Worker持久token和固定BGE验证通过；离线locked workspace
  build与二进制commit通过；Server、原Worker health/ready/metrics和原Qwen均为200；实验名称、
  端口和目录未占用；原进程、Worker 17、Model 21、Instance 87、同一容器/镜像和唯一GPU0基线
  完整封存；恢复计划生成并在封存前再次匹配原进程。
- 固定身份：最新二进制SHA-256为
  `5da7548598a3604142db8e0fe0869d3fed3a4cff206031e59c9aba5e0572a36a`；原容器完整ID为
  `3233adac6f2aea28d94001b74306babb0a031081b6c5206386b1010ce8c0491f`；唯一GPU UUID为
  `GPU-be80b448-dd25-a523-676f-a279bf5c9c9c`。
- 证据：`m8emb7-106/preflight-d706c32c-attempt2`状态PASS，manifest SHA-256为
  `b5c4248bace3550b39834817ca506987c5f7000b3bc0140a63d8cce3a943af7d`。独立`sha256sum --check`
  通过，源码HEAD/origin/工作树和五个健康端点复核通过，实验进程和数据/日志目录仍不存在。
- 影响边界：preflight只构建最新二进制、读取现场并写证据；没有切换maintenance、停止进程或
  容器、创建Server资源、启动vLLM或改变GPU任务。
- 当前停止位置：本记录会产生仅文档的新治理HEAD，因此attempt 2不能直接绑定一次性维护授权。
  下一步只允许同步最终HEAD并用全新目录重跑相同只读preflight；通过后才进入
  `ready_for_cookie_runtime_maintenance_authorization`。

### 2026-11-26：M8-EMB.7 cookie runtime attempt 1失败与完整恢复

- 最终门：治理HEAD`1393536b7597c8b7693f17ddbfeda3eb812b14d3`的preflight attempt 3通过，
  manifest SHA-256为`ba3b01df4c8079139f07836f08b2c9495bf37dd35702b2ac54747948c02fc4b5`；
  用户随后明确授权绑定该HEAD和manifest的一次性维护窗口。
- 运行：原Worker 17进入maintenance，精确停止原进程和同一Instance 87容器后GPU0归零；隔离
  Worker 418注册成功，Model 28、Instance 115、ModelFile 23和唯一pooling容器创建，vLLM最终到达
  running。watch完整事件只有`pending→scheduled→initializing→starting→running`，缺少Server拥有
  的`analyzing/downloading`，因此在推理前按冻结七状态门FAIL。
- 正式证据：`formal-1393536b-attempt1` manifest SHA-256为
  `d1517fc0a8ded72711168f66fb840a3c9d3967e41722cb2b9db9e4ca67be90a1`。该证据证明容器实际运行，
  但没有Server/Worker embedding响应，不能升级为推理PASS。
- cleanup安全停止：Rust Server对`model-files?worker_id=418`返回全部可见文件，工具在首个非目标
  路径处拒绝删除；正式和watchdog cleanup manifest分别为
  `64c2f0e9a831ad5eb57aed47a587b38b00c3e423834224751461a98918c213f3`和
  `685db917025762f453ab0aabe0dedf535778b5fa7ed9db2f33f34d362e1a35bf`。客户端二次过滤后又因Rust
  Server对精确ModelFile DELETE返回405停止，修复验证证据manifest为
  `08c31c20c2aa0a042b13e5e73766dc7ff3f551ff9b2a05d2198533b440be1581`。
- 精确恢复：按实验Worker UUID和Instance 115校验后删除唯一实验容器，删除Worker 418和实验目录，
  启动同一原容器并以最新二进制恢复Worker 17、maintenance=false、Model 21和Instance 87。人工
  恢复manifest为`097263337a3b1dc56eb31c15d4d380ead1a245ad2ce3dc7a8447435abb97a2c6`，首次独立
  post-audit manifest为`b9fed82836ae1e18360298efa657ce95f2bd6365aa6071350c8cbc7d778e08d4`。
- 孤儿元数据：删除Worker 418后ModelFile 23仍由API返回200；DELETE为405，OpenAPI只有GET/PUT，
  等待30秒也未回收。用户明确授权后，在Rust Server实际数据库`gpustack223`中执行单事务：断言
  Worker 418和Instance 115不存在、Model 28为唯一软删除行、ModelFile 23全部identity精确匹配，
  然后只删除该一行。API随后404，本地BGE文件保持完整；数据库补救manifest为
  `d7088fbc4e96ef6767daaa8dd5100c2f1bb30335bf765ea74012e582f6e19289`。
- 最终审计：第二次独立post-audit manifest为
  `f70fbeb9a54bf6b77515eac053b3eb3aa649d3d7512462f9b0d2b4e84a255cc2`。数据库残留计数、实验
  Worker/Instance/ModelFile/容器/目录均为0；Model 28软删除行保留；固定BGE manifest通过；原
  Server、Worker health/ready/metrics、Qwen均为200，同一原容器running且restart count 0。已用
  一次性授权和临时恢复工具全部删除，cookie暂留用于可能的后续诊断。
- 工具修正：ModelFile响应在客户端按精确worker_id二次过滤；若失败早于Instance ID写入，则只按
  唯一实验Worker UUID定位容器，避免遗留运行时。两项均增加离线回归，不把Server缺陷变成宽泛
  删除许可。
- 当前停止位置：`failed_during_window / fully_restored / server_fix_or_bypass_decision_pending`。
  未授权重试。下一步先提交工具修正和两份Rust Server缺陷报告，再由用户决定保持七状态门等待
  Server修复，或把缺失Server状态单独记FAIL后继续一次非正式Worker embedding运行时诊断。

### 2026-11-26：M8-EMB.7 Worker诊断旁路与恢复工具冻结

- 用户决策：接受D335，将Worker embedding诊断和Rust Server完整状态契约拆为两个同时输出的结论。
  Worker门继续要求`pending→scheduled→initializing→starting→running`完整有序；只有已确认由Server
  拥有的`analyzing/downloading`同时缺失时才可继续推理，Server七状态契约仍明确为FAIL。任何其他
  核心状态缺失、乱序或新增差异仍失败关闭。
- 清理边界：用户允许下一次诊断在公开ModelFile DELETE精确返回405时使用数据库兜底。工具固定
  `rust-server-db-1`、`postgres:17`、Compose `rust-server/db`和数据库`gpustack223`；事务同时断言
  ModelFile ID、Worker ID、cluster 1、owner 1、固定BGE路径，以及主模型和draft两个关联表引用数为
  0，只允许删除恰好一行。API为其他状态、identity不符、仍有引用或删除数不为1时均回滚并失败。
- 实现：提交`dbfd1d15`给M8-EMB.6接受的runner增加默认不改变行为的ModelFile删除和post-audit扩展
  钩子；M8-EMB.7单独覆盖双状态分类、405数据库兜底和API/数据库残留审计。Instance ID在状态门
  判定前写入runtime state，确保后续失败仍有精确容器清理身份。preflight新增只读数据库容器、表和
  零既有孤儿门；post-audit从已封存formal state读取实验Worker ID并双重核对零残留。
- 验证：本机`git diff --check`和修改文件88字符行宽检查通过。本机没有可用Python解释器，因此把
  当前补丁临时叠加到106的`/tmp`源码快照；旧M8-EMB.6七组self-test和新M8-EMB.7六组self-test
  全部PASS，退出时临时目录清理，106正式工作树和运行服务未改动。新自测覆盖完整七状态、已知五
  状态旁路、核心状态缺失拒绝、精确SQL及错误路径拒绝、阶段标签和扩展钩子。
- 漂移裁决：本次是用户明确接受的方法修订，不回写attempt 1结果，也不把诊断PASS提升为Server
  兼容PASS。数据库兜底只属于本诊断的恢复机制，不进入Worker产品路径或一般运维CLI。
- 当前停止位置：`tooling_ready / final_preflight_pending`。下一步只能先同步最终治理HEAD到GitHub
  和106，再用全新目录运行八组只读preflight并封存manifest；尚未授权maintenance、停止原Worker/
  容器、创建实验资源、数据库写入或GPU0使用。preflight通过后仍须用户绑定精确HEAD和manifest
  明确授权新的`M8-EMB.7-worker-embedding-diagnostic-window`。

### 2026-11-26：M8-EMB.7 Worker诊断只读preflight attempt 1通过

- 输入身份：本地、GitHub和106均为`8f4415dca15b94fcabaf8ab395682bb203574537`；106分支及
  origin跟踪引用一致、工作树干净。旧M8-EMB.6七组与新M8-EMB.7六组正式工作树self-test均PASS。
- 八组门：受保护cookie/token和固定BGE、locked/offline构建与二进制identity、Server/原Worker/
  metrics/Qwen健康、PostgreSQL容器/库/三张关联表及零既有孤儿、控制面隔离身份、原进程/容器/
  Model/Instance恢复计划和唯一GPU0基线全部通过。
- 证据：目录`m8emb7-106/preflight-8f4415dc-diagnostic-attempt1`，manifest SHA-256为
  `3a56ac63805e6a9983885bed25fee313e15d7486ace8240fd64a8743832816ca`。独立逐文件校验、HEAD/
  origin/工作树、五个健康端点、数据库readiness输出和实验进程/目录零残留复核均PASS。
- 影响边界：本门只读现场并构建最新二进制，没有切换maintenance、停止进程或容器、创建Server
  资源、执行数据库写入或使用GPU0。
- 当前停止位置：本检查点会产生新的仅文档治理HEAD，因此attempt 1不直接绑定一次性授权。同步新
  HEAD后须在全新目录重跑同一八组只读preflight；通过后才进入
  `ready_for_worker_embedding_diagnostic_authorization`，真实维护窗口仍未授权。

### 2026-11-26：M8-EMB.7 Worker诊断formal attempt 2名称冲突与完整恢复

- 最终门与授权：治理HEAD`7d34ecc89e75f6742577bbd1972720ec30436615`的preflight attempt 2
  通过，manifest SHA-256为`23ad88f86708a69e450bd62c7838256aa6fd549aa40ca2c7b765395dae1fdcc1`；
  独立manifest、HEAD、五端点、数据库和零实验残留复核通过。用户随后接受上一条精确授权范围，
  一次性0600授权绑定该HEAD和manifest。
- 运行结果：原Worker 17进入maintenance并精确释放GPU0，实验Worker 419完成注册屏障；创建
  `m8emb7-bge-small-zh-106`时Server返回HTTP 409，因此formal在`deploy_embedding_model`阶段FAIL。
  没有创建实验Model/Instance/ModelFile或vLLM容器，没有进入状态链、embedding推理或数据库删除
  兜底。正式manifest SHA-256为
  `1600a32ce54240e4bc3b86e9ba49964cdb5be3d2a7c581fe502f05305b38dfa6`。
- 恢复证据：正常cleanup和watchdog二次cleanup均恢复同一原容器、最新Worker、maintenance=false、
  Model 21/Instance 87和Qwen健康，manifest SHA-256分别为
  `a7d7c05b74f931c02a6829acdbb6499a4ba2fb850fffee4509ab449241c6eb20`与
  `f8fbd64dd101055cfe2e8687157cf1597f7746ece4e5e1625fedc9ed49037d95`。独立post-audit同时证明API/
  数据库ModelFile、实验Worker/进程/目录/端口零残留，manifest SHA-256为
  `2ec191a32e0b45a4f344f8a919ffa4c765019e2e3bad1585c0a2571933265173`。一次性授权已删除。
- 根因：只读数据库查询确认软删除Model 28仍保留同名，API list看不到该行但数据库唯一名称约束
  拒绝新POST。该问题属于实验资源身份未隔离，不是Worker、GPU或embedding实现失败。
- 修复：提交`db8ee543`把下一次Model名称固定为`m8emb7-bge-small-zh-106-attempt3`，并让preflight
  直接要求该名称在活动和软删除Model行中总计数为0；不删除历史Model 28。旧七组和新六组离线
  self-test再次PASS。
- 当前停止位置：`failed_before_runtime / fully_restored / retry_tooling_ready`。记录和同步最终HEAD后
  必须运行全新只读preflight；formal attempt 3仍须绑定新HEAD/manifest的明确维护窗口授权，不能
  复用已消费的attempt 2授权。

### 2026-11-26：M8-EMB.7 Worker诊断formal attempt 3参数表示假失败与恢复兜底实证

- 最终门与授权：治理HEAD`a1ff36ad8e3f65b579e4f01426a5e41127b69360`的preflight attempt 3
  通过，manifest SHA-256为`71e0b4ec2a889bd3c47e13475e32cf6a2898cf8eb3b68fd000f174672c4eae5a`；
  新增数据库门确认attempt 3名称在活动及软删除Model行中总计数为0。用户明确授权绑定该HEAD和
  manifest的一次性窗口。
- 运行结果：实验Worker 420、Model 29、Instance 117和ModelFile 24创建，唯一GPU0 pooling容器到达
  running。watch完整观察`pending→scheduled→initializing→starting→running`，Worker核心状态门
  PASS；Rust Server七状态契约因缺少`analyzing/downloading`继续为FAIL。工具随后把容器真实
  `--max-model-len 512`拆分argv误判为缺少等号形式，在推理前固定FAIL。formal manifest SHA-256为
  `94126a88575863984a4a117b294e7c47233eee2b244efc1bc97d10c0f8a5188a`。
- 产品裁决：cleanup保留的容器inspect证明固定Runner镜像、唯一GPU0、`--runner=pooling`和
  `--max-model-len 512`均存在；失败属于harness字符串表示检查，不是Worker丢参或vLLM启动失败。
- 恢复与D335实证：Rust Server对ModelFile 24 DELETE返回405，精确数据库事务完成`BEGIN/DO/
  deleted_count=1/COMMIT`并由API 404复核，首次真实证明D335兜底工作。正常cleanup和watchdog
  manifest分别为`c0baa9d0c62d8a31d8b8eb2ff013120497fc2883fe66105438620f2e5c09f65c`与
  `627beaadc77b3813653ad6e6837e92adb501e5fee2a5fef8f0d6199912409645`；独立post-audit manifest为
  `d5748fe27d911d0d1459a31a761fe70306d7b129906799d21a44cf5a710cb6c6`，原Worker/Qwen/容器、
  maintenance、健康端点及API/数据库零残留全部通过。一次性授权已删除。
- 修复：提交`8750a91a`增加有值容器参数语义解析，同时接受唯一等号式和拆分式，仍严格要求
  pooling与512；容器inspect改为先封存再断言。旧七组和新六组self-test再次PASS。
- 当前停止位置：`runtime_reached / inference_not_scored / fully_restored / retry_tooling_ready`。
  同步最终治理HEAD后必须再次运行只读preflight；formal attempt 4仍须绑定新HEAD和manifest的明确
  授权，不能沿用attempt 3授权。

### 2026-11-26：M8-EMB.7 formal attempt 4名称轮换

- attempt 3的正常cleanup按Server语义保留软删除Model 29，因此D336数据库门会拒绝再次使用
  attempt 3名称。D338明确每次正式重试都使用源码冻结的新名称，不删除历史行。
- 提交`8aa518b6`把当前目标固定为`m8emb7-bge-small-zh-106-attempt4`并同步self-test；旧七组和新
  六组离线测试均PASS。
- 当前停止位置：`attempt_4_final_preflight_pending`。同步最终治理HEAD后只允许运行全新八组只读
  preflight；真实维护窗口仍需新的明确授权。

### 2026-11-26：M8-EMB.7 Worker embedding diagnostic formal attempt 4通过

- 最终门与授权：本地、GitHub和106冻结治理HEAD
  `297e8fe808955f413339990cfb4a7095b127e943`；八组preflight及独立复核PASS，manifest SHA-256为
  `6b09053357d2dcf882276520b91506726f01f55e212613e95e5a12beda3467ac`。数据库确认attempt 4名称在
  活动及软删除Model行中总数为0。用户明确授权绑定该HEAD/manifest的一次性窗口。
- 资源与状态：实验Worker 421、Model 30、Instance 118和ModelFile 25创建；唯一容器完整ID为
  `13dfa94a70fb47d118637e6cbd26211c8d9de401862caee575ad21334c843d44`，restart count 0，spec hash为
  `6f1efe57fb43b39f4b3e089241a78d45ec9d67a2e02c70e810abc1f691dac5eb`。固定Runner、唯一GPU0、
  pooling、max-model-len 512和Worker/Instance ownership全部通过。
- 双状态结论：watch观察`pending→scheduled→initializing→starting→running`，Worker核心状态契约
  PASS；Server七状态契约继续FAIL，缺少`analyzing/downloading`。证据同时保存
  `worker_embedding_diagnostic_passed=true`与`server_managed_state_contract_passed=false`，没有
  用诊断PASS覆盖Server差异。
- 推理结果：Server双输入float为2×512维；首次路由请求按异步就绪边界返回404，5秒后重试200；
  单输入base64为200且解码2048字节，即512个float32；Worker直连为1×512。三次后续Server请求均
  首次200、每次1×512，容器ID、restart count和spec hash保持不变。
- 正式与恢复证据：formal状态PASS、smoke和cleanup均为true，manifest SHA-256为
  `a8db0493c8ca67a4f5639aa554a52db2afa52b335fcff4dbbd10a8798441c4a7`。Rust Server对ModelFile 25
  DELETE返回405，D335事务再次完成`deleted_count=1`；正常cleanup PASS，manifest SHA-256为
  `f3f1dc399277ea5e31cd3c9b6861a5fed71facdbb17382e7bc0361b22166e762`，watchdog没有触发二次cleanup。
  独立post-audit PASS，manifest SHA-256为
  `b251bccec8648ad9f271145abf8c9bbf610dbd01ab30757352e49336c956d9cb`。
- 最终外部复核：三份manifest逐文件通过；实验Worker/Model/Instance/ModelFile/容器/进程/目录/
  端口和数据库残留归零；原Worker 17、Model 21、Instance 87、同一Qwen容器、maintenance=false和
  五个健康端点全部恢复，恢复进程运行正式HEAD二进制。一次性授权已删除，管理员cookie暂留等待
  用户验收后退役。
- 当前停止位置：`M8-EMB.7 worker_diagnostic ready_for_review / server_state_contract FAIL`。下一步
  只允许向用户交付详细报告；用户接受后精确删除管理员cookie及可选session token，复核旧session
  不再保留，再把Worker诊断标记为`accepted`。Server状态/API Key缺陷继续独立开放，不自动进入
  M8-B或容器化阶段。

### 2026-11-26：M8-EMB.7验收与管理员session退役

- 用户验收：用户审阅Worker/Server双结论、推理形状、幂等、D335清理和完整恢复报告后明确回复
  “没问题”，M8-EMB.7 Worker embedding诊断由`ready_for_review`更新为`accepted`；Server完整
  七状态契约仍为FAIL，API Key和多租户缺陷仍开放。
- 退役语义：OpenAPI确认`POST /auth/logout`负责清cookie。首次只发送cookie但未写回响应不会改变
  stateless本地jar；随后使用同一0600文件作为`--cookie-jar`接收清除响应，logout返回200，同一文件
  访问Model list从200变为401，再精确删除cookie。该接口行为差异未暴露cookie内容。
- 文件结果：`m8emb7-admin-session.cookies`已删除；Bearer兼容探测此前为401，所以
  `m8emb7-admin-session-token`始终不存在；attempt 4一次性授权此前已删除。Cluster registration
  token、原Worker持久token和其他配置文件均未修改。
- 证据：受保护目录`m8emb7-106/session-retirement-297e8fe8-attempt4`的manifest SHA-256为
  `4ece04c7de27133d6df9e5eeb6cea3e04375acdc01b48cea04792f213affde2f`。独立逐文件校验、三个凭据
  路径零残留、实验进程不存在和五个健康端点200均PASS。
- 当前停止位置：`M8-EMB.7 worker_diagnostic accepted / server_state_contract FAIL`。本阶段没有活动
  凭据、授权或实验资源。下一步须先讨论并冻结是推动Rust Server三项缺陷修复复测，还是进入后续
  M8阶段；本次验收不自动授权任何Server修改、维护窗口、容器或GPU操作。

### 2026-12-01：M8-ACC多加速卡与Runner策略冻结

- 用户决策：在M8-B真实Worker容器化前插入M8-ACC，首批支持NVIDIA CUDA、海光DCU/DTK与
  昇腾910B3/CANN；分别使用可发现、可调度、可运行三个能力等级。国产卡首期只要求单Worker、
  单后端、单设备vLLM，不扩展Kubernetes、跨Worker、混合后端或重写Runner镜像。
- 架构冻结：把NVML/NVIDIA直接依赖收敛到Provider，实现通用AcceleratorProvider、registry、
  container injector与Runner resolver。允许厂商Provider隔离层受控动态加载SDK；生产路径仍禁止
  Python subprocess和PyO3，厂商CLI只作诊断oracle。
- Runner裁决：当前Rust显式digest且仅检查本地镜像的行为不等同原版。后续以GPUStack v2.2.3
  commit`1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`及
  `gpustack-runner==0.1.27.post4`为oracle，复现显式Model镜像、后端版本配置、Worker自动catalog、
  无候选硬失败的优先级和匹配规则。Rust使用版本化catalog数据，不执行Python；选定标签由Worker
  受控拉取、inspect并固定digest。Server保留规格、调度和显式覆盖职责，不替目标Worker完成最终
  解析。
- 环境前提：106 Rust Server、海光节点与昇腾节点已通过Tailscale互通；该事实只解除控制面网络
  阻塞，不证明厂商SDK、容器注入、Runner镜像或设备空闲，也不授权任何容器和计算操作。
- 漂移裁决：本阶段是用户明确接受的范围修订；D341、D343、D345分别修订D003、D007、D006，
  D342、D344、D346补充新架构和阶段边界。原NVIDIA实验和M8-A/API/EMB证据保持有效，Rust
  Server完整七状态契约仍为独立FAIL/开放项。
- 当前停止位置：`M8-ACC.0 accepted / governance checkpoint in progress`。下一步只允许提交并同步
  本文档检查点，然后进行代码基线审计和两台国产卡主机只读环境盘点；不得自动启动容器、修改
  Server、占用GPU/NPU或执行模型推理。

### 2026-12-01：M8-ACC.1A统一加速卡盘点层与NVIDIA回归

- 实现：提交`8655c45b`增加厂商无关的`AcceleratorProvider`、`AcceleratorRegistry`、设备快照和
  `Idle/Busy/Unknown`占用状态；NVML只保留在NVIDIA Provider。Worker资源上报与Managed运行时
  共享同一registry，Lab独立进程复用同一Provider实现；lint修复提交为`86b942e6`。
- 兼容边界：现有`GpuDeviceInfo`线形状、WorkloadSpec、NVIDIA Docker DeviceRequest、spec hash、
  ownership标签和CUDA readiness要求保持不变。通用identity允许非CUDA设备不提供compute
  capability；Managed和Lab遇到占用状态`Unknown`时拒绝部署，不把不确定状态当空闲。
- 验证：90服务器在最终HEAD`86b942e6656f30afb05f10169dca16c2096c7108`使用Rust/Cargo 1.99.1
  完成`cargo fmt --check`、`cargo check --workspace --locked --offline`、全工作区266项测试，以及
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`；工作树干净并与origin一致。
- 外部状态：本阶段只做代码构建和离线测试，没有停止或启动Worker、没有创建Docker容器，也没有
  使用GPU/NPU。M8-ACC.1A不构成海光或昇腾的discoverable/schedulable/runnable证据。
- 当前停止位置：`M8-ACC.1A implemented_and_verified / M8-ACC.1B pending`。下一步先讨论并实现
  ContainerInjector与RunnerResolver接口；完成NVIDIA回归后才能进入两台国产卡主机的只读Provider
  盘点，不自动授权任何容器、Server写入或设备计算。

### 2026-12-01：M8-ACC.1B容器注入与Runner解析接口

- 实现：提交`70bc0a2f`增加`ContainerInjector`、白名单`ContainerInjectionPlan`和registry；
  NVIDIA注入器继续按稳定GPU UUID生成原有Docker DeviceRequest。通用Docker spec支持设备请求、
  `/dev`映射和可选runtime。Managed与Lab在创建容器前都先通过同一injector registry生成计划，
  混合backend、重复设备、未知backend和注入冲突均失败关闭。
- Runner边界：新增`RunnerResolver`、宿主平台模型和显式不可变digest resolver；Managed与Lab向
  resolver传入accelerator backend/runtime、vLLM服务和真实`linux/amd64|arm64`平台，再由现有
  runtime层inspect所选镜像。本阶段没有实现catalog、拉取或标签解析，Python v2.2.3完整选择优先级
  仍属于后续Runner增量。因现有Server模型没有推理后端版本字段，提交`2f6a2def`把该可选输入留空，
  没有扩张线协议。
- 兼容性：`WorkloadSpecV2`内容和序列化未增加backend字段，继续明确解释为CUDA/NVIDIA兼容路径；
  characterization验证单GPU、双GPU spec hash和身份漂移失败闭合均保持稳定。容器镜像、命令、网络、
  labels和privileged不在injector权限内，现有ownership与恢复语义没有变化。
- 验证：90服务器最终代码HEAD`2f6a2def`使用Rust/Cargo 1.99.1通过`cargo fmt --check`、
  `cargo check --workspace --locked --offline`、全工作区271项测试，以及
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`。本地与origin代码一致；
  用户的`output/`目录保持未跟踪且未修改。
- 外部状态：本阶段只同步源码、编译和运行离线测试，没有启动或停止Worker/Server，没有创建或删除
  Docker容器，没有拉取镜像，也没有占用GPU/NPU或执行推理。
- 当前停止位置：`M8-ACC.1 implemented_and_verified / M8-ACC.2 pending`。下一步先分别审计海光
  x86_64与昇腾arm64的SDK、驱动、运行时和只读管理库输入，再冻结Provider实现方案；该状态不授权
  容器、Server写入或设备计算。

### 2026-12-01：M8-ACC.2H海光DTK只读Provider

- 范围裁决：昇腾主机暂时不可连接，按D349把M8-ACC.2拆为独立厂商子门，先完成海光而不把总阶段
  标为完成。本次只读取海光硬件与管理库并执行跨主机二进制探测，没有注册Worker、修改Server、
  创建容器、拉取镜像或执行设备计算。
- 环境盘点：海光主机`openeuler-dcu`为openEuler 24.03、x86_64、glibc 2.38；安装HYHAL
  6.3.31-V1.5.4、ROCM-SMI-LIB 7.6.0-0.9和`librocm_smi64.so`。两张PCI设备`1d94:55b7`
  映射为`0000:05:00.0`/`card1`/`renderD128`和`0000:06:00.0`/`card2`/`renderD129`；Docker只
  配置`runc`，本门未尝试厂商容器runtime。
- 实现：提交`607e3e3e`新增内部crate`gpustack-accelerator-smi`，以私有FFI模块动态加载最小ROCm
  SMI ABI；安全包装层和其余crate拒绝`unsafe`。`HygonProvider`产出vendor=`hygon`、backend=`dtk`、
  稳定`GPU-{unique_id_hex}`、BDF对应card index、驱动/runtime、gfx、计算单元、显存、利用率、温度
  及`Idle/Busy/Unknown`。提交`7b522168`完成格式化，提交`b5a8496a`按厂商枚举值处理
  `RSMI_STATUS_INSUFFICIENT_SIZE=11`并重试变化中的进程快照，查询失败保持`Unknown`。
- 代码接入：`AcceleratorRegistry::system()`在管理库存在时加载海光Provider，并保留NVIDIA Provider；
  Worker资源采集、统一`worker run`、Lab探测和Lab服务均切换到系统registry。NVIDIA注入器、
  `WorkloadSpecV2`、spec hash和ownership未改变；海光ContainerInjector、Runner catalog和Server线
  协议不属于本门。
- 90构建门：最终代码HEAD`b5a8496aa4b7b39be3e9d1ac34de5bad732a4c03`使用Rust/Cargo 1.99.1
  通过`cargo fmt --check`、`cargo check --workspace --locked --offline`、全工作区274项测试及
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`；单/双GPU NVIDIA
  characterization hash保持稳定。最终debug二进制SHA-256为
  `9ccee887a6f4c790210cc6a3c6983f07ff1a16d8283f75f05d78214d064283b9`。
- 真实主机对照：该二进制在海光节点执行`worker gpu list --output json`发现两张`ZIFANG`/Z100L，
  stable ID分别为`GPU-6f0cb08eb50618c1`和`GPU-6f8750a19eee21e1`，host index为0/1、device
  index为1/2、gfx为`gfx916`、每卡60个计算单元、总显存34,342,961,152字节、已用2,150,400
  字节、利用率0%、温度31°C且占用为空闲。紧邻执行的`hy-smi`在唯一ID、PCI、计算单元、可用显存、
  利用率、温度和无KFD进程上逐项一致。
- 后置审计：海光节点两个精确临时二进制已删除；`gpustack-rs`和Cargo进程、运行容器及KFD计算进程
  均为零。未停止或修改任何既有服务。Windows工作站生成的传输副本位于仓库外临时目录，不属于Git
  工作树或服务器运行态。
- 当前停止位置：`M8-ACC.2H discoverable implemented_and_verified / M8-ACC.2A
  waiting_for_connectivity / M8-ACC.2 partially_implemented`。下一步先评审M8-ACC.3H海光Server状态与
  调度干跑；`schedulable`和`runnable`仍未获得证据。

### 2026-12-01：M8-ACC.3H-A/B模型部署设备类型绑定

- 问题定位：Rust CLI的`model deploy`虽然会先解析目标Worker，但GPU selector仍固定拼成
  `worker:cuda:index`。该行为对NVIDIA成立，却会把Server已经上报为`dtk`的海光设备错误声明为
  CUDA；错误位于CLI请求构造，不需要修改Worker发现Provider。
- 实现：提交`30da2e16`把请求构造拆为本地参数准备与Worker绑定两个阶段。本地名称、路径、GPU
  index、tensor parallel和vLLM参数继续在任何网络请求前校验；解析唯一Worker后，从其
  `status.gpu_devices`逐个查找所选index的`type`，使用Server返回的精确Worker名称生成
  `resolved-worker-name:type:index`。设备缺失、同一index重复、类型非法或一次选择混合backend时，
  命令在Model创建请求前失败。
- 回归：既有CUDA双卡测试继续固定`rust-worker:cuda:0/1`；新增DTK单卡测试固定
  `hygon-worker:dtk:0`，并验证cluster与worker selector；混合CUDA/DTK和未上报index两项测试均
  证明只发出Worker GET、不发送Model POST。无category的既有LLM请求形状保持不变。
- 验证：90服务器在代码HEAD`30da2e168cf2d2ce3fff766b5fdaf4b25173568c`使用Rust/Cargo 1.99.1
  通过`cargo fmt --all -- --check`、`cargo check --workspace --locked --offline`、全工作区277项测试，
  以及`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`。本地、origin与90代码
  一致，用户的`output/`目录保持未跟踪且未修改。
- 外部状态：本子门没有访问或修改Rust Server，没有注册Worker、创建Model、启动Worker、创建
  Docker容器、拉取镜像、占用GPU/DCU或执行推理。
- 当前停止位置：`M8-ACC.3H-A/B implemented_and_verified / M8-ACC.3H-C pending / M8-ACC.3
  partially_implemented`。该结果证明CLI能构造DTK调度输入，不证明Rust Server已正确保存、筛选或
  评估DTK，也不把海光能力从`discoverable`提升为`schedulable`。下一步先冻结隔离Server干跑资源、
  凭据与清理边界，再单独取得写入授权；仍不得启动Docker或模型。

### 2026-12-01：M8-ACC.3H-C海光DTK Server调度干跑

- 授权与环境：用户明确同意在106 Rust Server上创建并清理隔离控制面资源，不启动Worker、Docker、
  模型或设备计算。Server为`v2.2.3`、implementation=`rust`、commit=`3438a8e`；新建短期平台管理
  Key ID 437，Server报告scope=`["*"]`、到期时间2026-12-08，完整值只存在106的0600单链接文件。
- 只读门：健康、版本、Cluster和Worker接口均为200；基线为3个Cluster、4个Worker。冻结名称
  `m8acc3h-dtk-cluster-a1`与`m8acc3h-dtk-worker-a1`均零匹配，证据目录此前不存在。旧管理Key
  返回401且其认证临时文件已逐个删除；新Key权限和认证通过后才进入写入。
- 写入输入：创建非默认Docker Cluster 5及READY synthetic Worker 422。Worker状态只含一张
  vendor=`Hygon`、type=`dtk`、index=0、arch=`gfx916`、32 GiB显存的synthetic设备，刻意不提供
  CUDA compute capability；地址使用文档网段`192.0.2.35`和未监听端口29950/29951，不启动进程。
- 保存与查询：Worker详情原样返回一张`dtk`设备且compute capability缺失；`GET /v2/gpu-devices`
  返回同一UUID、Worker 422、Cluster 5和type=`dtk`。因此Rust Server保存和GPU视图没有把海光
  改写为CUDA，也没有错误要求CUDA专用字段。
- Runner与评估：内置vLLM backend为DTK列出`0.8.5`、`0.9.2`、`0.11.0`和`0.18.1`，本次固定
  `0.8.5`的唯一framework为`dtk`。Model evaluation输入使用
  `m8acc3h-dtk-worker-a1:dtk:0`、local-path synthetic spec和跳过真实模型元数据的环境开关；返回
  HTTP 200、compatible=true、无compatibility error，并为Cluster 5声明RAM 2,940,000,000字节、
  VRAM 20,381,870,912字节。调度消息明确选择GPU 0并识别32.0 GiB可用显存。
- 非阻塞契约差异：`GET /v2/inference-backends/all`的OpenAPI响应声明为分页通用对象，运行时实际
  返回四元素JSON数组。第一次取证按分页形状得到空集合；识别真实形状后只读重取并通过DTK catalog
  门。该差异不影响本次调度功能结果，但保留为Rust Server OpenAPI待修项。
- 清理与审计：Worker 422和Cluster 5逆序DELETE均为204，之后按ID GET均为404；同名Cluster、
  Worker、synthetic GPU、evaluation Model/Instance均为0。独立post-audit恢复3个Cluster、4个
  Worker，Server及既有Worker health/metrics均为200，目标端口空闲且目标容器/进程均为0。
  证据目录含11个受保护文件，精确密钥和通用token扫描均为0命中；manifest文件SHA-256为
  `6dcc1fbbc7b88e36ebfb1f0a1c9bf934a7a06dba0e043ed6a43fe65d05ef17f6`。
- 结论：`M8-ACC.3H implemented_and_verified`，海光能力从`discoverable`提升为`schedulable`，
  仍不具备`runnable`证据。昇腾M8-ACC.2A/3A仍未完成，M8-ACC.3总状态保持
  `partially_implemented`。Key ID 437和本地密钥文件暂留到用户审阅，接受后精确删除并验证旧密钥
  返回401；该凭据不得用于后续容器、模型或设备阶段。

### 2026-12-02：M8-ACC.4H海光容器注入代码与离线验证

- 范围与漂移审计：本子门只实现和验证海光设备注入计划，不创建、启动或删除真实容器，不访问
  DCU计算，不修改Server和运行中Worker。`WorkloadSpecV2`继续保持CUDA契约，M8-ACC.3H的
  `schedulable`结论与M8-ACC.4真实诊断门均未被改写；结论为`aligned`。
- oracle与主机事实：GPUStack v2.2.3使用的`gpustack-runtime==0.2.1`会为海光CDI设备生成公共
  `/dev/kfd`、`/dev/mkfd`及所选设备的card/render节点。海光Z100L主机只配置默认`runc`，没有
  `/etc/cdi`或`/var/run/cdi`，SELinux为Enforcing；DCU0对应`card1/renderD128`，DCU1对应
  `card2/renderD129`。因此采用与CDI设备集合等价的Docker直接映射，不引入宿主机CDI依赖。
- 实现：代码提交`f3355749f8ea8143b71bdc9eb55708009ea7f5c2`让`HygonProvider`记录由sysfs
  解析的card/render节点，并增加持有实时`AcceleratorInventory`的`HygonContainerInjector`。
  注入器要求恰好一张DTK设备且backend、逻辑index和stable ID全部匹配当前快照；系统路径校验要求
  `/dev/kfd`、`/dev/mkfd`及唯一card/render均存在且为字符设备。计划只生成四个`rwm`设备映射、
  `HYGON_VISIBLE_DEVICES=void`和`seccomp=unconfined`、`label=disable`，不设置Docker runtime、
  DeviceRequest、mount或privileged。生产`worker run`和Lab环境均使用包含NVIDIA与海光实现的系统
  injector registry；NVIDIA行为未改变。
- 失败关闭与回归：离线测试证明选择DCU0时不包含DCU1节点，陈旧或不完整设备身份、节点缺失和
  多DCU选择均被拒绝；容器基线`no-new-privileges:true`与海光安全选项按去重规则合并。
  `WorkloadSpecV2`仍只产生CUDA选择，既有Managed协议、序列化、spec hash和ownership保持不变。
- 验证：90服务器在最终代码HEAD`f3355749f8ea8143b71bdc9eb55708009ea7f5c2`使用Rust/Cargo
  1.99.1通过`cargo fmt --all -- --check`、`cargo build --workspace --locked --offline`、
  `cargo test --workspace --all-targets --locked --offline`共284项测试，以及
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`。本地、origin与90代码
  提交一致；用户的`output/`目录保持未跟踪且未修改。
- 外部状态与凭据：本阶段没有访问海光Docker或DCU，没有拉取镜像、启动进程、停止服务或修改
  Rust Server。用户最新决定保留106的短期平台管理Key ID 437及受保护文件；它没有参与本子门，
  也不授权后续控制面、容器或设备操作。
- 当前停止位置：`M8-ACC.4H code_verified / real_diagnostic_pending`。海光仍为`schedulable`，
  尚不能标记`runnable`；昇腾M8-ACC.2A仍等待真实Provider验证。下一步须先复核海光设备空闲和
  目标容器零冲突，并取得独立明确授权，才能创建、检查、停止并删除唯一无模型诊断容器和验证零残留。

### 2026-12-02：M8-ACC.4H真实诊断attempt 1在容器创建前中断

- 授权与固定身份：用户同意创建、启动、检查、停止并删除唯一无模型诊断容器，只使用DCU0且不得
  触碰DCU1、其他容器或用户进程。冻结容器名`gpustack-rs-m8acc4h-dcu0-a1`、run ID
  `dcu0-a1`、证据目录`/root/.local/state/gpustack-rust-worker/evidence/m8acc4h-formal-a1`，镜像为
  `harbor.sourcefind.cn:5443/hcu/admin/base/vllm@sha256:42450e69ac1b74c48b10f1990b762b2823a85cb36590a96b27cdc6387c0bc212`。
- 访问边界：106生成仅用于本次诊断的临时ED25519密钥并由用户把公钥加入海光root授权文件；私钥
  位于106的0700目录且自身为0600。该密钥只授权SSH传输和本次诊断，不扩大容器或设备范围。
- 只读preflight：2026-12-02 09:51 CST海光主机`openeuler-dcu`仍为x86_64、Docker 25.0.3、默认
  `runc`、SELinux Enforcing。目标容器和证据目录均零冲突；固定镜像repo digest匹配且本地image ID
  为`sha256:46e8dc8f78ef6378b499cd31d4ca72992b45ba12e21cbbe0fb06a50187db0dc0`。DCU0保持
  `card1/renderD128`、DCU1保持`card2/renderD129`，两卡均为0% VRAM/0%利用率，KFD进程为空。
- 诊断工具：提交`0eb1759a062b12844cd5c707d46120780ef82667`新增
  `m8acc4h_hygon_probe`，它要求显式`--execute`，再次使用真实Provider验证目标空闲，调用生产
  Injector生成四个设备映射，并通过生产DockerRuntime创建容器；网络固定为none、非privileged，
  容器内断言未选择的DCU1节点不存在。失败清理必须先验证完整ownership tuple。新增3项专用测试，
  90服务器使用Rust/Cargo 1.99.1通过格式、离线workspace build、全工作区287项测试和全target
  `-D warnings` Clippy。
- 二进制身份：从冻结HEAD构建的debug二进制SHA-256为
  `b7377b585d9122c8d76bde880f6122d6a2a8875e45aa5a412726d079ce805754`；仅剥离调试符号的传输
  二进制为8,068,672字节，SHA-256为
  `a0525d72441c3264ae970c849dbfbdd2746d67c994bd37094c40360dd9d3e6bb`。其2,348,905字节gzip包在
  106验证为`4ffc9d135d0ed27189bb2e773800e074841aec470af53fb9b2a1abee2817f383`。
- 中断与裁决：经Tailscale DERP向海光传输时连接在约96%后停滞；中断后peer仍显示active/relay，
  但SSH端口一次30秒及连续五次5秒探测均超时，物理地址从106也不可达。容器创建命令从未执行，
  Docker、DCU和既有容器均未发生变更；attempt 1状态为
  `interrupted_before_mutation / non-scoring / waiting_for_connectivity`，不能算作Injector运行证据。
- 清理与残留：90的三个可重建传输副本已按精确路径删除，Git工作树干净。为便于恢复，106暂留
  完整受保护gzip包和临时私钥；海光暂留用户添加的对应公钥、已创建的0700证据目录和一个不完整
  `probe.stripped.gz`。因SSH不可达，不能在本次安全删除或验证其精确大小；这些均为已知残留，网络
  恢复后须优先核对、替换并在实验结束后退役。
- 当前停止位置：`M8-ACC.4H code_verified / real_diagnostic waiting_for_connectivity`。下一步只允许
  在海光SSH恢复后校验上述固定路径和凭据，重跑DCU0空闲/容器零冲突preflight，再从同一提交继续
  attempt 1；不得在网络恢复前宣称容器注入、隔离、可见性或零残留通过。

### 2026-12-02：M8-ACC.4H真实海光单DCU容器注入通过

- 恢复与重试：海光Tailscale恢复后先验证attempt 1不完整前缀，再安全传输固定二进制。attempt 1
  因诊断镜像没有预期的`/opt/hyhal/bin/hy-smi`失败；改用PyTorch oracle后，attempt 2只看到
  `card1/renderD128`，但导入时报`librocm_smi64.so.2`缺失。两次失败均由Rust探针验证ownership后
  删除容器，独立审计确认DCU、KFD、容器和进程零残留。
- 契约归因：本地`gpustack-runtime`海光CDI源码只生成`/dev/kfd`、`/dev/mkfd`、所选card/render和
  `HYGON_VISIBLE_DEVICES=void`，不负责用户态驱动库。海光历史工作容器使用默认`runc`、同类安全
  选项，并额外挂载`/usr/local/hyhal:/opt/hyhal:ro`；宿主该目录含真实
  `librocm_smi64.so.2.8`及HSA/HIP驱动库，镜像已有对应`LD_LIBRARY_PATH`。因此不映射整个
  `/dev/dri`，只补唯一只读驱动包挂载。
- 代码修订：提交`ccf45be98ff1c0b25a367ef2f6fd2ee8fad0fc28`让海光Injector在创建前验证
  `/usr/local/hyhal`为目录，并生成到`/opt/hyhal`的只读mount；设备、环境、安全选项与单卡失败
  关闭保持不变。提交`c634f186771247f6dcc64bbe069ff2948f089f92`把诊断命令改为无缓冲输出HIP
  runtime和`torch.cuda.device_count()`，移除不属于隔离门的设备名称深初始化，并把readiness等待
  从约10秒改为60秒，超时错误保留有界日志。
- 离线门：90服务器使用Rust/Cargo 1.99.1在最终HEAD完成`cargo fmt --all -- --check`、全工作区
  287项`cargo test --workspace --all-targets --locked --offline`，以及
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`。最终release诊断
  二进制SHA-256为`91987adb05d1c50b5b20767b3658c79c7385c3d9881dd69459c8c155c21373b6`；
  为适应DERP慢链路，使用133 KiB zstd差分包在海光端重建并逐哈希验证。
- 中间诊断：attempt 3/4在readiness旧上限内失败但均完整清理；attempt 4实时日志确认驱动缺失错误
  已消失。唯一分阶段attempt 5使用同一四设备、只读HYHAL、安全和网络契约，输出
  `torch_imported=2.10.0`及`torch_device_count=1`并以0退出，从而把失败归因到诊断readiness而非
  Injector或驱动。
- 正式结果：attempt 6通过生产`HygonProvider -> HygonContainerInjector -> DockerRuntime`创建
  唯一容器`gpustack-rs-m8acc4h-dcu0-a1`。独立inspect证明容器只映射`/dev/kfd`、`/dev/mkfd`、
  `/dev/dri/card1`和`/dev/dri/renderD128`，DCU1的`card2/renderD129`不存在；HYHAL为只读，
  runtime=`runc`、network=`none`、privileged=false，三个安全选项完整。容器输出
  `torch_runtime=6.3.26113`、`torch_device_count=1`和`m8acc4h-ready`，完成30秒观察后正常停止、
  进入exited并删除。
- 清理与证据：post-audit确认目标及ownership容器、Rust探针、watchdog和KFD进程均为0，两张DCU
  仍为0%计算/显存利用率，既有容器未修改。66个去敏证据文件manifest SHA-256为
  `d87e64007e2592ac9ba7f30398cd5e62d4a946e66a63719db256feb3b1f2a241`；14,044字节归档
  SHA-256为`43f89ed950f25bf357b97c479f359da7afaff339d4ff8cb3984cdf5052770664`，已在106逐文件
  复验并以0600保留。海光证据副本、90/106传输产物和临时私钥均删除；海光公钥原子撤销后复测
  SSH返回255。
- 结论：`M8-ACC.4H implemented_and_verified`。该结果证明真实海光单DCU容器注入、隔离、运行时
  可见性和零残留，不包含vLLM启动、模型加载或推理，因此海光尚不能标记`runnable`。下一步先讨论
  M8-ACC.5H单DCU vLLM的Runner镜像、模型、Server线协议、设备空闲与回滚计划；本结果不自动授权
  下一次容器或设备操作。

### 2026-12-02：M8-ACC.5H非CUDA工作负载身份与Runner兼容性门

- 漂移审计：本次只打通统一Provider库存到Workload/Injector的backend身份，并为首个海光vLLM门
  固定兼容输入；不改变D345的最终Runner自动选择目标，不启动容器、不写Server、不使用DCU。
  CUDA继续由schema v2表示且原固定hash必须不变，结论为`aligned`。
- 代码实现：提交`a9fb1dd638d8256de4dce1fbfc0a4269f4509ed1`给`AcceleratorBackend`增加
  可持久化默认CUDA身份；Workload对CUDA保留schema v2并省略默认字段，对非CUDA使用schema v3
  和显式backend。Managed/Lab探针不再丢弃DTK设备，planner把库存backend传入Runner解析、
  manifest及ContainerInjector；非CUDA首期仅允许单设备/TP=1。混合backend和同一host index的
  跨backend歧义均在创建容器前失败。格式提交`fbd21b8e`、编译契约修复`cd131594`及规范化backend
  修复`0d31fdc8`保持该边界可编译并拒绝持久化的非规范backend。
- 质量门：90服务器最终HEAD`0d31fdc833c3caad0a0806f1ade8cd2642a5aada`使用Rust/Cargo
  1.99.1通过`cargo fmt --all --check`、`cargo check --workspace --locked --offline`、
  `cargo build --workspace --locked --offline`、全工作区296项
  `cargo test --workspace --all-targets --locked --offline`及
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`。定向门覆盖DTK schema、
  Managed/Lab DTK探针、混合/歧义backend失败关闭和原CUDA单/双卡characterization；全部0失败。
- Runner只读兼容性：海光宿主的HYHAL/rock运行时为DTK 26.04。固定
  `gpustack-runner==0.1.27.post4`官方catalog为DTK 26.04列出vLLM 0.18.1；Quay候选
  `dtk26.04-vllm0.18.1`只有linux/amd64，平台manifest digest为
  `sha256:e0901159d230171a3091531e35ac7918462ed9c86a895425bf1f92ce50bdd2d4`，压缩层约
  8.28 GiB。本门只查询manifest，没有pull。
- 模型与存储：固定复用`/data/models/gpupilot-qwen25-05b`，10个文件共999,602,609字节，
  `model.safetensors` SHA-256为
  `fdf756fa7fcbe7404d5c60e26bff1a0c8b8aa1f72ced49e7dd0210fe288fb7fe`，config声明
  `Qwen2ForCausalLM`。主Docker根目录只有约17 GiB可用且存在22个不属于本阶段的停止容器，禁止
  删除；正式门拟使用`/data`上的隔离临时Docker data-root和socket，结束后只清理唯一实验范围。
- 外部状态：没有拉取镜像、创建/启动/停止容器、修改主Docker、启动Worker、写Rust Server或使用
  DCU。90上的源码工作树保持干净；用户的本地`output/`仍未跟踪且未修改。
- 当前停止位置：`M8-ACC.5H code_verified / formal_runtime_pending`。下一步先生成和审阅绑定最终
  HEAD、Runner digest、模型清单、唯一DCU、隔离Docker目录/socket、Server/Worker资源、watchdog、
  cleanup和post-audit的正式执行协议；只有取得独立明确授权后才能pull镜像、启动隔离daemon、创建
  Managed资源或占用DCU。Runner自动catalog选择仍未实现，不能用显式digest正式门替代D345。

### 2026-12-02：M8-ACC.5H正式工具链与只读preflight准备

- 工具增量：提交`5f3962b2`增加固定模型清单、中文正式协议、106编排配置、共享失败关闭辅助层、
  只读preflight和离线self-test；提交`264bec68`把海光SSH连接等待调整为适合DERP链路的30秒、三次
  有限连接尝试和保活。90与106均通过Linux self-test，90的locked offline workspace check通过，
  两次提交由90推送；本地`output/`未修改。
- 预检结果：HEAD`5f3962b2`的attempt 1在第二次SSH banner交换10秒超时后按设计STOP，失败证据
  manifest SHA-256为`aa4966fc1b3204d0c235beb6492b379cef7388fd2495c259061e132f265d8158`；此前同一
  preflight内的远端事实请求已成功，归因为DERP慢链路而非DCU或代码。重试逻辑修订后，HEAD
  `264bec68`的attempt 2通过，manifest SHA-256为
  `ea9181a731e5ce8aece9691f35d918fb7cb64188589fdbdc082ab38d99b5c815`。
- attempt 2只读事实：Server目标名称均未占用；海光Docker 25.0.3主根仍为`/var/lib/docker`，`/data`
  可用约269.9 GB，22150/22151和三个保留目录空闲，无目标进程/容器；DCU0/DCU1均为空闲；模型
  10文件/999,602,609字节及逐文件哈希匹配；Runner tag仍解析到固定linux/amd64 digest。没有远端
  写入、镜像pull、daemon/Worker/容器启动、Server写入或DCU使用。
- 正式编排补全：在attempt 2之后继续实现二进制构建/哈希/动态依赖和主Docker全量基线冻结，以及
  授权绑定的Cluster token安全安装、隔离dockerd、按digest pull、真实Worker注册、DTK Model、SSE
  状态链、schema v3/设备/HYHAL安全inspect、双路径推理、幂等、精确cleanup、watchdog和独立
  post-audit。由于该实现改变最终HEAD，attempt 2只保留为工具准备证据，不能用于正式授权。
- 当前停止位置：先完成新增工具的Black/Flake8/Linux self-test、Rust workspace门、提交和106同步，
  再用最终HEAD在全新目录运行只读preflight。只有最终manifest通过并经用户审阅后，才能请求一次
  包含Runner pull、隔离daemon、唯一Server资源和仅DCU0使用的明确维护窗口授权。

### 2026-12-02：M8-ACC.5H formal attempt 1网络停止与快照假失败

- 最终准备：工具HEAD`40f0b5cdea316d0fba3ce1765b0e64c52ad56666`的只读preflight attempt 3
  通过，manifest SHA-256为
  `27a87f79484b7be57906bede2bca772c7b3dcb5dc57b928f40a9ce930f7c1afd`；冻结Worker二进制
  SHA-256为`617cf61eea0b38df83d434c1234dc58e2ceb462075c1755bd3d0b3b57cb96966`。
- 正式停止：用户授权formal attempt 1后，执行器在第一项`volatile-remote-gate`因106到海光Tailnet
  SSH连接超时停止。此时尚未创建Cluster、Worker、Model、隔离dockerd、Runner镜像或容器，也未
  使用DCU。finally与watchdog两次幂等cleanup的manifest均为
  `a71f225406917eb66011944e6dff8a3d2f756711f8782f633a9caa4754abaccd`；formal manifest为
  `29e920e268e194134865d27af974f629c58b69072bd1de1a402fd11410ab21ca`。
- 网络恢复：106的Tailscale服务正常且海光可主动访问106，但反向Tailnet连接不回包；本机通过已知
  物理管理路径只重启海光`tailscaled`，未操作主机、Docker、模型或DCU。重启后106经Tailnet SSH
  恢复；Tailscale诊断ping仍不回包，但正式工具依赖的TCP/SSH通道可用。
- 审计工具缺陷：恢复后的post-audit读取到与preflight相同的22个容器和3个镜像，逐ID规范化比较
  确认无新增、删除或字段变化；原始文本只因Docker CLI随机改变`Mounts`和`Labels`列表顺序而不同。
  因此attempt 1业务结论保持`STOP before mutation / cleanup complete`，原post-audit失败证据保留，
  不能伪装为PASS；D357要求修正确定性快照并在新HEAD重跑preflight。formal attempt 1授权已消费，
  attempt 2仍须绑定新HEAD和新manifest的明确授权。

### 2026-12-03：M8-ACC.5H Tailscale硬NAT诊断与SSH会话加固

- 现场诊断：106与海光均运行Tailscale 1.104.7并监听UDP 41641。106的`netcheck`为UDP true、
  `MappingVariesByDestIP=false`且无PortMapping；海光为UDP true、
  `MappingVariesByDestIP=true`且无PortMapping。两端此前只显示跨区域DERP，未建立direct；本机物理
  地址直连海光SSH正常，故超时归因于硬NAT和DERP会话，而非海光sshd、Rust Worker或GPUStack。
- 短期工具边界：按D358增加固定control socket、最多5次连接阶段重试、5个间隔30秒的hostname与
  Server health只读样本，以及每条正式远端命令前的master可用性检查。连接准备可重试，Cluster、
  Model、目录、token、Docker和容器等业务写入保持单次；cleanup/watchdog能复用正式master，独立
  cleanup与post-audit也可建立新master，并在证据封存前关闭socket。
- 长期网络建议：优先在海光网关把公网UDP 41641静态映射到`192.168.10.15:41641`，或启用
  UPnP/NAT-PMP/PCP并放行UDP 41641、3478及TCP 443；不能修改网关时使用长期在线Linux节点配置
  Tailscale Peer Relay。重启`tailscaled`只作为会话恢复手段，不计为根治。
- 当前边界：该加固改变工具HEAD，`55c462d4`上的preflight attempt 4和用户对attempt 2的原则同意
  不再作为可执行授权。完成Linux self-test、Rust workspace门、提交、106同步和新只读preflight后，
  必须以新HEAD和manifest重新请求formal attempt 2明确授权。

### 2026-12-03：M8-ACC.5H formal attempt 2在Worker传输阶段停止

- 授权与稳定门：最终HEAD`3f63569d6abcd3a5c18aa2360cb90a85037fe023`的只读preflight
  attempt 5通过，manifest SHA-256为
  `28cffdf13db816a06e4c0fb60780b472b8863c534990d86cd9e3fa58b745361b`。用户授权attempt 2后，
  同一SSH master上的5个30秒间隔样本全部通过，每次均验证海光hostname和海光反向访问Rust Server
  health 200。
- 正式停止点：执行器创建Cluster 6并仅记录registration token元数据，随后复制190,817,488字节
  debug Worker时返回`lost connection`，固定停止于`prepare_remote`。Worker、Model、ModelInstance、
  ModelFile、隔离dockerd、Runner镜像和vLLM容器均未创建，两张DCU未使用。formal manifest
  SHA-256为`0efb5062e95854165135c1eba06b03e5f7f54ea8c60265c79abf27543ad9453c`。
- 恢复与审计：主cleanup PASS，manifest SHA-256为
  `cd9daefe2f2dfb11c9b730316efe8adb1cb00267498ca91f55bd01132c199c55`，已删除Cluster、远端实验目录
  并关闭master。watchdog第二次兜底cleanup因主cleanup完成后的瞬时Server拒绝连接保持FAIL，manifest
  SHA-256为`a4e57ad031e28e6ca1eab27eeb9eaf57c89e5cb8f485276b23e408d52f59a466`。随后Server health恢复200；
  独立post-audit PASS，manifest SHA-256为
  `ee765bf1005406508b46040ef7e6fad348ddb9b329946f4ed9dcb5a9ffb202c8`，确认资源、端口、进程、目录、
  控制socket和DCU零残留，主Docker基线未变。一次性授权文件已删除。
- 传输归因：小文件SFTP、默认SCP和legacy SCP均能复用同一master；原始工件传到`/dev/null`超过
  420秒仍未完成，启用SSH压缩后到600秒诊断上限仍未完成，master检查始终成功。相同提交的release
  Worker仅19,458,752字节，离线增量构建耗时20.75秒。因此D359改为release构建、压缩传入隐藏临时
  文件、海光端核对SHA-256后原子发布，传输预算600秒。
- 当前停止位置：`formal attempt 2 FAIL / cleanup and post-audit PASS / retry_preflight_pending`。
  修复需先通过两端Linux自测和workspace门、提交并同步，再在新HEAD运行全新只读preflight；formal
  attempt 3必须取得绑定新HEAD和manifest的新授权，不得复用attempt 2授权或证据路径。

### 2026-12-03：M8-ACC.5H formal attempt 3因Rust Server离线在写入前停止

- 修复与准备：提交`a82f2138e3f72d1fed609fece89903c2f7b4f734`把正式工件改为release Worker、
  SSH压缩传入隐藏临时文件并在海光端核对SHA-256后原子发布。90和106的Linux self-test均PASS；
  90通过`cargo fmt`、locked/offline workspace check及release build。preflight attempt 6为PASS，
  manifest SHA-256为`f31358f95e646b1c32e8e996e6529a8cf7ca1f6306e54e6f3df31fcb3a2cc9ba`；冻结
  release Worker为19,458,776字节，SHA-256为
  `71cd8962b3acd1c8e9a541f0573f60cce1e01449f8f42419b5209a52fd8d7f05`。
- 停止点：用户授权attempt 3后，唯一SSH master建立成功，但第一个稳定样本返回正确hostname和
  `server_health=000`，curl在10秒后超时。执行器固定停止于`ssh_stability`，未创建Cluster、Worker、
  Model、远端目录、隔离Docker或容器，也未拉取Runner或使用DCU。formal manifest SHA-256为
  `fadbe66ae0cc9ee1b4e86b6a066b1f4d2efa4e07cab73f1434f5f9db0d244450`。
- 清理与未闭环项：主cleanup PASS，manifest SHA-256为
  `037207c8fad9cdd81a00e4c6e72f1d56e2becb62437625a5ecb13ef644dafeac`。随后106本机
  `127.0.0.1:18091`也拒绝连接，`gpustack-server`进程与监听均不存在；watchdog cleanup在
  `verify_absent`失败，其manifest SHA-256为
  `7389c2a852e8da9f12430663d050d5eaf123dfc44f57a64cff7da39e87e9c2e6`。独立post-audit同样因
  Server拒绝连接FAIL，manifest SHA-256为
  `118b1c16209d759c7fc4e6d6d53c52b29fd04dbd8e2d75a64e392092f424a896`。runtime state只有
  `cleanup_passed=true`和`smoke_passed=false`，没有资源ID；一次性授权和control socket均已删除。
- 当前停止位置：`formal attempt 3 FAIL before business mutation / recovery audit blocked by Rust Server
  offline`。先确认106 Rust Server的原启动方式和归属并恢复健康，再在新治理HEAD运行全新preflight
  与恢复审计；后续formal必须取得新授权，不能把无资源ID推断成已完成零残留审计。

### 2026-12-03：M8-ACC.5H attempt 3恢复审计闭环

- Server恢复：106原Rust Server重新出现为唯一18091监听进程；本机
  `http://127.0.0.1:18091/healthz`和Tailnet `http://100.107.112.25:18091/healthz`均返回
  `200 "ok"`。本阶段只读取健康、进程和监听，没有重启或修改Server。
- 新只读基线：治理HEAD`7f9688497f9230e5169694c66d0d822c946698ca`上的preflight attempt 7
  PASS，manifest SHA-256为
  `48c61b52b63894f00132a24d0c4e43c9e093c4d666bcc56f10b79ecd29a2e545`。冻结release Worker
  SHA-256为`a1de26577b9ba9d907e19a4847fcce09b57e2c426938b0b1475f7ccd00b0023a`，内嵌提交
  `7f9688497f92`。
- 独立恢复结果：使用attempt 3原formal清单和新preflight基线运行的新目录审计为PASS，manifest
  SHA-256为`be2bd5aaedbea8510246c1c035dd917ce80c6ef2652ae5ea051788e44aac80e7`。Server目标名称和记录ID
  无残留；海光三个实验目录、22150/22151监听、目标进程和容器均为0；主Docker清单与新基线一致；
  DCU0/DCU1均为0%显存和0%计算利用率；control socket关闭，106工作树干净。
- 当前停止位置：attempt 3保持正式FAIL，但恢复状态已从blocked修正为`recovery_audit PASS / formal
  retry_preflight_pending`。记录提交会改变治理HEAD，因此下一步只在最终HEAD运行一次新的只读
  preflight；通过后才能请求formal attempt 4的新授权，attempt 3授权不得复用。

### 2026-12-04：M8-ACC.5H改用物理SSH反向Server隧道

- Tailnet复现：最终治理HEAD`d9ed99dc20c34d81e0fdccae87dc9d352b9a4f77`的preflight attempt 8
  和9均在`remote_host`安全STOP，海光访问Tailnet Server health为000并在10秒超时；106本机
  Server始终200。重启海光`tailscaled`后曾立即恢复200，但几十秒内再次失效，证明DERP会话不满足
  formal持续性要求。两次preflight都没有创建控制面资源、远端目录、Docker、Worker或模型。
- 新拓扑：用户关闭Tailscale后，106可以到达海光`192.168.10.15`，海光不能直接到达106；106使用
  既有受保护SSH密钥成功登录`root@192.168.10.15`。D361让106发起的唯一SSH master携带远端转发
  `DCU 127.0.0.1:28091 -> 106 127.0.0.1:18091`，Worker通过28091访问Server，同时以真实
  `192.168.10.15/enp1s0`注册。
- 双向诊断：临时master建立前DCU 28091空闲；建立后DCU通过该端口连续三次读取Server health均为
  200；关闭后master socket和28091监听均为0。DCU随后在22150/22151启动两个精确Python短生命周期
  HTTP探针，106直连两端口均为200；按PID停止后两个监听、进程和
  `/run/gpustack-m8acc5h-netprobe`全部删除。诊断未访问Docker、模型或DCU。
- 工具修订：正式SSH目标切换到物理地址，master增加`ExitOnForwardFailure`与固定`-R`；preflight
  要求唯一隧道监听和经隧道Server health；Worker命令使用远端loopback Server URL，注册IP/网卡
  保持物理身份。下一步在90/106运行Linux self-test与workspace门、提交同步并执行全新只读
  preflight；formal attempt 4仍须绑定新HEAD和manifest的独立授权。

### 2026-12-04：M8-ACC.5H TCP反向隧道安全停止与Unix Socket修订

- attempt 10结果：治理HEAD`f871fed1c8e411ee930c4169ef74891f285c3c04`的只读preflight在
  `remote_host`安全STOP；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-preflight-20261204-a10`，
  manifest SHA-256为`a847768c9451151a7fc0e551dad90613b236d69eb38750288a77afcd39a0cd7a`。
  经隧道Server health已经200，但预期的单一loopback监听实际成为IPv4/IPv6两个监听。
- 安全归因：海光`sshd -T`返回`gatewayports=yes`；现场`ss`确认SSH把请求的
  `127.0.0.1:28091`扩成`0.0.0.0:28091`和`[::]:28091`。该结果违反控制面不向LAN暴露的冻结约束，
  不是把期望监听数改为2即可接受的工具误报。attempt 10没有创建Cluster、Worker、Model、实验目录、
  Docker或容器，也未使用DCU。
- D362实现：SSH master改为反向Unix Socket；建立、复用和关闭都核验root/0600/单链接及
  `/proc/net/unix`唯一活跃身份，预先残留只在同一身份且不活跃时精确unlink。preflight与120秒稳定
  窗直接经Socket访问Server并强制28091零TCP监听。正式执行新增哈希固定代理，硬编码只绑定IPv4
  `127.0.0.1:28091`，按精确PID纳入cleanup和post-audit。
- 验证：106 Linux self-test通过语法、授权、稳定窗和代理真实字节流/半关闭测试，并从
  `/proc/net/tcp`证明代理只有`0100007F`监听。现场Unix隧道诊断a2经Socket读取Server health 200、
  28091监听为0，关闭后远端Socket和本地control socket均不存在；证据manifest SHA-256为
  `503d59525190831a983ad5f94baeec4bf6d2f3d1ba60982d4faa8264f75948e4`。a1虽完成同样检查和清理，
  但Windows here-doc在封存后产生CRLF包装错误，manifest
  `49941785e50ac84410870e6af293a3f473cbd04d8c841a2c529680e8d3179f4a`只保留为非评分诊断。
- 当前停止位置：`D362 implemented / final quality gates and attempt 11 pending`。下一步完成两端Linux
  self-test、Rust workspace检查、提交同步，并在全新目录运行attempt 11只读preflight；即使通过也
  只进入`ready_for_maintenance_authorization`，formal attempt 4仍须绑定最终HEAD和manifest的新授权。

### 2026-12-04：M8-ACC.5H preflight attempt 11本地化假失败

- 结果：HEAD`444870ad08a7b0ca5a08d3a23ec43e363ed0242c`的attempt 11在`remote_host`以
  `STOP/reverse Server socket metadata drifted`封存；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-preflight-20261204-a11`，
  manifest SHA-256为`2f5a8ca4f75de9b36f96aeb6008706284e45e91ebdccb44a3bca9a9e89fa3067`。
- 事实与归因：远端Socket health为200、`/proc/net/unix`监听数为1、28091 TCP监听数为0，权限、
  owner和链接数为`600/root/1`；失败仅因GNU `stat -c %F`受中文locale影响输出“套接字”，而工具比较
  英文`socket`。该假失败发生在Cluster、目录、Docker、Worker、Model和DCU写入之前。
- 清理：master关闭记录、远端absence和独立复核均确认control socket、远端Unix Socket、28091监听
  与代理进程归零。attempt 11保持STOP，不提升为PASS。
- 修复与下一步：远端事实改由Python `lstat`生成`kind:octal_mode:numeric_uid:nlink`，避免locale和
  用户名解析；self-test禁止重新引入`stat %F`。下一步完成两端门、提交同步并运行全新attempt 12；
  formal attempt 4仍无授权。

### 2026-12-04：M8-ACC.5H formal attempt 4因软删除Cluster名称冲突失败

- 最终准备：提交`083e3a2a306746c20d78ca49618f495575411092`修复语言无关Socket身份；90与
  106 self-test、Rust格式、locked/offline workspace check和release build均PASS。preflight
  attempt 12为PASS，目录
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-preflight-20261204-a12`，manifest
  SHA-256为`bdfc95c500e9afa6609b743b7a330fab0cc71a1f445aecbc12b82fe5adfcb581`；冻结release
  Worker SHA-256为`8b20f6501d7ca24750472f76831306535e8aeca31ed85bf2b97c941026cf77b1`。
- 正式结果：用户明确授权formal attempt 4。五个30秒间隔SSH/Unix Socket稳定样本和即时远端漂移
  门全部通过；第一次Cluster POST返回HTTP 409 `AlreadyExists`，Server消息明确指出同名旧Cluster
  已删除但仍占用名称。正式结果固定为`FAIL/create_cluster`；没有取得Cluster ID，没有复制Worker或
  代理、创建实验目录、启动隔离Docker、拉取Runner、注册Worker、创建Model/Instance/File、启动
  vLLM或使用DCU。formal manifest SHA-256为
  `04443bf8d70f2938331647682dd1f84da45797ae89fe8b0607648909c62880b5`。
- 恢复证据：主cleanup与watchdog二次cleanup均PASS，manifest SHA-256分别为
  `646597df0c684c3a3c5bd0b2093cd684e92d8880b0d1ce44d04da35562685b0d`和
  `208373102cf999dca42ca6a8a949008547c09a61012479510dd45268fd1fa218`。独立post-audit PASS，
  manifest SHA-256为`e6af8326e7491d189317195a2b3d98783c392c3afced567c2aa55d86b0035f6d`；Server 200，
  API目标、主Docker、海光目录/端口/进程、SSH Socket和两张DCU均回到基线。一次性授权按精确
  stage/HEAD/preflight身份删除。
- 归因与下一步：attempt 2曾创建后删除`m8acc5h-dtk-cluster-a1`；API list过滤软删除行，而数据库
  唯一约束仍拒绝复用，因此attempt 4是harness身份冲突，不是Rust Worker运行时失败。D363固定下一
  Cluster名称为`m8acc5h-dtk-cluster-a2`，不删除历史行。当前为`retry_preflight_pending`；新HEAD
  通过全新attempt 13后只进入formal attempt 5授权门，attempt 4授权不得继承。

### 2026-12-04：M8-ACC.5H formal attempt 5探针假失败与恢复

- 正式前提：治理HEAD`0bf2ca42b05a1f08e1048db77cb42127614cbb95`的preflight attempt 13
  PASS，manifest SHA-256为`dcc27a0004cbd53e063932efc4025c60aef904e097e3a6adc048cbd50855def0`。
- 结果：获授权的attempt 5完成稳定窗、创建Cluster 7、拉取固定Runner并注册ready Worker 423；
  Server正确看到两张空闲DTK设备。执行器错误地以loopback访问只绑定物理IP的Worker，固定为
  `FAIL/start_worker`；没有创建Model、vLLM容器或DCU任务。
- 恢复：活动代理使旧Unix Socket计数把监听和连接都算入，主cleanup和watchdog停止。授权范围内按
  精确PID和Server ID完成恢复；恢复cleanup manifest为
  `03462d928dbcc09fa50d435e3c20cf3bc1a87f7648b265056ee22570c0f6b25e`，独立post-audit
  manifest为`b49ea5e19aaae0909a485256bae18c57e017ae6a22e66aadd2a105b9d65f339a`，现场零残留，
  授权退役。D364修正真实IP探针、Unix监听判定和Worker ID恢复。

### 2026-12-04：M8-ACC.5H formal attempt 6运行时失败与恢复闭环

- 准备：D364/D365修订后的最终HEAD`9b090641e0077ace09464f00b4ac3ca42e75bec0`通过preflight
  attempt 18；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-preflight-20261204-a18`，manifest
  SHA-256为`80bf9645dc60d6297db0c01d24ddbde810147fed4ec64bf52a72f8d0af42b73f`，冻结release
  Worker SHA-256为`2e12c5f7f3d1c100ddf78da800316fdbf588d9fcb74c666f931b034869781ed0`。
- 正式结果：用户明确授权attempt 6。Cluster 8、Worker 424、Model 33、Instance 123和唯一Runner
  容器均成功创建；状态经过pending、scheduled、initializing和starting。容器使用固定digest及DCU0，
  但在vLLM EngineCore初始化阶段以exit code 1退出，Instance进入error。正式证据manifest为
  `d2a15e3d8525c5760879f9d37a4fdfdf1e6f840c23739e7f3152744dc266d93c`；结果固定为
  `FAIL/wait_instance`，没有完成模型健康、推理或日志验收。
- 证据限制：公开state message只包含被512字符边界截断的traceback。旧cleanup先删除Model，Worker
  随即按设计清除serve日志与失败容器，完整Python异常在取证前丢失；因此当前只能确定EngineCore启动
  失败，不能可靠断言更深根因。剩余现场诊断已封存，manifest SHA-256为
  `2f51de71dc4bf0d37bbb57a70433870fb77f96186848ec77b143621f21f71967`。
- 恢复：旧cleanup又因活动代理仍占用28091而在`ssh_master`停止。随后在原授权回滚范围内按精确PID
  停止Worker、隔离dockerd和代理，把已验证Runner data-root迁入专用持久缓存；该步manifest为
  `ccc8b7066f7598063fa6ca8dc0f00162e0b102aa6b756112e743ca2d35b333a6`。恢复cleanup删除Worker 424、
  Cluster 8和临时目录，manifest为
  `d7286f9031e8f4d8ee38ff654b9b906974f631d5bd66c61f1b4b2dea29abb2eb`。
- 审计与停止点：独立post-audit PASS，manifest为
  `57c3097378689c7d5aeb954c69978d8f88ae9cbe26787b7c44c8bdbf808ec832`；Server资源、主Docker、
  三个端口/进程、Socket、临时目录和两张DCU均回到基线。授权退役证据manifest为
  `70b8de95de81b5c078cf08d0f69fd9fc42fb97c3cf25f4fb6a58f448041b4907`。D366要求先修复日志保存、
  清理顺序和持久Runner缓存，再轮换Cluster a4、Worker a3、Model a2并运行全新preflight；formal
  attempt 7必须重新授权，不得自动执行。

### 2026-12-04：M8-ACC.5H D366工具门、迟到残留清理与preflight attempt 21

- 工具修订：提交`9bf0ebd69a6bec631c0747fcc23061174005ba73`实现D366。正式cleanup会在删除
  Model前封存有界Worker stderr、dockerd stderr、serve日志、容器日志/inspect和Runner身份，并先
  停止精确Worker、容器、隔离daemon与loopback代理；隔离Docker改用专用持久缓存，缓存中只允许
  固定Runner digest且必须保持零容器。下一轮身份固定为Cluster a4、Worker a3和Model a2。
- 质量门：90与106的`m8acc5h_106/self-test.sh`均PASS；90上的`cargo fmt --all --check`及
  `cargo check --workspace --locked --offline`均PASS。90未安装`black`、`flake8`和`shellcheck`，
  因此仓库级对应门没有运行，未以缺失工具冒充通过。
- 只读拒绝：preflight attempt 19因106的`origin/codex/rust-worker`仍指向旧提交而在source门STOP，
  manifest SHA-256为`467eb86d3e7c488f0785c5e71c5bcaaf6a45f22b9dad0dc158ab4b7a7312e9a0`；
  精确更新远端跟踪引用后，attempt 20在remote_host门发现两个旧保留目录并STOP，manifest SHA-256为
  `916eaca2fc3310148f6e0f3800e151034bda8fc505c83f88b7d785ba5f987854`。两次均未启动Docker、
  Worker或DCU工作负载。
- 迟到残留：`/run/gpustack-rust-m8acc5h/docker-exec/netns/default`是隔离dockerd遗留的单一
  `nsfs`挂载，另一个远端formal evidence目录为空。cleanup a1在挂载保护门停止且没有形成完整manifest；
  cleanup a2同样在删除前停止并封存，manifest SHA-256为
  `cf76392f32c6691f03e77b37a738c5c7d48d6ed6130482e9e5c5fb6ba9f5f1cb`。a3确认没有目标进程或
  22150/22151/23791/28091监听，使用普通`umount`精确解除该`nsfs`引用后删除两个固定空目录；
  持久Runner缓存保持root所有、0710且未删除。a3 manifest SHA-256为
  `99aa1a008827a1c4f3be41f5de13766341622c5754b35d757d440c1f5bbf2743`。
- 当前结果：同一工具HEAD的preflight attempt 21从头PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-preflight-20261204-a21`，manifest
  SHA-256为`868119d3a5eb60ce5ee73e6d31177193dbcaaf4cfd6180fa7bdeeb8650c61333`。记录提交会再次
  改变治理HEAD，因此当前停止于`final_preflight_pending`；必须在记录后的最终HEAD运行全新只读
  preflight。即使最终preflight通过，也只进入formal attempt 7授权门，不自动启动任何真实运行。

### 2026-12-05：M8-ACC.5H formal attempt 7定位HCU算子兼容性并完整恢复

- 最终门与授权：治理HEAD`84c1447a7547db3311101acc6e1aa75477ce6ed7`的preflight attempt 22
  PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-preflight-20261204-a22`，
  manifest SHA-256为`230b957e4ebaf03646bc40082cc0ff787ed66253a9a33a91ae885de96239b93c`。
  授权文件逐值绑定该HEAD、manifest、固定stage和唯一nonce；正式窗口开始前再次证明目标名称、
  端口、进程和临时目录未占用，主Docker快照一致、固定缓存安全且DCU0/DCU1空闲。
- 执行前缀：正式执行完成120秒稳定窗，创建Cluster 9、Worker 425
  (`abdb3098-9cdd-4780-afa4-6043728d4993`)、Model 34和Instance 124。固定Runner digest命中持久
  缓存，没有重复pull；唯一容器ID为
  `ab6ad5c7470e392c44a23a445804042113558093abc68cc120386afc2441d9f1`，只选择DCU0。Runner镜像
  ID为`sha256:0c1f13aef3e70efc7c9f02b98325ef90e93dff936e100606e482f4f1fc6034d8`，大小
  33,479,136,606字节。
- 根因：完整容器日志证明vLLM 0.18.1已在0.90秒内加载Qwen2权重；失败发生在KV-cache内存分析的
  dummy forward，调用路径进入`vllm_hcu/ops/rms_norm.py`和
  `torch.ops.vllm.hcu_rmsnorm_forward_autograd`，最终返回`HIP error: invalid device function`。
  宿主KFD事实为Z100L、PCI device `0x55b7`、`gfx_target_version=90106`；镜像环境声明
  `AMDGPU_TARGETS=gfx906;gfx926;gfx928;gfx936;gfx938`，但环境声明不能证明该自定义算子的实际设备
  代码可执行。正式manifest SHA-256为
  `347251d285fcc118b149e09e248f87ce31fec18201b0d386a459352e67d2e3a6`，结果固定为
  `FAIL/wait_instance`。判定范围是固定Runner/HCU RMSNorm算子兼容性，不是Rust Worker调度、设备
  注入或模型文件失败。
- 自动清理与补救：主cleanup和watchdog都在删除Server资源、停止Worker/容器/daemon/代理并保存完整
  诊断后，到`remove_remote_trees`因
  `/run/gpustack-rust-m8acc5h/docker-exec/netns/default`的唯一`nsfs`挂载收到`EBUSY`；两份cleanup
  manifest SHA-256分别为`e0c124556b69f00b1263b5e15254cfe3cd2c6b0e9939e07f8230c33431e9539e`和
  `4c28f0c56627f55e65d15b79759253d48999b674d1d235383f01ec97025126b2`。授权内恢复核验精确挂载
  root、类型和`net:[...]`身份后只执行普通`umount`，再删除固定临时目录；恢复manifest SHA-256为
  `734824b5e62833a62592db6edc35bc935dc6d17b013a705f88cea0cb3a2ad4a3`，PASS。
- 独立审计与授权退役：post-audit manifest SHA-256为
  `fb1626483ea9eb33c0f770f50b77d194e67090c2eb49d0b613de2976334b36d4`，PASS；Cluster 9、Worker
  425、Model 34及关联记录均为404，主Docker与基线一致，端口/进程/临时目录归零，持久缓存保持
  root所有且零容器，两张DCU空闲。一次性授权文件已经不可逆删除，退役manifest SHA-256为
  `762d2af3a6f3a433fbc1f1b4428e3563fb16524b005142129e2a150232dc2fc2`，PASS。
- 工具修订与停止点：D367让cleanup只在三个精确临时根的规范路径和root所有权通过后，识别唯一固定
  Docker namespace的普通文件/`net:[...]`/`nsfs`身份，使用普通`umount`后再删除；其他挂载、歧义、
  force或lazy unmount全部失败关闭。当前状态为`runner_compatibility_decision_pending`：D355 Runner
  不再可用于formal重试，先选择或构建Z100L兼容Runner并做隔离诊断；attempt 8尚未授权。
- 验证与同步：D367实现提交为`ea2b2d23dd1135c65004a550a8cca0bd16710f97`。90与106均通过
  `python3 -m py_compile`和五段M8-ACC.5H self-test；90另外通过`cargo fmt --all --check`及
  `cargo check --workspace --locked --offline`。两端仓库快进到同一提交且工作树干净；本次没有启动
  Worker、Docker、模型或DCU工作负载。

### 2026-12-05：D368冻结Z100L Runner候选与隔离诊断工具

- catalog结论：本地`gpustack-runner==0.1.28`和GPUStack v2.2.3 image selector均未提供新的
  Z100L已验证Runner；DTK vLLM 0.18.1已由D367算子失败排除。HYGON-AI公开镜像表提供vLLM
  0.21.0等版本，但公开适用硬件未列Z100L，因此不能把海光镜像名称直接解释为Z100L支持。
- 现有候选：海光机已有vLLM 0.21.0基础镜像，image ID为
  `sha256:46e8dc8f78ef6378b499cd31d4ca72992b45ba12e21cbbe0fb06a50187db0dc0`，RepoDigest为
  `sha256:42450e69ac1b74c48b10f1990b762b2823a85cb36590a96b27cdc6387c0bc212`。现有gfx906
  Triton wheel和`sitecustomize.py`分别按SHA-256
  `0b8d62adcb5e8513befa0a0381effebc13fd98e340009ea524f7ee9c77909de0`与
  `8742a84469e4baa55e43e8aed5686170b186f1a8cb65b987ed66ebb949904014`冻结；其来源是社区分支，
  只作为诊断输入。
- 工具实现：新增`m8acc5h_z100l_106`工具组，分离无卡基础元数据与启用补丁后的Torch/Triton、
  RMSNorm数值对照、Qwen2.5-0.5B端到端推理。执行器只注入DCU0的四个节点，显式拒绝DCU1
  节点；使用独立dockerd、唯一label、非privileged安全选项、回环端口、finally/watchdog、精确
  netns普通unmount和独立post-audit。主Docker只读导出已有镜像，post-audit按容器ID和镜像ID集合
  对照preflight基线。
- 本地验证：Windows原生Python 3.12完成所有新Python文件`py_compile`；Git Bash完成全部shell
  `bash -n`；五段离线self-test通过，覆盖冻结配置、计划输出、授权/证据绑定、单卡容器参数、无
  `docker pull`约束、普通unmount语义和三次确定性推理响应检查。本地没有black、flake8或
  shellcheck可执行文件，未把缺失门冒充通过。
- 外部影响：本阶段没有连接海光机、没有复制镜像、没有启动Docker/容器、没有访问模型或使用DCU。
  当前停止于`z100l_diagnostic_preflight_pending`；下一步先提交同步工具，再在106对最终HEAD运行
  只读preflight。任何真实诊断仍须使用stage
  `M8-ACC.5H-Z100L-runner-diagnostic-window`的新授权文件。
- 提交与106验证：实现提交`2d63a8c48b66de249e087aa7e745f1543655e653`已推送到
  `origin/codex/rust-worker`。106的`/home/wujiaxing/gpustack`从`cb2496ca`只允许快进到该提交，
  分支和远端跟踪一致、工作树干净；Linux原生五段self-test全部PASS。只读`plan`输出SHA-256为
  `36e69c8fd297bf4961e4272b2d03c57450f25f82983311f7c0feb2ebf061cf33`。本次只登录106并执行
  Git同步和离线测试，没有从106连接海光机，也没有运行preflight、Docker、模型或DCU操作。
- 首轮只读preflight：治理HEAD`163bb8732edfb22096d28c7e336a727212dc7a7c`上的a1为PASS，证据
  目录是`/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-d368-preflight-20261205-a1`，
  manifest文件SHA-256为`3903b937fecffdd3e39f8917a59ec621f13e975e6b44a4b8b29673845041f1a9`；目录为
  0700、调用者所有，清单全部条目复算通过。候选基础镜像大小32,598,470,648字节，image ID、
  RepoDigest、wheel/补丁哈希、模型999,602,609字节/10文件、DCU0设备节点、主Docker ID集合、
  端口/进程/目标容器零占用和两张DCU空闲均满足冻结条件；持久候选缓存尚不存在。
- 首轮影响与停止点：a1只创建106证据目录并通过既有SSH密钥读取海光状态，没有启动dockerd、容器、
  vLLM或DCU负载，也没有修改海光主Docker。记录a1将改变治理HEAD，因此状态为
  `z100l_final_preflight_pending`；下一步同步本记录并运行全新a2，a1不得用于真实诊断授权。
- D369同步异常：106访问GitHub时以GnuTLS `-110`失败；交互shell未启用`errexit`，后续命令在旧
  HEAD继续并生成preflight a2。a2虽然只读PASS，manifest为
  `9095abb180e95a04f8c2ede477728aab650b1593c54344034f0e2a84ca22726e`，但绑定的仍是
  `163bb8732edfb22096d28c7e336a727212dc7a7c`，因此固定为superseded且不得用于授权。未产生
  Docker、容器、模型服务或DCU工作负载。
- 离线同步与a3：本地生成只含D369提交的2728字节Git bundle，SHA-256为
  `f848a8c5611f1a76f9207582b0f0f790a700f52853b4276d15e11b7ef6406728`；106验证先决提交和bundle
  身份后只允许快进到`e097e5e86de6b40a753fae2436729286a8a8b9c0`，随后从两端删除bundle。
  Linux self-test再次PASS；a3只读preflight PASS，manifest为
  `c020930314f7ceae3ff59a6a30086e624605375712e16e621db508f489327250`，其manifest条目复算、
  0700权限、主Docker a1到a3身份不变和三端HEAD一致均通过。
- 正式前工具审计：在创建授权文件前发现执行器只验证封存preflight，没有在写入远端目录前重查
  授权等待期间可能变化的DCU、主Docker、输入、端口和路径。D370要求把即时
  `remote_pre_mutation_gate`放在`window_entered`之前；当前没有创建授权文件或进入真实窗口，状态
  回到`z100l_tool_hardening_pending`。修订后必须重新同步、self-test和preflight，再请求新授权。
- D370实现与最终门：提交`e3cf9e42f75c1b3f6a023b85747012849fc978e0`增加即时门、逐文件模型哈希
  对照和主Docker漂移拒绝回归；本地语法与self-test通过。106通过5745字节、SHA-256为
  `877abd5ea1f7f1f38954641087cad0a240845a87955d017d791086cd99d6f310`的最小bundle快进并删除
  两端临时文件；Linux self-test PASS。最终preflight a4 PASS，manifest为
  `96aca1ec83fae689f9c64790fa04a49157903d56fb6ef7c26fe82285dcd4ffec`，主Docker从a3到a4不变。
- formal a1：用户按D370 HEAD和a4 manifest重新明确授权。授权文件通过0600、单链接、调用者所有、
  stage/HEAD/manifest/nonce验证后执行；结果在约30秒内为`FAIL/pre_mutation_gate/window_entered=0`，
  formal manifest为`f18ec194f103b30ba741469f60fcae1a8c262389716514880a071cf93e92b198`。所有冻结事实输出正确，
  失败由`hy-smi`的重复分隔线被`parse_key_values`解析为重复键导致，不是镜像、模型或DCU失败。
- 恢复审计：watchdog cleanup因生成的内嵌Python在mountinfo转义表处出现unterminated string而FAIL，
  manifest为`2777c56eb455ac0e3033666bf98d26eeaec34fb408198d9a3034add7ff9a730f`；由于窗口未进入，独立
  post-audit仍为PASS，manifest为`53296150ea7a725a9b35eb8f1cef6236af48bc97b1e42614068396aca8b9b490`。
  主Docker、端口、进程、运行目录和两张DCU均为基线，授权已不可逆退役。
- D371修订方向：把SMI输出从键值事实中分离，并让self-test对`cleanup_remote`实际生成的完整Bash和
  内嵌Python分别执行语法检查。当前状态为`z100l_harness_fix_pending`；不得复用formal a1授权或
  把本次结果计入候选Runner评分。
- D371落地：提交`54d500daf5c8c27f232c71f21ecf1ab409662c24`已推送并通过4274字节、SHA-256为
  `f28f761af40ca6e486f21c28e1fad25d7e3b9450a8f609d439b9db96dda2a76a`的增量bundle同步106；
  Linux源码编译、shell语法和五组self-test全部PASS。最终preflight a5 PASS，manifest为
  `f6e6f4255489d3496643f5516fde6be1b906efeb4b0ee9fb732b011a525c7f34`，a4到a5主Docker不变。
- formal a2：一次性授权以0600、单链接绑定D371 HEAD/a5 manifest并限定DCU0、独立dockerd、
  DCU1禁用和主Docker只读。窗口前门、远端准备和探针传输/哈希均通过；`start_docker`执行主daemon
  `image save`时在`/var/lib/docker/tmp/docker-export-*`报`no space left on device`，结果为
  `FAIL/start_docker/window_entered=1`，formal manifest为
  `c99c8ce940f95568252bb7fc8558a967da6edaa4b3d1cbbca94276214ab2d244`。四级Runner门均未运行。
- 恢复：automatic cleanup和watchdog cleanup都因dockerd真实argv为socket在data-root之前，而工具按
  相反顺序匹配，安全拒绝为FAIL；watchdog manifest为
  `407b407d14430934b5d4a65e752267c525a4f5909778fe4762d2722c429e98b6`。只读核验确认唯一独立dockerd/
  containerd身份、零容器、零挂载后，精确TERM并删除冻结运行目录，恢复证据PASS、manifest为
  `b51ae66509e25c077f99197aab3dda5adb422ec58dfe5a2d035191843dfa4e87`。post-audit PASS、manifest为
  `53296150ea7a725a9b35eb8f1cef6236af48bc97b1e42614068396aca8b9b490`；主Docker、两张DCU、端口、
  进程和路径回到基线，授权已退役。
- D372方向：registry上的冻结RepoDigest只读探测成功；不清理或重配主Docker根分区，改由独立dockerd
  把同一digest直接拉入`/data`并核验image ID。cleanup改为无序精确argv匹配。当前状态为
  `z100l_d372_fix_pending`，不得自动重试formal。
- D372落地：提交`2169362ad2a592dffd2d394c4bf82239fe86a619`已推送，并通过4733字节、SHA-256为
  `5cbcaaaa896169ba1bc7690508ab78072e600135980a2cae3e5a915d2b5428c3`的增量bundle同步106；
  Linux编译、shell语法和五组self-test均PASS。preflight a6 PASS，manifest为
  `731c98aa0f5780fbc4fe54c4e4983b4079c243af130abc2ed97fd3b46d1a742b`，registry可达、缓存初始为空，
  a5到a6主Docker不变。
- formal a3：一次性授权绑定D372 HEAD/a6 manifest。冻结digest直接拉入`/data`独立data-root并验证
  image ID，缓存约31GB；无卡元数据门通过。DCU0 Torch/Triton门通过，容器仅见1张Z100L，Torch
  `2.10.0`、HIP`6.3.26113`、Triton`3.5.0`，确定性vector sum为`33152.0`。RMSNorm在层构造时因
  未进入`set_current_vllm_config`上下文失败，尚未执行算子/数值比较，vLLM模型门未开始。formal结果
  为FAIL，manifest为`9d957b7c146d38b03ecee13182ab954a2be80150fac720b1b54529b0efd1f752`。
- 恢复与审计：watchdog cleanup因生成shell含提前解释的NUL而FAIL，manifest为
  `fb26f0c9ecaf685f47ef7d294a11dcc07b27755d853444cee83ee8e65dd8147c`。三次补救在删除前分别因
  已退出PID、进程查询自匹配和中文`stat %F`安全拒绝；第四次语言无关精确恢复PASS，manifest为
  `4672c21cb692ffb7676f9ab853e7ca168289a6369e80e4b9ba60b1b1ea1c8516`，保留31GB缓存。标准post-audit
  因同一locale假失败，manifest为`6543a77f756ecdd85629f5ce00453cee95cf04e53aa0b8e5ac91a371fad09e54`；
  等价语言无关post-audit PASS，manifest为`a7af8440ce0e514cb151fabf805fba2c134140912ab999014b53c6977955ca78`，
  主Docker逐字等于a6基线、两张DCU空闲、进程/端口/运行目录归零，授权已退役。
- D373方向：镜像层源码确认`VllmConfig()`可默认构造且官方包内存在对应上下文用例；修正RMSNorm
  probe、NUL二次转义、失效PID幂等和locale无关缓存检查，并把Torch/Triton与RMSNorm失败步骤拆开。
  当前状态为`z100l_d373_fix_pending`，不得自动重试formal。
- D373落地：提交`7f94bdf2ecac48e0f14441f5331b6096ea55c503`已推送并通过5369字节、SHA-256为
  `f8e173e52b230dfd9804be50658a249d7e33cd02b451ed1c3b6478b8e2719d5e`的增量bundle同步106；
  Linux编译、shell语法和五组self-test均PASS。preflight a7 PASS，manifest为
  `72451f7b446914d006b4405c0e3e4d9c713bdab763dcf21c0064aacc17e6850f`，缓存身份为`710:0:3`，
  a6到a7主Docker不变。
- formal a4：一次性授权绑定D373 HEAD/a7 manifest。独立dockerd从31GB缓存恢复镜像后，工具使用
  `docker image ls -q`得到12位短ID并与冻结完整ID比较，结果在`start_docker`拒绝；没有启动任何诊断
  容器或DCU负载。formal manifest为`68c48c53c16e708e2b04fe781f2db2fce1baa73289f7f6c25f39cf8d9af054f5`。
  automatic cleanup与watchdog cleanup均PASS，watchdog manifest为
  `bcabe6445d74ff7d5e4c4c0463f42ebafdc9e9dbd894663b9524d946e42ccfa5`；标准post-audit PASS，manifest为
  `d72ead873d20b4cf3fa5a19b6fb04e5b1db735ea983f57419ea7775a2e1dd47f`，现场和主Docker回到a7基线。
- D374方向：缓存镜像枚举增加`--no-trunc`并保留后续`image inspect`完整ID复核，self-test固定该约束。
  当前状态为`z100l_d374_fix_pending`，attempt a4授权已退役，不得自动重试formal。
- D374落地与最终只读门：提交`391552a5112d8224c8eebc249185122b2d19acf0`已推送并同步106；
  Linux self-test和preflight a8均PASS。a8证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-d368-preflight-20261206-a8`，manifest
  文件SHA-256为`cb8900c0097041e2f75fd301d20f661bd8cf050fbee48d379352a46313193679`；缓存身份
  为`710:0:3`，目标进程/端口为零，主Docker从a7到a8不变。
- formal a5：一次性授权以0600、单链接绑定D374 HEAD/a8 manifest，并限定独立dockerd、DCU0、
  DCU1禁止和主Docker只读。缓存镜像完整ID双重核验通过；无卡元数据门通过。Torch/Triton门只看到
  一张Z100L，Torch`2.10.0`、HIP`6.3.26113`、Triton`3.5.0`，确定性vector sum为`33152.0`。
  独立RMSNorm使用bfloat16 `[4,128]`，最大绝对误差`0.015625`、最大相对误差`0.0078125`，均低于
  `0.03`阈值。
- vLLM失败归因：Qwen2.5-0.5B的0.92GiB权重成功加载，但EngineCore在KV cache profile run中调用
  `vllm_hcu.ops.rms_norm.forward_hip`，随即收到`HIP error: invalid device function`并无法完成readiness。
  独立探针按默认配置走`native` RMSNorm，真实模型走HCU替换内核，故前者PASS不证明后者兼容。
  formal结果为`FAIL/vllm-readiness`，manifest文件SHA-256为
  `755235242907e20743717c7e5e19b2705120f66bd45122cdfc9bc1401b3f02a1`；没有执行模型发现或三次推理。
- 恢复与裁决：automatic cleanup和watchdog cleanup均PASS，watchdog manifest文件SHA-256为
  `bcabe6445d74ff7d5e4c4c0463f42ebafdc9e9dbd894663b9524d946e42ccfa5`；独立post-audit PASS，
  manifest文件SHA-256为`4fa262d0125078e410ac477c40618f13e808fe423629478e747435ce6aa35318`。
  主Docker、DCU0/DCU1、端口、进程和临时目录恢复基线，31GB缓存保留。D375排除当前候选，状态为
  `z100l_compatible_kernel_candidate_pending`；下一步寻找明确编译Z100L内核的镜像或重编译
  `vllm_hcu`，不得直接构建派生Runner或进入Managed attempt 8。

- 候选2只读调研：海光节点通过官方SourceFind registry读取
  `vllm:0.8.5-ubuntu22.04-dtk25.04.1-py3.10`清单成功；固定manifest digest为
  `sha256:92edff609d044adf5e2b7d42828c34df68e50e95aec3476907628bcd6711959b`，config/image ID为
  `sha256:4fb54ad6960d23a4166126b5b8186bbc671862e53f8709e70886e11be9d8ffc9`，平台linux/amd64，
  28层、压缩总量6,633,316,596字节（约6.63GB/6.18GiB）。主Docker未缓存该镜像，本次未拉取、
  未启动容器、未使用DCU。公开GPUWorks目录把此tag用于Z100而非Z100L，故只接受为gfx906候选。
- D376工具改造：`m8acc5h_z100l_106`切换到独立`z100l-v085`运行身份和缓存；移除候选1的Triton/
  sitecustomize覆盖与HCU强制开关；preflight改为按不可变digest验证远端manifest、config digest、平台、
  层数和压缩大小，不要求候选预先存在于主Docker。模型、单卡设备注入、四级诊断、finally/watchdog/
  post-audit边界保持不变。当前状态为`z100l_v085_tool_verification_pending`；代码提交、106 Linux
  self-test和最终HEAD只读preflight完成前，不得申请或执行真实镜像拉取与DCU诊断。
- 候选2工具与只读门：提交`a058ba53281523575a4e96c3b1bedcbaacb8aa28`、
  `53ff9a0bc49e2a64b728e86851d552683be873f8`和`b28daf55cd127c0c34b74e0c1bfb35c61623142d`
  已推送并同步106；Linux五段self-test最终PASS。preflight a1绑定最终HEAD并PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-v085-preflight-20261206-a1`，manifest
  文件SHA-256为`9b6168c08fa3b911d3c8c2f0ddd95a94343bf4f9bce9a52d8a36c23fba8245ef`。registry身份、
  999,602,609字节/10文件模型、约186GB可用空间、两张空闲DCU、主Docker基线和全新目标路径均通过。
- formal a1：用户明确授权只使用DCU0、DCU1不可见且空闲、独立dockerd和完整回滚。候选按固定digest
  拉入全新缓存，无卡元数据门通过：Torch `2.4.1+das.opt1.dtk25041`、Triton
  `3.0.0+das.opt1.dtk25041`、vLLM `0.8.5.post1+das.opt1.dtk25041`，无独立`vllm-hcu`包。单DCU
  Torch/Triton门在首次编译确定性加法kernel时由`triton/backends/hcu/compiler.py`返回
  `unsupported target: 'gfx906'`和`PassManager::run failed`，结果为`FAIL/torch_triton`；按冻结门没有
  进入RMSNorm、权重加载或推理。formal manifest为
  `d378fba53418d01fe3c626d75c5a7ee8e079511f02c38c50898bcd993a93153e`。
- 恢复与裁决：watchdog cleanup PASS，manifest为
  `bcabe6445d74ff7d5e4c4c0463f42ebafdc9e9dbd894663b9524d946e42ccfa5`；独立post-audit PASS，
  manifest为`53296150ea7a725a9b35eb8f1cef6236af48bc97b1e42614068396aca8b9b490`。主Docker清单逐字等于
  preflight，两张DCU回到0%显存/0%利用率，端口23250、进程和临时目录归零，一次性授权已退役。
  独立缓存保留约24,758,590,711字节、mode 0710/root所有。D377排除候选2，当前状态变更为
  `z100l_gfx906_source_build_planning`；下一步先冻结并构建明确面向gfx906的源码Runner，构建完成前不再
  申请DCU窗口，也不把海光标记为`runnable`。
- D378只读构建预检：海光机上的源码树位于`/data/gpustack-rust-worker/z100-vllm-source`，为干净的
  detached提交`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`/tag `0.1.3`，占约201MB；LICENSE和NOTICE
  SHA-256分别为`c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`和
  `11cb646a1a2858890521e22cd9753d237d323bf33cbdc662a69d032f2a2e3a86`。基础镜像不在主Docker，
  registry manifest可达并冻结为D378 digest；Torch/Triton直链均返回200和固定长度。
- 空间门：`/data`总计295GB、当前约150GiB可用；根分区仅17GB可用，不能承载Docker临时数据。
  三条被D367、D375和D377排除的独立缓存分别占34,074,173,440、33,150,103,552和
  25,175,957,504字节，总计92,400,238,592字节；逐个复核为root所有非symlink目录、活动进程0、
  mount 0。本轮未删除目录、未拉取基础镜像、未创建容器、未映射或使用DCU。状态为
  `source_build_space_reclamation_authorization_pending`，需明确授权精确删除三个缓存后才能继续。
- D379空间回收：用户明确批准删除上述三个精确缓存。attempt 1至3均在任何删除前由安全门停止：
  attempt 1为空mount结果与`pipefail`组合导致提前退出；attempt 2使用`findmnt --target`时把承载目录的
  `/data`文件系统误判为目录内mount；attempt 3发现D378合计手算多4,096字节。三个逐项值始终不变，
  正确合计为92,400,234,496字节；前三次manifest文件SHA-256依次为
  `2e479a3e0d4eade45605a75deb3ef96d8d6ffd643c88e9f90bfce8926d120774`、
  `c5f0decf89a82659c654f231f7df3ea96714fdccd728ec6a044df4dedee9e169`和
  `503adbedf78293c1027f15aa08d13b83d612150e642c4a7e19c8250f7f07be3f`。
- formal attempt 4：按三个路径分别校验精确父目录、规范路径、root所有权、非symlink、零mount及固定
  逐项字节后，使用`rm --one-file-system`完成删除。主Docker快照SHA-256前后均为
  `52569f495adc9f1aee8fd62f7e5a439345da80c696876a59d0bf5ec59e805656`；`/data`可用空间由
  161,051,119,616增至253,434,241,024字节，增加92,383,121,408字节并通过220,000,000,000字节门。
  attempt 4 manifest文件SHA-256为
  `20aa8779a8d85224d29fe1b03c127bef0e93bc56cc1108eee5aee538f415249b`。
- 独立post-audit：三个目标路径均不存在；源码树仍为干净提交
  `ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`；长期`evidence`、`image-cache`父目录和源码目录保留；
  源码构建进程为0，主Docker中原有历史容器未被删除。post-audit PASS，manifest文件SHA-256为
  `369643e25f9b19b874d172bcfcb6554ac799a6620b6d804ae39cac0d82abf779`。三个缓存只能通过重新下载
  固定digest恢复；当前状态为`source_build_harness_pending`。
- D380工具实现：新增`m8acc5h_z100l_build_106`配置、证据、构建计划、Dockerfile生成器、只读preflight
  和四段self-test。配方固定Z100 fork提交`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`/tag `0.1.3`/
  版本文件`0.1.0.dev0`，不再沿用调研阶段对vLLM版本的推测；Triton固定提交
  `7c56a5e40f7fd928dfd5c72902d5def0097db73a`。独立dockerd使用专用data-root且禁用bridge/iptables，
  Docker build显式12GiB内存、`MAX_JOBS=4`和`PYTORCH_ROCM_ARCH=gfx906`，设备映射列表为空。
- Linux self-test：106同步提交`1a231fe31e5dbf8c235768bd2fc178a174b6a07a`后，Python/shell语法、冻结
  身份、零设备配方和生成远端脚本四组均PASS。首次preflight a1同样PASS，manifest为
  `a54d03f55ecbd62dfd3a6b26a1c0f87233c1ba106b559f27770da7b691fbf9d3`；随后为防止大文件下载中途
  才发现漂移，增加两个厂商wheel的HTTP Content-Length精确门，因此a1只保留为superseded证据。
- 最终代码HEAD`de1522e0`的self-test再次PASS。preflight a2为PASS：`/data`可用
  253,434,241,024字节、可用内存130,640,834,560字节；源码提交、tag、版本和九个关键文件哈希一致；
  基础镜像manifest/config、35层和19,074,775,146字节一致；Torch/Triton wheel分别返回HTTP 200且
  Content-Length为1,215,468,925/120,053,194字节；三个预留路径、目标进程和目标容器均为零。a2
  manifest文件SHA-256为`f5736edb6413b69d451bd55757e5255fb2f006f306d5a1c67553ebc50b91e457`。
- 当前停止点：只读工具和构建配方已验证，但尚未拉取基础镜像、创建独立dockerd、下载依赖或编译；
  `requirements/common.txt`包含范围依赖，正式构建前还需生成逐文件哈希固定的wheelhouse和解析报告。
  状态为`source_build_executor_and_dependency_lock_pending`；本次文档提交改变HEAD后，a2不得直接用于
  写操作授权。

### 2026-12-07：D381 gfx906依赖锁执行器与最终只读门

- 实现：提交`43efea9c263216c272b314108cddb30f143f9cb6`新增`dependency_lock.py`、
  `runtime_tool.py`、`dependency-lock.sh`和`watchdog.sh`。执行器在独立dockerd中按D380固定digest
  拉取基础镜像，联网生成pip解析报告和仅二进制wheelhouse，再生成带逐文件SHA-256的
  `resolved-requirements.txt`并在无网络容器中执行`--require-hashes`安装复核；设备映射始终为空。
- 恢复加固：提交`e47eded91e69d77ea139499c4ec3e731ec8c4a9e`区分缓存不存在与安全复用时的
  空间门，处理陈旧Socket、流式哈希和镜像entrypoint，并确保失败时删除不完整依赖锁、保留身份完整
  的基础镜像缓存。五段Linux self-test全部PASS；cleanup dry-run证据位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-build-cleanup-dry-20261206-a1`，
  manifest文件SHA-256为`38740953ba99510ac042b43d977f6691e6f718675786dcd3b777c5be9c6ac383e`。
- 网络边界：代码HEAD`43efea9c`上的只读preflight a3为PASS，manifest文件SHA-256为
  `af80a06f791f82ab16c9a2379c1aa8dc1e7a32fe9502504f4542009e9c0929f7`。后续a4因106到海光的SSH
  探测超过300秒而STOP，未生成远端inventory且没有远端写入；其manifest文件SHA-256为
  `7cc3d5876e9c4a423777115e4f8d9a6af543d6767a56425dbfd593fbca8764bd`。提交
  `11c5efc2d43a05d04903450f5c37281640bedd44`把curl、registry和整体SSH探测限制为有界超时，未降低
  digest或Content-Length门。
- 最终只读复核：a5因离线bundle只快进本地分支、106的`origin/codex/rust-worker`仍指向旧提交而在
  source门STOP；未进入远端inventory或任何写入，manifest文件SHA-256为
  `b70615e7d4ac8fd880ac36b53c5b1b3925366a4494857480d15b5abbc8b3c92b`。用`git ls-remote`确认GitHub
  分支与本地HEAD均为`11c5efc2`后条件更新远端跟踪引用，a6随后PASS。
- a6证据：路径为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-build-preflight-20261207-a6`，
  manifest文件SHA-256为`617a3fb701b0595e83c59c79e1b70c277fd33534d96c3eb9d68a4cb0809ba4f7`。
  `/data`可用253,434,241,024字节、内存可用130,496,499,712字节、缓存状态`absent`、目标进程和主
  Docker目标容器均为0；基础镜像仍为35层/19,074,775,146字节，两个wheel仍为
  1,215,468,925/120,053,194字节，构建计划设备映射为空。证据清单逐项校验PASS。
- 当前停止点：没有拉取基础镜像、没有创建独立dockerd、没有下载依赖、没有运行源码编译或使用DCU。
  状态为`dependency_lock_final_head_preflight_pending`。本次文档提交改变HEAD后，需同步106并在最终HEAD
  重跑self-test和全新只读preflight；其PASS后才能请求用户对
  `M8-ACC.5H-Z100L-gfx906-dependency-lock`的独立写操作授权。

### 2026-12-07：D382 dependency-lock attempt 1快照假漂移与恢复

- 授权与入口：用户批准只执行依赖锁窗口，不包含DCU映射、主Docker写入或源码编译。一次性授权绑定
  HEAD`2b5771bd205f0c929cc676de5cfa3cc5e1b02e64`和preflight a7 manifest文件SHA-256
  `e32afdbf7427ed20e7c24ae1ab188c4aa2ebb9b3f7dee6b38cfe2a274e150069`，文件为0600、单链接。
  supervisor在主执行器结束后无条件运行独立watchdog cleanup。
- 停止结果：attempt 1在`pre_mutation_gate`比较主Docker原始JSON时返回
  `GateError: main Docker identity drifted`；`window_entered=false`，授权仍未消费。因为finally中的第二次
  原始比较也受同一问题影响，最终`failed_step`显示为`main_docker_post_audit`。formal证据位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-dependency-lock-20261207-a1`，manifest
  文件SHA-256为`e32a3f7d64c53d3e6af1cf6ef51124562767c3c1aa3385d77ae96f46799c4583`。
- 原因裁决：差异只来自同一容器的`Mounts`、`Labels`等逗号集合输出顺序；按D357既有语义规范化函数
  重算后，`canonical_preflight_equals_pre_mutation=true`且
  `canonical_pre_mutation_equals_post=true`，规范快照均为24,268字节。容器ID和镜像ID集合没有变化，
  因此这是工具假失败而非主Docker真实漂移。
- 恢复：formal post-audit确认`dependency_cache_state=absent`、`dependency_lock_state=absent`并PASS；
  独立watchdog cleanup同样PASS，manifest文件SHA-256为
  `3874095394479e3c05637531325c4b86d88189b53806c986f8ea82996dac383e`。没有拉取镜像、创建独立
  dockerd、下载依赖或使用DCU。未消费授权移动到运行记录并退役，不能用于修复后的HEAD。
- 修复：快照现在按ID和JSON键排序，并规范化`Labels`、`Mounts`、`Networks`和`Ports`集合；回归测试
  固定不同字段顺序和集合顺序必须得到相同规范快照。真实记录增删或字段值变化仍会拒绝。
- 当前停止点：`dependency_lock_final_head_preflight_pending`。提交并同步D382修复后，需重跑五段
  self-test、最终HEAD只读preflight并创建新的绑定授权，才能重新进入依赖锁写入窗口。

### 2026-12-08：D383 dependency-lock attempt 2与厂商Triton拆分

- 最终门：D382提交`45f9d55441242e01b05b0be97eb9ce4d624aa12e`同步106后，Linux五段self-test
  PASS；只读preflight a8位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-build-preflight-20261207-a8`，
  manifest文件SHA-256为`ef2508e9465e64eea1bf4dba63184f730ef5b8926dd46175e1b0cd0deabcb819`。
  主Docker规范快照即时复核相等，授权仍只允许零设备依赖锁窗口。
- formal attempt 2：证据位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-dependency-lock-20261207-a2`，manifest
  文件SHA-256为`bb7e652ca49969c61723059116125294b5ac8c4eeb00562a5d2c1ec468a7da5b`。独立dockerd按固定
  digest拉取35层基础镜像并验证image ID，缓存保留在
  `/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build`。pip随后报告Torch
  `2.11.0+das.opt1.dtk2604.2608241728.gfb4aa7`与厂商Triton声明的`torch==2.10.0`冲突，
  `dependency-lock.exit=1`；未生成`.complete`、未启动源码编译、未映射DCU。
- 恢复问题：formal cleanup和独立watchdog都因生成脚本中的NUL转义错误拒绝匹配自身dockerd完整argv；
  watchdog manifest文件SHA-256为`6733ec5f1136b9a717484e6ccf76bafb9ed46e3e9674eea95b1da86efa461bf2`。
  安全门没有终止错误进程。人工恢复先用`/proc/<pid>/exe`和NUL分隔argv验证唯一独立dockerd，再停止
  该PID；随后确认run root下唯一mount为`docker-exec/netns/default`，精确卸载后删除run root与不完整
  构建root。最终没有相关进程、Socket、临时目录或mount；基础镜像缓存保留，`/data`可用
  183,965,609,984字节，主Docker和两张DCU均未修改。
- 原因裁决：固定源码的归档构建结果明确用`pip install --no-deps`组合同一Torch 2.11与厂商Triton
  wheel，说明厂商发布物的依赖元数据与其实际验证安装方式不一致。修订后的联网解析过滤直接Triton
  行，普通依赖继续生成带哈希锁；厂商Triton单独下载原始wheel、读取其METADATA并生成
  `vendor-overrides.txt`，离线阶段用`--no-deps --require-hashes`安装。解析器若间接选择Triton仍拒绝。
- cleanup修复：生成脚本不再包含实际NUL；只对精确run root下`docker-exec/netns/*`执行umount，其他
  mount失败关闭；删除前后均扫描run root和构建root的全部子mount。self-test新增真实假wheel和pip报告
  的锁文件生成回归，以及生成Bash语法、NUL缺失、netns白名单和未知mount拒绝断言。
- 当前停止点：`dependency_lock_final_head_preflight_pending`。需提交并同步D383，运行Linux self-test、
  cleanup恢复证据和最终HEAD只读preflight；门通过后可复用已拉取缓存重跑依赖锁，不得开始源码编译。

### 2026-12-08：D384 dependency-lock attempt 3与双覆盖锁

- 修复验证：D383提交`df5cc6305cff2d89a3515d2bbe5cd5b1cd3a926e`同步106后，Linux五段self-test
  PASS。cleanup-only恢复证明位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-dependency-lock-recovery-20261208-a1`，
  `cleanup.exit=0`、输出`dependency_lock_cleanup=PASS`，manifest文件SHA-256为
  `3874095394479e3c05637531325c4b86d88189b53806c986f8ea82996dac383e`；缓存未删除。
- 最终只读门：preflight a9路径为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-build-preflight-20261208-a9`，
  manifest文件SHA-256为`82719954f5a152b901090609d059ff2531f7dc60dfc9d5b191b4895ca3e851e5`，
  状态PASS。一次性授权逐值绑定该HEAD与manifest，仍只允许零设备依赖锁窗口。
- attempt 3解析结果：复用固定基础镜像缓存，pip dry-run成功越过attempt 2的厂商Triton元数据冲突，
  但完整报告明确列出固定Torch 2.11与其传递依赖公共`triton==3.8.0`；`timm`又通过`torchvision`
  保留对Torch的传递依赖。这证明只过滤显式Triton行不足以生成可离线复核的普通锁。
- 有界停止：D383生成器会拒绝任何解析器Triton，继续下载注定失败。操作先在独立Socket上验证容器名
  `gpustack-z100l-source-lock`及owner label，再只停止该隔离容器；主Docker容器不在目标范围。
  formal结果为`FAIL/dependency_lock`、`dependency-lock.exit=137`，manifest文件SHA-256为
  `b88912f61862d6cdf5519984adc8228576abda2d09d0c00d7bbfee8c2eecd16a`。formal cleanup与
  post-audit均为0/PASS，确认缓存存在、依赖锁不存在；独立watchdog也PASS，manifest文件SHA-256为
  `3874095394479e3c05637531325c4b86d88189b53806c986f8ea82996dac383e`。
- D384实现：解析报告仍包含Torch及其公共Triton闭包；生成器验证固定Torch报告哈希，删除公共Triton
  wheel，把固定Torch和厂商Triton共同写入`vendor-overrides.txt`，其余完整闭包写入
  `resolved-requirements.txt`。两份锁均使用`--no-deps --require-hashes`离线安装；summary记录被丢弃
  Triton的原始归档、版本和哈希。回归测试构造普通包、固定Torch、公共Triton和厂商Triton四份归档，
  验证最终锁、公共Triton删除和审计摘要。
- 当前停止点：`dependency_lock_final_head_preflight_pending`。提交并同步D384后重跑Linux self-test和
  最终HEAD preflight；通过后才重跑formal，仍不授权源码编译或任何DCU映射。

### 2026-12-08：D385 dependency-lock attempt 4与内部清单修复

- 最终门：D384提交`997b943983b52c7c4f05a8634bbd07a04a9a1187`同步106后，Linux五段self-test
  PASS；preflight a10位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-build-preflight-20261208-a10`，
  manifest文件SHA-256为`eaed38f2711dec55a388a2187271606963bdc28f82efce57915baf126ea5be76`，
  状态PASS。attempt 4继续复用基础镜像缓存，不映射DCU、不访问主Docker写接口、不编译源码。
- 解析与锁结果：普通wheelhouse下载完成后，生成器验证固定Torch SHA-256为
  `35d9657b50dcd742e38de23c8eb7db901460200bef02873ae04bbf4ba7d3d007`，删除公共
  `triton==3.8.0`归档并在summary记录其SHA-256
  `6d914c52f89dc942b1819db959e7c07a5999f678ec760f677625c706b7e0d743`；厂商Triton SHA-256为
  `d48a23a7b9e981b983ab3b9b3d0b62ed881ee86a36fac00cf6ed7507f312db83`。最终wheel为152个，普通
  包150个；两份锁均在无网络容器中以`--no-deps --require-hashes`安装PASS。
- formal结果：`dependency-lock.exit=0`、`cleanup.exit=0`、`post-audit.exit=0`、
  `post-main-docker.exit=0`，主Docker规范快照前后一致，一次性授权不存在。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-dependency-lock-20261208-a4`，manifest
  文件SHA-256为`fef94fa3c3e292daae08bf06e0b237a97d8a319931c1f0652a49701aafdfb756`；独立watchdog
  也PASS，manifest文件SHA-256为`3874095394479e3c05637531325c4b86d88189b53806c986f8ea82996dac383e`。
- artifact复核：最终目录为root所有、mode 0700、1,570,069,261字节，`.complete`存在，`/data`可用
  182,395,170,816字节，公共Triton归档不存在，临时run root不存在。但`lock-files.sha256`的六条记录
  使用移动前`.dependency-lock.tmp`绝对路径；在最终目录执行`sha256sum -c`全部因路径不存在而失败。
  旧post-audit只检查完成标记，未重验内部清单，因此其PASS不足以接受artifact。
- 修复：`lock-files.sha256`改为在临时锁目录内生成相对路径；成功post-audit必须在最终目录重新校验
  `lock-files.sha256`与`wheelhouse.sha256`。self-test新增生成脚本相对清单和最终两级复核断言。
- 当前停止点：`dependency_lock_invalid_artifact_retirement_pending`。当前锁必须在精确身份、错误形态、
  零进程和零mount验证后退役，保留基础镜像缓存；随后才可重跑最终HEAD preflight和formal。

### 2026-12-08：D386 dependency-lock formal attempt 5完成

- 无效产物退役：最终工具提交前，attempt 4构建root经验证为规范路径、root所有、mode 0700、
  1,570,069,261字节，完成标记存在，`lock-files.sha256`六行全部指向`.dependency-lock.tmp`，相关进程和
  mount均为0；基础镜像缓存为root所有mode 0710。只删除精确构建root，缓存保留，主Docker规范快照
  前后一致。证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-invalid-lock-retirement-20261208-a1`，
  manifest文件SHA-256为`4887ad595f5f13ef275e25f9ef2bcd811e86cb75853f2d6522f6083757fbc004`。
- 最终工具门：相对清单与最终两级复核实现提交为`e685c4a0`，稳定格式断言提交为`f384a6fd`；106因
  GitHub TLS失败使用两个增量bundle快进，远端跟踪引用同步后工作树干净。最终HEAD
  `f384a6fdfa4b9ddbbe73bbeab104e05a669b4df0`的Linux五段self-test PASS。preflight a11路径为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-build-preflight-20261208-a11`，
  manifest文件SHA-256为`1cdf975342b854789b57a57446ecc8658d278543da7b8a2a3976581de4235214`，PASS。
- formal attempt 5：证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-dependency-lock-20261208-a5`，manifest
  文件SHA-256为`94d5310dcb556bb63fc3022107d88131333e48e2d0cbfcad10f92dfd3d53bf1d`；结果
  `PASS/failed_step=none/window_entered=true`。`dependency-lock.exit`、`cleanup.exit`、`post-audit.exit`和
  `post-main-docker.exit`均为0；独立watchdog同样PASS，manifest文件SHA-256为
  `3874095394479e3c05637531325c4b86d88189b53806c986f8ea82996dac383e`。
- 锁内容：最终wheel 152个、普通包150个。固定Torch SHA-256为
  `35d9657b50dcd742e38de23c8eb7db901460200bef02873ae04bbf4ba7d3d007`；厂商Triton SHA-256为
  `d48a23a7b9e981b983ab3b9b3d0b62ed881ee86a36fac00cf6ed7507f312db83`；公共Triton 3.8 SHA-256
  `6d914c52f89dc942b1819db959e7c07a5999f678ec760f677625c706b7e0d743`只保留在丢弃记录，最终归档
  不存在。普通锁和双覆盖锁在`--network=none`容器内以`--no-deps --require-hashes`安装PASS。
- 最终artifact验收：最终目录内`lock-files.sha256` 6项、`wheelhouse.sha256` 152项独立复核全部PASS，
  绝对路径数量0；目录root所有、mode 0700、1,570,068,859字节，`/data`可用182,395,170,816字节。
  `.complete`存在，临时run root不存在；主Docker规范快照相同，一次性授权不存在，随后独立复查相关
  进程为0。
- 当前停止点：`source_build_executor_pending`。依赖锁阶段完成，但尚未运行源码编译、生成最终Runner
  镜像、做ELF/gfx906审计或使用DCU。下一步先离线实现和审核源码构建执行器，再走新preflight与授权。

### 2026-12-08：D387 gfx906离线源码构建执行器

- 实现：提交`c23aa65d4aeaee6f0abb18307149ec5d7fdc02ec`新增`source_build.py`、
  `source_build_preflight.py`、`source_runtime_tool.py`及三个Shell入口。正式构建复用独立dockerd缓存，
  验证D386依赖锁后用硬链接只读语义准备context；Z100 fork由固定Git对象归档，Triton在构建前按提交
  `7c56a5e40f7fd928dfd5c72902d5def0097db73a`获取递归子模块并验证干净状态。Docker build显式
  `--network=none`，设备映射为空，Python安装固定为本地wheelhouse、`PIP_NO_INDEX=1`、
  `--no-deps --require-hashes`。
- artifact与恢复：成功结果要求压缩镜像归档、image inspect/history、Python包清单、SPDX 2.3 SBOM、
  LICENSE/NOTICE、两个源码context清单、扩展ELF清单/哈希/头和gfx906命中集合，再生成并复核统一
  `artifact-files.sha256`。无论成功失败都停止精确隔离daemon和owner容器；只删除`.source-build.tmp`
  与无完成标记的`source-build`，保留D386依赖锁和固定基础镜像缓存。post-audit再次校验依赖锁、构建
  artifact、零进程、零mount和主Docker规范快照。
- 回归修正：`0ff9ba7d`把Triton提交写入OCI标签；`292a9ef8`改为按实际隔离Docker argv验证源码获取与
  离线构建顺序；`fdaa0999`移除`strings | grep`在`pipefail`下的SIGPIPE歧义并补齐宿主工具门；
  `eeafab9f`移除不适用于目录的固定`st_nlink=1`假设，继续保留规范路径、非symlink、mode和owner/group
  校验。
- 验证：106使用增量bundle快进后，Python/Shell语法、固定身份、离线零设备配方、依赖锁保持、生成
  远程脚本和源码构建契约六段self-test全部PASS。随后只读现场探测返回`/data`可用
  182,395,170,816字节、内存可用130,291,843,072字节；依赖锁152个归档/150个普通包、两级清单、
  root所有权限、基础镜像缓存、固定源码/Triton身份、所需工具、零构建进程和零主Docker目标容器均
  通过。该探测不创建目录、不启动daemon、不拉镜像、不编译且不使用DCU。
- 当前停止点：`source_build_final_head_preflight_pending`。本次治理提交会改变HEAD；推送并同步106后
  重跑六段self-test和正式只读preflight。长时间源码构建仍未运行，需用户对
  `M8-ACC.5H-Z100L-gfx906-offline-source-build`另行明确授权，且不包含DCU诊断。
- formal preflight a1：最终治理HEAD`819bdc1e65e8a393d442f53f142642b02c3dece6`同步106且六段
  self-test PASS后，a1在本地`plan`门因证据对象缺少`build_argv`键返回STOP；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a1`，
  manifest文件SHA-256为`95cd37d08ebecff7ba1bca2eb3a4dd6631b53a7c48bb61f90f157b4f39f8674d`。
  该尝试未进入credential或remote_host门，未连接海光、未创建目录、未启动daemon、未编译。修复将
  dockerd/build argv和渲染命令显式写入preflight plan并增加回归断言；必须在新HEAD使用新证据目录
  重跑，不修改或复用a1。

### 2026-12-08：D388 source-build formal attempt 1与Triton归档

- 最终入口：HEAD`3807081c841f8f71c9a76fe1ae562d187587c37e`同步106后六段self-test PASS；
  preflight a2路径为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a2`，
  manifest文件SHA-256为`0c97eefb313d2eda01208132462a2bf38dba01124a7944b1c030f783ad25fc9f`，
  结果PASS。用户同意固定stage后创建0600一次性授权，正式入口复核通过并消费授权。
- attempt 1结果：依赖锁6项元数据和152个wheel重新校验PASS，随后完整Triton Git clone从海光访问
  GitHub，在136,068毫秒后因443连接失败退出。隔离dockerd尚未启动，未运行Docker build、未编译
  Triton/vLLM、未生成镜像、未映射DCU。formal证据路径为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a1`，manifest
  文件SHA-256为`6738c9e30da13b6c8beaa11fea7c992f7bfc96cd636502f41a9f660a2c315d00`，结果
  `FAIL/offline_source_build/window_entered=true`。
- 恢复：formal自身cleanup完成后，独立watchdog再次返回PASS；watchdog证据manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。海光临时context、run root和
  最终build目录均不存在，相关进程为0，`/data`可用空间恢复到182,395,170,816字节；依赖锁和基础
  镜像缓存保留。
- D388修复：固定提交的GitHub codeload归档为6,613,750字节，SHA-256为
  `8ba190385454224199d1561f0330f88bcf4df5097973fffb9980b82082e1822f`。本机VPN下载和海光直接流式
  读取分别得到相同身份；归档1,692项且无submodule。执行器改为有界重试下载、长度/哈希验证和单顶层
  解包，仍在Docker build前完成，离线构建与零设备边界不变。
- 当前停止点：`source_build_final_head_preflight_pending`。旧preflight和授权已消费；修复提交后必须
  重跑Linux self-test和新HEAD正式只读preflight，PASS后才能申请attempt 2授权。

### 2026-12-08：D389 source-build formal attempt 2窗口前快照漂移

- 最终入口：D388提交`1f1f8dc360b7807b4d85159d66516b7cb389b957`同步106后，六段self-test
  PASS；preflight a3证据位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a3`，
  manifest文件SHA-256为`c17ca86a99fe3514344bc7b41f8372a645058facb4aea5b9d59cc4f671efda0c`，
  状态PASS。
- attempt 2结果：正式入口再次复核依赖锁与环境均通过，但主Docker规范快照与a3基线不等，立即在
  `pre_mutation_gate`返回`FAIL/window_entered=false`，一次性授权未消费。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a2`，manifest
  文件SHA-256为`cff175a16065de132012a819d16e994d6f24e7a5536a574d9ccbcea638fb5260`。cleanup、post-audit、
  post-main-docker均为0，独立watchdog PASS，manifest仍为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。
- 差异裁决：a3与attempt 2快照分别为SHA-256 `c642268431a4cbc1da704cf97f838819e1b535adf9a47d6bea64388d756ad320`
  和`ea2c84adabcded182fb015f5c7c6b3cca3b8c5aa4bf241ba00b67dcb9606038f`；逐字段diff只有容器
  `1655655c...`的`RunningFor`及`Status`相对时间从3周滚动到4周，稳定身份与退出码未变。attempt 2
  没有连接海光执行构建脚本，未下载归档、未启动dockerd、未编译。未消费授权在验证0600、单链接、
  调用者所有及精确绑定后删除。
- D389修复：规范化删除`RunningFor`，并从`Status`保留稳定运行/健康/退出码/重启码语义，去掉相对
  时间；新增相同退出码跨周相等、不同退出码不等的回归测试。当前停止点为
  `source_build_final_head_preflight_pending`，需新HEAD自测、preflight和attempt 3授权。

### 2026-12-08：D390 source-build formal attempt 3 context路径

- 最终入口：D389提交`8a7eb3295bd7da410473e49e1764b6cc29ffbaa7`同步106后六段self-test PASS；
  preflight a4证据位于
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a4`，
  manifest文件SHA-256为`3e2fce9b5dcd3e68f34cfd8f7c53a463ce54208288bb0af6cd64a483c5e7ae66`，
  状态PASS。用户批准attempt 3后，新授权绑定该HEAD和preflight并在进入窗口时消费。
- attempt 3结果：D386依赖锁两级复核PASS；D388归档下载成功并匹配6,613,750字节及SHA-256
  `8ba190385454224199d1561f0330f88bcf4df5097973fffb9980b82082e1822f`。执行器准备源码/context，
  启动独立dockerd并通过固定基础image ID门；Docker build随即因旧context路径
  `/data/gpustack-rust-worker/z100l-source-build/context`不存在而退出，尚未执行Dockerfile或编译。
  formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a3`，manifest
  文件SHA-256为`cd6d43acc5ad917b6a7602fb7155c00a377af64def95e05039dba4c4af68064a`，结果
  `FAIL/offline_source_build/window_entered=true`。
- 恢复：`source-build.exit=1`，但cleanup、post-audit、post-main-docker均为0，主Docker规范快照相等；
  watchdog PASS，manifest为`6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。
  海光`.source-build.tmp`、run root、最终build目录和相关进程均归零，`/data`恢复到
  182,395,174,912字节。
- D390修复：构建argv改用`Config.remote_build_context`，self-test精确断言最后一个参数等于
  `.source-build.tmp/context`。当前停止点为`source_build_final_head_preflight_pending`，需新HEAD自测、
  preflight和attempt 4授权。

### 2026-12-08：D391 source-build formal attempt 4离线工具链缺口

- 正式结果：D390修复HEAD`6975a9b4c1b85303c305b8ae587de65761313736`通过最终self-test和只读门后，
  用户批准attempt 4。执行器再次验证D386依赖锁、D388 Triton归档、构建context和固定基础镜像，
  Docker build进入Triton wheel步骤并成功执行gfx906补丁；随后Triton构建系统尝试访问
  `developer.download.nvidia.com`获取CUDA NVCC，因`--network=none`返回名称解析失败。本次结果为
  `FAIL/offline_source_build/window_entered=true`，没有生成最终Runner镜像，也没有使用DCU。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a4`，manifest
  文件SHA-256为`c4e0d01b5ef603e7b04c3b3a319eb49ef58842a1c3885bba8fd0fce7172a5ceb`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0。独立watchdog为PASS，证据目录
  `z100l-offline-source-build-watchdog-20261208-a4`的manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。主Docker前后快照逐字相等，
  海光临时构建、run和最终输出目录均不存在，相关进程与mount为0；基础镜像及已完成层缓存按设计保留。
- 根因裁决：Triton提交固定LLVM为`f6ded0be897e2878612dd903f7e8bb85448269e5`。官方归档
  `llvm-f6ded0be-ubuntu-x64.tar.gz`经范围下载重建后为1,234,838,471字节，SHA-256为
  `7c1a2eb0a80c216f7e44e436e2293cd94bdaded31c1710013b8a4753995227f3`，并确认含LLVM/LLD CMake配置、
  `llvm-config`及许可文件。厂商DTK LLVM和历史Triton 3.5缓存均不作为替代输入。
- D391实现：构建前以8 MiB分片、16并发和逐片长度门获取固定LLVM，合并后再验证完整长度/哈希；
  LLVM目录进入单独context清单和许可证据。Dockerfile设置`TRITON_OFFLINE_BUILD=1`、
  `LLVM_SYSPATH=/opt/triton-llvm`、`TRITON_BUILD_PROTON=OFF`及仅AMD codegen。隔离临时副本已通过Python
  编译、全部Shell语法和生成后正式构建脚本`bash -n`检查。
- 当前停止点：`source_build_fix_validation_pending`。完成格式/self-test、提交同步和最终HEAD新preflight
  后才能请求attempt 5授权；attempt 4授权不得复用，当前没有正式重试权限。

### 2026-12-08：D391提交、自测与只读preflight a6/a7

- 提交与同步：`11abe759946199239a8a9cc0e77b0b690f8c5176`已推送到
  `origin/codex/rust-worker`。106直连GitHub fetch无进展后安全中断，改用仅包含
  `6975a9b4..11abe759`的7,517字节增量bundle；本地与106的bundle SHA-256均为
  `c04c2621c523aa9cc4846aa97b4664d53fed0e8168565d536587894f818fbaa1`。工作分支快进后干净，六段
  source-build self-test全部PASS。
- a6安全停止：增量bundle最初只快进当前分支，没有更新106的
  `refs/remotes/origin/codex/rust-worker`；HEAD为`11abe759`而远端跟踪引用仍为`6975a9b4`。a6在第一道
  `source`门以`STOP/origin reference drifted`结束，证据目录为
  `z100l-offline-source-build-preflight-20261208-a6`，manifest文件SHA-256为
  `b70615e7d4ac8fd880ac36b53c5b1b3925366a4494857480d15b5abbc8b3c92b`。未进入credential或remote_host
  门，没有连接海光或产生实验写入。
- a7结果：从同一已校验bundle显式快进远端跟踪引用后，HEAD、origin和工作树身份一致。新证据目录
  `z100l-offline-source-build-preflight-20261208-a7`返回PASS，manifest文件SHA-256为
  `b7fefa3f6859172fe3615b48661015fbc4644ac5d8896aa78b7e123c6c247384`。只读门确认固定LLVM归档返回
  HTTP 200且Content-Length为1,234,838,471，依赖锁、缓存、磁盘/内存、工具、零占用和隔离边界均通过。
  本次没有下载1.23 GB正文、启动独立Docker、编译或使用DCU。
- 当前停止点：记录提交将再次改变治理HEAD；同步后必须运行最终self-test和全新a8。a7不自动授权
  formal attempt 5，旧attempt 4授权已消费且不可复用。

### 2026-12-08：D392 source-build formal attempt 5双后端依赖

- 正式入口：治理HEAD`dbbe150f214d1eac11548aab75e2a99e5395669f`通过六段self-test和最终
  preflight a8；a8证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a8`，
  manifest文件SHA-256为`6e6864d0e15913968da60aa645932193fd1c7e933786268f055c5aab224773c1`。
  用户批准attempt 5后，一次性授权绑定该HEAD、stage和a8身份并在进入写窗口时消费。
- 已验证路径：固定Triton归档和1,234,838,471字节LLVM归档均通过完整哈希；离线wheel锁安装返回0，
  gfx906补丁应用成功，匹配LLVM从`/opt/triton-llvm`使用。独立dockerd执行的Docker build保持
  `--network=none`、12 GiB内存、`MAX_JOBS=4`和零设备映射。Ninja成功完成前165个目标。
- 失败裁决：第166个目标`TritonInstrumentToLLVM/InstrumentationToLLVM.cpp.o`缺少
  `nvidia/include/Dialect/NVGPU/IR/Dialect.h.inc`。生成记录显示CMake后端为`amd,proton`；固定提交的
  核心转换代码无条件引用NVGPU/TritonNvidiaGPU，而AMD-only覆盖阻止NVIDIA后端生成所需头文件。
  结果为`FAIL/offline_source_build/window_entered=true`，不是LLVM、网络、内存或DCU故障。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a5`，manifest
  文件SHA-256为`873450060a9a85c127c00072179d19300fd9299c779739ed3400f4912c4ceec1`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0。独立watchdog PASS，证据目录
  `z100l-offline-source-build-watchdog-20261208-a5`的manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。主Docker前后快照逐字相等；
  海光临时构建、run和最终输出目录均不存在，相关进程及mount为0，`/data`可用166,649,991,168字节。
- D392修复：删除`TRITON_APPEND_CMAKE_ARGS=-DTRITON_CODEGEN_BACKENDS=amd`，恢复固定提交上游默认的
  `nvidia;amd`构建图；离线、固定LLVM、关闭完整Proton profiler、无网络、零设备和gfx906目标均不变。
  当前停止点为`source_build_final_head_preflight_pending`；新HEAD必须通过自测和全新只读preflight，
  formal attempt 6仍需新的明确授权。

### 2026-12-08：D393 source-build formal attempt 6 DTK运行库路径

- 正式入口：D392提交`fd776aa50db81f28704f2911281c9bde2a338e0a`通过六段self-test；preflight a9
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a9`，
  manifest文件SHA-256为`2c3a87efa0c729ca194f932fc7e2402d8c74f0184ddd16158ee369ae32ae0865`。
  用户批准attempt 6后，一次性授权绑定该HEAD、stage和a9身份并在写窗口入口消费。
- Triton结果：固定LLVM归档、离线wheel锁和gfx906补丁全部通过；默认`nvidia;amd`构建图完成613条
  Ninja日志，成功链接`triton/_C/libtriton.so`。生成wheel大小275,802,582字节，SHA-256为
  `d5a837d0360223e6bf4742e5ef7b0f2686c6811033cce440f36c926980b5ee4d`。该结果证明D392已经修复
  attempt 5的NVIDIA生成头缺失，且整个过程仍为`--network=none`和零设备映射。
- 失败裁决：下一层运行`python3 setup.py build_ext --inplace`时，Torch导入报告
  `ImportError: librocm_smi64.so.2: cannot open shared object file`。只读缓存盘点确认基础镜像中
  `/opt/dtk/.hyhal/rocm_smi/lib/librocm_smi64.so.2 -> librocm_smi64.so.2.8`存在且SONAME正确；基础
  image config的`LD_LIBRARY_PATH`未包含该目录。`/opt/dtk/env.sh`使用Bash专有`BASH_SOURCE`，历史
  构建命令则记录为`/bin/sh -c`，不能把该路径依赖临时source。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a6`，manifest
  文件SHA-256为`b6a6da7ba99ab3a5d7ff0dd543d41d6cbdff2239fdc29df16e034c6ff0c93383`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0，主Docker前后快照逐字相等。
  独立watchdog PASS，manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。海光临时context、run root、
  最终build目录、相关进程及mount均归零，`/data`恢复到148,621,205,504字节可用。
- D393修复：在已缓存Triton层后持久加入ROCm SMI库目录并把后续构建shell固定为Bash，既修复构建和
  最终运行环境，也保留已验证Triton缓存。当前停止点为`source_build_final_head_preflight_pending`；
  formal attempt 7不得自动启动。

### 2026-12-08：D394 source-build formal attempt 7 triton_kernels离线输入

- 正式入口：D393提交`4060be59807476afc9403eec6f39a9348398bdf5`通过六段self-test；preflight a10
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261208-a10`，
  manifest文件SHA-256为`9a2028ad1c915a0ddb19ae2ea61408a0a35b2d75204a753336ed2d3efd12d779`。
  用户批准attempt 7后，一次性授权绑定该HEAD、stage和a10身份并在写窗口入口消费。
- 已验证路径：固定Triton、LLVM和依赖锁层全部命中已验证缓存；D393新增的Bash和
  `/opt/dtk/.hyhal/rocm_smi/lib`环境生效。Torch导入成功，`torch.version.hip=6.3.26113`，vLLM CMake
  识别`VLLM_TARGET_DEVICE=rocm`、Clang 18和`gfx906`，完整越过attempt 6的ROCm SMI动态库失败点。
- 失败裁决：vLLM的`cmake/external_projects/triton_kernels.cmake`随后尝试克隆
  `https://github.com/ROCm/triton.git`的固定提交
  `669b31acc1dd1b3fd93286afd5db67f65d9f7557`。Docker build保持`--network=none`，三次克隆均以
  `Could not resolve host: github.com`停止。结果为`FAIL/offline_source_build/window_entered=true`；
  NumPy 2兼容提示、可选`hipsparselt`和kineto提示均不是本次失败原因。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261208-a7`，manifest
  文件SHA-256为`5d863547c327ccbb704acc7541801e905c40af8635d91a1f6facf4b6f588f83a`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0。独立watchdog PASS，manifest
  文件SHA-256为`6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。主Docker
  前后快照逐字相等；海光临时context、run root、最终build目录、相关进程和mount均归零，`/data`
  可用148,621,099,008字节。
- D394修复：冻结官方ROCm/triton codeload归档为7,713,147字节、SHA-256
  `81849d1a06ae9c6ed272cbf5fbc7857f6be943b229f72440150217d50ed49d7f`，在宿主侧校验和解包；
  Dockerfile在Triton缓存层后复制源码并设置上游原生支持的`TRITON_KERNELS_SRC_DIR`。当前停止点为
  `source_build_fix_validation_pending`；formal attempt 8不得自动启动。

### 2026-12-09：D395 source-build formal attempt 8 DTK HSA头文件路径

- 正式入口：D394提交`955d8c80121254aa28be9e978e9182f9bae29d83`通过六段self-test；preflight a11
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261209-a11`，
  manifest文件SHA-256为`2506b908e400af8c21fc830cbf0e0a066d2a5ccc3f13637713d9e759e60e54e3`。
  用户批准attempt 8后，一次性授权绑定该HEAD、stage和a11身份并在写窗口入口消费。
- 已验证路径：vLLM日志明确记录从
  `/opt/triton-kernels-source/python/triton_kernels/triton_kernels`读取本地源码，未再访问GitHub；固定Triton
  完成269个目标并生成`libtriton.so`。这证明D394已经修复attempt 7的离线源码缺口，Docker build仍为
  `--network=none`、零设备映射和独立dockerd。
- 失败裁决：vLLM进入ROCm/gfx906 CMake生成阶段后，导入目标`hip-lang::device`包含不存在的
  `HSA_HEADER-NOTFOUND`路径。只读镜像盘点确认`/opt/dtk/include/hsa`最终指向空的`/opt/hyhal`，真实
  `hsa.h`位于`/opt/dtk/.hyhal/include/hsa/hsa.h`，大小188,823字节、SHA-256为
  `7d589f1d66643ad9c69b65b97cacc924f87b6c503cc7ddc01e0ebf460ecf951d`；同目录
  `hsa_ext_amd.h`大小90,565字节、SHA-256为
  `0fd4ca1973709de7926b74a328fcc473906211da10ec436e49eaf9620049240b`。结果为
  `FAIL/offline_source_build/window_entered=true`，不是网络、Triton源码或DCU故障。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261209-a8`，manifest
  文件SHA-256为`c4e8d805e0e7704ab9177c44b1aba99f0b2ebb99503390ed603d610d23d1b269`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0。独立watchdog PASS，证据目录
  `z100l-offline-source-build-watchdog-20261209-a8`的manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。主Docker前后快照逐字相等；
  海光临时context、run root和最终build目录均不存在，相关进程及mount为0，`/data`可用
  130,559,819,776字节。
- D395修复：vLLM构建前显式检查DTK真实HSA头文件并通过
  `CMAKE_ARGS=-DHSA_HEADER=/opt/dtk/.hyhal/include`传给CMake；不修改厂商配置或冻结源码。保留约
  119.7 GB的已验证隔离缓存，将构建前空间门调整为120 GB，构建后40 GB门保持不变。当前停止点为
  `source_build_fix_validation_pending`；formal attempt 9不得自动启动。

### 2026-12-09：D396 source-build formal attempt 9 Python 3.10源码布局

- 正式入口：D395提交`a1b6de92aa80e2b091347c1d120dc7f4e499ec56`通过六段self-test；preflight a12
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261209-a12`，
  manifest文件SHA-256为`fe741ea2a1b071ee7b97fb5de403a67beb4acbed2f70acc8ac833d282768396f`。
  用户批准attempt 9后，一次性授权绑定该HEAD、stage和a12身份并在写窗口入口消费。
- 已验证路径：构建日志包含`CMAKE_ARGS=-DHSA_HEADER=/opt/dtk/.hyhal/include`及真实
  `-I/opt/dtk/.hyhal/include`编译参数，完整越过attempt 8的`HSA_HEADER-NOTFOUND`。vLLM的55个目标
  全部完成编译和链接，生成`_C.abi3.so`、`_C_stable_libtorch.abi3.so`、
  `_moe_C_stable_libtorch.abi3.so`、`_rocm_C.abi3.so`和cumem allocator，并安装本地
  `triton_kernels`。这证明D395、固定Triton/LLVM、DTK运行库路径及离线源码链路共同有效。
- 失败裁决：扩展编译成功后的`python3 -m pip install --no-build-isolation --no-deps .`拒绝Python
  3.10.12，错误为`Package 'vllm' requires a different Python: 3.10.12 not in '<3.15,>=3.11'`。冻结源码
  `pyproject.toml`确实声明Python 3.11以上，但同一提交的README和BUILD明确规定DTK 26.04轮子只有
  cp310，并给出`setup.py build_ext --inplace + PYTHONPATH`生产方案；因此本次不是编译、网络、
  HSA、Triton或DCU故障。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261209-a9`，manifest
  文件SHA-256为`383f747dc9340b4f5cd9d7fe3492b9f93b5f618a3a46f8fca1141af9c8fa751d`；
  `source-build.exit=1`、cleanup为0，但首次正式post-audit因进程收敛时序返回1，因此最终裁决为
  `FAIL/post_audit/window_entered=true`。独立watchdog PASS，其manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。主Docker前后快照逐字相等，
  SHA-256均为`da9ca2d7dd745581978072ad20d44d57fed70c4e1bebb1ceb72250d57a1f24ff`。稍后重跑完全相同的只读
  post-audit返回0，确认依赖锁哈希通过、最终build/temp/run目录均不存在、相关进程和mount为0，
  `/data`可用130,559,819,776字节；该重检证明恢复完成，但不改变formal FAIL裁决。
- D396修复：删除vLLM源码的pip安装步骤，改为源码树、`egg-info`和标准CLI包装入口，并在构建及最终
  artifact审计中固定验证命令、模块与元数据来源；cleanup新增30秒有界自然收敛等待，超时仍失败关闭。
  当前停止点为`source_build_fix_validation_pending`；formal attempt 10不得自动启动。

### 2026-12-09：D397 source-build formal attempt 10 Python 3.10 typing兼容

- 正式入口：D396提交`9280ac531df8e7b29beb59c85cdab3575341ef52`通过六段self-test；preflight a13
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261209-a13`，
  manifest文件SHA-256为`f3daa6f5874dd43965dd92986ca537d48859ea6da992fb8cece1108969a78949`。
  用户批准attempt 10后，一次性授权绑定该HEAD、stage和a13身份并在写窗口入口消费。
- 已验证路径：固定LLVM归档的148个分片完成精确长度和整包SHA-256门；Docker build保持
  `--network=none`、12 GiB内存、`MAX_JOBS=4`和零设备映射。D396删除源码pip安装后，vLLM再次完成
  全部55个gfx906目标并复制四个主扩展、cumem allocator及本地`triton_kernels`；随后
  `setup.py egg_info --egg-base .`成功生成本地元数据，`/usr/local/bin/vllm`包装入口也成功生成。
- 失败裁决：镜像构建的首个`vllm --help`导入`vllm/utils/import_utils.py`时，Python 3.10.12无法从
  标准库`typing`导入Python 3.11才提供的`Never`。冻结源码全量扫描进一步发现`Self`、`Required`、
  `NotRequired`和`assert_never`也被多个运行模块直接从`typing`导入，而Python 3.10同样不提供。
  结果为`FAIL/offline_source_build/window_entered=true`，不是gfx906编译、HSA、Triton、网络或DCU故障。
  Torch同时打印“NumPy 1.x编译模块运行于NumPy 2.2.6”的警告，但没有导致本次退出；源码ROCm测试锁
  本身也选择NumPy 2.2.6，因此暂不改变依赖，留待真实设备运行门判断。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261209-a10`，manifest
  文件SHA-256为`7255983333fca06f24daa13341d5d9ee4e33bac4c4c384c4f67b603c9baf9749`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0。独立watchdog PASS，manifest
  文件SHA-256为`6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。
  主Docker前后快照逐字相等；海光相关进程、临时context、run root和最终build目录均归零，`/data`
  可用129,741,950,976字节。
- D397修复：增加只补Python 3.10缺失符号的集中`sitecustomize`兼容层，来源固定为锁中的
  `typing_extensions==4.16.0`；构建与最终镜像审计逐一验证五个符号的对象身份。当前停止点为
  `source_build_fix_validation_pending`；formal attempt 11不得自动启动。

### 2026-12-09：D398 source-build formal attempt 11 torchvision ABI边界

- 正式入口：D397提交`2981746e4a4a39e485309ac382953df462e4d619`通过六段self-test；preflight a14
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261209-a14`，
  manifest文件SHA-256为`b3416b633d81da6f20ae511bc0f5682ae718c7beef5d444dca5e92a4dddee096`。
  用户批准attempt 11后，一次性授权绑定该HEAD、stage和a14身份并在写窗口入口消费。
- 已验证路径：固定LLVM归档148个分片完成长度与整包哈希门；Docker build继续使用`--network=none`、
  12 GiB内存、`MAX_JOBS=4`和零设备映射。vLLM再次完成全部55个gfx906扩展目标、`egg_info`及标准
  CLI包装。D397的五个`typing`对象身份断言通过，证明Python 3.10 typing兼容层已经越过attempt 10
  的失败点。
- 失败裁决：`vllm --help`继续导入transformers时加载公共`torchvision 0.26.0`；该wheel尝试注册
  `torchvision::nms`，但DTK厂商`torch 2.11.0+das.opt1.dtk2604...`没有对应算子，最终返回
  `RuntimeError: operator torchvision::nms does not exist`。冻结源码`requirements/dcu.txt`明确写明
  DTK不提供匹配`torchvision/torchaudio`，同一提交的`tools/dcu/install_torchvision_shim.sh`则专门为
  text-only导入链提供失败关闭shim；因此本次不是gfx906编译、typing、网络、HSA或DCU故障。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261209-a11`，manifest
  文件SHA-256为`b8d2f74697cb5b4c486a9d2365ea77255c9f475a96cb21b7cf1572ee241a178c`；
  `source-build.exit=1`，cleanup、post-audit和post-main-docker均为0。独立watchdog PASS，manifest
  文件SHA-256为`6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。
  主Docker前后快照逐字相等；海光相关进程、临时context、run root和最终build目录均归零，`/data`
  可用128,923,738,112字节。
- D398修复：校验冻结shim脚本SHA-256
  `8d83b6ab30c529fdeeadd63c9dc6f921731ce9ac64f4e548ad21bf05412ded74`，在编译完成后移除不兼容
  公共Torch扩展并安装其text-only import surface；最终审计还要求任何真实`torchvision.ops`调用明确
  失败。当前停止点为`source_build_fix_validation_pending`；formal attempt 12不得自动启动。

### 2026-12-09：D399 source-build formal attempt 12完整构建与制品导出

- 正式入口：D398提交`2fd817be86e5229d942c9fd5d52fbdc3bbdba7f0`完成自测并同步106；最终只读
  preflight a15证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-preflight-20261209-a15`，
  manifest文件SHA-256为`69147730dd3466c5f65b884fb2b7a460e7f41f1cdef71f9aca239db795117b34`。
  用户明确批准attempt 12后，一次性授权绑定该HEAD、固定stage和a15身份，并在正式写窗口入口消费。
- 构建结果：固定LLVM的148个分片通过精确长度和整包SHA-256门，Docker build继续使用
  `--network=none`、独立dockerd和零设备映射，并复用已验证重型编译缓存。D398的text-only
  torchvision shim越过attempt 11的ABI失败点；最终镜像身份为
  `sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892|amd64|linux`，
  标准`vllm --help`成功。运行时固定为Torch 2.11.0、Triton 3.6.0及
  `vllm 0.1.3+dtk2604`，模块与元数据均来自`/opt/gpustack-z100-vllm`；真实
  `torchvision`和`torchaudio`分发均不存在。
- 审计结果：最终SPDX SBOM记录295个包，7个ELF包含gfx906目标；shim版本、标记、插值枚举及
  `torchvision.ops`失败关闭语义全部通过。NumPy 2.2.6兼容警告继续作为真实设备阶段风险记录，未在
  已冻结依赖之外擅自调整。
- 交付制品：镜像归档位于
  `/data/gpustack-rust-worker/z100l-source-build/source-build/image.tar.gz`，大小
  28,883,153,937字节，SHA-256为
  `b327f839556cbc2e86d3ae353754a7676901a14695bed020de5a348182a2cdde`。逐文件清单
  `/data/gpustack-rust-worker/z100l-source-build/source-build/artifact-files.sha256`自身
  SHA-256为`22bdea5ef0936bf2d93f92ab68a0aad29e996705217219a281b95555c8a8dfee`，并包含相同归档哈希；
  `.complete`标记存在，制品目录权限为`0700`且所有者为root。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-offline-source-build-20261209-a12`，
  manifest文件SHA-256为`04591c238684a3d4b08161cf14bdbec91987acdcc09187f5e85fb771ae07f6d1`；
  `formal.exit`、`source-build.exit`、`cleanup.exit`、`post-audit.exit`、
  `post-main-docker.exit`和`watchdog.exit`均为0。watchdog manifest文件SHA-256为
  `6f621dff461bcab99f72e1855b54cc76d8868cd7c6e8a54743b62901c2de8d63`。主Docker前后快照逐字
  相等，临时目录、run root和目标进程归零，最终构建后可用空间为93,810,618,368字节。导出期间空间
  曾暂时低于最终40 GB门，但临时保存状态在正式cleanup中释放，最终验收值满足门槛。
- 最终裁决：`PASS/none/window_entered=true`。该结果证明Z100L Runner可以离线构建、审计、归档和
  完整回滚，不证明真实DCU执行已经通过。当前停止点为
  `z100l_runner_image_accepted_dcu_diagnostic_preflight_pending`；下一步仅允许准备新的真实Z100L四级
  诊断计划和只读preflight，未取得新的一次性授权前不得导入镜像、映射DCU或启动模型推理。

### 2026-12-09：D400 Z100L源码Runner四级诊断工具重绑定

- 只读盘点：海光主机`/data`可用100,029,587,456字节；Attempt 12制品目录为root所有、`0700`，归档
  28,883,153,937字节且SHA-256仍为
  `b327f839556cbc2e86d3ae353754a7676901a14695bed020de5a348182a2cdde`，制品清单SHA-256仍为
  `22bdea5ef0936bf2d93f92ab68a0aad29e996705217219a281b95555c8a8dfee`。镜像inspect记录展开大小
  87,257,615,965字节。两张Z100L均为0%利用率，端口23260与目标进程为0；该盘点没有启动daemon、
  导入镜像或映射设备。
- 容量决策：源码构建缓存
  `/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build`约122.96 GB且保留精确镜像配置；
  另起空data-root会重复展开约87.26 GB镜像并只剩约12.77 GB，因此正式诊断改为复用受保护缓存。
  preflight要求缓存镜像配置哈希等于镜像ID、没有使用该data-root的dockerd或mount；任一不满足即STOP。
- 工具实现：四级探针继续使用无卡元数据、单DCU Torch/Triton、公共vLLM RMSNorm数值对照及
  Qwen2.5-0.5B健康/模型发现/三次确定性推理。候选输入改为Attempt 12归档，不再请求Registry；正式
  daemon启动后先验证缓存中的精确ID，再流式`docker image load`并复核tag、ID、amd64和linux。
  运行时元数据门固定Torch 2.11.0、Triton 3.6.0、vLLM 0.1.3+dtk2604及源码模块根。
- 隔离边界：唯一设备仍为DCU0的KFD/MKFD、`card1`和`renderD128`，DCU1节点拒绝注入；新容器前缀
  `gpustack-rust-z100l-source`、端口23260、独立socket/exec-root和所有权标签均与历史诊断及主Docker
  分离。cleanup只删除精确临时root和自有容器，保留已验收制品与源码构建缓存。
- 本地验证：Python编译、Black检查、Shell语法和五段self-test通过；覆盖归档漂移拒绝、授权/证据绑定、
  主Docker漂移拒绝、设备隔离、cleanup生成脚本及推理响应语义。当前停止点为
  `z100l_source_diagnostic_final_head_preflight_pending`；先提交并同步106，再在最终HEAD执行全新只读
  preflight。该步骤仍不授权启动隔离dockerd、导入归档或使用DCU。

### 2026-12-09：D401 Z100L源码Runner formal attempt 1探针初始化契约

- 正式入口：D400提交`0b008a491c50eb6938af98feb129fdbaedf4a6f0`同步106；最终只读preflight
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-diagnostic-preflight-20261209-a1`，
  manifest文件SHA-256为`b2e897c62205ea37dbe3a7e66c5b68c1ceff5479ad10cbf2e50e153923113f02`。
  用户明确批准后，一次性授权绑定该HEAD、固定stage和preflight身份，并在正式写窗口入口消费。
- 已验证路径：完整读取28,883,153,937字节归档并通过隔离Docker恢复精确镜像ID；无卡元数据门固定
  Torch `2.11.0`、Triton `3.6.0`、`vllm 0.1.3+dtk2604`及源码模块根。单DCU0
  Torch/Triton门通过，设备计数为1、名称为`Z100L`、HIP为`6.3.26113`，确定性向量和为
  `33152.0`。DCU1未注入且保持空闲。
- 失败裁决：RMSNorm探针在构造`RMSNorm`时退出，错误为`Current vLLM config is not set`；尚未执行
  RMSNorm kernel，也未进入Qwen服务阶段，因此不能据此裁决镜像、算子数值或模型推理不兼容。冻结
  `sibadaaa/z100-vllm`源码的`CustomOp.dispatch_forward`在构造期读取当前`VllmConfig`，其自带
  `default_vllm_config`测试夹具也用`VllmConfig()`和`set_current_vllm_config(...)`包裹直接算子测试。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-diagnostic-formal-20261209-a1`；
  监督器记录formal退出1、post-audit退出0，一次性授权已退休。独立cleanup和post-audit均PASS，临时
  运行树不存在，两张DCU均为0%/Normal，主Docker前后清单一致。formal manifest文件SHA-256为
  `ccd28157e8e4e8dc8e101234211f69a7fd246141cdbbe7b6ba1f8b8fdbb5eaab`，watchdog cleanup manifest
  文件SHA-256为`0b09ae5ce9ad000d85bdb8d0955d884cfc67409fc436db20f5e30905ddb05131`，
  post-audit manifest文件SHA-256为`acc93dcc7d2fa8109860f9d6d35a52499e22eb8a3fc2cffefa54d4b170854af5`。
- D401修复：探针在同一进程内按冻结源码公开契约创建默认`VllmConfig`上下文，并把RMSNorm构造、
  权重设置和调用全部放在该上下文内；数值输入、参考公式、容差、设备隔离和四级顺序不变。当前停止点
  为`z100l_source_diagnostic_probe_fix_validation_pending`；完成自测、提交、106同步和新只读preflight
  后，formal attempt 2仍需新的明确一次性授权，不得复用attempt 1授权。

### 2026-12-09：Z100L源码Runner formal attempt 2 NumPy ABI边界

- 正式入口：D401提交`97e50ffe9a88314cf0def79d3c8a4c7da4ae0abb`同步106并通过Python编译及
  五段self-test；只读preflight a2证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-diagnostic-preflight-20261209-a2`，
  manifest文件SHA-256为`449b9444a3d08edfa2f76c8a2cb53a2248441e9755e1ee1e0233b322dbcbb095`。
  两张DCU均为0%/Normal，主Docker、模型、归档、隔离缓存和约100.03 GB可用空间均满足冻结门。用户
  明确同意上一条完整授权范围后，一次性授权绑定该HEAD、preflight和stage并在窗口入口消费。
- 已验证路径：完整28,883,153,937字节归档成功导入且临时空间恢复；无卡元数据门再次固定Torch
  `2.11.0`、Triton `3.6.0`、`vllm 0.1.3+dtk2604`和源码模块根。单DCU0 Torch/Triton门识别
  `Z100L`、HIP `6.3.26113`并得到确定性向量和`33152.0`。D401修复后的RMSNorm真实执行成功：输出
  dtype为BF16、形状`[4,128]`、最大绝对误差`0.015625`、最大相对误差`0.0078125`，低于冻结的
  `atol=rtol=0.03`。这证明attempt 1是探针假阴性，当前源码CustomOp路径和基础数值门均已越过。
- 失败裁决：Qwen vLLM在创建`UvaBuffer`时调用`self.cpu.numpy()`，DTK Torch拒绝初始化NumPy并返回
  `RuntimeError: Numpy is not available`。运行日志同时明确说明Torch扩展按NumPy 1.x编译，不能在
  NumPy 2.2.6下安全运行；当前依赖锁确实固定`numpy==2.2.6`。因此结果为
  `FAIL/vllm/window_entered=true`，健康检查、模型列表和三次推理未执行；该结果不是DCU、Triton、
  RMSNorm、模型权重或端口故障。
- 依赖冲突审计：同一锁还固定`opencv-python-headless==5.1.0.95`，其Python 3.10元数据要求
  `numpy>=2`；仅将NumPy降为1.x会制造不可接受的依赖冲突。PyPI固定wheel盘点显示
  `numpy==1.26.4`的cp310 manylinux wheel SHA-256为
  `ffa75af20b44f8dba823498024771d5ac50620e6915abac414251bd971b4529f`，而
  `opencv-python-headless==4.11.0.86`支持Python 3.10的`numpy>=1.21.2`，其x86_64 wheel SHA-256为
  `0e0a27c19dd1f40ddff94976cfe43066fbbe9dfbb2ec1907d66c19caef42a57b`。冻结fork的
  `requirements/common.txt`却要求OpenCV 4.13以上，故任何兼容修复都必须显式修订并审计该文本Runner
  的依赖元数据，不能仅用`pip --no-deps`覆盖。
- 证据与恢复：formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-source-diagnostic-formal-20261209-a2`，
  manifest文件SHA-256为`cef7eea18d61a41433d00a7d55adb0edf820df2b867afd2cd1da701aa2512691`；
  watchdog cleanup manifest为`0b09ae5ce9ad000d85bdb8d0955d884cfc67409fc436db20f5e30905ddb05131`，
  post-audit manifest为`7df6bc1a001818b637388b49c45ca45e6ce69314d181063d81afdcd0b667f544`。
  formal退出1、post-audit退出0；临时运行树不存在，两张DCU恢复0%/Normal，主Docker前后清单一致，
  一次性授权已退休。
- 当前停止点为`z100l_numpy_abi_remediation_design_pending`。候选修复为在已验收源码镜像之上构建薄
  兼容层：离线安装精确哈希的NumPy 1.26.4和OpenCV 4.11.0.86，精确修改源树依赖声明并重生成
  `egg-info`，要求`pip check`、Torch tensor与NumPy互转、OpenCV导入、`vllm --help`及SBOM全部通过。
  该方案可复用已编译gfx906扩展，但属于候选镜像身份变更；必须先讨论冻结设计，再准备零设备构建门，
  未经新授权不得构建镜像或重跑DCU诊断。

### 2026-12-10：冻结Z100L NumPy ABI薄兼容层

- 用户确认D402后，新增`compat_config.py`、`compat_plan.py`、`compat_preflight.py`、
  `compat_runtime_tool.py`和`compat_build.py`，以及preflight、formal build、watchdog和self-test入口。
  基础镜像固定为已验收ID`sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892`；
  两个PyPI wheel的URL、字节数与SHA-256全部写入单一配置。构建上下文中的补丁只接受原始第5行
  `numpy`和第36行OpenCV声明，任何重复应用、行号变化或文本漂移都失败关闭。
- 远程方案复用已存在且受保护的源码构建Docker data-root，只启动独立socket/exec-root；构建命令固定
  `--network=none`且不出现`--device`、`/dev/kfd`或`/dev/dri`。宿主网络只用于在构建前下载两个固定
  wheel并立即校验大小和哈希。失败清理只删除完整ownership匹配的候选镜像、容器与临时树；成功保留
  候选镜像和小型审计制品，不在本门再次导出约29 GB基础镜像归档。
- 镜像内同时更新实际wheel和冻结源码依赖声明，重生成`egg-info`，并在构建层及独立零设备容器中执行
  `pip check`、NumPy/OpenCV版本、Torch tensor到NumPy及反向转换、标准`vllm --help`。正式制品还须
  记录运行包清单、运行版本、修改后依赖文本、镜像inspect/history与SPDX 2.3 SBOM。
- 本机Black、flake8、Python编译、shell入口语法、生成的六段远程Bash语法和Python契约测试均通过；
  当前尚未同步106、运行最终HEAD self-test或只读preflight，也未启动daemon、下载wheel、创建镜像或
  访问DCU。停止点为`z100l_numpy_compat_tooling_commit_pending`。
- 首个工具提交`f0c4b711`已通过106上的五段Linux self-test。只读preflight a1随后以
  `STOP/remote_host`封存，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a1`，
  manifest文件SHA-256为`4d5e50de90e58c536227c575eaf80729500c958737e3c3b9e8fcdda1f7a1544a`。
  实际源树、四个制品哈希、基础镜像身份、100,029,583,360字节可用空间、约130.20 GB可用内存、两个
  wheel HTTP 200、零目标进程和零主Docker目标容器均通过；失败只因生成器未在相邻制品事实命令间
  插入shell命令换行，使第2～4个键被输出为`testaccepted_artifact_hash_*`。修复将事实片段显式用换行
  连接并增加逐键回归断言；a1不改写、不作为授权依据，新HEAD必须重新运行a2。
- 修复提交`80c63cf4`同步106后，五段Linux self-test再次通过；只读preflight a2为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a2`，
  manifest文件SHA-256为`6ff9d27a9880ba2b0a360e6f7dcc776e92712f0b34846695c84bf33e85968bb8`。
  a2没有启动隔离Docker、下载wheel、创建镜像或访问DCU。记录a2结果会改变HEAD，因此a2只作为工具
  与环境准备证据；完成本文档检查点后必须在新治理HEAD运行全新a3，只有a3可以绑定一次性正式构建
  授权。

### 2026-12-10：Z100L NumPy兼容层formal attempt 1依赖基线边界

- 最终治理提交`06ad5da4`的只读preflight a3为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a3`，
  manifest文件SHA-256为`99a0ee74f71e178802b150c7aa76633d787de69f4c96e45105ec6bd6f2432c12`。
  用户确认绑定该HEAD、manifest和固定stage的完整授权后，一次性授权在正式入口消费。
- 两个官方wheel分别以约15.6 MiB/s和3.9 MiB/s下载，大小与SHA-256门通过；离线Docker build成功
  精确修改两行依赖、卸载OpenCV 5.1.0.95和NumPy 2.2.6、安装OpenCV 4.11.0.86和NumPy 1.26.4，
  并重生成vLLM `egg-info`。失败发生在随后绝对`pip check`，尚未运行Torch/NumPy往返、CLI和最终
  镜像审计。
- 检查输出包含基础镜像已经存在的厂商Torch版本错配、可选包缺失、text-only torchvision shim无
  分发元数据等问题；本次变化额外暴露`cupy-cuda12x 14.0.1`要求NumPy大于等于2。只读源码与锁审计
  证明CuPy只出现在CUDA专用`kv_connectors_cu12.txt`，不在DCU `common.txt`、`dcu.txt`、最终依赖锁
  或vLLM源码导入中。
- formal结果为`FAIL/offline_compatibility_build/window_entered=true`，证据manifest文件SHA-256为
  `2ce19548fc2fdce15f7f2ad557e90dca9ae3916d258685b0efb6d81c612b88ff`；cleanup和post-audit均PASS。
  独立watchdog再次执行幂等cleanup并PASS，manifest文件SHA-256为
  `73c69367c0b776650d82df9bb198904918065cdbaeffad105bac86970c5cd0e7`。候选镜像、目标进程、远端构建树
  和run root均不存在，主Docker比较未漂移，授权已退休。
- D403改为在基础镜像和候选镜像分别运行完整规范化`pip check`并要求输出完全相同，同时精确移除
  NVIDIA专用`cupy-cuda12x==14.0.1`；两份输出、退出码和移除记录必须进入审计制品。当前停止点为
  `z100l_numpy_compat_baseline_diff_fix_pending`，未经新HEAD、新preflight和新授权不得重试构建。
- D403提交`aea739fe`同步106并通过五段self-test；只读preflight a4为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a4`，
  manifest文件SHA-256为`dede674c9f99509d7c91b01e088ffa1ce62300904c52f059f8fbf3a1464002d5`。
  用户确认新授权后，formal attempt 2完成两个wheel下载和哈希门，但Docker在执行任何RUN层前返回
  `dockerfile parse error on line 21: unknown instruction: '`。根因是生成模板中的`printf '%s\n'`只
  转义一层，渲染后格式串被换行拆开；依赖基线差分尚未执行。
- attempt 2 formal结果仍为`FAIL/offline_compatibility_build/window_entered=true`，manifest文件
  SHA-256为`d72d2debe018e9ff29795708f550f3e6b200145024985151bd57595959d7dba6`；cleanup、post-audit和主
  Docker比较PASS。独立watchdog幂等cleanup再次PASS，manifest文件SHA-256仍为
  `73c69367c0b776650d82df9bb198904918065cdbaeffad105bac86970c5cd0e7`。远端候选树、隔离daemon和镜像
  均不存在，授权已退休。修复将输出字面量`\\n`并增加渲染行回归断言；新HEAD、新preflight和新授权
  前不得执行attempt 3。
- 转义修复提交`0b8187b1`同步106并通过五段self-test；只读preflight a5为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a5`，
  manifest文件SHA-256为`0e75c5590113eb9b11d86446db90b4a1d66d0e4319b6e398c1c03e5aeb827112`。
  用户确认attempt 3授权后，formal在消费授权和进入窗口之前以`STOP/main Docker identity drifted`结束；
  formal manifest文件SHA-256为`a5a1c2d0cbfedda27c918ae7cffd29d8e8d22e2e30e04ebc77c56b9bfbf49400`，
  `window_entered=false`。cleanup、post-audit和watchdog均PASS，没有下载wheel、启动隔离daemon或创建镜像。
- a5基线与正式入口快照的唯一差异是相同镜像ID
  `sha256:8d47f350f297ef7e66c3b99c0f6f7418d9ddff823017054f5148b080a4804f91`的Docker相对展示字段
  `CreatedSince`从`4 weeks ago`自然变为`5 weeks ago`。绝对`CreatedAt`、镜像/容器集合及所有其他字段
  一致。公共规范化器只移除了容器`RunningFor`而遗漏镜像`CreatedSince`，造成前置门假阳性。
- attempt 3授权未被程序消费，但只绑定旧HEAD和a5 manifest，已按单次授权规则精确退役。修复只移除
  `CreatedSince`这一非身份字段，保留`CreatedAt`和全部身份比较，并增加跨周快照回归；兼容层工具清单
  同时纳入直接依赖的`support.py`和`config.py`。新HEAD、新preflight和新授权前不得执行attempt 4。
- Docker快照修复提交`2aea9bcb`同步106并通过五段self-test；只读preflight a6为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a6`，
  manifest文件SHA-256为`c852476307df5a73a3ce89e809399a08c6fc31ac9b55da064507f4c973ad5ed4`。
  用户确认attempt 4授权后，正式窗口越过全部既往工具故障：基础镜像身份、两个wheel、Dockerfile解析、
  基线`pip check`快照、`cupy-cuda12x 14.0.1`卸载、NumPy/OpenCV兼容对安装和`egg_info`重生成均成功。
- attempt 4在严格基线比较处返回
  `pip-check-base.txt pip-check-candidate.txt differ: byte 1, line 1`；旧`cmp`没有输出差异内容，而失败
  cleanup按设计删除了候选容器和未完成层，因此不能从现有证据裁决是哪一项变化。formal结果为
  `FAIL/offline_compatibility_build/window_entered=true`，manifest文件SHA-256为
  `63ffe091b5459dcf1ea8e5bbe36b11cb53b0c42834dff03096ec36d00d0b9b5c`；cleanup、post-audit、主Docker
  比较和watchdog均PASS，watchdog manifest文件SHA-256仍为
  `73c69367c0b776650d82df9bb198904918065cdbaeffad105bac86970c5cd0e7`，授权已退休。
- 比较器改为Python unified diff：完全相同才继续；不同则把完整差异输出到正式日志后失败，不设置允许
  列表。新增不同输入必须失败的回归测试，并把比较器本身纳入preflight工具哈希。新HEAD、新preflight
  和新授权前不得执行attempt 5。
- D404提交`3d9c50b6`同步106并通过本地及Linux五段self-test；只读preflight a7为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a7`，
  manifest文件SHA-256为`ae2d1dc41796c18af6cb3f38a6a52cf6e6f21a57a622dd1eb37a1e1e24c05c98`。
  用户确认绑定该HEAD、manifest和固定stage的attempt 5授权后，正式窗口再次完成wheel、CuPy移除、
  NumPy/OpenCV替换和`egg_info`重生成。
- attempt 5的完整diff仅删除两条基础问题：`amd-quark 0.11.1`要求NumPy不高于2.1.3，`cupy 12.3.0`
  要求NumPy小于1.29；其余17条逐行一致且没有新增问题。formal结果保持
  `FAIL/offline_compatibility_build/window_entered=true`，manifest文件SHA-256为
  `68d16d3131d5dabe0da2d24ceb6e20662e9e069ab773e2df8ea04f2d10db11f8`。cleanup、post-audit、主Docker
  比较和独立watchdog均PASS，watchdog manifest文件SHA-256为
  `73c69367c0b776650d82df9bb198904918065cdbaeffad105bac86970c5cd0e7`，授权已消费。
- D405将验收改为基础结果精确删除上述两条冻结文本；两条缺失、新增或其他差异继续失败并输出完整diff。
  完成新HEAD、106 self-test和新只读preflight前不得请求attempt 6授权。
- D405提交`a4b57618`同步106并通过本地及Linux五段self-test；只读preflight a8为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a8`，
  manifest文件SHA-256为`f221cfcdc4074608270079dc142fac784eaa0c9c04c901e7b890be13398399ff`。
  用户确认attempt 6授权后，正式窗口通过两条冻结旧冲突消失门、Torch/NumPy互转、OpenCV和标准CLI，
  并成功构建、标记候选镜像；制品提取入口随后因遗留逐字节`cmp`误判失败。
- attempt 6结果保持`FAIL/offline_compatibility_build/window_entered=true`，formal manifest文件SHA-256为
  `01b70d11b62d22d502222dfcd5f8b9343a94044e405990ada9375e25154c30da`。cleanup、post-audit、主Docker
  比较和独立watchdog均PASS，watchdog manifest文件SHA-256为
  `73c69367c0b776650d82df9bb198904918065cdbaeffad105bac86970c5cd0e7`，候选镜像和临时制品已删除，授权已消费。
- D406让Docker构建、制品提取和成功post-audit复用同一冻结比较器，并把脚本纳入artifact清单；self-test
  禁止后两阶段残留`cmp`。新HEAD、106 self-test和新只读preflight前不得请求attempt 7授权。
- D406提交`a369612e`同步106并通过本地及Linux五段self-test；只读preflight a9为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-preflight-20261210-a9`，
  manifest文件SHA-256为`b68df0c35b13526d2d234befeedf44feff298935941df076c97c567f1ea81488`。
  用户确认attempt 7授权后，正式窗口完成全部构建、审计、制品封存、正常cleanup和成功post-audit。
- formal结果为`PASS/failed_step=none/window_entered=true`，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy-compat-formal-20261210-a7`，manifest
  文件SHA-256为`881bb24707f00e5ee42dec1d94632b2ec1f4b3d46f23dff2d86147f2fc33ac5a`。四个正式子步骤
  `compatibility-build`、cleanup、post-audit和主Dockerpost比较均为0；一次性授权已消费。
- 候选镜像ID为`sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`。运行时审计记录
  NumPy 1.26.4、OpenCV 4.11.0.86、Torch 2.11.0、Triton 3.6.0、vLLM分发版0.1.3+dtk2604和
  Torch/NumPy往返PASS；基础/候选`pip check`分别为19/17条，精确消除D405两条；SPDX含294个包。
- 成功artifact目录为`/data/gpustack-rust-worker/z100l-numpy-compat/build`，23个普通文件、873,884字节、
  root:root/0700。`artifact-files.sha256`、`runtime-versions.json`、`sbom.spdx.json`和`image-identity.txt`
  的SHA-256分别为`9993d83464f63f3a4f9f1311edf58057476d1995039d57326ec8080977226c0c`、
  `77a3f8af96de6ff8451766195cbd8869dee3ef0d7175cb746e13e7eeda929e45`、
  `1a3dd650dd271d35029e0a29506df2bb61c5627e49b6f958fa93798ab24d0fd4`和
  `099f06e9f73f0f7b8bcbc7936f035e90a25c34637f9e08515ee1979e65a8168d`；清单独立复算PASS。
- 正常cleanup保留成功镜像和artifact但停止隔离daemon；post-audit确认run root不存在、owned process为0、
  owned mount为0且主Docker前后逐字相同。失败态watchdog会删除成功候选，因此本次按D407不执行。
  当前状态为`z100l_numpy_compat_ready_for_review`，用户验收前不得启动真实DCU诊断。

### 2026-12-10：接受NumPy1候选并准备四级真实DCU诊断

- 用户接受D407。D408冻结新的诊断对象为镜像
  `sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`及artifact清单SHA-256
  `9993d83464f63f3a4f9f1311edf58057476d1995039d57326ec8080977226c0c`；零设备构建PASS不继承旧镜像的
  真实DCU结论，也不授权Managed部署。
- `m8acc5h_z100l_106`工具已切换到NumPy1专用标签、容器ownership、端口23261、运行目录和三个stage。
  preflight与正式入口验证受保护artifact和隔离缓存中的精确镜像，不再依赖或加载旧28.88 GB归档；四级
  探针、只允许DCU0、拒绝DCU1、失败即停、精确cleanup和主Docker恒等门保持不变。
- 本机对变更Python文件的Black、全目录Python编译、flake8、`git diff --check`及五段self-test均PASS；
  self-test覆盖候选身份、无归档加载、授权绑定、容器隔离/清理和三次推理响应语义。尚未同步106、运行
  最终HEAD只读preflight、启动隔离Docker或访问DCU。
- 当前停止点为`z100l_numpy1_diagnostic_tooling_commit_pending`。下一步仅允许提交精确文件、同步106并
  执行只读preflight；真实诊断须等待绑定最终HEAD与preflight manifest的新一次性明确授权。

### 2026-12-10：NumPy1四级诊断formal attempt 1定位skinny GEMM启动缺陷

- 工具提交`bfb8b6e1`同步106并通过Linux五段self-test；只读preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-diagnostic-preflight-20261210-a1`，
  manifest文件SHA-256为`40ae5e1ee1cefee8d485266644428a130ae79cf6040f80a89a0060eb8596b3f2`。两张
  DCU均为0%/Normal，候选artifact、隔离缓存镜像、模型、主Docker和零残留门全部通过。用户确认上一条
  完整授权范围后，一次性授权绑定该HEAD、manifest和固定stage并在正式入口消费。
- 无卡元数据、单DCU0 Torch/Triton和RMSNorm门通过。Torch识别唯一Z100L、HIP `6.3.26113`、Triton
  `3.6.0`并得到向量和`33152.0`；RMSNorm BF16最大绝对/相对误差为`0.015625`/`0.0078125`。Qwen
  safetensors权重完整加载，模型占用约0.93 GiB，说明NumPy ABI、权重文件、基础DCU执行和CustomOp
  不再是当前阻断。
- vLLM在首次dummy forward进入`rocm_unquantized_gemm_impl`时以
  `NameError: name 'on_gfx950' is not defined`退出，健康接口未就绪，模型列表和三次推理按失败即停未执行。
  只读overlay源码审计确认实际`utils.py` SHA-256为
  `b8b113e75a4ad575fcc217eb90be733150e37152cece9dd54229d282be2ae390`：默认
  `VLLM_ROCM_USE_SKINNY_GEMM=True`，实际函数引用`on_gfx950/on_gfx1x/on_gfx11`，但相关导入只存在于
  另一个函数的局部作用域。gfx906对这些架构判断均应为false。
- formal结果为`FAIL/vllm/window_entered=true`，证据manifest文件SHA-256为
  `6dab552e959700d1d8564fb84d63a0a92b64320fb5d70164445b16efb066c9b8`。自动cleanup无错误；watchdog
  幂等cleanup PASS，manifest文件SHA-256为`3fe0418c911426e7682afb7cd4fc601b2b90b089e9ed5d8c2faa202fda6ecffe`；
  独立post-audit PASS，manifest文件SHA-256为
  `ee6b42a85a9e47b0e5f0697f19b7df7f74456838cc26b0282c188307c819e561`。授权已退休，主Docker、两张DCU、
  端口、进程、mount和临时目录均恢复。
- D409把Z100诊断的vLLM环境固定为`VLLM_ROCM_USE_SKINNY_GEMM=0`，不改候选镜像、源码或验收门。
  当前停止点为`z100l_numpy1_skinny_gemm_runtime_fix_validation_pending`；完成验证、提交、106同步和新
  preflight前不得重试真实DCU诊断。

### 2026-12-10：NumPy1四级诊断formal attempt 2全部通过

- D409提交`6166d7ec`同步106并通过Linux五段self-test。只读preflight a2为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-diagnostic-preflight-20261210-a2`，
  manifest文件SHA-256为`142d64bec9a3cd705ba0827f73291830437e817cc34f1b8033a4f8b2cfb22bbb`。
  两张DCU均为空闲，候选镜像展开大小87,540,247,473字节，模型10个文件共999,602,609字节，目标
  容器、进程、端口、cache daemon和mount均为0。用户确认上一条完整授权范围后，新单次授权在入口消费。
- formal结果为`PASS/failed_step=none/window_entered=true`，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-diagnostic-formal-20261210-a2`，
  manifest文件SHA-256为`7cce3352b54cc28b2922ea3c44e176f7a9193350939b110a6865e54707793893`。
  容器inspect证明非privileged、host网络、只映射DCU0的`/dev/kfd`、`/dev/mkfd`、`card1`和
  `renderD128`，命令在`exec vllm`前导出`VLLM_ROCM_USE_SKINNY_GEMM=0`；DCU1节点未映射。
- 元数据门固定Torch `2.11.0+das.opt1.dtk2604.2608241728.gfb4aa7`、Triton `3.6.0`、vLLM
  `0.1.3+dtk2604`和源码模块路径。Torch/Triton门识别唯一Z100L、HIP `6.3.26113`并得到`33152.0`；
  RMSNorm BF16最大绝对/相对误差为`0.015625`/`0.0078125`。vLLM health返回200，模型列表精确包含
  `z100l-numpy1-qwen25-05b`，三次completion逐字相同，文本SHA-256为
  `97f2c09872a5582521ea9faa6791506895909ab69b387af8513aa920d2b3e907`。
- vLLM运行期间DCU0显存51%、DCU1显存0%且利用率0%。可选gfx1250 Triton kernel导入和Python 3.10
  usage线程仍记录非致命告警，但没有阻止health、模型枚举或推理；本阶段不扩大修复范围。
- 正常cleanup删除精确容器和临时树并退休授权。独立post-audit PASS，证据manifest文件SHA-256为
  `6d30b8386df11c3207416f6de7b648fc3c2407b5171a4ec825951e112fd33b11`；两张DCU恢复0%/Normal，运行时
  残留为0且主Docker与preflight基线一致。成功路径未运行只用于失败恢复的watchdog cleanup。
- 当前停止点为`z100l_numpy1_diagnostic_ready_for_review`。用户验收前不把结果提升为accepted，也不进入
  Rust Worker Managed或自动Runner选择实现。

### 2026-12-10：验收NumPy1 Z100诊断并盘点镜像存储

- 用户审阅D410详细结果后确认没有问题，显式Runner候选在Z100/DCU0上的单设备文本vLLM诊断更新为
  `accepted`；Managed生命周期、自动Runner选择、多卡和Worker容器化仍保持未验证。
- 镜像名为`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1`，ID为
  `sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`，linux/amd64展开大小
  87,540,247,473字节。镜像层只保存在海光节点
  `/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build/docker-data`；该data-root当前约115 GiB，
  同时包含基础层和构建缓存，不能把目录总大小解释为单镜像大小。
- 当前隔离dockerd精确进程数为0，主Docker对该标签执行inspect为不存在。因此默认连接
  `/var/run/docker.sock`的`docker image ls`看不到候选；只有在受控窗口启动同一隔离data-root并连接其
  独立socket时才能用Docker CLI列出。没有把候选导入主Docker。
- `/data/gpustack-rust-worker/z100l-numpy-compat/build`为root:root/0700的审计artifact，现场约924 KiB，
  包含23个身份、Dockerfile、依赖差分、包清单、SPDX SBOM、inspect/history和CLI记录；不包含候选
  `image.tar`或`image.tar.gz`。后续如需迁移，必须单独导出并冻结归档哈希，不能复制该artifact替代镜像。
- 当前停止点为`z100l_numpy1_diagnostic_accepted`。下一步先讨论Managed接入、自动Runner选择和镜像交付
  三者的优先级及边界，不直接启动新运行窗口。

### 2026-12-10：实现Z100L显式Runner Managed接入工具

- 用户接受D412-D413：当前阶段只验证显式本地不可变Runner的Rust Worker Managed生命周期，不实现自动
  镜像选择、镜像导出/交付、多DCU或主Docker导入。正式对象固定为DCU0、已验收NumPy1候选、Qwen
  2.5-0.5B和`dtype=bfloat16`；缺少精确隔离缓存时失败，不允许临时拉取替代镜像。
- 产品提交`5a77cc76`让Runner解析器接受完整`sha256:<image-id>`，同时保留标准RepoDigest并继续拒绝tag与
  短ID；Hygon注入器只在实时`DTK + gfx906`设备上写入`VLLM_ROCM_USE_SKINNY_GEMM=0`。关键注释只说明
  gfx906为何需要禁用不适用的优化路径，没有加入变更历史式注释。
- `rust/scripts/m8acc5h_106`已重绑定到Worker `m8acc5h-z100l-worker-a1`、Cluster
  `m8acc5h-z100l-cluster-a1`、Model `m8acc5h-z100l-qwen25-05b-a1`及独立run/evidence目录。preflight直接
  核对artifact清单与缓存中镜像ID、标签、linux/amd64、展开大小、镜像配置哈希和零活动daemon/mount；
  正式工具移除pull分支，只验证并复用既有镜像，同时新增gfx906和skinny GEMM环境门。
- 106质量门结果：`cargo fmt --all --check` PASS；Runner 3项、Hygon 6项测试PASS；
  `cargo test --locked --offline --package gpustack-worker`的213项单元测试、3项characterization和6项
  package contract全部PASS；`cargo check --workspace --locked --offline`及五段工具self-test PASS。首次
  offline尝试只因未缓存`convert_case 0.10.0`在编译前停止，正常获取开发依赖后离线复验通过，不属于
  产品失败。106缺少Black、flake8和uv，故没有声称完整`make lint`。
- 本阶段未启动Hygon隔离daemon或容器，未映射DCU，未创建Server资源，也未修改主Docker。当前停止点为
  `z100l_managed_final_head_preflight_pending`：治理文档提交、推送和106最终HEAD同步后，才运行全新只读
  preflight；正式Managed attempt 1必须再绑定最终HEAD、preflight manifest和固定stage取得一次性明确授权。

### 2026-12-10：Managed preflight a1因106 Server端口迁移停止

- 治理提交`f908d397`推送并同步106后，最终HEAD再次通过213项Worker单元测试、3项characterization、
  6项package contract、离线workspace check和五段工具self-test，106工作树与远端跟踪引用一致。
- 只读preflight a1证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a1`，
  manifest文件SHA-256为`56f5982d4e85569fb615215e9d22fd35781a4d2fb084a298ea047b23588d4cd6`。结果为
  `STOP/credentials_and_server`：旧配置访问18091的Cluster列表得到HTTP 401。
- 用户确认106 Rust Server已迁移到9000。只读复核显示9000 health为200，当前Key对9000的Cluster和Model
  接口均为401；旧Key文件一度过期，后续保存的Key也不是9000有效凭据。a1在打开海光SSH master前停止，
  未启动隔离Docker/容器、未创建Server资源、未连接或映射DCU，也未修改主Docker。
- D414把活动本机API和反向Unix Socket目标统一切换到单一9000端口常量；历史18091记录保持事实不改。
  当前停止点为`z100l_managed_server_9000_key_refresh_pending`。端口修订须提交、同步和重测，并由9000
  新签发平台管理Key后，才可使用全新a2目录重跑只读preflight；正式运行仍需之后的独立明确授权。

### 2026-12-10：纠正Rust Server目标端口为18092

- 用户立即说明真实Server URL为`http://10.213.80.106:18092`，9000是错误目标。D415保留D414的错误
  判断记录但取代其活动配置；本机API和海光反向Unix Socket目标统一改为18092，远端代理仍为28091。
- 同一受保护Key访问18092的`GET /v2/clusters?page=-1`返回HTTP 200并可见2个Cluster，证明Key属于目标
  管理面；`GET /v1/models`返回401只反映推理API权限，preflight实际使用`/v2/models`。无需再次创建Key。
- 18092当前存在瞬时不稳定：一次初始health在10秒内超时，随后三次15秒探测依次为超时、200（3.28秒）
  和超时；后续`/v2/*`管理请求也出现一次15秒超时。该现象发生在任何海光SSH、Docker、资源写入或DCU
  操作之前。冻结的10秒健康门不放宽，先完成端口纠正和只读稳定性检查。
- 当前停止点为`z100l_managed_server_18092_stability_check_pending`。Server稳定后才使用全新a2证据目录
  重跑最终HEAD只读preflight；正式Managed窗口仍须preflight PASS后的独立一次性明确授权。

### 2026-12-10：恢复正式Rust Server目标18091

- 用户最终确认106正常Rust Server仍运行在18091，18092是另一测试Server，本项目无需继续检查或处理。
  D416取代D414-D415的活动目标；两次错误端口判断及只读结果保留为不计分历史，不删除、不解释为产品结果。
- 活动配置、106本机API与海光反向Unix Socket目标全部恢复为18091；海光Worker仍只经本地28091代理访问，
  镜像、DCU0、资源名、状态链、cleanup和授权边界均未改变。后续禁止访问无关18092测试Server。
- a1的401重新归因于旧Key过期或Key发行方错误，而非Server端口迁移。当前停止点为
  `z100l_managed_server_18091_key_refresh_pending`：提交、同步并复验工具后，需要由18091正式Server签发
  新平台管理Key，随后才可用全新a2证据目录执行只读preflight。

### 2026-12-10：修正M8-ACC.5H管理Key路径误拼

- 用户把新Key保存到语义正确的`m8acc5h-management-api-key`；该文件为0600、单链接、58字节，访问18091
  Cluster管理接口返回HTTP 200并可见3项。工具配置仍读取历史误拼的`m8acc3h-management-api-key`；后者
  修改时间为2026-12-01、59字节且返回401，完整解释此前认证失败。
- D417让工具直接读取正确阶段文件并在self-test固定名称；不复制秘密、不打印内容，也不删除旧文件。
  当前停止点为`z100l_managed_key_path_fix_validation_pending`：提交、同步及质量门通过后，可直接运行全新
  a2只读preflight；正式Managed窗口仍未授权。

### 2026-12-10：Z100L Managed formal attempt 1定位HSA架构识别差异

- Key路径修复提交`2051a29b6af60b394cef05be278db23ab8085ff0`同步106并通过最终质量门。只读preflight
  a2为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a2`，
  manifest文件SHA-256为`7b8e6e83939b64dbfe5eecd9a9b14d4caf788b1f0bd092745a31904f35bd96f6`；release
  二进制SHA-256为`7be990e0c3075539cb7eb673df277706ee9c5cf33602a02eb3ae7f4aad846a43`。模型、精确
  Runner缓存、18091控制面、反向Unix Socket、端口、目录、主Docker和两张空闲DCU门均通过。
- 用户明确授权绑定最终HEAD、a2 manifest和`M8-ACC.5H-Z100L-numpy1-managed-vllm-window`后执行formal
  attempt 1。唯一Cluster 10、隔离Docker、回环代理和release Rust Worker均成功启动；Worker进程PID为
  4092463，health、ready和metrics均为200，Rust Server创建Worker 427并完整返回两张DTK设备。DCU0稳定
  UUID正确，但两张设备的`compute_capability`均为`gfx916`，故流程在`start_worker`门停止，尚未创建Model、
  vLLM容器或任何DCU计算负载。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-formal-20261210-a1`，
  manifest文件SHA-256为`fbf60c429c928278cdffc23ed49becfd02323366f169adada4a7b2187e30dca5`，结果固定为
  `FAIL/start_worker`。
- 正常cleanup PASS，manifest文件SHA-256为
  `8bb65bbc775d2429809ff9f8e9d311fdf53b19cebb43e7b0aa186bd050a0f0c2`；watchdog幂等cleanup PASS，
  manifest文件SHA-256为`33b1954f7d8c87b295a1981d3fda83c334175db9e45c49c3f542c56ca433e367`；独立post-audit
  PASS，manifest文件SHA-256为`4c4c3db6616ed7c3aad54aaa3da9959c95f7db97e01c8d46be3148ffad2f70a1`。
  授权已退休，Server对象、实验进程、端口、Socket、mount和临时目录归零，固定Runner缓存保留，两张DCU
  为Normal/0%。
- 只读根因审计确认Rust Server没有丢弃或改名字段，只是原样保存Worker值。海光节点的ROCm SMI返回
  graphics数值`916`；HSA运行库`/usr/local/hyhal/lib/libhsa-runtime64.so.1.11.0`对两个相同UUID的GPU
  agent均返回name=`gfx906`，KFD两个GPU节点的`gfx_target_version`均为`90106`。固定Python
  `gpustack-runtime`实现先按BDF或UUID取HSA `compute_capability`，只有缺失时才查询ROCm SMI；Rust此前
  只实现后者，因此根因属于Rust Worker，不属于Server或门禁。
- D418实现最小HSA安全绑定与BDF优先、UUID兜底匹配，并保留HSA不可用时的SMI回退；这同时恢复正确
  Worker上报和D412的`VLLM_ROCM_USE_SKINNY_GEMM=0`注入条件。Managed工具在架构比较前保存
  `worker-observed.json`，错误文本明确显示实际值与期望值，不放宽`gfx906`门。
- 106验证结果：`cargo fmt --all --check`、`gpustack-accelerator-smi`完整测试、216项Worker单元测试、3项
  characterization、6项package contract、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`、
  离线workspace check和五段工具self-test均PASS。SHA-256为
  `e1a7b2e6fdef2b8d148557806e0d34d1afdaadd944ebe0ef532bda825a70b01b`的未提交release二进制只读运行
  `worker gpu list`，两张稳定UUID设备均返回`vendor=hygon`、`type=dtk`和`compute_capability=gfx906`；
  临时探针随后按root/0755/单链接/精确大小验证并删除。该结果只验证设备探测，不是Managed formal结果。
- 当前停止点为`z100l_managed_hsa_identity_fix_commit_pending`。下一步只提交、推送、同步并在最终HEAD重跑
  质量门和全新a3只读preflight；a2和attempt 1授权不能复用。formal attempt 2须等a3 PASS后取得新的精确
  一次性授权。

### 2026-12-10：Z100L Managed formal attempt 2被软删除Cluster名称占用阻断

- HSA修复产品提交`d214f686`和治理提交`dfdeaf36`已推送并同步106；最终HEAD
  `dfdeaf364e9aa2ceacc29fa9affc7506d84ba7de`通过格式、Clippy、离线workspace check、1项SMI测试、216项
  Worker单测、3项characterization、6项package contract和五段工具self-test。只读preflight a3为PASS，
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a3`，
  manifest文件SHA-256为`939b948899f8b319496e89103536bec492331866cd053e0867ac45817c480d10`，release
  二进制SHA-256为`7f4db368f1716b6847f215229b1ba6b4825abe815d9c0fa443d71759b06ee830`。固定Runner、模型、
  18091控制面、反向Unix Socket、主Docker基线和两张空闲DCU门均通过。
- 用户同意上一条完整授权范围后，一次性授权绑定最终HEAD、a3 manifest、固定stage和随机nonce；正式证据
  目录创建后授权立即退休。formal attempt 2完成5次SSH稳定采样和远端写入前门，两张DCU均为Normal/0%。
  首个Server写入`POST /v2/clusters`返回HTTP 409：软删除的旧Cluster仍占用冻结名称
  `m8acc5h-z100l-cluster-a1`，Server明确要求使用新名称。流程固定为`FAIL/create_cluster`，没有创建新Cluster、
  Worker、Model、ModelInstance、vLLM容器或DCU计算负载。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-formal-20261210-a2`，
  manifest文件SHA-256为`a36b5b2ca84858002c91c3d176f13e51d35eb624b4edd98f8ea58b952f867bf4`。
- 正常cleanup PASS，manifest文件SHA-256为
  `67f73fbca9fced6d3f7e1948d29cc8ea274c4de68f9d4dcc130503681603d5b7`；watchdog幂等cleanup PASS，
  manifest文件SHA-256为`96ef0f03e1604f112ea367f4b2b51f0434a8b4edbf3d86b9e45ede771373e978`；独立post-audit
  PASS，manifest文件SHA-256为`a0a4b1863a98529ca06943dc5708b2e5fc5cb2ee49835d9e5df5670c5feb9206`。
  实验进程、端口、Socket、mount和临时目录归零，主Docker基线未改变。
- 当前停止点为`z100l_managed_soft_deleted_name_amendment_pending`。该失败发生在Worker启动之前，既不验证也不
  否定HSA修复。下一步须先取得用户同意，把Cluster、Worker和Model冻结名称统一换为新的唯一attempt后缀；
  不直接清理Server数据库中的软删除记录。名称修订须提交、同步、重跑质量门和全新只读preflight，之后
  formal attempt 3仍需新的精确一次性授权。

### 2026-12-10：冻结Z100L Managed a3资源身份

- 用户接受D419：Cluster、Worker和Model统一切换到a3后缀，旧a1历史和软删除记录保持不动。该修订只解决
  Server名称唯一约束，不改变HSA实现、Qwen模型、固定Runner、DCU0、端口、隔离目录、状态链或验收规则。
- `Config`作为唯一名称来源，既有创建、worker selector、GPU ID、推理和精确清理路径继续从该配置传播；
  self-test固定三项新名称，防止部分组件继续使用a1。
- 当前停止点为`z100l_managed_a3_name_change_commit_pending`。下一步提交、推送、同步106并在新最终HEAD重跑
  质量门和全新a4只读preflight；formal attempt 3须在a4 PASS后取得绑定新HEAD、manifest和stage的一次性
  明确授权。

### 2026-12-10：Z100L Managed formal attempt 3定位manifest层级校验错误

- a3名称修订产品提交`0c3db5e8`和治理提交`8e42bb6d`同步106后通过完整质量门。只读preflight a4为
  PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a4`，
  manifest文件SHA-256为`9482e53fc3ada28314c6791cd6806c1fcff2bcd4ee88a969e3c1e6c1af982864`，release
  二进制SHA-256为`e18b5d3843ddceb9e24d6ce291b78e7791d5425747985ec58a6a0cb0da6208cc`。
- 用户授权绑定该HEAD、a4 manifest和固定stage后执行formal attempt 3。Cluster 11、Worker 428、Model 35和
  Instance 127创建成功；Worker为ready，两张DTK设备的稳定UUID正确且均上报`gfx906`。Instance watch完整
  观察到`pending -> scheduled -> initializing -> starting -> running`，poll也观察到从scheduled到running。
  容器已通过不可变Runner、非privileged、host网络、仅DCU0四个设备节点、HYHAL只读挂载、
  `HYGON_VISIBLE_DEVICES=void`、`VLLM_ROCM_USE_SKINNY_GEMM=0`、安全选项和schema 3标签门。
- 随后formal工具把持久manifest顶层当作Workload spec，要求顶层schema 3并从顶层读取backend/GPU/image；
  实际Rust契约和现场JSON均为顶层`ManagedRuntimeManifest` schema 1、嵌套`spec` schema 3。因此结果固定为
  `FAIL/validate_container`，尚未执行Server chat、Worker直连chat、日志和幂等门。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-formal-20261210-a3`，
  manifest文件SHA-256为`bad6d7ef0781d171eff41ff82a7bd3ddf07934e496991b3a5d6a212cca327e5f`。
- 正常cleanup PASS，manifest文件SHA-256为
  `16ea8f3d88bc24abd083623f90c7a7462425640de891b5df9aefc6945190a34b`；watchdog幂等cleanup PASS，
  manifest文件SHA-256为`b411b3e54ed2dbcb2a005d201b2d6c0dbdca729585adefbb9fd7b9332059f915`；独立post-audit
  PASS，manifest文件SHA-256为`16c1f4cf1282bac8aaff08379f6d8f82274e49397bdfc42cf1ffb40d233ce387`。
  授权退休，Server对象、容器、进程、端口、Socket、mount和临时目录归零。
- D420保持Worker格式不变，只让工具分别验证顶层recovery envelope与嵌套workload spec，并增加正确双层结构
  通过、扁平结构拒绝的回归测试。当前停止点为`z100l_managed_manifest_gate_fix_commit_pending`；下一步
  提交、同步、重跑质量门和全新a5只读preflight，formal attempt 4仍需新授权。

### 2026-12-10：Z100L Managed formal attempt 4确认软删除名称不可复用

- D420工具提交`9451d380`和治理提交`cc66f682`同步106后通过完整质量门。只读preflight a5为PASS，证据
  目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a5`，
  manifest文件SHA-256为`bb94abad1bca8c97a0738f53415d4e3311bfadce4e3516290e9e4e3293e345cc`，release
  二进制SHA-256为`07fbfc6ad28716bd16269b12e9963f8285d07c4103f1dbc6d599ede0ecdc7607`。
- 用户授权绑定最终HEAD、a5 manifest和固定stage后执行formal attempt 4。5次SSH稳定采样及远端写入前门
  通过，两张DCU为Normal/0%；首个`POST /v2/clusters`却返回409，说明attempt 3创建后软删除的
  `m8acc5h-z100l-cluster-a3`仍占用名称。流程固定为`FAIL/create_cluster`，本次没有创建Cluster、Worker、
  Model、ModelInstance、容器或DCU负载，也没有进入D420 manifest复验。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-formal-20261210-a4`，
  manifest文件SHA-256为`6e4d10cb667894575c653e578439275a03544ce5e292361ffe60827bbfaa631d`。
- 正常cleanup PASS，manifest文件SHA-256为
  `dc50200aeb27c02d570403223f9ce4940aae464645e1cd657717165bae835273`；watchdog幂等cleanup PASS，
  manifest文件SHA-256为`6f50a2c4202c3fab8090f4ab65760a5a50dc3629fe524314436d85e81cb270c1`；独立post-audit
  PASS，manifest文件SHA-256为`d210d69ba4b3f64ea5c75fe2b9933cb588d60df616fa37cc1463b932f3b158b1`。
  授权退休且全部实验边界零残留。
- D421把成功创建过的正式资源后缀视为永久消费，下一次统一使用从未创建过的a5；不通过删除软删除记录来
  规避Server语义。当前停止点为`z100l_managed_a5_name_change_commit_pending`；下一步提交、同步、重跑
  质量门和全新a6只读preflight，formal attempt 5仍需新授权。

### 2026-12-10：Z100L Managed formal attempt 5通过生命周期但暴露语义乱码

- a5资源名产品提交`0ff0670a`和治理提交`51c9daa3`同步106后通过格式、1项SMI测试、216项Worker单测、
  3项characterization、6项package contract、Clippy、离线workspace check和五段工具self-test。只读
  preflight a6为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a6`，
  manifest文件SHA-256为`8b12569692e245559f107afb7a9d8b84ca46fb48f0a9e084bc18ce0235bf6202`，release
  二进制SHA-256为`e9e52386bacde1c3bc97fba429b463c63eed261f9860c4e2891935a71b741089`。固定Runner
  image ID为`sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2`，两张DCU
  均为Normal/0%。
- 用户对绑定最终HEAD、a6 manifest、仅DCU0及watchdog回滚的完整授权范围直接确认后，一次性授权文件通过
  0600/单链接/HEAD/manifest/stage/nonce门，并在formal证据目录建立后立即退休。attempt 5完成120秒SSH
  稳定窗，创建Cluster 12、Worker 429、Model 36和Instance 128。Worker上报两张稳定UUID的DTK/gfx906；
  watch完整观察`pending -> scheduled -> initializing -> starting -> running`，poll观察scheduled到running。
- 容器`91d1762d7464...`使用固定image ID、host网络、非privileged、仅DCU0的`/dev/kfd`、`/dev/mkfd`、
  `card1`与`renderD128`，模型和HYHAL只读挂载，`HYGON_VISIBLE_DEVICES=void`、
  `VLLM_ROCM_USE_SKINNY_GEMM=0`、`no-new-privileges`及schema 3身份均通过。顶层Managed manifest schema 1
  与嵌套spec schema 3通过D420双层门；容器未重启，三次重复请求保持同一容器ID。
- Server chat、Worker直连chat和三次Server重复chat均返回HTTP 200、单一assistant choice、16个输出token及
  正确模型名，故旧工具把结果写为`PASS/inference`。但固定提示明确要求精确返回`HYGON_OK`，五次正文实际
  都是稳定乱码，且Server首个响应与后四次内容不同。旧`validate_chat`只检查正文非空，故该工具PASS只接受
  生命周期、路由和容器幂等，不接受语义推理正确；M8-ACC.5H尚未最终完成。
- 封存日志确认vLLM识别`Qwen2ForCausalLM`并完整加载0.93 GiB权重，同时记录gfx906无原生bfloat16而强制
  转float16、Triton kernels因缺少`is_hip_gfx1250`导入失败、rocBLASLt找不到gfx906 code object和Python
  3.10遥测线程的`datetime.UTC`异常。前三项是乱码候选根因，当前证据不能区分；遥测线程异常未阻断服务。
- formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-formal-20261210-a5`，manifest
  文件SHA-256为`34d72e2ad3a67172852efb4df2939b6b581f2b4a1875cf18f58ffdd6e5d976a7`。正常cleanup、
  watchdog幂等cleanup和post-audit均为PASS，manifest文件SHA-256依次为
  `7be094b6bd2994a6d47f4acbb6a90c87738b0c36010eafa20a0747242f70d813`、
  `93100258d6e05ba9744110ddaefce08b283ec77891954e933453790af8d9f668`和
  `b4cbc3d8c4ea2e0e4e11bcd55b3bb6130d5c23c640ecbba0dcf553046857c77a`。Server资源ID均为404，
  ModelInstance/ModelFile消失，目标进程、端口、Socket、mount和临时目录归零，主Docker清单未变，固定
  Runner缓存保留，两张DCU恢复Normal/0%/0%。
- D422将响应正文精确匹配`HYGON_OK`纳入既有固定请求的成功门，并增加精确标记通过、空正文、附加文本和
  无关文本拒绝的回归测试。当前停止点为`z100l_managed_semantic_chat_gate_fix_commit_pending`；下一步完成
  本地/106质量门、提交同步及全新只读preflight。formal attempt 6必须取得绑定新HEAD、新manifest和同一
  stage的新一次性明确授权。

### 2026-12-10：Z100L Managed语义响应门通过只读预检

- D422实现和attempt 5记录提交`c260ebdf9f9a45b219cd16ebfe08fe4744f56fc3`已推送并快进同步106。格式、
  1项SMI测试、216项Worker单测、3项characterization、6项package contract、Clippy、离线workspace
  check和五段工具self-test全部PASS；self-test证明只接受去除首尾空白后精确为`HYGON_OK`的响应。
- 只读preflight a7为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a7`，
  manifest文件SHA-256为`77183d570c38738f6df5eade912c5e8509c2a3f57f0db34891292540ac2e3398`，release
  二进制SHA-256为`a1462834969daf41ada80d8a76b8647f82d6a6d5b91f3db713faebcf6e0f4a51`。固定Runner
  image ID和artifact manifest均未改变，两张DCU为Normal/0%/0%，Server、端口、进程、目录和主Docker
  基线门均通过。
- 当前停止点为`z100l_managed_semantic_gate_governance_checkpoint_pending`。本记录提交会产生新HEAD，因此
  a7只作为语义门实现检查点，不用于下一次formal授权。下一步提交并同步本记录，在最终HEAD重跑完整质量门
  和全新a8只读preflight；formal attempt 6仍需用户绑定a8 manifest的新一次性明确授权。

### 2026-12-10：a8预检通过但资源身份漂移，转入BF16语义诊断

- 最终HEAD`5f6a330098e3284afdac22532006c23e9c4e89aa`上的只读preflight a8为PASS。证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-managed-preflight-20261210-a8`，
  manifest文件SHA-256为`ba3f461f7856646df7cdc646ac6994971cb8f96ac67c01c8784e17ce35f8ae49`，release
  二进制SHA-256为`287bfc69e42265cec1ace9ac38f20ccda011a29c070353501e8c32695d2ee902`。证据清单逐文件
  复算通过，镜像、模型、端口、目录、主Docker和两张DCU准备条件均满足。
- 正式授权前发现a8仍使用a5名称，而attempt 5已创建并软删除a5资源。按D421这些名称已经消费，故a8不
  能用于formal attempt 6；D423将下一次Cluster、Worker、Model统一轮换为a6，不删除历史软删除数据。
- 复核旧Runner诊断证据发现`vllm-inference.stdout`的三次确定性文本为
  ` Bleveland'\\Forgot羚 f egg defStyle`，并非有意义模型输出。旧诊断与Managed attempt 5都记录相同
  BF16转FP16、`is_hip_gfx1250`导入失败和rocBLASLt缺少gfx906 code object现象，因此乱码已经存在于
  Runner直接推理，不归因于Rust Server或Worker代理。
- D424把D410-D411的能力结论收窄到硬件执行、模型就绪、HTTP结构和确定性，镜像身份与存储边界继续有效。
  下一诊断保持镜像、模型、DCU0和vLLM参数不变，只增加`VLLM_DCU_BF16=1`，三次chat都必须精确返回
  `HYGON_OK`；使用独立端口23262、容器、目录、stage和证据链，不创建Server资源。
- 当前停止点为`z100l_bf16_semantic_diagnostic_tool_verification_pending`。下一步完成离线自测、提交、同步
  和全新只读preflight；真实Docker/DCU诊断仍须新的明确一次性授权，Managed attempt 6暂不运行。

### 2026-12-10：BF16语义单变量诊断失败并完整恢复

- a6资源名与BF16工具提交`cbd5aca0`、`4995bee8`及治理提交`247f4627`同步106后，完整质量门通过。
  BF16语义preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-bf16-semantic-preflight-20261210-a1`，
  manifest文件SHA-256为`e50ba51034e1950b8099dcd8f85f846fac8ed6f1e563decd45a2fd2426ecff56`。
- 用户确认只使用DCU0、不创建Server资源并由watchdog完整回滚的范围后运行formal a1。无卡元数据、
  Torch/Triton、BF16 RMSNorm及vLLM readiness均通过；RMSNorm最大绝对误差0.015625、最大相对误差
  0.0078125。容器命令在`exec vllm`前导出`VLLM_DCU_BF16=1`和skinny GEMM开关，引擎日志确认dtype为
  `torch.bfloat16`，没有再发生BF16转FP16。
- 首个chat响应为乱码`Polygon oceptar肥亭十条 QDialog出*tzieเก�ackle2iosing`，精确`HYGON_OK`门在
  `vllm-inference`拒绝。formal保持`FAIL/vllm`，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-bf16-semantic-formal-20261210-a1`，
  manifest文件SHA-256为`8f2307690db7fadb97fb389018c86e5d94569e2a80dc574e87e4ef2c3e35a2f0`。
- 自动cleanup后watchdog幂等cleanup与独立post-audit均PASS，manifest文件SHA-256分别为
  `448612696020ff0232406827d034688c2e872275d87dccfb0d3889477d5e9514`和
  `a7125aa97baabbdd593aa1cc48944f9fef8245bd42c74157f40c68c7bba49dd5`。三份清单独立复算通过，授权文件
  已退休；目标进程、23262监听、容器、mount及临时目录归零，主Docker未变，两张DCU恢复Normal/0%。
- 该结果排除默认BF16转FP16是充分根因。Triton仍因缺少`is_hip_gfx1250`导入失败，rocBLASLt仍找不到
  gfx906 code object；但修改计算栈前先提议同镜像、同模型的零设备CPU/FP32参考，以区分模型/tokenizer与
  DCU计算路径。CPU工具只做离线实现，实际容器仍须用户确认方案、最终HEAD preflight和新授权。
- 当前停止点为`z100l_cpu_reference_proposal_pending_review`；Managed attempt 6继续禁止运行。

### 2026-12-11：零设备CPU参考暴露任意标记门禁偏差

- 最终HEAD`0b06c9426311a6e02e94651cab9ae5c41d0e2b7c`重新通过格式、1项SMI测试、216项Worker单测、
  3项characterization、6项package contract、Clippy、离线workspace check和两套工具self-test。CPU参考
  preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-cpu-reference-preflight-20261210-a1`，
  manifest文件SHA-256为`f92425fe0a74ebe456909a3fbe0f08fca391d3ec0d5562032b6a4251053eecaf`。
- 用户确认零设备、无Server资源和watchdog回滚边界后执行formal a1。隔离容器使用`network none`、不映射
  KFD/MKFD/DRM、只读挂载同一Qwen2.5-0.5B模型，并用Transformers 5.19.0和FP32加载全部290个权重分片。
  固定greedy提示没有生成`HYGON_OK`，实际返回`Polygon_OK`，因此formal按冻结语义门记录为
  `FAIL/cpu_reference`；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-cpu-reference-formal-20261210-a1`，
  manifest文件SHA-256为`067bd71511121e7a73c53d2815b572b921e95c39d431efd1ee7d71a035a57c88`。
- 自动清理、watchdog cleanup和独立post-audit均完成；cleanup证据manifest文件SHA-256为
  `0bc871dbe566bb2bf2c9f88b7fe75329300905cc1820de078f528a31b429096b`，post-audit证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-cpu-reference-post-audit-20261211-a1`，
  manifest文件SHA-256为`6b6a7412ebc0b15c646e5323756f1b5939ba32033cf992f9d12a326a3795a568`。四份清单复算
  通过；授权已退休，目标进程、容器和23263监听均无残留。
- D426不把`Polygon_OK`解释为CPU乱码，而是撤销任意`HYGON_OK`作为唯一语义oracle的假设。下一步实现自然
  问题的CPU/FP32、直接Transformers BF16/DCU0和vLLM BF16/DCU0三段差分，冻结文本、token ID和首个分歧
  位置后再决定是否修改Triton或rocBLASLt。当前停止点为
  `z100l_natural_prompt_differential_tooling_pending`；Managed attempt 6仍不运行。
- 产品提交`d38c6a0f`新增独立配置、自然问题探针、三段executor、watchdog、cleanup、post-audit及回归测试。
  CPU阶段无设备映射；直接Transformers和vLLM阶段仅映射DCU0并拒绝DCU1；两项自然问题分别固定答案`4`和
  `Paris`。直接DCU必须与CPU文本及token ID完全一致，vLLM必须与CPU文本一致，前一级失败不得进入后一级。
  本地Python编译、Black、Flake8、计划/语义单测及106五段离线self-test均PASS，未访问海光主机、Docker或
  DCU。当前停止点为`z100l_natural_prompt_differential_final_checkpoint_pending`；下一步提交治理记录、同步
  106并运行新最终HEAD质量门与只读preflight。

### 2026-12-11：自然问题差分将乱码收敛到vLLM路径

- 最终HEAD`4539443826ac7c03cc19c3d3b4f6a6cc36c3eb9e`通过216项Worker单测、3项characterization、
  6项package contract、格式、Clippy、离线workspace check和两套工具self-test。只读preflight a1为PASS，
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-natural-differential-preflight-20261211-a1`，
  manifest文件SHA-256为`49e3279da86fb02410c8c815658b00293da2acf9faa0b43c954541d95d9450c1`。
- 用户确认CPU零设备、DCU阶段只映射DCU0、无Server资源及watchdog回滚后执行formal a1。CPU/FP32输出
  `4`/`Paris`，token ID为`[19,151645]`/`[59604,151645]`；直接Transformers BF16/DCU0输出、token ID和
  结束token逐项相同，可见设备数为1。两段均PASS。
- vLLM BF16/DCU0完成加载和health，但两题分别返回以`4`和`Paris`开头、后续为混合语言乱码的16-token文本。
  实际JSON在判定前写入`natural-vllm-record.json`，formal固定为`FAIL/vllm`；证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-natural-differential-formal-20261211-a1`，
  manifest文件SHA-256为`8ee8a5bac964680fb62307d2be3ec6dcc43af214506ee8c9ff8de96c9a29ead9`。
- watchdog cleanup与独立post-audit均PASS，manifest文件SHA-256分别为
  `c10ee03b04df78ae894bead72d9a4939d2212e4d2b22d633772af41213886cb2`和
  `61642541b76c5a7dc5ffd44d91a5c4ad3d143bfc5829e549411f7628a51061c6`。四份清单复算通过，授权退休，
  进程/容器为0，23264端口空闲，两张DCU恢复0%/Normal，主Docker未变。
- 只读源码复核确认固定commit`ea1623ed`在gfx906上优先TRITON_ATTN，并提供仅替换unified-attention的
  `VLLM_GFX906_ATTN_EAGER_FALLBACK=1`。下一步实现同镜像、BF16、DCU0和自然问题的vLLM-only单变量工具；
  不先切换会同时改变KV cache布局的ROCM_ATTN。当前停止点为
  `z100l_eager_attention_fallback_tooling_pending`；Managed attempt 6继续禁止运行。
- 产品提交`56906a71`新增独立eager-attention配置和完整执行/恢复包装。计划、自测与配置差分证明镜像、模型、
  dtype、DCU0、自然问题和vLLM参数不变，唯一新增变量为`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`；106五段离线
  self-test为PASS，未启动Docker或访问DCU。当前停止点为`z100l_eager_attention_final_checkpoint_pending`；
  下一步提交本记录、同步106、运行新最终HEAD完整质量门及只读preflight，formal仍须新授权。

### 2026-12-11：eager-attention单变量命中gfx906 unified-attention路径

- 最终HEAD`e827b9873cbf33714f0bda6233ac8b0465267ff2`通过格式、Clippy、离线workspace check、216项Worker
  单测、3项characterization、6项package contract以及两套M8工具self-test。只读preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-eager-attention-preflight-20261211-a1`，
  manifest文件SHA-256为`554ba4c66b7c9fdd5a920f8d0d3d19eb27a1ad79116f0ef53762b0d087ca9ce6`。
- 用户确认单DCU0、无Server资源、唯一vLLM容器和watchdog回滚后执行formal a1。相对D427失败基线，唯一新增
  环境变量为`VLLM_GFX906_ATTN_EAGER_FALLBACK=1`；vLLM health为200，模型列表只含冻结served name。
  `What is 2 + 2?`精确返回`4`，法国首都问题精确返回`Paris`，没有附加token或乱码。formal结果为
  `PASS/none/window_entered=true`，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-eager-attention-formal-20261211-a1`，
  manifest文件SHA-256为`7c6be99af17760dc9304e1a647319d2f83943f1365b82a0e9dd4d7e9f983c5a9`。
- 执行器自动清理完成，一次性授权文件已删除。独立post-audit为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-eager-attention-post-audit-20261211-a1`，
  manifest文件SHA-256为`8926588f380cefeaf103446985c8e5ee14a89d861365d1286161cdec05d63753`；目标容器、隔离
  daemon、进程、23265端口、mount与临时目录归零，主Docker和两张DCU恢复preflight基线。
- 该A/B结果证明gfx906 Triton unified-attention是冻结栈出现语义分歧的必要条件，模型、tokenizer、基础
  Transformers BF16和其余保持不变的vLLM路径能够生成正确短答案。eager fallback仍只作诊断旁路，尚未验证
  长上下文、连续解码、并发、吞吐和显存，不直接注入Rust Worker生产路径。当前停止点为
  `z100l_unified_attention_fix_design_pending`；在确定修复或受限fallback验收方案前，Managed attempt 6继续禁止。

### 2026-12-11：冻结真实Qwen形状的attention kernel差分

- 只读源码审计确认当前候选Triton已经包含历史gfx906 VEGA/CDNA分类与DPP reduction修订；活动镜像实际从
  `/opt/triton-gfx906`加载该构建，不存在旧Triton或持久JIT cache混用。当前专项测试没有覆盖Qwen2.5-0.5B的
  `14 Q heads / 2 KV heads / head_dim 64 / GQA 7`因果prefill/decode，因此不重复应用旧补丁。
- D429冻结18个model-free case：BF16/FP16各一个43-token prefill，以及四个decode KV长度分别使用默认和单
  segment；每个case运行3次并记录有限性、误差、首错位置、错位数和输出哈希。单case由子进程隔离，kernel
  错误或超时保留为诊断结果；容器本身仍为network none、无模型挂载、无Server资源且只映射DCU0。
- 产品提交`dd3e1e75cb335b637eb460340fb3a3fc66dbcf3c`新增完整工具与回归自测。106同步后通过格式、216项Worker
  单测、3项characterization、6项package contract、Clippy、离线workspace check和两套M8 self-test；未启动
  Docker或访问DCU。当前停止点为`z100l_attention_kernel_preflight_pending`，下一步在治理最终HEAD重跑完整
  质量门和只读preflight；formal仍须新授权，Worker fallback注入与Managed attempt 6继续禁止。
- 治理HEAD`195b08d15ec199a916ecf9d5b0ee9efd7888dc43`在106重新通过相同完整质量门。只读preflight a1为
  PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-attention-kernel-preflight-20261211-a1`，
  manifest文件SHA-256为`eaa99c6ba3294011c5a293dd97de2bac11c572d50d478a5a79a30cfb8c3ed7bd`；没有启动
  Docker、容器或kernel。为记录该解锁检查点而产生的下一治理提交会改变HEAD，因此a1只保留为有效环境证据，
  不得签发formal授权；必须在新最终HEAD重跑a2。

### 2026-12-11：attention kernel差分定位decode分段物理步长

- 最终HEAD`9b90822698bb299144e4bd3174cc7fc3e232d161`重新通过216项Worker单测、3项characterization、
  6项package contract、格式、Clippy、离线workspace check和两套M8 self-test。只读preflight a2为PASS，
  证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-attention-kernel-preflight-20261211-a2`，
  manifest文件SHA-256为`a5dfce98a546733b1f21c0bb092bd57fd34f33bb3747920d49b70076cc365b28`。
- 用户明确授权后，watchdog只启动隔离dockerd和唯一model-free容器；容器为`network none`、非privileged，
  只映射DCU0四个设备节点，不挂载模型，不创建Server资源。18个case全部完成，三次重复均确定性，所有输出
  NaN/Inf均为0；因此formal工作流为有效`PASS`。正式证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-attention-kernel-formal-20261211-a1`，
  manifest文件SHA-256为`e80a10ab11b0df621c4790f23188e68ccf64cb9bfbf35f205cce061416f39a0e`。
- 数值矩阵为11项通过、7项不匹配。BF16 43-token prefill通过；FP16 prefill只有1个元素超过冻结容差，
  最大绝对误差0.001953125。decode在KV 44/128/512上，BF16与FP16的默认多segment共6项大面积不匹配，
  首错都为`[0,1,0]`；相同输入强制单segment后全部通过。KV 2048的默认与单segment在两种dtype下都通过。
  该模式排除随机不稳定和BF16专属lowering，把主因限定到短上下文decode的分段工作区寻址。
- 固定源码`triton_unified_attention.py`的只读审计确认：工作区第三维容量为256，短上下文活动segment为16；
  `kernel_unified_attention_3d`用活动`NUM_SEGMENTS_PER_SEQ`计算writer物理偏移，而`reduce_segments`按
  `segm_output.shape[2]`即容量256读取。head 0的基址偶然相同，head 1开始错位，解释了统一首错；KV 2048时
  活动segment恰为256，writer与reader步长重新一致。`kernel_unified_attention_3d_mq2`存在同类写法，须同步
  修正，但其他producer在修改前继续单独审计。
- 独立post-audit为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-attention-kernel-post-audit-20261211-a1`，
  manifest文件SHA-256为`2f8d32bbea7b510438c5ecb211c5f9824b2463bce1cfcd8d5797483de5ac3f2d`；授权文件已退休，
  临时目录、容器、daemon、进程、mount均归零，主Docker未变，两张DCU恢复基线。
- 当前停止点为`z100l_attention_segment_stride_fix_implementation_pending`。下一步只实现受哈希保护的最小
  vLLM源码overlay、离线正反回归和构建计划；不得向Rust Worker注入eager fallback，不得直接重跑Managed
  attempt 6。新的DCU正式差分仍须最终HEAD只读preflight和新的一次性授权。

### 2026-12-11：实现三哈希绑定的attention segment stride overlay

- 产品提交`7f1dad8d`实现两个3D writer的物理`SEG_STRIDE`参数与六组工作区偏移替换，并在标准3D和mq2
  两个launch点传入缓冲区真实第三维。`NUM_SEGMENTS_PER_SEQ`继续只控制活动segment；reducer、segment策略、
  Rust Worker环境和eager fallback均未修改。后续提交`17764d90`、`51a141d9`和`de830e28`只修正overlay文本
  规范、测试位置与GNU patch对上游尾随空格的兼容性，不改变应用后源码SHA-256。
- overlay三重身份固定为：原始目标文件`a0ab1ecf6128b9091f6c1c7cf650758093bc6ed597bf6238d760f4a16bf5758a`，
  overlay `5b968f4cc3caf025a4d6b1656f9d6fe17fbb74357c7dd9c2c21ba71048c109a5`，应用后目标文件
  `8e58fb53faecc16716c13d73f8982337304eb07fffecd113cec2ce438374dfe0`。构建计划把新源码作为后置薄层，
  镜像标签改为`gpustack/z100l-vllm:gfx906-ea1623ed-segstride1`，不会重新编译既有重型扩展。
- 离线地址回归覆盖`active=16/capacity=256`时旧writer与reducer从非零token/head开始错位、新公式一致，
  `active=capacity=256`行为不变，以及mq2两行都按相同物理容量跨行。overlay明确不修改`reduce_segments`，
  自测同时要求两个writer参数和两个launch实参完整存在。
- Hygon节点上的GNU patch 2.7.6在固定源码的临时副本以`--fuzz=0`完成dry-run和真实应用，应用后哈希精确
  等于冻结值；原始源码HEAD仍为`ea1623ed98d4b08d25b0154c54e5d81e3a126cdc`、目标文件哈希未变、工作树
  clean。验证临时文件、reject和临时目录均已删除。
- 106在最终实现提交上通过源码构建工具7/7自测、既有Z100L诊断工具5/5自测、Python compileall和
  `git diff --check`；本机Black、Flake8和overlay身份/范围检查通过。`uv run pre-commit`因Windows执行环境
  返回“不受信任的装入点”而未启动，随后使用可用的独立格式/静态门完成校验；106没有安装Black和ShellCheck，
  因此没有把缺少工具误写为代码失败。
- 当前停止点为`z100l_attention_overlay_tooling_ready_final_preflight_pending`。本阶段没有启动Docker、构建
  镜像、访问DCU或创建Server资源。下一步须先提交本治理检查点并在新的最终HEAD运行只读source-build
  preflight；离线薄层构建仍需要单独的一次性授权，18项DCU差分和Managed attempt 6均继续禁止。

### 2026-12-11：纠正segment stride overlay的NumPy1父链

- 治理HEAD`2430eaadc797124fb925482fc1682b28609382d5`的只读source-build preflight a1在
  `remote_host`失败关闭：Hygon `/data`可用空间为99,739,664,384字节，低于旧全量源码构建固定的
  120,000,000,000字节门。证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-attention-segstride-source-build-preflight-20261211-a1`，
  manifest文件SHA-256为`72a7fbdf6aeaf09f98f9dda2780d7ac664a0eccbdf93ea211d1c497ebd749b51`。
  该次没有启动Docker、构建镜像、访问DCU或修改Server；全部证据文件清单复核通过。
- 失败后的漂移审计发现更重要的父链错误：D431把Overlay接到原始源码Runner
  `gfx906-ea1623ed`，因此候选不会继承已验收`numpy1`镜像的NumPy 1.26.4、OpenCV 4.11.0.86和
  CuPy清理。降低120 GB门会构建一个重新暴露NumPy ABI问题的错误候选。a1及旧标签
  `gfx906-ea1623ed-segstride1`因此标记为失效方案的`STOP`证据，不重试、不授权，也不删除。
- 产品提交`24f971c351c57f571644953454a6f1756deb0885`精确恢复原始源码构建工具到Overlay引入前的内容，
  并把相同三哈希Overlay迁到NumPy1兼容链末尾。新候选标签为
  `gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`；它使用独立远端目录、运行目录、owner label、
  审计容器和授权stage。构建上下文仍先在临时副本执行GNU patch `--fuzz=0`，Dockerfile只在NumPy1
  ABI审计之后替换目标文件，并在镜像内、制品提取和post-audit再次验证哈希。
- 本机Black、Flake8、compileall、生成计划契约和`git diff --check`均通过。106同步该提交后，原始源码
  构建自测6/6、新NumPy1+Overlay自测6/6、既有Z100L诊断自测5/5、compileall和工作树审计全部PASS。
  当前停止点为`z100l_numpy1_attention_overlay_tooling_ready_final_preflight_pending`。下一步只允许在包含本
  治理记录的新最终HEAD运行只读compat preflight；零设备构建仍须独立的一次性授权，DCU差分和Managed
  attempt 6继续禁止。

### 2026-12-11：NumPy1 segment stride候选完成零设备构建

- 最终HEAD`23372e52a4f1c5533cd1b3be0ce5dea78e8cbedb`在106重新通过源码构建6/6、NumPy1+Overlay
  6/6、既有Z100L诊断5/5、compileall和工作树门。只读compat preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-attention-overlay-preflight-20261211-a1`，
  manifest文件SHA-256为`0adfd790c50a35f946b7800cb5dcf9c870122790d53eaae32b1451279fdd5398`。
  固定源码、原目标文件、历史基础镜像、两枚wheel、共享隔离缓存、GNU patch、99,739,664,384字节可用
  空间、零设备和主Docker基线全部通过；预检没有启动daemon、容器或DCU任务。
- 用户明确授权后，formal a1绑定上述HEAD和manifest并消费模式`600`的一次性授权文件。独立watchdog以
  3900秒延迟武装；主流程在时限内完成后立即取消，watchdog没有触发。正式证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-numpy1-attention-overlay-build-20261211-a1`，
  manifest文件SHA-256为`168bbf5b0d58b6ce739d1d4709369d2de65faa029a9e703236b6d2f626ca06cf`，
  结果为`PASS`且`failed_step=none`。
- 新候选标签为`gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`，镜像ID为
  `sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`，平台linux/amd64，
  展开大小87,540,465,213字节。镜像label同时绑定基础镜像ID、固定源码commit和overlay SHA-256。
- 零设备审计确认NumPy 1.26.4、OpenCV 4.11.0.86、Torch 2.11.0、Triton 3.6.0、vLLM分发版
  0.1.3+dtk2604以及Torch/NumPy往返；`cupy-cuda12x==14.0.1`被精确移除。完整`pip check`从基础
  19项变为候选17项，只消除D405冻结的两条NumPy 2.2.6旧冲突。
- Overlay原文件、补丁和应用后文件SHA-256分别为`a0ab1ecf...5758a`、`5b968f4c...109a5`和
  `8e58fb53...dfe0`；构建时、镜像内审计、制品提取和独立post-audit均匹配。受保护artifact位于
  `/data/gpustack-rust-worker/z100l-numpy1-attention-overlay/build`，约1,000,711字节，清单中全部文件
  复核通过。
- 正式audit容器为非privileged、`network=none`、设备列表空、DeviceRequests为空，只挂载artifact目录。
  cleanup和post-audit均PASS；隔离daemon、容器、进程、mount、运行目录和临时目录归零，主Docker前后
  恒等，可用空间为99,449,548,800字节。该结果只达到`ready_for_review`，尚未证明真实DCU kernel修复。
  当前停止点为`z100l_numpy1_attention_overlay_build_ready_for_review`；用户接受后才允许为新镜像重绑定
  同一18项DCU0矩阵工具并执行新的只读preflight，正式DCU运行仍须独立授权，Managed attempt 6继续禁止。

### 2026-12-11：接受Overlay候选并重绑定18项kernel矩阵

- 用户确认零设备构建结果没有问题，D433将精确镜像ID、标签、展开大小和artifact manifest固定为真实DCU
  差分候选。接受范围不包含DCU kernel、自然问题语义或Managed结果。
- 产品提交`92a19366abf494f6fd923454f74046b0d36a4bae`新增`AttentionKernelOverlayConfig`及独立的
  preflight、executor、watchdog、cleanup和post-audit入口。旧`AttentionKernelConfig`、旧镜像和旧入口保持
  不变；公共工具改为显式config dispatch，默认历史入口仍创建旧配置。
- 新配置只替换候选镜像、artifact、容器前缀、owner label、端口、远端目录和stage。它继续复用同一
  `attention_kernel_probe.py`：BF16/FP16各一个43-token prefill，以及KV 44/128/512/2048的默认与单segment
  decode，共18项；Q heads 14、KV heads 2、head size 64、seed 20261211、三次重复和冻结容差均未变化。
  计划继续为`network=none`、无模型挂载、无Server资源，只在正式窗口映射DCU0四个设备节点并要求DCU1
  全程空闲。
- 本机Black、Flake8、compileall、计划契约和`git diff --check`通过。106同步后完整Z100L自测5/5、
  compileall、18项计划身份和工作树审计全部PASS；没有访问Hygon、启动容器或占用DCU。
- 当前停止点为`z100l_segstride1_attention_kernel_tooling_ready_final_preflight_pending`。下一步只允许提交本
  治理检查点，在新最终HEAD重跑相同无设备门并执行只读preflight；preflight通过后停止等待DCU0 formal
  的新一次性授权，Managed attempt 6继续禁止。

### 2026-12-11：Overlay kernel formal因Unix socket路径过长而非评分退出

- 最终HEAD`35d94d66ed57308b498b91488f242547bc5310b2`上的只读preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-preflight-20261211-a1`，
  manifest文件SHA-256为`4db5160bacc685a91d34ec2c3176d1bfdb9f64ac62192e82b49c663ad46621f0`。
  用户随后明确授权只映射DCU0、无模型、无网络、无Server资源的18项formal。
- formal a1在`start_docker`阶段失败关闭。隔离dockerd把长`remote_run_root`继续扩展为
  `docker-exec/containerd/containerd-debug.sock`，超过Linux Unix-domain socket的104字节限制；containerd
  在任何容器或kernel case启动前退出。因此本次没有产生18项数值结果，不能计为修复通过或失败，只是
  `non-scoring infrastructure failure`。formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-formal-20261211-a1`，
  manifest文件SHA-256为`09190632c353cb936b029efe2e4093dc6e998ae926c00c4bd88e74d48303e4da`。
- watchdog cleanup因失效socket存在而执行`docker info`失败，结果为FAIL；其证据manifest文件SHA-256为
  `5fad000e4bc0e5c6ce886926d3e9adcb2aa88d4c818c4082e390205e11cf3cee`。只读审计确认目标容器、dockerd、
  containerd、进程和mount均为0，仅剩本阶段的两个精确临时目录及失效socket。验证规范路径、零进程和零mount
  后只删除这两个实验专用目录；镜像缓存、主Docker、DCU1和Server均未修改。
- 独立post-audit为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-post-audit-20261211-a1`，
  manifest文件SHA-256为`6bce78fb33a94e6d6b3bd9c0d2cd02cae1a26b119f9191511d45b769af5b75bd`。
  两张DCU均回到0%且只有2 MiB基础占用，实验目录、进程、mount和容器归零，主Docker与preflight基线一致。
- 提交`16e4de62`把Overlay阶段运行根缩短为`/run/gs-z1-ak-s1`，并让cleanup仅在daemon可响应时枚举容器；
  失效socket被明确记录后继续执行受路径、所有权、进程和mount约束的目录清理。提交`edd5c269`修正对应的
  生成脚本回归断言。新增自测同时约束containerd debug socket编码长度小于104字节。
- 106在`edd5c2691c72f182fa0ff0866321d8e5a7f13d0b`上通过Python compileall、全部Shell语法和Z100L工具
  5/5 self-test；本机`git diff --check`、compileall和Overlay plan JSON门通过。修复没有改变镜像、artifact、
  probe、18项case、seed、容差、三次重复或设备映射。
- 当前停止点为`z100l_segstride1_attention_kernel_repaired_final_preflight_pending`。旧preflight、授权和formal
  均不得复用；下一步只能在包含本记录的新最终HEAD重新执行只读preflight。通过后仍须用户给出新的DCU0
  formal授权，Managed attempt 6继续禁止。

### 2026-12-11：Overlay矩阵消除全部decode错位，但严格formal尚未验收

- 最终HEAD`3e86aa14deccf7b06703ce79c9777e9cd68f03b9`在106通过compileall、全部Shell语法、Z100L
  5/5 self-test和干净工作树门。只读preflight a2为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-preflight-20261211-a2`，
  manifest文件SHA-256为`8374bac4d0751ec5b50a979f5201e32644a5709a1b141410ab5a03438721ad03`；
  14项清单全部复算通过，两张DCU均为空闲，镜像、artifact、模型清单和新短运行根满足门禁。
- 用户重新授权后，formal a2成功越过`start_docker`并完成18/18项，每项3次输出确定，所有NaN/Inf均为0，
  error case为0。唯一容器为非privileged、`network=none`、无DeviceRequests，只映射DCU0的KFD、MKFD、
  `card1`和`renderD128`，不挂载模型，不创建Server资源；DCU1未映射。
- 数值分类为17项通过、1项不匹配。BF16 prefill通过；KV 44/128/512/2048下BF16和FP16的默认segment与
  单segment共16个decode case全部满足原冻结容差，证明D430定位的物理stride错位已经被Overlay消除。
  唯一不匹配仍是旧矩阵已经观察到的`prefill-float16-2d`：三次均只有索引`[2,6,13]`的一个元素越界，
  最大绝对误差`0.001953125`，而冻结FP16门为`atol=rtol=0.001`。不得在看到结果后放宽容差。
- formal执行器和自动cleanup为PASS，授权文件已退休。正式证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-formal-20261211-a2`，
  manifest文件SHA-256为`6f1a81fe4efc27cf542898444db8a7b5bc54dff89048f7307ab68880d8ef656b`；
  47项清单全部独立复算通过。
- 独立post-audit的实验专用恢复项通过：data/run root、目标进程、mount和容器均归零，两张DCU恢复
  `0% / Normal`。但整体结果为FAIL，因为formal窗口内主Docker被并发新增一个已退出的
  `/gpustack-worker`容器和两个GPUStack v2.2.2/v2.2.3镜像，违反“主Docker集合前后恒等”冻结门。该容器
  ID为`df179741...f74e89`，创建于16:50:54，使用官方v2.2.3镜像且设备列表为空；主Docker事件明确记录
  create/start。实验使用独立`/run/gs-z1-ak-s1/docker.sock`，不会创建这些对象；本项目没有停止或删除它们。
- post-audit证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-post-audit-20261211-a2`，
  manifest文件SHA-256为`e617bdaea3b22303d11425c6e8ade7e9728a16980f34e5a958dd129ce1025a57`；
  8项清单复算通过。该外部漂移不改写18项数值观察，但阻止把整个formal标记为accepted。
- 当前停止点为`z100l_segstride1_attention_kernel_result_ready_for_review_with_external_drift`。下一步须共同
  决定是否接受“decode stride修复成立”并把FP16 prefill作为独立精度问题，或坚持18/18后先分析prefill；
  任何重跑、容差修改、自然问题语义门和Managed attempt 6均未获授权。

### 2026-12-11：接受Segment-stride decode修复并恢复主Docker基线

- 用户确认formal期间新增的主Docker容器和两个镜像由其主动下载，不属于本实验影响，明确同意删除并接受本阶段
  验收通过。删除前再次验证唯一容器ID、名称`/gpustack-worker`、`exited`状态、v2.2.3镜像ID、空设备列表，
  并确认两个镜像没有运行容器使用、v2.2.2无任何容器引用、v2.2.3只被该唯一容器引用。
- 清理没有使用`--force`，按精确ID删除一个容器和两个镜像，随后确认三者均不存在，主Docker容器/镜像快照
  与preflight a2逐字节一致。受保护证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-external-main-docker-cleanup-20261211-a2`，
  manifest文件SHA-256为`ffcf404d96937e0236ca6892928e095ca6ca630041356ebb37388ab932b63272`；
  4项清单全部复算通过。
- 原post-audit FAIL证据保持不可变。新增reconciled post-audit为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-attention-kernel-post-audit-20261211-a2-reconciled`，
  manifest文件SHA-256为`21f82a0acc9302a2514da21c90806f396bdabcf61f5d7686cfec0c535c46f9d0`；
  7项清单复算通过。主Docker恢复preflight身份，实验运行根、进程、端口、mount和容器归零，两张DCU为
  `0% / Normal`，固定候选镜像缓存保持完整。
- D436按用户裁决接受Segment-stride decode修复：目标16个decode case全部通过且消除了D430定位的布局错位；
  `prefill-float16-2d`的单元素轻微越界属于未修改2D路径的独立精度问题，不否定本次decode修复，但仍保留
  真实17/18结果和原始容差，不宣称18/18通过。
- 当前状态为`z100l_segstride1_attention_decode_fix_accepted`。下一项允许工作是设计并执行新镜像的自然问题
  语义复核；FP16 2D prefill可作为独立诊断并行规划。自然语义真实DCU执行仍须最终HEAD只读preflight和新的
  一次性授权，Managed attempt 6仍不得直接运行。

### 2026-12-11：实现修复镜像的自然语义验收门

- D437将新门限定为vLLM HTTP自然语义复核。CPU/FP32和直接Transformers BF16/DCU0已经在D427通过，
  本轮不重复；复用同一`natural_prompt_probe.py`，两题仍须精确得到`4`和`Paris`。
- 提交`187171ce6952778ed3f19c172cdb4d79c1cdfea5`新增`SegmentStrideSemanticConfig`和独立的preflight、
  executor、watchdog、cleanup、post-audit入口。它固定修复镜像ID`sha256:6753bb55...0df0`、artifact清单、
  Qwen2.5-0.5B模型、BF16、DCU0、端口23268和短运行根`/run/gs-z1-nat-s1`。
- 计划环境只有`VLLM_DCU_BF16=1`和`VLLM_ROCM_USE_SKINNY_GEMM=0`，确认不存在
  `VLLM_GFX906_ATTN_EAGER_FALLBACK`。容器计划为非privileged，只读挂载模型，只映射DCU0的KFD、MKFD、
  `card1`和`renderD128`；不映射DCU1，不创建Server资源。
- 既有eager诊断执行函数改为显式接收配置和证据身份；旧入口仍固定输出`eager-attention-result.json`、
  `eager_attention_status`和`eager_attention_vllm`失败步骤，历史诊断契约没有改变。
- 本机compileall、Black、Flake8、计划JSON、self-test中的纯Python契约和`git diff --check`通过。106同步后
  compileall、全部Shell语法、Z100L 5/5 self-test、计划JSON和干净工作树均PASS。所有操作均为无设备检查，
  没有连接Hygon、启动daemon或容器、访问DCU或修改Server资源。
- 当前停止点为`z100l_segstride1_natural_semantic_tooling_ready_final_preflight_pending`。下一步提交本记录后，
  在新最终HEAD复跑无设备门并运行只读preflight；通过后必须停止等待用户新授权，不能直接启动模型容器，
  Managed attempt 6继续禁止。

### 2026-12-11：修复镜像通过两项自然语义formal

- 最终HEAD`21abc293dfaef3d48e3e1893ccb25b3bbc53d989`在106通过compileall、全部Shell语法、Z100L
  5/5 self-test、最终plan身份和干净工作树门。只读preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-natural-semantic-preflight-20261211-a1`，
  manifest文件SHA-256为`2aa1563ad064b0235d73985c3d86c68ba46f73cb496505fd116aa416f614d7d5`；
  14项清单全部独立复算通过。两张Z100L均为`0% / Normal`，目标容器、进程和端口为0。
- 用户确认上一条完整授权范围后，一次性授权绑定最终HEAD、preflight manifest和自然语义stage。formal a1状态为
  PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-natural-semantic-formal-20261211-a1`，
  manifest文件SHA-256为`29f6bc00e3eaf40a46825a0df6359a8edf4756c75add0c33106ef8353fcca64e`；
  54项清单全部复算通过，授权文件已经退役，watchdog补救清理没有触发。
- vLLM模型列表包含`z100l-segstride1-natural-qwen25-05b`。两项真实HTTP响应分别为`4`和`Paris`，与冻结
  预期逐字一致。实际容器镜像ID为`sha256:6753bb55...0df0`，启动命令导出
  `VLLM_DCU_BF16=1 VLLM_ROCM_USE_SKINNY_GEMM=0`，没有`VLLM_GFX906_ATTN_EAGER_FALLBACK`。
  命令中的`--enforce-eager`是vLLM执行模式参数，不启用attention eager fallback。
- 容器为非privileged、host网络、DeviceRequests为空，只映射`/dev/kfd`、`/dev/mkfd`、`card1`和
  `renderD128`；模型、探针和hyhal挂载均为只读。运行期间DCU0显存51%，DCU1显存和利用率均为0%。
- 自动cleanup返回`remote_trees_removed=true`。独立post-audit为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/z100l-segstride1-natural-semantic-post-audit-20261211-a1`，
  manifest文件SHA-256为`557b1ed298f5d9e6e20471de8a81c7ee066daf21486aa2c9ba3b7bf00ee939e1`；
  7项清单复算通过。两张DCU恢复`0% / Normal`，实验运行时归零，主Docker前后恒等。
- 当前状态为`z100l_segstride1_natural_semantic_result_ready_for_review`。D438不提前代替用户接受结果，
  也不授权Managed attempt 6、Runner自动选择、多DCU或Server资源操作。

### 2026-12-11：接受Z100L修复镜像自然语义门

- 用户审阅D438后确认没有问题，D439将自然语义结果从`ready_for_review`更新为`accepted`。
- 接受结论为：固定Segment-stride镜像在Qwen2.5-0.5B、BF16和仅DCU0条件下，不启用attention eager
  fallback即可经vLLM HTTP精确返回`4`和`Paris`，且自动cleanup、授权退役和独立post-audit完整通过。
- 本次接受不推广到Rust Worker Managed生命周期、Runner自动选择、镜像分发、多DCU或其他海光架构。
  formal授权已经消费，不能复用。
- 当前停止点为`z100l_segstride1_natural_semantic_accepted`。下一步先讨论Managed attempt 6与Runner自动选择
  的阶段边界和顺序；未形成新设计、最终HEAD、preflight及授权前，不启动任何新Worker或DCU负载。

### 2026-12-11：实现Z100L修复镜像Managed attempt 6离线工具

- 用户接受先验证显式不可变镜像的Managed完整生命周期，再单独实现Runner自动选择。D440冻结唯一候选为
  `gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1`及镜像ID
  `sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0`，a6资源名继续使用，自动
  catalog选择、镜像分发、多DCU和其他海光型号均不进入本门。
- 产品实现提交`d06ba034b61ac9f48d7f61bdc2582d2942de3220`让Hygon注入器对实时`gfx906`设备同时加入
  `VLLM_DCU_BF16=1`和`VLLM_ROCM_USE_SKINNY_GEMM=0`；其他DTK架构不继承。formal容器门还明确拒绝
  `VLLM_GFX906_ATTN_EAGER_FALLBACK`，所以Managed不会用D428诊断旁路替代修复kernel。
- formal工具把旧`HYGON_OK`门替换为D437-D439已经验真的算术题和法国首都题。Server路由与Worker直连
  都要求精确答案`4`和`Paris`；Server路径随后重复三轮，并检查同一容器ID和零重启。Runner镜像、展开
  大小、artifact路径与manifest SHA-256均切换到D433接受值，短运行根为`/run/gs-z1-mgd-a6`。
- 本机Python compileall、Black、Flake8和`git diff --check`均PASS。提交通过4,166字节增量bundle同步106，
  bundle SHA-256为`419786a1418c54f12a624ad43fb91a3006d203422c3b5ea49c63e71365398b8c`；106校验父提交、
  bundle及目标HEAD后快进，临时bundle在两端精确删除。
- 106离线质量门全部PASS：`cargo fmt --all -- --check`；Hygon定向9/9；`gpustack-worker` 216项单元测试、
  3项characterization和6项package contract全部通过；locked/offline workspace check、全目标Clippy
  `-D warnings`、Python compileall、全部Shell语法及五段Managed工具self-test通过。最终HEAD与origin跟踪
  引用一致，无跟踪文件漂移。
- 本阶段没有连接海光、访问DCU、创建Server资源、启动Worker、隔离daemon或模型容器。当前停止点为
  `z100l_segstride1_managed_attempt6_tooling_ready_final_preflight_pending`。下一许可动作是提交并同步本治理
  检查点，在新的最终HEAD复跑离线门并使用全新目录执行只读preflight；preflight通过后必须停止，formal
  仍须用户按最终HEAD、manifest和`M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-window`单独授权。

### 2026-12-11：Z100L Managed attempt 6首次只读preflight通过

- 治理提交`3a0ee6acba0cfc7bf61fc1c2f897bdc2d4e92eb2`同步106后再次通过`cargo fmt`、Worker
  216+3+6项测试、locked/offline workspace check、全目标Clippy `-D warnings`、Python/Shell语法和
  Managed五段self-test，远端工作树保持干净。
- 只读preflight a1为PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-segstride1-managed-preflight-20261211-a1`，
  manifest文件SHA-256为`3ecc89858f67c3cff78a8331ed171006975962e92b238a336de82acd5a1c5639`。结果文件绑定
  stage `M8-ACC.5H-Z100L-numpy1-segstride1-managed-read-only-preflight`和正确40位HEAD，失败步骤为none。
- preflight构建的release Worker SHA-256为
  `4cc8c6476290a0e238b3d88b18e42256a9ad1fc90786102933eb89e39d922459`，嵌入Git commit为
  `3a0ee6acba0c`。正式Server health为200，Hygon主机为`openeuler-dcu`，冻结Runner身份、artifact、模型、
  端口、隔离目录、主Docker基线和设备空闲门均通过。
- a1实际包含55个证据文件且全部为0600，54条manifest记录覆盖除manifest自身外的全部文件。早先根据截断
  终端列表记录的46项计数已纠正；独立调用`support.verify_manifest`复算清单通过，封存哈希和PASS状态不变。
  证据目录不存在token、key或authorization命名的文件；preflight已关闭临时SSH master和反向Socket。该过程
  没有创建Server资源、启动Worker/隔离daemon/模型容器或运行DCU负载。
- 本记录会改变Git HEAD，因此a1保留为`PASS/non-authorizing checkpoint`，不得直接生成formal授权。当前停止点
  为`z100l_segstride1_managed_attempt6_final_authorization_preflight_pending`；下一许可动作是提交并同步本记录，
  在新最终HEAD复跑离线门并以全新a2目录执行只读preflight，a2通过后停止等待用户授权。

### 2026-12-12：Z100L Managed attempt 6正式通过并进入审阅

- 最终授权HEAD为`bdfd913a1ce4f367251a837b1cf3cc3ecd7d5522`。106再次通过`cargo fmt`、Worker
  216+3+6项测试、locked/offline workspace check、全目标Clippy、Python/Shell语法和Managed五段self-test。
- a2只读preflight PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-segstride1-managed-preflight-20261212-a2`，
  manifest文件SHA-256为`30d9a47fd5101af42e6425ab433313572a0d585af0bc4927712fce9338900fff`；release
  Worker SHA-256为`57083273f0dc20a3ce562953a46af4a09348fdd4d2465de576d2a2d53bf9b9aa`。55个证据
  文件均为0600，54条manifest完整覆盖除manifest自身外的所有文件，独立复算通过。
- 用户确认正式范围后创建0600单链接一次性授权，精确绑定HEAD、a2 manifest和segment-stride stage。watchdog
  退出0，创建Cluster 13、Worker 430、Model 37和Instance 129。事件链为
  `pending/scheduled/initializing/starting/running`；轮询从scheduled采样到running。
- 容器使用`sha256:6753bb55...ec420df0`，非privileged、host网络、DeviceRequests为空，只映射DCU0的
  `/dev/kfd`、`/dev/mkfd`、`card1`和`renderD128`。环境含`VLLM_DCU_BF16=1`与
  `VLLM_ROCM_USE_SKINNY_GEMM=0`，不含`VLLM_GFX906_ATTN_EAGER_FALLBACK`。
- Server路由和Worker直连的算术题、法国首都题分别精确返回`4`、`Paris`；Server路径随后重复三轮，两题
  全部一致。三次inspect证明容器ID不变且RestartCount为0。
- formal证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-segstride1-managed-formal-20261212-a6`，
  manifest文件SHA-256为`593952a686bd2fbf9ad40955b1485159ffc9d099506287d420d08ba71bc71829`；104个
  证据文件全部为0600，`smoke_passed=true`且`cleanup_passed=true`。
- 主cleanup PASS，manifest文件SHA-256为
  `7edbdd5d2c107f39cc1adf7211d9960b2035157d36852d9d91450dc2c5fe200b`。独立post-audit PASS，证据目录为
  `/home/wujiaxing/.local/state/gpustack-rust-worker/evidence/m8acc5h-z100l-segstride1-managed-post-audit-20261212-a6`，
  manifest文件SHA-256为`2ffbaf8729a6dbaae32e95c0f62d930da2e0798e32a92fdc0e8cd5cc1c37a8d6`。
  两张DCU恢复idle，实验资源、进程、端口、目录和mount归零，主Docker与preflight基线一致，固定Runner缓存保留。
- 一次性授权已按精确路径退役；watchdog补救cleanup未触发。四份manifest均独立复算通过。当前状态为
  `z100l_segstride1_managed_attempt6_result_ready_for_review`；下一步仅为用户审阅，不自动开始Runner选择实现。

### 2026-12-12：接受Managed attempt 6并建立常驻海光联调Worker

- 用户接受D441的Managed attempt 6结果，D442把显式修复镜像、单DCU0和完整Managed生命周期更新为
  `accepted`；Runner自动选择、镜像分发、多DCU和其他型号仍在范围外。
- 106在干净HEAD`145d479b2dca8c3e3f598e962522396e6e69f4b1`构建release Worker，二进制SHA-256为
  `6f9d89699b99945dcc6dc6abbe113d0c44937d60cdf50431f9552c917d0def6c`，嵌入commit为`145d479b2dca`；
  loopback代理SHA-256为`9fc0bf18b60e223832f465756db81c7e58e04cd3a42414e9f9eab92783fed310`。
- 106安装并启用系统级`gpustack-z100l-tunnel.service`；海光安装并启用
  `gpustack-z100l-docker.service`、`gpustack-z100l-server-proxy.service`和
  `gpustack-z100l-worker.service`。四个unit最终均为`enabled/active`。
- 新建长期Cluster `hygon-z100l-cluster`（ID 14），registration token通过SSH标准输入写入海光
  `/etc/gpustack-rust-z100l/registration-token`，元数据为`600:root:root:1:58`，内容没有进入argv、日志、
  聊天或Git。第一次远端`bash -c`尝试因SSH参数重新分词只打印环境变量，未输出任何secret；在启动Worker前
  已改用`ssh -T ... bash -s`重新安装并验证文件元数据。
- Worker `hygon-z100l-worker`注册为ID 431，归属Cluster 14，Server状态为`ready`，地址为
  `192.168.10.15:22150`，metrics为22151，两个设备均上报`vendor=hygon/type=dtk`。106到health、ready、
  metrics均返回200。
- 隔离Docker核对固定镜像ID、linux/amd64和展开大小87,540,465,213字节；最终容器数为0，两张DCU均为
  `0% / Normal`。因此常驻注册没有启动模型或占用设备。
- 当前停止点为`hygon_z100l_persistent_worker_active`。用户可在前端刷新查看节点；自动选择实现前，部署模型
  必须显式填写固定镜像ID。下一许可动作是讨论并冻结Runner自动选择阶段，不把本次常驻运行当作formal证据。

### 2026-12-21 M8-DL 公开 ModelScope 方案讨论

- 本轮按用户指定的新任务推进，M8-ACC.5H 常驻节点与 Runner 自动选择的既有进度独立保留。
  用户接受 D444–D447 的来源和架构。D008 的本地限制仅在该范围内扩展，D318 继续适用。
- 核对本地、fork 分支和 106 源码基线 `b91adbcab0e92e9bd31754e706e6e270037a23a2`。
  Python 参照为 v2.2.3 的 `1cfcbbff02aacdb51f0a390378dd7bcddd9bf365`。
  106 运行中 Rust Server 的 OpenAPI 和路由 Allow 只读观察显示，集合 `/v2/model-files` 仅开放
  GET/HEAD。独立预下载缺少创建入口。自动部署的控制器行为、租户可见性和状态写回仍待验证。
- [接口与验收讨论稿](m8dl-modelscope-contract.md) 将已确认边界和待议契约分开。
  当前停在 `m8dl_architecture_accepted_contract_proposed`。下一步确认 CLI、版本复用、重试取消、
  Server 对接和分阶段验收。未实现下载器，未创建模型、下载整仓、启动工作负载或修改服务。

### 2026-12-21 M8-DL 方案确认与 Rust Server 交接

- 用户确认 CLI、自动复用、三种文件状态、默认删除语义、内部固定 commit 及 DL.1–6 顺序，见 D448–D449。
  在编码前按用户要求交付[独立对接文档](m8dl-rust-server-requirements.md)，由用户转发。
- 基于 `1159e51db74dfd3ab3558ef2ddbedcdd43c63261` 和 Python v2.2.3 核对完整 PUT、来源索引、
  Model 创建、实例状态及 Watch 格式。再次只读核对 106 的 OpenAPI 与 Allow，文件集合仍缺 POST。
  `POST /v2/models` 的请求引用未定义、成功响应声明为分页对象，属于需核实的文档差异。
- 当前为 `m8dl_plan_accepted_server_handoff_ready`。Server 未执行 A01–A12 本轮验收。后续从 DL.1
  本地行为特征测试开始，再迁移文件管理职责。此次没有改动程序、运行服务或实验资源。

<a id="m8dl1-verification"></a>
### 2026-12-22 M8-DL.1 本地模型文件职责拆分与离线验证

- 基线为 `codex/rust-worker` 的 `28732e77`。专项方案已记录，总计划漏记。开发前在
  `d6edc5b3` 补齐[六阶段实施计划](implementation-plan.md#m8-dl)、前提、通过条件及停止点。
- `8aae37c578e83616629894b3aa8c54560bafa337` 先补 4 项测试。原实现通过 18 项协调器测试，
  Worker 共 220 项单元测试和 9 项集成测试。覆盖最新字段完整 PUT、重复事件、跳过非目标任务、
  解析期间输入变化和分片缺失，成功与失败结果均需复查输入。
- `8d62d2a1cccf268137d3c4844ad12ba7c2cfdb55` 将文件准备和写回集中到 ModelFileManager。
  统一 worker run 由 Supervisor 分别管理 managed_instances 和 managed_files，复用 DesiredState
  订阅与结果通道。保留原协调器调用入口。文件仍逐个处理，两个任务间的结果按完成顺序到达。
- 本地文件解析前后读取 ModelFile，核对 ID、本机归属、状态、来源及路径。归属主体或输入变化时
  丢弃过时结果，只基于最新对象更新。两次读取不能代替 Server 端条件写入，DL.1 未验证并发取消。
  新增 3 项测试覆盖 ID 或主体变化、文件读取阻塞时实例仍可初始化且能关停、旧快照重放只写一次。
- 90 主机 Linux x86_64，在 rust/ 使用 Rust/Cargo 1.99.1，Cargo.lock 未变。以下检查通过。
  - `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`。
  - `cargo build --workspace --locked --offline`、`cargo test --workspace --locked --offline`。
    工作区 302 项通过，0 失败，0 忽略，含 Worker 223 项单元和 9 项集成测试。21 项协调器测试另重复 10 轮均通过。
  - `git diff --check` 通过。本地 Windows 对改动文件执行 pre-commit，适用的文件结尾检查通过。
- 限制：90 缺少 uv，仓库级 `make lint` 在 hack/lint.sh 第 14 行停止。离线全平台 metadata 缺少
  combine 4.6.9 缓存，按 x86_64-unknown-linux-gnu 过滤后通过。未验证其他目标平台。
- 当前为 `m8dl1_ready_for_review`。未下载模型，未调用业务 Server、Docker、GPU 或替换运行服务，
  未改变 Server 的 P0-A/P0-B 验收状态。若需撤回，先回退拆分提交并复跑基线测试。验收后进入 DL.2。

<a id="m8dl2-verification"></a>
### 2026-12-22 M8-DL.2 公开 ModelScope 快照下载库

- 用户验收 DL.1 后，从 `codex/rust-worker` 的 `8535c6aa2329033fee2da9f16d2b308bea026263` 开始。
  实现提交 `9f136075ccc9e17d316feec095a102c9841821d7`，在 90 的 Linux x86_64 上使用 Rust/Cargo 1.99.1。
  Cargo.lock SHA-256 为 `f62d3e64ef5238f0e117a3da125035a6e4f6e6db71d4960fa58a94e4e6bad9a9`。
  新增一个工作区成员，锁文件只新增本地包，第三方依赖版本未变。
- 参考 [ModelScope SDK 提交查询](https://github.com/modelscope/modelscope/blob/v1.33.0/modelscope/hub/api.py#L1268)
  和[返回字段](https://github.com/modelscope/modelscope/blob/v1.33.0/modelscope/utils/repo_utils.py#L295)，
  用本机 modelscope_hub 0.1.6 的 _legacy_api.py 核对清单及文件 URL。协议测试在 reqwest 请求构造后
  注入模拟响应，不发送网络请求。库的调用顺序与缓存边界见[架构说明](architecture.md#m8dl-hub)。
- 20 项库测试覆盖固定提交、清单异常、嵌套路径与空文件、编码、缓存重用、虚假区间、200 重写、
  206 追加、流中断、重试次数、取消后续传、大小与摘要校验、额外文件、链接、目录替换和发布目标冲突。
  8 个模拟文件并发上限为 2，观测峰值为 2。单个快照的重复写入者返回 Busy。
- 首次手工构造的续传文件因 90 的 umask 0002 允许同组写入，被缓存权限检查拒绝。已让夹具使用与
  下载器一致的 0600 权限，并断言异常范围请求确实发出、返回指定错误且原有字节未变。
  初次失败的结果不计入通过证据。最终 20 项测试另连续 5 轮通过。中断恢复后复核暂存树及锁文件，
  重跑下列检查，结果一致。已审阅关键英文注释、下载错误脱敏与文件操作边界。
- 在 rust/ 下运行 `cargo fmt --all -- --check`、
  `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings` 和
  `cargo build --workspace --locked --offline` 均通过。
  `cargo test --workspace --locked --offline` 通过 322 项，增加 `--all-targets` 后通过 328 项，
  两次均 0 失败、0 忽略。两组都包含新库测试，不累加。仓库根目录 `git diff --check` 通过。
  90 上 `make lint` 因缺少 uv 在 hack/lint.sh 第 14 行停止，未获得全仓 pre-commit 结果。
- 停在 `m8dl2_ready_for_review`。未接入 Worker 或 CLI，未下载真实模型，未调用业务 Server、GPU
  或 Docker，未更换运行中的服务。真实清单、CDN 域名和部署环境的文件可读性仍需验证。
  如需撤回可回退实现提交并重跑工作区检查，无线上资源需要清理。
  用户验收后按[实施计划](implementation-plan.md#m8-dl)进入 DL.3，沿用同一快照和控制面订阅。

<a id="m8dl3-verification"></a>
### 2026-12-22 M8-DL.3 文件任务管理与重启恢复

- 用户验收 DL.2 后，从 90 的 `codex/rust-worker` 分支 `16db1ddb36152f21cb360f2c110ff3ce4848381d` 开始。
  实现提交 `e465531f25606a1f40a727ca256fc23aad029a1d`。Linux x86_64，Rust/Cargo 1.99.1。
  Cargo.lock SHA-256 为 `57e49bf92b3057286c3015e112d870b77062388b1c0b7ae6d98258ae471d4f5c`。
  锁文件仅增加 Worker 对工作区下载库的依赖，Linux 生产代码复用 tempfile，第三方版本未变。
- [下载任务](architecture.md#m8dl-hub)接入既有 Supervisor。模拟 Server 与受控传输确认两个文件 ID
  共享同一授权快照时仅传输一次，删除一个后继续，最后一个退出后停止。跨主体和跨集群不共享。
  覆盖重复快照、同 ID 换源、无 Watch 时归属或代次变化、PUT 失败再协调、异常版本记录、磁盘不足、
  下载失败和重启恢复。阻塞传输期间本地文件正常 ready，控制面至少发出 3 次模拟心跳。
  已有实例协调与关闭隔离回归也通过。
- 在临时目录构造已发布快照，经生产文件管理器和下载库复核。正常文件返回单一目录及实际大小，
  同长度损坏文件被拒绝，原文件仍在。没有连接业务 Server 或真实模型站点，没有使用 Docker 或 GPU。
- 首次编译复用了过期的加速器构建产物，定向清理并重建 gpustack-accelerator-smi 后通过，未修改其源码。
  阻塞测试夹具最初漏增快照 revision，补齐真实控制面的递增行为后通过。仅记录最终通过结果。
- 在 rust/ 执行 `cargo test --locked --offline -p gpustack-worker --lib managed::file_manager`，
  16 项连续 5 轮通过。下载库 21 项通过。相较 DL.2 新增 16 项 Worker、2 项 Client 和 1 项下载库测试。
  `cargo test --workspace --locked --offline` 通过 341 项，增加 `--all-targets` 通过 347 项，
  均 0 失败、0 忽略。以上统计范围重叠。
  `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`、
  `cargo build --workspace --locked --offline` 和 Git 差异检查均通过。
- 90 根目录 `make lint` 缺少 uv。Windows 在独立工作树补跑全仓 pre-commit，已有 M8 脚本格式、
  json_tool.py 的 C901 以及 ShellCheck 检查未通过。未引入这些脚本的格式化改动。
  在干净工作树对本次 14 个实现文件单独运行 pre-commit 通过，Rust 质量检查以 Cargo 结果为准。
- 当前 `m8dl3_ready_for_review`。未验证真实 ModelScope、业务 Server、远程模型初始化和挂载。
  最后一次读取与写入之间仍有竞态。零进度且无本地 Pin 时只能按新任务解析。
  本轮没有更新运行中的服务，无线上资源需清理。需要撤回时可回退实现提交并重跑离线检查。
  用户验收后按[计划](implementation-plan.md#m8-dl)进入 DL.4，核实 P0-A，再验证独立预下载。

<a id="m8dl4-verification"></a>
### 2026-12-22 M8-DL.4 独立预下载 CLI 离线验证

- 用户验收 DL.3 后，从 90 的 `codex/rust-worker` 分支 `175b8d50f258e9294d5c9876fa94c889049006ed` 开始。
  实现提交 `9ae8dff0120844e23fe65020cb586ccb40e1c7a3`。Linux x86_64，Rust/Cargo 1.99.1。
  使用已锁定 Tokio 的 test-util 测试特性模拟时间。Cargo.lock 未改，SHA-256 为
  `57e49bf92b3057286c3015e112d870b77062388b1c0b7ae6d98258ae471d4f5c`。
- 106 仅做只读探测。当地时间 21:14 在 18091 通过 OPTIONS 与 GET /openapi.json 复核。
  文件集合 Allow 为 GET、HEAD，OpenAPI 只列 get。单项有 GET、HEAD、PUT、DELETE，reset 有 POST。
  方法表无法证明业务鉴权、重置原子性或路由写入行为。未写业务资源、未下载模型、未部署二进制，
  未申请 GPU 或启动容器。
- 从[原命令编排](../crates/gpustack-cli/src/managed.rs)拆出[文件模块](../crates/gpustack-cli/src/managed/files.rs)。
  [离线测试](../crates/gpustack-cli/src/managed/tests/downloads.rs)从实际参数解析进入类型化 Client，
  仅替换 HTTP 传输。检查最小创建体、409 唯一复查、405、越权、响应丢失不重放、重试与超时续看。
  进度输入 0、37、37、99、100 只发出四次变化，结果保留 5,000,000,001 字节和一个绝对目录。
  模拟任务覆写、进度倒退、签名 URL、错误响应与中断均有断言。未测试 OS 信号投递或真实 Server。
- 恢复时复核 90 未提交文件与远端分支。首轮 Worker 重名回归因分页总数与夹具项目数不一致，
  优先返回了集合不完整。改为先识别已出现的重名，保留不完整集合不能证明唯一性的检查。
  另补重复创建命中 error 时的非零退出、单项查询可读和禁止隐式 reset。
- 在 rust/ 执行 `cargo test -p gpustack-cli --lib --locked --offline managed::tests::downloads`，
  19 项连续 3 轮通过。另新增 1 项 Client 测试。`cargo test --workspace --locked --offline`
  通过 361 项，增加 `--all-targets` 通过 367 项，均 0 失败、0 忽略，各口径重叠。
  `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`、
  `cargo build --workspace --locked --offline` 和 Git 差异检查通过。提交后重建核对 version 为
  `9ae8dff01208`，核对 download、status、retry 的帮助。90 根目录 `make lint` 缺 uv，未获得全仓通过结果。
- 停在 `m8dl4_cli_ready_for_review`。独立创建的真实联调等待 P0-A。详见[计划](implementation-plan.md#m8-dl)
  与[命令说明](cli-design.md#m8dl-cli)。下一步复查集合 POST，确认 Worker 版本与授权、测试仓库、
  现场基线和恢复范围后再做真实验证。条件取消和自动部署未交付。本轮无需线上清理，
  撤回时可回退实现提交并重跑离线检查。

<a id="m8dl5-verification"></a>
### 2026-12-23 M8-DL.5 远程部署离线实现与回归

- 从 90 的 codex/rust-worker 分支 `a9555b63f651e2e297c7e6a4d417124ccd7c7ea0` 继续。
  实现 `5e0b655b44495fb269d44f8a3462cdc48c2405ab`，帮助修订 `2e20c9de42cae174e97d742c0da346e13544fa0b`。
  Linux x86_64，Rust/Cargo 1.99.1。Cargo.lock 与 DL.4 相同，SHA-256 为
  `57e49bf92b3057286c3015e112d870b77062388b1c0b7ae6d98258ae471d4f5c`。
  本轮未改 Server、未部署新二进制、未写线上资源或实际下载模型，未操作容器及设备。
- 当地 01:19 在 106 的 18091 复核。OPTIONS 返回 405，模型集合 Allow 为 GET、HEAD、POST，
  文件集合仅 GET、HEAD。GET /openapi.json 中 models 有 POST，文件集合只有 GET。
  缺少引用的 ModelCreate 定义，ModelInstances 未声明 model_file_id。没有实测控制器行为。
- [CLI 测试](../crates/gpustack-cli/src/managed/tests/remote_deploy.rs)用模拟 HTTP 检查
  CLI 参数、Worker 选择、Model 201 的唯一创建请求和 Instance 301 的 Watch、列表结果。
  模拟 Qwen 冷启动、BGE 下载中加入与 ready 快速启动，检查进度、脱敏、拒绝错仓库和错误目标。
  Watch 提前结束时最后快照的 error 曾被报为连接结束，现统一检查列表结果并补回归。
- [Worker 测试](../crates/gpustack-worker/src/managed/reconciler/tests/modelscope.rs)使用临时真实文件、
  合成清单、模拟 Server、Hub、GPU、Docker 和健康探针。文件 51 的传输替身每次交付 3 字节。
  模拟 33% 时重复收到同一文件分配，只调用一次传输。ModelFileManager 持久化 Pin 并上报 ready，
  由测试替身把路径交给实例，运行时检查只读挂载与最终命令，健康通过才发布路由。
  核对 19 种错误输入、同尺寸文件替换、运行中关联丢失和暂时的 API 读取失败。
  符号链接最初虽被拒绝，但误归为临时 I/O 故障，现按目录不安全处理。完整 PUT 测试使用与
  进度字段一致的浮点期望值。首次检查帮助发现标题只提到本地路径，已修正并增加断言。
- 在 rust/ 运行 `cargo test -p gpustack-cli --locked --offline --lib managed::tests::remote_deploy`
  和 `cargo test -p gpustack-worker --locked --offline --lib modelscope`，分别 4、7 项连续三轮通过。
  `cargo test --workspace --locked --offline` 通过 374 项，另加 `--all-targets` 通过 380 项，
  两种口径重叠，均 0 失败、0 忽略。格式检查、全目标全特性 Clippy 拒绝警告、锁定离线构建、
  Git 差异检查通过。重建后 version 为 `2e20c9de42ca`，model deploy --help 同时列出两种来源。
  90 的根目录 `make lint` 因未安装 uv 退出 2。
- Windows 在独立临时检出 `fedab99d` 上使用本机已缓存的 pre-commit 环境副本，
  修正副本中的 Python 启动器后单独运行检查。23 个改动文件适用的文件末尾检查通过。
  全仓 YAML、debug-statements、Black 通过。全仓未通过项包括
  rust/scripts/m8emb6_106/runtime_tool.py 的文件结尾、同目录 json_tool.py 的两个 C901
  （复杂度 18 和 24，限制 15），以及 hack/install.sh 等既有脚本的 ShellCheck 报告。
  已核对从 `a9555b63` 到 `fedab99d` 的 hack 与 rust/scripts 无差异。未修改这些脚本。
- 停在 `m8dl5_offline_ready_for_review`。真实联调须按[实施计划](implementation-plan.md#m8-dl)
  单独核验 P0-A、P0-B 与资源恢复方案。尚无真实仓库字节、服务端关联、容器或推理证据。
  本轮无线上资源需清理，必要时可按相反顺序回退帮助与实现提交并重跑离线测试。

<a id="m8dl5-106-download"></a>
### 2026-12-23 M8-DL.5 · 106 的 Qwen 实仓下载与部署前检查

- 用户同意优先推进 106 上的 Qwen 冷启动。主开发树 90 和 fork 同为
  `a16657ac2d2bf8cee0f5da20d0f3c0542c5cef84`。106 从干净的 codex/rust-worker
  `b91adbcab0e92e9bd31754e706e6e270037a23a2` 经增量 Git bundle 验证后快进。
  bundle SHA-256 为 `525022ccc85b829183c5bdd7a19221f632ff0f7d59876eac8d7de75d9c115f1c`。
  在 106 的 ~/gpustack/rust 以 Rust 1.99.1 执行 `cargo build -p gpustack-cli --locked --offline`，
  version 为 a16657ac2d2b，debug 二进制 SHA-256 为
  `774683af7a3173d36504052157d3463c9dd0d20aa2198c0e6ceea270302a5ab2`。
- 106 证据目录 `~/.local/state/gpustack-rust-worker/evidence/m8dl5-106-a16657ac-20261223/`
  权限 0700。保留 rust-build.log、probe.rs、probe-1.log、check-cache.txt、worker-read.txt、
  file-filter-check.txt、baseline-final.txt、target-snapshot.txt 和原程序备份 worker-before。
  隔离 CLI Context 仅记录凭据文件引用。原 Worker 的运行映像和备份 SHA-256 均为
  `b214c272cd6c096ff1ae111b1d29470ed834f09016423b49f9bae84863c2c58b`。
  原 PID 768509 的宿主进程仍运行 3f63569d6abc，磁盘同路径已被 Cargo 替换。未重启进程。
- 09:40 UTC+8 使用仓库外的临时 Rust 探针直接链接新构建的 gpustack-model-hub 与 Tokio。
  探针采用当前构建支持的单线程 Tokio，库内文件并发设为 4。公开 ModelScope
  `Qwen/Qwen2.5-0.5B-Instruct` 固定 commit `186d8559ad54c32cf47dc3a8225f993742c507b8`，
  manifest SHA-256 为 `9322a9f5d8f342aaadd5ad2cf0cf7cf6046b4a71d515807bd9f168d0fe7bdfe4`。
  空缓存开始，11 个文件共 999,604,128 字节。15.956 秒到达全部文件偏移，平均 59.74 MiB/s，
  33.125 秒完成校验与发布。独立 verify_published 用时 17.136 秒，同 Pin 再调用 download
  用时 17.281 秒，reused=true，传输进度回调为 0。计时来自 debug 构建，未抓取网络流量。
- 发布目录位于证据目录下
  `qwen-isolated/ms-0b5e1169b8b42ff967488ffd2d7c947c0264cc19c3f2bf020942a06fb483ca9d/model`。
  Python 3.10 另行分块核对文件集合、长度与每个 SHA-256，11/11 通过。未执行仓库代码。
  未向正式缓存搬运文件，未向 Server 写入 ModelFile。该结果只验证 Rust 库与真实仓库的兼容性。
- 106 Server 自报 cadc745。新 CLI 查询 Worker、文件和模型成功。09:47–09:49 分别用 Worker
  与运维身份比较原始列表、分页和 Watch。指定 Worker 17 均返回 3 条目标记录和 19 条其他节点
  记录。CLI 过滤后只有 3 条本地 ready 文件。详见[Server 复现报告](rust-server-model-file-worker-filter-issue.md)。
  独立文件 POST 仍未在 OpenAPI 列出，未尝试写入。未测增量、租户越权写入和关联控制器。
- 09:49 复核 Worker 17 ready，maintenance=false，目标节点无实例，无同仓库部署。
  现有运行实例 98、133、137、139 均保留。唯一 RTX 5090 有其他用户的计算进程，
  占用 28,476 MiB，整卡仅余 3,567 MiB。Worker 的启动前检查要求选中 GPU 无活动计算进程。
  90 两张 A100 均有任务。未停止任何进程，未创建线上资源、调度模型或更改容器。
  Server healthz、Worker healthz、readyz、metrics 均为 200，无线上变更需回滚。
- 停在 `m8dl5_106_download_verified_deploy_blocked`。真实 A04、A12 仍未执行。
  后续按[计划](implementation-plan.md#m8-dl)重新检查隔离和设备空闲情况，核对恢复方案后
  再切换新版 Worker。不得复用旧 PID 作操作依据，不清理其他任务或用户目录。

<a id="m8dl5-90-qwen"></a>
### 2026-12-24 M8-DL.5 · 106 Rust Server 与 90 A100 的 ModelScope 生成模型实测

- 用户同意把设备切换到空闲的 90 GPU0，保留 106 Rust Server。两台机器的源码均为
  `190dfea1`，实测 CLI 报 `a16657ac2d2b`，Worker 报 `2e20c9de42ca`，其间 Rust 源码无差异。
  Server 报 Rust v2.2.3、cadc745，运行实例以实测 API 行为为准。
  测试 Worker 二进制 SHA-256 为 `6bc5c49a1ba78ff97cbf5c7715c55ada7568d435f528b739f6c793f6a2e643b1`。
- 隔离与恢复。原 Worker 22 名下的 ModelFile 27 自 12 月 3 日处于 downloading 0%，
  切换其可执行文件可能接管无关任务。10:16:42 UTC+8 开始维护，保留原程序备份，
  挂起原 Rust 进程、停止精确 Python Worker 容器，设置两端定时恢复。用独立 data 目录、
  名称 m8dl5-90-1224a 和 24150/24151 端口运行 `worker run`，注册为 Worker 432。
  原 Worker 22 暂时 not_ready。两台 Server 与其他节点未停止。测试通过 106 的运维 CLI
  提交，按 worker-name 和 cuda:0 绑定一张 A100。GPU1 未分配给实验。
- 固定输入。公开仓库 `Qwen/Qwen2.5-0.5B-Instruct`，commit
  `186d8559ad54c32cf47dc3a8225f993742c507b8`，清单 SHA-256
  `9322a9f5d8f342aaadd5ad2cf0cf7cf6046b4a71d515807bd9f168d0fe7bdfe4`。
  11 个文件共 999,604,128 字节。vLLM 单卡、TP=1、max-model-len=2048、
  gpu-memory-utilization=0.2、dtype=half、enforce-eager。未启用远程代码。
  通过 `model deploy` 非等待模式提交，另做 GET 采样和事件观察。
- 首次失败。Model 42 / Instance 140 / ModelFile 37 的下载与独立逐文件校验完成，
  传入 `quay.io/gpustack/runner:cuda13.0-vllm0.25.1` 标签，Worker 在创建容器前拒绝可变引用。
  删除测试模型和无引用的文件元数据，停止测试 Worker 并移开本次私有缓存。
  用原测试身份重新启动，核实没有文件任务，采用同一镜像的 RepoDigest
  `quay.io/gpustack/runner@sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`。
- 冷启动。Model 43 / Instance 141 / ModelFile 38。Worker 收到 scheduled 并初始化端口 40000。
  10:20:25 创建文件，列表采样从 0% 经 99% 到 100%，10:21:39 文件 ready，约 74 秒。
  发布前无可挂载目录。实例从 downloading 进入 starting，10:23:29 收到 running，
  10:23:44 经 Server 的 `inference chat` 对 2+3 返回 5，finish_reason=stop。
  容器 722f99d89a1d 只读挂载已校验的 model 目录，设备请求仅含 GPU0 UUID。
  删除部署后 Worker 回收容器，文件 38 仍为 ready。独立 Watch 从下载 73% 起记录，
  个别并行行交错，早期状态由 Worker 日志与 GET 交叉证明，不能宣称已完整捕获冷启动事件序列。
- 热部署。Model 44 / Instance 142 复用文件 38，未新建 ModelFile。
  预先开启 Watch，观察 scheduled → initializing → starting (100%) → running。
  容器 fc95c08ea394 使用同一摘要、同一只读目录和唯一 GPU0。
  10:26:37 观察 running，10:26:40 chat 首次收到 HTTP 404。10:26:48 验证模型出现在
  `inference models` 中，10:26:50 对 3+4 返回 7，vLLM 记录 POST 200。
  仅凭该轮观测无法把 404 归因于某个路由组件。两个成功实例切换至 running 附近各有一次
  `ModelScope assignment changed during refresh`，之后协调成功。142 删除时另有一次 Server
  404 日志，随后 Worker 报 container_removed=true。未观察到重复容器。
- 复用证据。三次独立读取文件，逐一比对完整清单、大小和 SHA-256，11/11 一致。
  后两次 inode、mtime、ctime 均一致，ModelFile 38 更新时间未变。热部署前至推理后约 147 秒，
  Worker PID 的 307 次 TCP 采样均未见 443 连接，最大间隔 0.48 秒，wchar 增加 553,780 字节，
  write_bytes 增加 503,808 字节。证据支持没有重新下载权重，未采集完整网络包，
  不能用文件大小或进程累计写入量作为精确的线上传输字节数。
- 还原。删除测试模型后等待容器自行回收，停止临时 Worker，删除无引用的 38 元数据
  (`cleanup=false`) 和 Worker 432。10:27:47 恢复原进程与容器，10:28:11 两者健康。
  10:30 复核 Rust Worker PID 3664310 及原运行映像哈希不变，Python Worker 容器 68cd9a516eb2，
  两个 Server 和 Worker 共 7 个检查均为 200。106 的 6 个 Worker、11 个 Model、2 个实例和
  22 个文件 ID 与实验前完全相同，测试资源逐 ID 复查均已不存在。Worker 22 为 ready，
  文件 27 状态、进度与更新时间未变。Python Server 原两个 pending 实例保留。
  GPU0 回到 0 MiB。GPU1 在恢复后另有进程出现，未干预。两侧 watchdog 已撤销。
  按清单核对后删除本次独立测试目录中的两份下载、锁文件和测试身份，没有清理其他缓存。
- 证据。两端均位于各自的 `~/.local/state/gpustack-rust-worker/evidence/m8dl5-90-20261224-a/`，
  目录 0700。90 留存 binaries.sha256、worker.log、manifest.json、cold-hashes、b-hashes、c-hashes、
  cold-container.txt、warm-container.txt、net.log、warm-comparison.txt、resume.log、post-audit.txt。
  106 留存 first-error.json、三轮 observations.jsonl、b-stream.log、stream.log、b-chat.json、
  c-chat.err、c2-chat.json、before.txt、after.txt、cleanup.log 和 worker-filter-retest.txt。
- 后续修正 `305f3336`。CLI 在 Worker 查询、Watch 与 POST 前调用 Worker 的不可变摘要校验。
  失败回归先证明旧逻辑会发请求，修正后本地与远程负例均零请求。CLI 63 项、常规工作区
  375 项、全目标全特性 381 项通过，fmt、Clippy -D warnings、git diff --check 通过。
  90 的 make lint 因缺 uv 停止。未替换线上二进制，实测使用修正前程序。
- 状态为 `m8dl5_qwen_cold_warm_verified`。本轮验证了 A04 的实际部署结果和 A12 的生成分支，
  仍需补齐冷启动全程事件、独立预下载及下载中关联、向量推理、失败与本地回归。
  106 现已声明文件集合 POST，按 P0-A 验证真实创建与去重，避免单凭 OpenAPI 判定通过。
- 补充检查。Windows 在 d6f1a759 的独立工作树运行 pre-commit 4.7.0。
  本轮 6 个变更文件检查通过，全仓检查失败于 end-of-file-fixer、flake8 和 ShellCheck。
  自动修正仅涉及原有 M8 Python 脚本，已随临时工作树撤销。未修改这些脚本或现有本地工作。

<a id="m8dl4-106-bge"></a>
### 2026-12-24 M8-DL.4 · 106 的 BGE 独立预下载和失败重试

- 状态 `m8dl4_predownload_verified_retry_blocked`。用户同意继续独立预下载。
  106 的 Rust Server 自报 v2.2.3、cadc745。运维 CLI 使用独立 Context，只引用本机保护文件。
  注册临时 Worker 433 时设置 maintenance.enabled=true，初始无 GPU 清单。注册响应的 state
  短暂为 ready，等待运维和 Worker 身份查询均为 maintenance 后才启动标准 worker run。
  使用独立目录和 24150/24151 端口，Worker 正常探测设备，未部署模型、创建实例或申请计算资源。
  原 Worker 17 PID 768509 全程运行，原 GPU 计算进程 PID 226029 未干预。
- 输入为公开 `BAAI/bge-small-zh-v1.5` 整仓，commit `02ed473a14d4a4b3b9a61399080c77ccb485820b`。
  提交前单独读取该版本的递归上游清单。两次冷下载均得到 manifest SHA-256
  `a16a3c36b86886f890667ad716c2f78c67a43050c5af716ff565b31201928af2`。
  逐一读取磁盘文件，核对集合、大小和 SHA-256，含嵌套的 `1_Pooling/config.json`，
  14/14 一致，总计 192,250,194 字节。没有执行仓库代码。
- 第一轮二进制 0e0e366e，SHA-256 `49ed668e02d1e9c07f2bbc5d08558e2b40b2caa99d0a9ddd426d5c5aa64b7ae6`。
  两种身份同时建立 Watch 后，CLI 提交独立下载。13:55:47 至 13:55:59 UTC+8，
  文件 39 从创建到 ready 约 11.94 秒。两路观察均为 0 → 35 → 41 → 58 → 68 → 99 → 100，
  只有 ready 带最终单目录。同 Worker、Cluster 1、owner 1，单项、按 Worker 列表、
  status、Watch 与最终 GET 一致。下载中和完成后重复提交均获得 39，文件始终只有一条。
  独立重复 POST 得到 HTTP 409 AlreadyExists，前后对象完全一致。1 秒等待超时退出 30，
  原任务继续，按 ID 续等成功。对 ready 执行 retry 在 CLI 拒绝，退出 10，更新时间不变。
- 故障验证。先停止临时 Worker，确认无引用，使用 cleanup=false 删除 39 元数据并移开本次缓存。
  仅在新建的临时目录中用空文件占用缓存根目录，重启测试 Worker。14:03 创建文件 40，
  Worker 上报 error、进度 0、无路径，等待退出 30，后续未自行重试。未影响原有文件。
- 接口核对。106 的响应包含 download_attempt，OpenAPI 指明重试写回任务开始时的次数。
  原远程更新体漏传该字段，单独检查 generation 无法识别实际重置。90 上 4 项回归先复现。
  提交 0766426d 在 client 保留可选次数，仅远程 PUT 回传。Worker 在任务替换、刷新和响应核验时
  检查次数，缓存固定版本不随重试变化。CLI 要求显式 reset 后次数递增，拒绝在等待时跨次接收结果。
  保留 generation 兼容检查。旧协议缺少次数时仍可工作，无法仅凭客户端保证原子保护。
- 新版 0766426d 二进制 SHA-256 `315f6e03d265030ba99774fcaf432bf763bed857e0d0ba2ce32649f8363bb268`。
  移除故障空文件，以原测试身份重启并校验维护状态，14:09:19 对 40 执行一次 retry。
  Server 返回 HTTP 409 Conflict，要求安装 download_attempt 迁移，CLI 退出 30。
  错误、原 ID、次数 0、时间和空路径均未变。见[交接说明](rust-server-model-file-reset-migration.md)。
  未访问数据库或执行迁移。测试记录 40 已清理，不把新任务算成原 ID 重试。
- 新版正常路径执行 download --wait。文件 41 于 14:09:58.875 创建，14:10:09.675 发布，
  约 10.80 秒，CLI 等待命令总计约 13.26 秒。两路 Watch 均为 0 → 35 → 50 → 68 → 86 → 99 → 100。
  最后一次同时返回 ready、100%、大小和唯一路径。重复提交返回原 ID 和时间。
  新版与首轮清单完全相同。CLI 按秒查询可略过短暂进度，事件记录使用独立 Watch。
- 恢复。14:12 停止测试服务，删除无引用的文件 41 元数据与 Worker 433，按 ID 确认
  文件 39、40、41 和临时 Worker 均为 404。逐项核对目录与清单后，释放两份隔离下载和测试身份。
  撤销定时恢复任务。前后 6 个 Worker、11 个 Model、2 个实例、22 个文件、27 个 Docker 容器
  的 ID 清单相同。计算进程集合不变，原 Server 与 Worker 的四个检查均为 200，测试端口已释放。
  106 仓库和磁盘调试版已更新，常驻 Worker 17 未切换程序。
- 90 与 106 证据目录均为各自的 `~/.local/state/gpustack-rust-worker/evidence/m8dl4-106-1224a/`，
  权限 0700。106 保留 before/after.json、trial.log、first-operator/first-worker.jsonl、http.log、
  verify.log、failed.json、reset.err、after-reset.json、final-run.log、final-verify.log、
  operator/worker.jsonl、cleanup.log、release.log 及清单。90 保留 red/green.log、clippy.log、
  test-regular/test-all.log 和 make-lint.log。fmt、Clippy -D warnings 和 git diff --check 通过，
  常规工作区 377 项及全目标全特性 383 项通过。90 的 make lint 缺 uv，Windows 独立工作树
  pre-commit 检查本次 Rust 变更通过，全仓仍有原有 M8 脚本的文件尾、flake8 与 ShellCheck 问题。
- A01 顺序去重通过。A02 和 A08 仅覆盖上述场景。未测大文件、跨租户拒绝、并发去重、
  同 ID 成功重试、迟到写入和在用删除。A05/A06、远程向量推理和 DL.6 仍待验证。

<a id="m8dl5-243-bge"></a>
### 2026-12-25 M8-DL.5 · 243 上的下载中部署、缓存复用和向量推理

- 状态 `m8dl5_bge_join_reuse_verified_route_fix_offline`。用户指定 243 的 GPU0，
  允许把 Model 45 临时缩到 0 再恢复到 1。90 只用于源码和离线测试。106 运行 Rust Server，
  /version 自报 v2.2.3、cadc745。90、106 工作树基线 e6b9be1d。106 CLI 和复制到 243 的
  临时 Worker 均自报 0766426dd8fb，SHA-256
  `315f6e03d265030ba99774fcaf432bf763bed857e0d0ba2ce32649f8363bb268`。
  原 Worker 24 保持原进程和版本，未写 243 源码。独立数据目录，统一 worker run 注册
  m8dl5-243-1225a 为 Worker 434，24150/24151，eno1，Cluster 1、owner 1。
- 前置检查。243 的 RTX 5090 显存 41 MiB，无计算进程。实例 143 处于 scheduled，
  已分配至 24 的 GPU0。在 106 记录 Model 45 的非动态配置摘要及全量可见资源 ID。
  106 和 243 先设用户级定时恢复，再单独 PUT replicas=0，确认原实例消失后启动临时 Worker。
  模型、实例和指定 Worker 文件的三条 Watch 均先返回 200。推理使用 106 的 CLI 和 Server。
- 固定输入。BAAI/bge-small-zh-v1.5，提交 `02ed473a14d4a4b3b9a61399080c77ccb485820b`。
  两轮 manifest SHA-256 均为 `a16a3c36b86886f890667ad716c2f78c67a43050c5af716ff565b31201928af2`，
  与前一日独立上游清单一致。包括嵌套目录的 14 个文件逐个核对路径、大小、SHA-256，共 192,250,194 字节。
  两次均指定 `quay.io/gpustack/runner@sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`，
  vLLM 0.25.1、GPU0、TP 1、embedding、pooling、长度 512、显存比例 0.1、auto 和 eager。
- A05 的真实进度场景。10:24:05.937 UTC+8 独立预下载产生 ModelFile 42。文件 Watch 为
  0 → 40 → 48 → 57 → 99 → 100，约 12.12 秒后 ready。CLI 在 40% 事件后立即发起部署，
  10:24:11.046 创建 Model 46，当时最近一次进度为 48%。实例 144 从 pending 经 analyzing、
  scheduled、initializing 到 downloading，首次进度 99%，与当时的文件一致。随后文件 ready，
  实例取得相同的唯一目录并以 100% 进入 starting，10:25:42.179 running。
  model deploy --wait 耗时 93.60 秒，退出 0。未命中指定的 37%，未验证多个关联实例同时更新。
- A06。通过 Server 删除 46，确认实例 144 和容器 5d605f91962d 已清理，GPU 无计算进程。
  保留 ready 文件 42。10:27:12 发起新部署，Model 47、实例 145 从 pending 经 analyzing、
  scheduled、initializing 直接到 starting，10:28:42.201 running。等待 90.15 秒，退出 0。
  第二轮没有新文件事件。文件单项 GET、列表及两轮记录的 ID、更新时间、次数 0 和目录均一致。
  实例响应没有直接的文件 ID，依据分配范围、唯一文件记录、事件和相同目录交叉核验，未查询数据库。
- 两个容器按顺序运行，第二个为 0e627b6c3f30。按临时 Worker UUID 各查得唯一容器，设备仅为
  GPU0 的 UUID。容器内外模型绝对路径相同且只读，14 个文件的 inode 和 mtime 均未变化。
  对临时 Worker 及其子进程记录 connect、close 和原始读调用返回值，不采集请求或响应正文。
  按连接到 443 的描述符汇总，首轮 7 个连接，读取 192,635,988 字节，含 TLS 和协议开销。
  第二轮部署前至推理后为 0 个新连接、0 字节。该计量仅覆盖被跟踪进程，不代表整机网络流量。
- A12 的向量分支。两轮均在首次查询 inference models 时看见目标。通过 106 调用
  inference embeddings，各执行两条文本的 float 批请求和第一条文本的 Base64 请求。
  4 次 CLI 调用均首次成功，vLLM 日志均为 POST /v1/embeddings 200。两条向量不同且各 512 维，
  全部为有限值。Base64 解码 2,048 字节，按小端 float32 比较最大绝对差约 1.39e-17。
  两轮同批浮点向量最大绝对差 0。两次首批推理分别用时 14.31、14.30 秒。
- 恢复。删除 47，等容器清理和显卡释放后停止测试服务，再删除文件 42 元数据
  （cleanup=false）和临时 Worker。两组模型和实例、文件及 Worker 按 ID 回读均为 404。
  另行逐文件核验并释放本次隔离下载、测试 Worker token 和临时程序。两台机器的恢复任务已撤销。
  106 的 6 个 Worker、12 个模型、20 个文件 ID 集合不变。原实例 133 仍在 431 running。
  Model 45 的配置摘要一致，副本数已恢复为 1，实例 143 由 146 替代，仍在 24 的 GPU0 scheduled，
  未声称已提供推理。原 Worker PID 963513 和启动时间不变，readyz 200，106 healthz 200。
  243 回到 41 MiB，临时端口已释放。整机 Docker 清单前后 193 和 192 条，减少两个旧 ID，
  新增一个 Kubernetes 容器，未能核实两个旧 ID 的来源。仅操作两个带本次身份的推理容器。
- 复核。两轮首次进入 running 附近各出现一次 ModelScope assignment changed during refresh。
  删除 144 时实例读取另见 404，随后正常删除容器。未把单次 404 作为容器删除授权。
  90 上用旧 starting 快照重放已完成 running 写回的实例，复现同一报错且原路由变为 None。
  生产 /readyz 使用协调完成信号，不能证明某一实例仍有路由。此竞态可导致推理 404，
  无法单凭这次结果确认此前 Qwen 首次 404 的唯一原因。
- 修复 `7ee3f04cc68344714144667bc970dc5367c5bbfd` 只做离线验证。存在路由时先查最新实例，
  仅匹配原分配且 running 时进入常规运行检查。重放、临时读取失败、重新分配和丢失文件关联
  由 3 个新增用例覆盖。90 上常规工作区 380 项、所有目标和特性 386 项通过，fmt、Clippy
  -D warnings 和 git diff --check 通过。90 上 make lint 缺 uv，本机独立工作树本次 Rust 文件
  pre-commit 通过，全仓仍有原有脚本文件尾、flake8 和 ShellCheck 问题。
- 证据。106 与 90 使用各自的 `~/.local/state/gpustack-rust-worker/evidence/m8dl5-243-1225a/`。
  106 保留 before/after.json、config45.json、restored45.json、post-instances.json、三组 jsonl、
  a05/a06.log、check05/06.log、推理结果、http.log 和 cleanup.log。90 保留 red-route.log、
  green-final.log、test-regular/test-all.log、clippy.log 和 make-lint.log。243 的隔离目录
  `~/.local/state/gpustack-rust-worker/m8dl5-243-1225a/` 保留 worker.log、manifest.json、
  144/145.json、两组 HTTP 状态、transfer.trace、transport.json、before/after.ids 和 release.log。
  目录均为 0700。下一次实际窗口复核新程序首个 running 事件后的即时推理、删除时的协调、
  A04 完整冷启动和受控 37% 事件。DL.6 及重试迁移问题继续分项记录。

<a id="m8dl6-offline-reliability"></a>
### 2026-12-25 M8-DL.6 · 下载排队、重试和故障隔离的离线回归

- 状态 `m8dl6_offline_reliability_verified`。90 上以 `8a5d922bf1ced53cbcd17a465309016a2da69409`
  为基线，Rust 1.99.1，修复提交 `ab12afe89206d32a34fb5df86319e4dcf6740204`。
  Cargo.lock SHA-256 为 `57e49bf92b3057286c3015e112d870b77062388b1c0b7ae6d98258ae471d4f5c`。
  使用模拟的 Server、仓库响应和容器运行时，文件操作使用临时目录。没有调用真实模型接口、
  访问 GPU 或变更服务。沿用 D444–D449 的公开整仓、统一 Worker 和保留磁盘约定。
- 复现一。占满 2 个名额，第三项首次 GET 后被改派，不投递此次 Watch。释放名额后，
  没有固定版本时出现第 3 次解析，已固定版本时出现第 3 次传输，均应只有 2 次。
  [协调器](../crates/gpustack-worker/src/managed/file_manager/remote.rs)现在在拿到名额后先重读任务，
  授权失效则不解析、不下载、不写回。新任务从版本解析到传输使用同一名额。
  同一作用域内仓库、提交和清单完全相同的已固定任务可在满载时加入已有传输，仍需复查授权。
- 复现二。模拟 PUT 返回不一致的 local_dir，原实现仍报告 ModelFileReady。现在重新解析响应中的
  任务身份并比对完整 ModelFileUpdate。目录、单文件限定、版本、重试次数、清理策略或归属异常时，
  本轮均不确认成功。响应校验不能撤销 Server 已提交的写入，最终 GET 后发生重置仍需 Server 原子拒绝。
- [文件任务用例](../crates/gpustack-worker/src/managed/file_manager/tests/reliability.rs)还覆盖共享发起方退出、
  不同提交分离、任务重置、删除后重建、远程摘要错误与本地文件隔离，以及旧 ready 被模拟 409 拒绝后
  从全量同步恢复。已有进度用例改用 12,345,678,900 字节的模拟总量，验证 37% 和 JSON 往返精度。
  这两项没有验证 Server 对大文件的持久化或实例在指定进度下的实际关联。
- [Hub 用例](../crates/gpustack-model-hub/src/tests.rs)预置已完成的 3 字节文件。另一个 6 字节文件
  收到 2 字节后断流，接着两次 503，重试耗尽时没有发布目录。新客户端从固定版本记录和原断点恢复，
  仅发一次 `Range: bytes=2-`，收到 206 后补齐 4 字节，最终校验并发布 9 字节。
  [实例用例](../crates/gpustack-worker/src/managed/reconciler/tests/modelscope.rs)验证远端失败时
  本地路由不变、远端无路由。另将已发布权重替换为同长度错误内容，复核失败时撤回对应路由，
  不覆盖文件。两例的模拟运行时均共启动 1 次、停止 0 次、删除 0 次。
- 90 的 `rust/` 下运行 `cargo test --offline --locked --workspace`，基线 380 项，修复后 391 项。
  追加 `--all-targets --all-features` 共 397 项通过。提交后两套复跑均无失败或忽略。
  `cargo test --offline --locked -q -p gpustack-worker --lib tests::reliability`
  连续 20 轮各 8 项通过。格式检查、全目标全特性 Clippy 拒绝警告和 git diff --check 均通过。
  90 的 make lint 因缺少 uv 失败。Windows 独立工作树使用 pre-commit 4.7.0 检查本次 10 个文件，
  适用的文件尾检查通过。全仓检查仍报既有文件尾、flake8 与 ShellCheck 问题，基线与本轮的
  完整输出相同，SHA-256 为 `629bb66f770ba6f73de6a800e3c37213bcbe8e73ba39444ceea23727b7545f03`。
- 证据位于 90 的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-offline-1225a/`。
  baseline.txt、baseline.log、red.log、red-pinned.log、repeated.log 和 make-lint.log 保留基线、
  失败和重复测试记录。`committed/` 下的 source.txt、fmt.log、clippy.log、test-regular.log 和
  test-all.log 对应修复提交的复核。Windows 检查日志位于 `%TEMP%/m8dl6-1225a/`。
- 停在 [DL.6 离线验证](implementation-plan.md)。先复核 106 的 download_attempt 迁移能否支持
  同 ID 重试。2026-12-24 观察到的 409 尚未在本轮重测。跨租户可见性、在用删除、迟到写入和
  重启仍需端到端证据。保持条件取消关闭。后续 GPU 窗口再测首个 running 后即时推理和本地负载共存。

<a id="m8dl6-106-recovery"></a>
### 2026-12-28 M8-DL.6 · 106 的真实预下载故障、重启续传与同 ID 重试

- 状态 `m8dl6_106_retry_and_worker_resume_verified`。用 106 环回地址 18091 的 Rust Server、
  运维 Context 和 3 个临时维护 Worker 验证公开整仓预下载。时间为 UTC+8。临时身份、服务、
  缓存、端口和定时恢复均独立。注册时维护标志为真，空设备清单，注册响应短暂为 ready。
  等两种身份均读到 maintenance 后才运行标准 worker run。仅探测设备，无推理和 GPU 分配。
- Rust 1.99.1，离线锁定构建。首次为 `cbf4c3e7f5a7baa32f736adbafd861fcf7341f6b`，
  二进制 SHA-256 为 `74674b7c1b25aada7276f851139275e433711063e3e8cc6d04a09ffe4dbee5de`。
  BAAI/bge-small-zh-v1.5 的上游提交为 `02ed473a14d4a4b3b9a61399080c77ccb485820b`。
  发布清单 SHA-256 为 `a16a3c36b86886f890667ad716c2f78c67a43050c5af716ff565b31201928af2`。
  文件 45、46、47、48、49 分别核验目录、大小及全部 14 个文件的 SHA-256，均为 192,250,194 字节。
- 09:30 Worker 435 的文件 44。仅在隔离空目录用普通空文件占住缓存根，触发真实缓存错误。
  停止测试 Worker 并移除故障后，retry 仍返回 HTTP 409，提示安装 download_attempt 迁移，
  原文件完全未变。删除无引用元数据后才提交下一组，文件 45 不计作原 ID 重试。
- 对 Worker 435 用 4 个并发 POST 提交同仓库预下载，1 次 200、3 次 409 AlreadyExists，
  只产生文件 45。对同一主机、同一 Cluster 和归属下的 Worker 436 提交相同仓库产生文件 46。
  目录与权重文件分别独立。删除 46 元数据后，磁盘仍在，45 不变。未执行跨租户或并发部署。
- 两次中断均只操作临时 Worker。无最终目录，任务记录和清单重启前后摘要一致。
  通过仅记录系统调用和字节计数的 strace 统计 partial 下逐文件写入，两个大文件均从原偏移继续，
  未截断。下表是落盘字节，不含 TLS 或 HTTP 开销。没有人为中断主机网络。

| 文件 | 中断时 Server 进度与方式 | 磁盘已有 | 重启后补写 | 两路 Watch 一致的进度序列 |
|---|---|---:|---:|---|
| 45 | 0%，终止临时进程 | 32,261,119 | 159,989,075 | 0 → 16 → 31 → 42 → 60 → 69 → 79 → 99 → 100 |
| 46 | 32%，正常停止服务 | 69,809,737 | 122,440,457 | 0 → 32 → 41 → 56 → 61 → 75 → 89 → 99 → 100 |

- 约 09:38，文件列表和单项 GET 对运维和 Worker 短时返回 500 database error，healthz 仍为
  200。暂停写入，09:39 复查恢复。未操作 Server 或数据库。文件 47 缓存故障解除后，09:40:56
  重置成功，次数 0 → 1。Server 自报 v2.2.3、cadc745。系统显示 PID 从 1172533 变为
  4151955，新进程启动于 09:41:45。重置成功早于新进程启动，迁移状态变动原因未核实。
  47 的双 Watch 收到重置，随后流结束，重新订阅两路均回放 ready，未获得中间过程的连续事件。
- 对 47 的新 downloading 发送旧次数的 1% 进度，成功下载后再用旧次数回写同一 ready。
  两次均为 HTTP 409 Stale download attempt，每次用两种身份读取都确认完整记录不变。
  这验证了顺序提交时拒绝过期写入，不能证明所有并发交错都受保护。
- 文件 48 由临时 Worker 身份受控 PUT 37% 和 error，两路 Watch、直接查询确认进度与状态。
  运维 CLI 重置原 ID 后由真实 Worker 完成下载。两路事件均为次数 0 下 0 → 37 → error 37，
  次数 1 下 0 → 48 → 65 → 81 → 93 → 99 → 100。没有部署模型，不计作 A05 实例在 37% 加入。
- 44 和 47 的真实错误已写入 Server，但 Worker 误报授权或写回失败。用 48 的 PUT 逐字段核对，
  仅 state_message 被统一为 `ModelScope download failed`。90 复现后提交
  `137e0c3d463b2db4d15ef9fd565bf9fa291572cd`。仅 error 响应允许这一条通用脱敏文本，
  日志保留本地安全诊断。拒绝错误次数、任意替换消息、缺失消息和 ready 附加错误。
  10 项可靠性用例、工作区 393 项、全目标全特性 399 项、fmt、Clippy 拒绝警告和差异检查通过。
  90 的 make lint 缺 uv。Windows 独立工作树用 pre-commit 4.7.0 与 cbf4c3e7 对照。
- 在 106 重新构建修复版，SHA-256 为 `fd1af4e502dd20f470e29680f9db2a57f033982496550029eaa5fb939fa4a7d5`。
  Worker 437 对文件 49 复现相同缓存错误，日志为 outcome=error 和 invalid ModelScope cache, pin or path。
  移除故障后，`model file retry 49 --wait --timeout 160` 耗时 15.62 秒，退出 0。
  两路连续事件均为次数 0 的 downloading → error，次数 1 的 0 → 18 → 33 → 46 → 58 → 77 →
  89 → 95 → 99 → 100。原 ID、创建时间、仓库、归属和 Worker 一致，CLI、GET 和列表均为 ready。
- 恢复。临时 Worker 435–437、ModelFile 44–49 按 ID 均为 404。仅删除无引用测试元数据，
  cleanup=false，核对归属、清单和文件后独立释放 5 份隔离下载、临时凭据和程序副本。
  临时服务、端口和定时恢复已撤销。原 Worker 17 PID 768509 及启动时间不变，Server 和
  原 Worker 四项探测均为 200。6 个 Worker、21 个文件、28 个 Docker 容器和 1 个 GPU 计算进程
  的 ID 集合保持一致。首轮期间外部新增 Model 49 和实例 149，位于 Worker 22，与测试
  ModelFile 49 属于不同资源，未操作。修复版复测前后 14 个模型、4 个实例及其他清单完全一致。
- 证据根目录为各机的 `~/.local/state/gpustack-rust-worker/evidence/`。106 的
  `m8dl6-106-1228a/` 保留构建、初始快照、reset、concurrent、cut、writes、两路 jsonl、
  verify 和 after。尾字母 b 的同名目录保留第二次续传、inspect、reset、initial 两路 jsonl、
  late-downloading、late-ready、msg-error、verify47 和 verify48。尾字母 c 保留修复版构建、
  failed-worker、final、retry-wait、两路 jsonl、verify 和 after。三组均有 cleanup 和 release。
  90 的 `m8dl6-106-1228a/` 保留 red、green、regular、all、clippy、fmt 和 make-lint 日志。
- 下一步见[实施计划](implementation-plan.md)。同 ID 重试不再受本次 409 阻塞。跨租户、在用删除、
  并发条件操作和真实断网仍未完整验收，不开放条件取消。未切换常驻 Worker 或修改 Server。

<a id="m8dl6-reference-protection"></a>
### 2026-12-28 M8-DL.6 · 106 的并发关联、共享进度与在用删除保护

- 状态 `m8dl6_reference_protection_verified`。90 与 106 源码 `0cff1ca6060516bb3c7cbbc0bb023061b3d52a4b`。
  Rust CLI 自报 `137e0c3d463b`，其后只有文档改动。二进制 SHA-256 为
  `fd1af4e502dd20f470e29680f9db2a57f033982496550029eaa5fb939fa4a7d5`。
  106 Rust Server 18091 自报 v2.2.3、cadc745，PID 4151955。
- 为隔离竞态，新建非默认 Docker Cluster 15 与模拟 Worker 438，均属于主体 1。
  用两张模拟 CUDA 设备约束调度。启动临时心跳、四路 Watch 和定时清理后，真实 CLI 提交
  `model deploy`，调度由 Server 完成。实例 scheduled 后用该 Worker 身份按 Rust 更新结构
  复查分配、填入端口并上报 initializing。进度受控，没有启动生产 Worker、vLLM 或 GPU 任务。
  模型采用 BAAI/bge-small-zh-v1.5、embedding、pooling、TP 1。未执行模型仓库中的远程代码。
- Model 50 的实例 150 已 scheduled，尚无文件。把独立预下载 POST 与该实例的 initializing PUT
  同时发出，两请求耗时区间重叠 451.68 ms，均返回 200。两路文件 Watch 只记录一次文件 51 创建。
  这是文件创建和部署内部关联的并发，Model POST 本身先完成。客户端时序无法证明数据库事务重叠。
- 上报 37% 后，Model 51 的实例 151 加入同一仓库，其第一个 downloading 事件即为 37%。
  150 和 151 都收到 62%。用 106 编译的 gpustack-model-hub 在独立目录下载真实权重，
  固定提交 `02ed473a14d4a4b3b9a61399080c77ccb485820b`，清单 SHA-256 为
  `a16a3c36b86886f890667ad716c2f78c67a43050c5af716ff565b31201928af2`。
  逐文件校验 14/14，192,250,194 字节，热复用无传输回调。上报 ready 后两个实例均收到
  100%、同一绝对目录并进入 starting。未声称在此轮达到 running。
- 用运维身份执行 `DELETE /v2/model-files/{id}?cleanup=false`。文件 51 在下载中有两个引用、
  就绪后有两个引用、删除 Model 50 只剩一个引用时均返回 409 Conflict，消息为
  `Model file is still in use.`。逐次复核文件和实例未变。删除 Model 51 并确认实例消失后，
  文件元数据可删，单项 404，磁盘 14/14 仍匹配。跨资源类型同号的 Model 51 与 ModelFile 51 独立核验。
- 文件 52 的删除与实例 152 初始化请求重叠 373.50 ms。关联成功、删除返回 409，
  实例继承 37% 并继续到 68%。上报 error 后实例同步 error、进度 68%、无路径。
  下载中与失败后删除均返回 409。移除 Model 52 后文件仍在，随即单独删除成功。
- 反向时序。文件 53 在实例 153 关联前被删，控制器新建 54。临时脚本错误假定成功 DELETE
  返回对象，首次未保留准确的响应时间。只按 Watch 与 GET 记录结果。修正临时脚本，用新模型复测。
  文件 55 的删除和实例 154 的初始化请求重叠 222.12 ms，均返回 200。两路 Watch 先见 55 删除，
  后见 56 从 0% 创建，原 37% 未继承。CLI 重复预下载得到 56 且更新时间未变。
  54、56 后续都同步至 64%，在用删除均被拒绝。只验证这两种可观察顺序，不推断所有并发顺序。
- 临时工具首次解析部署响应时把嵌套 model 当作顶层字段。经精确选择器、ID 和事件确认已创建
  Model 50，未重发。首次 ready 后工具仍要求空路径，修正为验证实际目录后沿用原任务。
  上述问题只涉及取证脚本，本轮没有修改产品代码或引入依赖。
- 恢复。5 个模型 50–54、5 个实例 150–154、6 个文件 51–56、Worker 438 与 Cluster 15
  逐一 GET 均为 404。运维和 Worker 两路文件各 22 个事件，剔除本地采样时间后完全相同。
  4 个集群、6 个 Worker、14 个模型、1 个实例、21 个文件、28 个 Docker 容器和 1 个 GPU 计算进程
  的前后 ID 集合完全一致。原 Worker 17 PID 768509 启动时间不变，4 个健康探测均为 200。
  核对摘要和归属后仅释放隔离下载和探针程序，撤销定时任务、临时身份及 Watch。
- 证据在 106 的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-ref-1228a/`。
  before/after.json、四路 jsonl、race0、checks、publish、protect、collide、failed、order、
  probe、manifest、audit、cleanup、release 和 evidence.sha256 对应各项记录。90 同名目录
  保留源码身份及 make-lint.log。90 缺 uv，仓库 make lint 未完成，另用本机 pre-commit 检查文档。
- 按[实施计划](implementation-plan.md)进入真实 GPU 回归准备。90 和 243 均有可见同一物理 GPU
  的 Python Worker。执行前需满足[设备隔离要求](charter.md)并核实停止与恢复范围。
  在用删除已覆盖，跨租户授权、条件取消、生产推理回归仍单独验收。

<a id="m8dl6-file-pages"></a>
### 2026-12-29 M8-DL.6 · 超过 100 条的文件分页与同租户节点隔离

- 状态 `m8dl6_file_pagination_and_worker_scope_verified`。源码与远端均为
  `881ce422f07dc579cb45d76bd5e95c31aa505384`。106 Rust Server 自报 v2.2.3、cadc745。
  106 CLI 自报 137e0c3d463b，SHA-256 为 `fd1af4e502dd20f470e29680f9db2a57f033982496550029eaa5fb939fa4a7d5`，
  至 881ce422 的产品代码一致。本轮只做真实 Server 和 CLI 联调，无产品源码或依赖变动。
- 在 106 新建非默认 Docker Cluster 16，注册处于维护状态的模拟 Worker 439、440，均为主体 1。
  用受保护的运维身份创建 102 条测试元数据，分别关联 101 条和 1 条。文件 ID 57–158，
  其中 58 属于 440。测试仓库名仅用于区分元数据，未启动下载、模型、实例或 GPU 工作负载。
- 运维身份和两个节点各自的凭据直连 Server。按 worker_id 查询，439 每页 100 条时返回
  100、1、0，每页 37 条时返回 37、37、27、0，440 均返回 1、0。两种页宽的总数、页数、
  越界空页、逐项内容和合并 ID 集合与创建结果一致。page=-1 全量回读 101 和 1。
  用真实 `model file list --worker` 按 ID 与精确名称各查一遍，结果一致。只看 CLI 会受到
  客户端二次过滤的影响，原始 HTTP 也单独比对。删除各一条后，默认分页总数为 100 和 0。
- 运维与节点身份分别订阅两个 worker_id，共四条 HTTP Watch。439 回放 101 条，
  收到文件 158 的 37% 和 57 的 62% 更新、158 删除。440 只收到 58 的初始记录、11% 更新和删除。
  每个节点的两路事件按类型、文件 ID、节点 ID、进度逐条一致。共 104 和 3 条，未见另一节点的事件。
- 同集群内 440 身份指定 439 查询，返回 200 空集合和 total=0，单项 GET 57 返回 404。
  以两个临时节点身份对 57 发送相同的进度 PUT，440 返回 404，运维回读完整对象未变。
  439 返回 200，进度与运维回读一致。只使用隔离记录。未覆盖跨租户身份、跨节点 reset、
  删除授权、改派或重连，A09 仍有未验项。
- 取证修正。临时工具早期将第二节点请求的身份标签记成 operator，旧标签不作身份判据。
  修正后一次复测写入 64%，断言仍要求 63%，丢弃该次断言结果。单项回读确认 64% 后，
  使用 finalput.py 完成 65% 对照，见 finalput.log 及标明 worker-440、worker-439 的 http.log。
- 清理。删除只针对已核对来源、归属、ID 和创建时间的临时对象，文件使用 cleanup=false。
  102 个文件、2 个 Worker 和 1 个集群逐项 GET 均为 404。移除临时凭据目录，撤销恢复定时器。
  4 个集群、6 个 Worker、14 个模型、1 个实例、21 个文件、28 个 Docker 容器、1 个 GPU 计算
  进程的前后 ID 集合一致。原 Worker 17 启动时间不变，Server 和 Worker 的 4 个健康探测均为 200。
- 证据位于 106 的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-pages-1229a/`。
  before/after.json、pages.log、cli-*.json、四路 jsonl、streams.log、access.json、finalput.log、
  cleanup.log、audit.log 和 evidence.sha256。校验清单的 SHA-256 为
  `513bef0a1f377604ce949ce40a998dee52e7a3f01d040ff4f520d11ce1279812`。
- 下一步准备 A04 和首次推理回归。90 使用 Rust 1.99.1 从 881ce422 按锁文件离线构建，
  独立二进制位于 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-gpu-1229a/worker-test`，
  SHA-256 为 `f2767d2589d9bc74b813abba6d3f5c5c08bc5783975fae0ee311e245e1dcde16`。
  validate-config、镜像、端口和原进程检查通过。90 Python Server 中待定实例 53 和 55 只匹配
  离线 Worker 5，106 没有向 90 分配实例。这些是当次只读观察。尚未停服务或使用 GPU。
  正式执行需确认本次维护范围并复查两端分配和 GPU 空闲。90 上 make lint 因缺少 uv 未完成。

<a id="m8dl6-file-snapshot"></a>
### 2026-12-29 M8-DL.6 · 全量文件快照完整性校验

- 状态 `m8dl6_file_snapshot_guard_verified`。上一轮 106 正常返回完整列表。
  检查异常响应处理时发现，控制面全量同步与 CLI 普通列表直接使用 items，
  运行时和重复创建后的查询才检查总数。相同 ID 还会在按 ID 建表时静默覆盖。
  这项风险由构造响应离线复现，没有证据表明 106 实际丢失了第 101 条记录。
- 基线 5c916fc3。新增用例先在旧版复现两项失败。客户端接受重复 ID，CLI 对总数 2、
  实收 1 的响应正常输出。修复提交 `f31fd94b7e6c0201ccb1ea727c2216a6f94654ba`。
  `ServerClient::list_model_files` 在本地过滤前核对 total 和原始条数，另用集合检测重复 ID。
  校验失败返回契约错误。已运行的 Worker 沿用全量同步失败处理，保留上次有效快照，
  CLI 不展示不完整的成功结果。移除两处重复检查。无新增依赖，未修改 API、数据库或命令参数。
- 正例覆盖 101 条唯一记录、每页元数据仍为 100 的全量响应。反例覆盖重复 ID、
  total 大于及小于实际长度、CLI 缺项。调整两组旧夹具的总数与唯一 ID，保留跨节点、
  跨归属的本地二次过滤和敏感字段清理断言。异常校验仅限 ModelFile 全量列表，
  无法识别服务端同时少报条数和 total 且其余 ID 均唯一的情况。
- Rust 1.99.1、锁定依赖、离线。90 常规工作区 395 项和全目标全特性 401 项通过，
  两组均无失败或忽略，fmt、Clippy -D warnings 与 git diff --check 均通过。
  make lint 因缺 uv 未完成。Windows 独立工作树另用 pre-commit 检查。
- 106 单独构建同提交的 CLI，以运维身份只读对照 Server。对节点 17、22、24 分别按 ID 和精确名称
  调用 model file list，4、5、3 条记录的 ID、状态和所属节点全部与原始 HTTP 一致。
  两台主机均保留原有调试二进制，常驻 Rust Worker 进程可执行文件校验不变。
- 证据在两台主机的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-sync-1229a/`。
  90 包括 red/green-client、red/green-cli、regular、all、clippy、fmt、build 和 make-lint 日志。
  106 包括 verify.py、verify.log 和 verified.json。两端保留 version.json 和 binaries.sha256。
  本次准备的 90 worker-test SHA-256 为 `6855ca29c41dca3f927b60f0cd54d2060b41e213c13518e3c1fd1faf65d27160`，
  106 gpustack-rs 为 `9b76301563cc1c44d9482fcee4cdc213e1d9d2cc2874066e3439288544371008`。
- GPU 回归改用这两个 f31fd94b 构建。90 的 host.sh 和 106 的 base.py 均已更新路径，
  仍在各自 `evidence/m8dl6-gpu-1229a/`。原 881ce422 构建只作准备记录。
  90 新程序已通过配置验证和现场预检。尚未设置本轮维护定时器，未暂停任何服务。
  开窗前重查两台 Server 分配、进程身份、设备和网络，先准备超时恢复，再进入 BGE 冷启动。

<a id="m8dl6-gpu1-bge"></a>
### 2026-12-29 M8-DL.6 · 90 GPU1 的 BGE 完整冷启动、缓存复用和首次推理

- 状态 `m8dl6_bge_gpu1_reuse_verified_first_request_503`。A04 冷启动和 A06 的复用行为通过。
  A12 稳态向量请求通过，首次 running 后经 Server 的两次即时推理均为 503。
  [给 Server 开发者的说明](rust-server-inference-readiness-gap.md)含时间线、分层对照和复现方法。
- 预检与变更。原定 GPU0 上出现独立用户会话的 vLLM PID 771397，卡占用 67,133 MiB。
  首次检查在停止服务前退出。用户明确改用 GPU1。90 和 106 的 HEAD 均为 0358b2e4，
  产品代码与[已校验的两个 f31fd94b 构建](#m8dl6-file-snapshot)一致。106 Server 18091
  自报 Rust v2.2.3、cadc745，PID 4151955。90 的 Python Server 实例 53 和 55 仍为未分配的
  pending，只选离线节点 5。106 无指向原 Worker 22 的实例。
- 先在 106 安排 15 分钟后删除测试模型并等待 Worker 停止，再在 90 安排 18 分钟后恢复。
  22:10:27 UTC+8 起挂起原 Rust Worker PID 3664310、停止 Python 容器 68cd9a516eb2。
  用独立目录、24150 和 24151 端口执行 worker run，注册 Worker 441、Cluster 1。
  两台 Server 持续运行。GPU1 UUID 为 GPU-b1f89e65-e9c4-26f5-a306-8a520df07708。
  106 的三个 Watch 均在部署前建立。CLI 显式选择 GPU1，实例索引和 Docker DeviceRequests
  均核对通过，两个先后运行的容器各仅绑定该 UUID。原 GPU0 进程启动时间未变。
- 固定 BAAI/bge-small-zh-v1.5、提交 02ed473a14d4a4b3b9a61399080c77ccb485820b，
  vLLM 0.25.1、TP 1、embedding、pooling、长度 512、显存比例 0.1、auto、eager。
  镜像为 `quay.io/gpustack/runner@sha256:f9c58b163ec7eb537404c7d268f3d96e101cbf19e05acb8df6b7637f9e64c3af`。
- 冷启动未预下载。一次 model deploy 创建 Model 55、实例 155。pending → analyzing →
  scheduled → initializing → downloading → starting → running。文件 159 从创建到 ready
  约 12.723 秒。文件与实例均收到 0、22、31、73、99、100%。四舍五入到毫秒的
  CLI --wait 耗时 105.611 秒，退出 0。容器 4d8e522fe153。删除 55、确认实例和容器消失，
  保留 ready 文件 159。文件与实例分属不同事件流，按各自流内顺序和单项响应判定。
- 复用。Model 56、实例 156 从 initializing 直接到 starting，进度 100%，随后 running。
  CLI 等待 80.835 秒，退出 0，容器 95f1ab06689f。无新增文件事件，159 的 ID、目录、
  更新时间、尝试次数 0 均一致。两次目录均以相同绝对路径只读挂载。清单 SHA-256 为
  `a16a3c36b86886f890667ad716c2f78c67a43050c5af716ff565b31201928af2`。
  14 个文件共 192,250,194 字节，冷、热、回收后三次逐项检查哈希、inode、mtime 和 ctime 一致。
  按临时 Worker 进程及其线程的 443 连接和原始读取返回值统计，冷启动 7 个连接、
  192,579,464 字节，含传输开销。复用轮 0 个连接、0 字节。未采集传输正文。
- 首次请求。106 在 running 事件后约 1.05 和 0.74 毫秒分别发起请求，均返回 503。
  同期模型列表均不可见。两轮收到 ready_replicas=1 分别晚 4.004 和 2.156 秒。
  热复用时 90 独立 Watch 触发的 Worker 直连首次即为 200。106 后续三次探测为
  `No healthy deployment target`，+2.459 秒发出的探测返回 200。上线前需单独复测该时间差。
- 两轮后续 CLI 批量 float 和单条 Base64 均一次成功。每条 512 维且有限，两条不同。
  Base64 解码 2,048 字节，第一条与其 float 结果最大绝对差约 1.39e-17。
  冷热首批第一条完全相同，第二条最大绝对差 0.0002965182，余弦相似度 0.999999584。
  热部署再请求两次同批文本，均与冷启动逐值一致。不承诺逐位可重复。
  infer.py 的两轮末尾断言因即时 503 失败，保留失败记录，稳态成功未替代首次结果。
- 回收。删除 156 时观察到一次协调 HTTP 404。确认容器已消失后即停止临时 Worker，
  当时 156 的本地 manifest、缓存、日志仍在。未等到第二次完整清理事件，不能判定自动回收全部完成。
  22:19:44 前已恢复原进程和精确容器，两端定时器和实验服务均已撤销。
  55、56、155、156、159、441 逐项查询均为 404。文件只删元数据。106 资源 ID 与测试前相同。
  再次核对临时 Worker 身份、容器归属、路径和文件指纹后，显式清理本次 90 隔离目录与临时凭据。
  GPU1 显存回到 0 MiB，GPU0 原任务仍在，五个服务探测均为 200。
- 现场变化。首次比较 Docker 全量集合时发现新增无 GPU 请求的外部容器，暂停并核对后
  改为检查基线容器全部仍在、实验容器为零、目标卡空闲。只调整取证脚本 observe.py 的集合判断。
  回收快照 24 个基线容器都在，另有 8 个新增 ID，未操作任何外部容器。保留初始和最终脚本摘要。
- 双端证据在各自 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-gpu-1229a/`。
  106 的 evidence.sha256 摘要为 `ea2059dbfe034d57c546c1ad20cf041e240c2d4d854ede063990323668d6bb63`，
  含 Watch、timing.log、CLI 原始结果、delta.json、audit.log。90 为
  `9a0cfeb03926dd7fd5d740cd87ecfb3231ec4f1d791cd11e33a0692bc4e28126`，
  包括 enter/resume、worker.log、route.log、传输统计、容器摘要、三次文件校验、
  remaining-manifest.json 和 release.log。90 的 make lint 仍缺 uv，本轮无产品代码变更。
- 本次维护窗口已关闭。下一步对照 Server 的健康目标选择与事件发布时序，在修复或明确信号后
  复测冷、热首次推理。下轮回收须等完整清理结果和本地状态消失后再结束 Worker。
  原有跨租户、真实故障、大文件及本地部署共存等未验项仍独立跟踪。

<a id="m8dl6-cleanup-recovery"></a>
### 2026-12-30 M8-DL.6 · 删除中断、旧快照与仓库复用回归

- 状态 `m8dl6_cleanup_recovery_offline_verified`。基线 def2b643。提交 88a68a02 和 e23e2500
  只改 Worker 测试。生产逻辑、接口、依赖和常驻程序保持原状。没有开启新的维护窗口。
- 复核[上次窗口](#m8dl6-gpu1-bge)。实例 155 有 `outcome=deleted container_removed=true`。
  156 在多条 running 对账记录之后出现一次 HTTP 404，随后收到终止信号。现场没有对应的
  deleted 记录。Docker 已移除容器，清理脚本接管前仍有 manifest、实例缓存和日志。
  `confirm_instance_deleted` 会接受实例 GET 的两类 404。在最后一次确认后才清本地状态。
  历史日志未标注具体失败请求，不能据此断言 156 的 404 来自哪个 GET 或认定唯一根因。
- 真实文件系统、模拟 Server、Docker 与健康探针。用旧 running 快照对账，实例 GET 返回 404，
  观察到失败且没有 stop/remove。收到移除实例的快照后，对账结束并撤销路由。另一用例让
  Docker 删除成功后阻塞实例读取，向运行循环发送关闭信号，确认三类状态仍在。再对账时如
  Server 仍返回实例则保留文件，确认已删后仅清目标文件。另一个实例的日志内容未变。
  Docker stop 和 remove 累计各一次。该用例验证同一协调器重新对账，未模拟进程跨重启。
- ModelScope 用例从模拟下载生成真实的临时仓库。移除实例 301 后，运行记录、缓存和日志均消失，
  模型内容不变。实例 302 复用同一已发布目录，通过只读挂载和就绪检查。另有既有用例验证
  远程实例处于 downloading 和 error 时本地运行实例路由保持、容器不重启。
- 90 主机使用独立 Cargo 输出目录、Rust 1.99.1 和锁定依赖离线验证。工作区 398 项、
  全目标全特性 404 项均通过，无失败、忽略。包含上述场景的 48 项协调器测试连续 20 轮通过。
  fmt、全目标全特性 Clippy -D warnings、git diff --check 通过。make lint 因缺 uv 未完成。
  两端证据目录为各自的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-local-1230a/`。
  90 的 tests.sha256 摘要为 `9e84fd1f03c75f0760a3bcbda64a915ed1a8c93a0941082aef43c45612812e02`。
- A12 仅做了联调准备。两端复用[已核对的 f31fd94b 构建](#m8dl6-file-snapshot)。90 检查
  worker validate-config、既有进程、镜像、GPU1、端口、本地 Qwen2.5-0.5B-Instruct 的 10 个文件摘要。
  106 预检首次因新增 scheduled 实例 158 停止。核实 Model 57 的 GPU UUID 唯一属于节点 24
  （243），与 90 两卡不同。只为该绑定放行预检，仍拒绝 90 已分配、未分配或其他未就绪任务。
  重查时共 6 个节点、15 个模型、2 个实例和 22 条文件记录。未修改任何业务资源。
- 预备脚本清单 scripts.sha256 的 SHA-256 分别为 90 的
  `be315366801f0cdaa553ba90cc78bf9bedbcfac15befab1151d1a3382fd0ce9f` 和 106 的
  `ef9eb3144f2d28c7a7135ec021579c260998fe289487269ecd09c61c6c4c0e59`。
  尚未启动定时任务。确认维护窗口后，复查两端基线并启用超时回滚，先开 Watch，再以 GPU1
  部署本地模型。连续调用 chat，向同一 Worker 提交一次不存在仓库的独立预下载，比较前后
  实例、容器、路由和原始文件。独立预下载不覆盖远程部署失败的完整调度路径。
  回收须等 deleted 结果、容器及实例三类文件消失，再结束临时 Worker 并复核服务恢复。

<a id="m8dl6-local-failure"></a>
### 2026-12-30 M8-DL.6 · GPU1 本地 Qwen 与独立预下载失败共存

- 状态 `m8dl6_local_chat_and_cleanup_verified`。A12 的本地模型共存与本地实例自动清理通过。
  本次用户确认的窗口已关闭。双端源码 7afa07bf，复用[双端 f31fd94b 构建](#m8dl6-file-snapshot)，
  Rust Server v2.2.3、cadc745。90 原常驻程序和工作树调试二进制均未替换。
- 相对[准备阶段](#m8dl6-cleanup-recovery)，243 上 Model 57 的实例 158 已被 159 替换，
  新增 ready 文件 162。核对实例、文件、仓库和绑定的 GPU UUID 后保留最初发现快照
  before-discovery.json，并以开窗时的 before.json 为恢复基线。原实例 133、159 正在运行。
  90 的 GPU0 由独立 tmux 会话占用，GPU1 空闲，Python Server 实例 53、55 未分配且仅选择
  离线 Worker 5。两台 Server 全程保留。
- 时间均为 UTC+8。106 在 10:19:27 启用 15 分钟回滚，90 在暂停前启用 18 分钟恢复。
  10:19:41 挂起原 Rust Worker 22 的 PID 3664310，停止 Python 容器 68cd9a516eb2。
  临时 Worker 442 通过 worker run 注册，端口 24150、24151。106 在部署前打开三个 Watch。
- 106 执行 model deploy --local-path，固定 `/home/wujiaxing2/flowscale-system-validation/models/Qwen2.5-0.5B-Instruct`。
  镜像沿用[上一轮 vLLM 0.25.1 摘要](#m8dl6-gpu1-bge)，TP 1、长度 1024、显存比例 0.15、
  auto、eager。Model 58、实例 160、文件 163。实例 pending → scheduled → initializing →
  starting → running。Server 创建本地文件记录时已为 ready，进度和大小为空，解析路径正确。
  CLI --wait 用时 94.834 秒，退出 0。容器 a646401df401 仅绑定 GPU1
  `GPU-b1f89e65-e9c4-26f5-a306-8a520df07708`，模型目录同路径只读挂载。
- 先调用 inference chat 和 HTTP，再向同一 Worker 执行一次 model file download --wait，
  仓库为预期不存在的 GPUStackTest/m8dl6-missing-1230a-8de40ba3。文件 164 的 Watch
  从 downloading 到 error 间隔 1.998 秒，进度 0，未发布路径。Worker 上报通用失败消息，
  单项 GET 确认 error，CLI 等待 3.567 秒，退出 30。没有将上游具体 HTTP 状态作为结论。
- 经 106 Server 的 2 次 CLI 对话和 9 次 HTTP 探测均返回非空文本，vLLM 记录 11 次
  POST /v1/chat/completions，全部 200。按 106 同一时钟，5 次探测在下载命令等待期内发起，
  3 次与 downloading 至 error 的事件区间重叠，其中 2 次完整落在区间内。故障前后本地模型、
  实例及文件的选定字段相同。按临时 Worker 的 UUID 过滤 Docker 事件，仅一次 create/start，
  容器 ID、启动时间一致，重启 0 次。Docker 事件模板首次使用 .ID 取值报错，改用 .Actor.ID
  从开窗时间重新读取事件，不重新部署。
- 删除 Model 58 后，90 按约半秒间隔采样。10:24:51.906 Docker 报告 destroy，
  10:24:52.136 容器已消失，manifest、实例缓存和日志仍在，尚无 deleted 结果。
  10:24:52.653 三类文件均消失，Worker 已记录 `outcome=deleted container_removed=true`。
  0.517 秒为两次采样的间隔。实际清理完成时间位于其间。确认后才终止临时 Worker。
  该现象印证了单独等待容器消失的风险，不能确定[实例 156 的历史 404](#m8dl6-gpu1-bge)来自哪个请求。
- 10:25:06 开始恢复，10:25:37 两个原 Worker 健康。106 对文件 163、164 使用 cleanup=false
  删除元数据，再删 Worker 442。模型、实例、两个文件和节点的单项 GET 均为 404。
  6 节点、15 模型、2 实例、23 文件的 ID 集合与开窗前相同，133 和 159 仍在运行。
  90 的 10 个源文件 SHA-256 未变，GPU0 原进程 PID 2653404 启动时间未变，GPU1 为 0 MiB。
  两端定时器和监听均已停止，临时运行目录与凭据已清理。两台 Server、原 Rust Worker、
  Python Worker 和指标端点复查均为 HTTP 200。
- 证据位于两台主机各自的 `~/.local/state/gpustack-rust-worker/evidence/m8dl6-local-1230a/`。
  90 的 runtime.sha256 摘要为 `04a5d83ece8c0f62e3504a63d82e8712ffb46a029987e56ae94e39bf1527200b`，
  含 docker.events、前后容器记录、cleanup.jsonl、worker.log、resume.log 及源文件摘要。
  106 为 `285eb02f1bc745820058ef9d4c81e8292b994e5446c11ee0b0a3fa4d89438d4a`，
  含 Watch、probes.jsonl、timing.log、concluded.log、audit.log 和两次 CLI 对话。
- 本次只验证独立预下载失败与本地模型共存。未测远程 model deploy 在下载失败时的调度全链路，
  未在 running 事件到达后立即调用 embeddings。首次推理 503 保留跟踪。下一步优先复核跨租户
  测试身份与访问范围，随后安排受控故障和大文件验证。不得复用本次已结束的维护窗口。
