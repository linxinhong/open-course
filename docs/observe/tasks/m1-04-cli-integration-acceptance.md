# M1-04：切换为 Agent-owned authoring 并完成离线验收

## 状态

blocked（本地验收通过，仅待 push 后取得当前变更的三平台 CI 证据）

## 目标

移除发布路径中的内置 LLM/Provider 编排，建立 OpenPencil 风格的 read → batch command →
apply → validate authoring 内核，并用薄 CLI 证明全链路离线可用。

## 范围

包含：

- `course_create`：由结构化 Stage 创建空课程容器；
- `course_get`：读取 outline、Stage 或指定 Scene；
- `course_apply`：事务式批量 add/replace Scene，返回结果与 command；
- `course_validate`：返回结构化 DSL issues；
- 从发布依赖图移除 `oc-generate`、HTTP Provider、API key 环境变量和生成式 CLI；
- 四项能力的 CLI 映射、JSON 文件/stdin 输入、原子保存和离线端到端测试；
- crate map、设计、README、测试矩阵和 observe 状态同步。

不包含：MCP stdio transport、任何内置 LLM/prompt/repair、Scene remove/reorder、viewer、播放、
tutor、analytics、导出或 PDF 输入。

## 约束

- tool 基于不可变 Container 快照工作；写工具只返回 command，调用方成功后才 apply。
- `course_apply` 任一 operation 失败时整批回滚；错误包含 operation index/code/path/message。
- replace 由领域层维护 `contentRev` 和 manifest revision/history，Agent 不能绕过版本语义。
- 默认拒绝覆盖目标；显式覆盖使用同目录临时文件原子替换，失败保留原字节。
- CLI 只做参数/JSON 输入输出/文件桥接，不承载 authoring 业务。
- 自动化测试无 key、无公网，可并行且可重复运行。

## 禁止

- 在 CLI 复制 Stage/Scene 校验、batch 模拟、revision、manifest 或 ZIP 逻辑。
- 保留隐藏 Provider fallback、测试 Provider 或环境变量触发的模型路径。
- 用字符串化 JSON 字段代替标准 nested object/array。
- 执行 best-effort 部分批次，或为 Agent 输出放宽 M0 不变量。

## 验收

- `cargo tree -p oc-cli` 不含 `oc-generate`、`reqwest` 或其他 HTTP client。
- `cargo test -p oc-mcp agent_authoring --offline` 与 `cargo test -p oc-cli --offline` 通过。
- 端到端完成：Stage create → 一批 slide/quiz add → get/validate → `.cr` reload；Course
  合法且 actions 保留。
- replace 只更新目标 Scene 与 manifest revision/history，runtime、未知字段和其他条目不变。
- 坏批次的第二项能证明第一项也未落地；另覆盖 stageId 不匹配、未来格式、目标存在、
  不可写目录和保存失败。
- `opencourse --help` 只展示 deterministic authoring 命令，运行不需要 Provider 环境变量。
- workspace fmt/build/check/test/clippy、`tools/check-all.sh`、cargo-deny 与 GitHub 三平台 CI
  全部通过并记录证据。

## 依赖

M0 容器/DSL 与 M1-03 command/apply 形态；允许替换尚未发布的生成式 M1 契约。

## 风险等级

L4（公共工具契约纠偏与发布依赖移除）。

## 升级条件

- structured batch 无法由 serde/MCP schema 表达。
- 需要改变 `.cr`、M0 validation 或 runtime 契约。
- 快照验证与 apply 无法保证整批原子性。

## 交付

报告四项工具、移除的 Provider 面、批次回滚、Agent 输入端到端、文档与所有门禁；未经
用户另行授权不提交或 push。
