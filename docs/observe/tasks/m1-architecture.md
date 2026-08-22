# M1 Architecture Boundary：Agent-owned authoring

## Goal

让外部 Agent 负责课程内容推理与生成，open-course 只提供确定性的课程文档读取、批量
修改、校验和 `.cr` 持久化能力。

## Context

- M0 已提供 Course、Stage/Scene/Action 校验、raw-preserving `.cr` 和 runtime append-only。
- 已实现的 `oc-generate` Provider/提示词/重试链属于被本次决策取代的探索实现；真实模型
  测试证明第二个不可观察的 LLM 循环不适合作为 Agent 工具内核。
- OpenPencil 的对应边界是：`batch_get` 定向读取，`batch_design` 基于快照校验并返回
  command，host 再 apply；`lint_document` 返回结构化问题；CLI 只映射 MCP。
- `oc-mcp` 继续作为逻辑中心，CLI 和后续 stdio MCP 复用同一 command/apply 语义。
- CLI 当前把底层 I/O 失败折叠为同一条文本，Agent 和人类无法区分缺少输入、无法读取、无法
  创建临时文件或原子替换失败。

## Global Constraints

- 外部 Agent 是唯一推理平面；发布二进制不请求 LLM、不读取 Provider key、不选择模型、
  不执行 prompt/repair 状态机。
- 最小 authoring 工具固定为 `course_create`、`course_get`、`course_apply`、
  `course_validate`。
- `course_get` 支持按 outline、stage、scene ids 定向取回上下文，避免每轮传输整门课程。
- `course_apply` 接受结构化批量操作；M1 至少支持 Scene add/replace。整批先在容器快照上
  模拟和校验，任一操作失败则整批无 command、无文件变更。
- 写工具保持 `&self -> outcome + command`；host/CLI 只在成功后 apply 并原子保存。
- 校验问题返回稳定的 operation index/code/path/message，供 Agent 修正后重试。
- CLI 文件错误必须同时表达失败动作和调用方给出的目标路径；底层 OS 原因只作为 source 显示，
  不回显文件内容或凭据。
- M0 格式版本、unknown-field preservation、runtime append-only 契约保持兼容。

## Forbidden

- 不在 open-course 内调用 LLM、保存 key、拼 prompt 或执行模型修复重试。
- 不用不透明字符串 JSON 绕过结构化参数和 typed errors。
- 不让 CLI/transport 复制 DSL、manifest、revision、ZIP 或批处理逻辑。
- 不执行 best-effort 半批次写入；M1 的 `course_apply` 默认且仅支持事务式语义。
- 不以预制课程或测试专属分支冒充 Agent 工具调用成功。
- 不提前实现 viewer、播放、tutor、analytics、导出或网络 MCP transport。

## Global Acceptance

- 无 Provider 环境变量、无网络时，Agent 输入可创建课程、批量加入 slide/quiz、定向读取并
  校验，产物 reload 后合法且保留 actions。
- 批量更新只改变目标 Scene 与 manifest revision/history，runtime、未知字段和其他条目保留。
- 坏批次返回逐操作可修复错误，失败前后目标文件不存在或字节完全一致。
- 发布依赖图不含 `oc-generate`、HTTP client 或 LLM SDK。
- workspace fmt/build/check/test/clippy、边界脚本和 cargo-deny 通过。

## Key Risks

1. Scene schema 较大，需要精确 input schema、定向 read 和结构化 validation 共同降低重试成本。
2. 快照验证与真实 apply 间必须避免 revision 漂移和错误的成功回执。
3. 移除已提交但未发布的生成路径是一次 pre-release contract replacement，文档和测试必须
   同步清除旧心智模型。

## Architecture Escalation Conditions

- 标准 MCP nested JSON 无法表达 Stage/Scene/operations，必须退回不透明字符串协议。
- Agent-first authoring 必须修改 `.cr` 格式或放宽 M0 DSL 校验。
- 原子批量 apply 无法复用现有 Container/command 边界。
- 现有生成 API 已形成发布兼容承诺，而非 0.1.0 开发期接口。
