# M1-05：让 CLI 文件错误可诊断

## 状态

done

## 目标

当 `opencourse` 无法读取输入、加载课程、写入临时文件或原子替换目标文件时，让 Agent 和
人类知道失败动作与调用方给出的路径，而不是只得到笼统的 `file operation failed`。

## 范围

包含 CLI 文件 I/O 的错误边界、回归测试和最小使用说明。输入 Stage 与 operations 仍由调用
Agent 或用户提供；本任务不让 CLI 自动生成课程内容。

不包含 `.cr` 格式、DSL、`oc-mcp` authoring 语义、MCP stdio、Provider 或模型能力。

## 约束

- `oc-cli` 仍然只是参数、文件桥接与输出层，不能复制 `oc-mcp` 的校验或业务逻辑。
- 错误保留 typed-error/source 链；显示失败动作与调用方路径，但不显示文件内容、环境变量或凭据。
- 缺少或不可读输入不能创建/改写 `.cr`；原子保存失败不能破坏已有目标。
- 诊断契约应跨平台稳定：动作和路径可断言，OS 错误文本仅作为补充信息。

## 禁止

- 用一个通用 I/O 文案吞掉路径或根因。
- 为了使示例成功而隐式创建 `stage.json`、`scenes.json` 或预制课程。
- 放宽 DSL 校验、覆盖保护或原子保存语义。

## 验收

- `cargo test -p oc-cli --offline` 通过，且覆盖缺失 Stage、operations、course 三种输入路径。
- 每个上述失败都包含稳定的失败动作和原样路径；不存在的输入不会创建输出，也不会修改已有
  `.cr`。
- 正常的 create/apply/get/validate 往返测试保持通过。
- README 明确 Stage/operations 是调用方输入，`.cr` 是工具产物，并给出从 `target/debug` 执行时
  使用路径的正确示例或等价说明。
- `cargo check --workspace --offline`、`cargo clippy --workspace --offline -- -D warnings`、
  `cargo fmt --all --check` 与 `tools/check-all.sh` 全部通过。

## 风险等级

L2（Agent-facing CLI 错误契约）。

## 升级条件

- 要得到安全、跨平台的诊断必须改变 `oc-format` 的公开错误契约。
- 目标平台的 rename/replace 语义导致无法同时保持原子性与可诊断失败。

## 交付

稳定错误形态为 `opencourse: failed to <action> <path>: <OS source>`；回归测试覆盖缺失
Stage、operations、course，且证明没有副作用。`cargo test -p oc-cli --offline`（6 通过）、
workspace check/test/clippy/fmt、边界脚本和 cargo-deny 均已通过。
