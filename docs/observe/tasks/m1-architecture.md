# M1 Architecture Boundary

## Goal

让 open-course 能从主题生成、检查和局部重生成一门结构合法的课程，并通过 MCP 逻辑层
和薄 CLI 产出可重新加载的 `.cr` 文件。

## Context

- `oc-dsl` 已提供 `Course`、Stage/Scene/Action 及 validate/normalize/migrate。
- `oc-format` 已提供 raw-preserving `.cr`、`scenes/*.json`、prompt 普通条目和 runtime
  append-only 接口。
- `oc-generate`、`oc-mcp` 目前只有模块说明；CLI 只打印版本。
- 依赖方向固定为 `oc-generate -> oc-dsl`，`oc-mcp` 组合 generate/format，CLI 只依赖
  `oc-mcp`。

## Global Constraints

- 模型响应是不可信输入；进入 Course 或 `.cr` 前必须完成解析和 DSL 校验。
- 生成与修复重试必须有明确上限；失败返回 typed error，不留下部分课程或半写文件。
- Provider 的网络、认证和超时职责只在 `oc-generate`；API key 不进入 prompt 快照、
  错误、日志或生成产物。
- Prompt 作为版本化资产内嵌；每次生成返回实际使用的 prompt 快照，供上层写入
  `prompts/`。
- 生成逻辑不读取系统时钟和随机全局状态；ID、时间及确定性参数由调用方提供或通过
  可替换接缝注入。
- 写工具遵守 validate-then-command：工具不直接修改文档或路径，只有显式 apply 才落地。
- M0 的 DSL、格式版本、raw-preserving、未来版本拒写和 runtime append-only 契约保持
  向后兼容。

## Forbidden

- 不让 `oc-generate` 依赖 `oc-format`、`oc-mcp` 或其他能力 crate。
- 不把 provider 专属响应结构泄露为生成管线的领域接口。
- 不通过放宽校验、吞掉坏 scene、无限重试或硬编码演示课程让生成“成功”。
- 不在测试中访问真实 LLM、真实 API key 或公网。
- 不在 CLI 复制 prompt、校验、重试、manifest 或容器业务逻辑。
- 不顺手实现 viewer、播放、tutor、analytics、PPTX、TTS 或完整 MCP stdio server。

## Global Acceptance

```bash
cargo fmt --check
cargo check --workspace --offline
cargo test --workspace --offline
cargo clippy --workspace --offline -- -D warnings
tools/check-all.sh
```

另需一条确定性的端到端测试证明：主题经 fake provider 生成课程，保存为 `.cr`，重新
加载后 Course 校验通过；失败场景不产生或覆盖目标文件。

## Key Risks

1. Provider transport 选择可能把 async/runtime 依赖扩散到整个 workspace。
2. 模型输出修复策略可能悄悄改变 DSL 语义或造成非确定性重试。
3. create/regen 同时涉及外部调用和本地写入，错误顺序不当会留下部分状态。
4. Prompt 资产的来源、许可证或版本未固定会使生成不可复现。

## Architecture Escalation Conditions

- 需要修改 M0 的公开 DSL、`.cr` 格式或版本兼容规则。
- 需要把网络/async 依赖加入 `oc-dsl`、`oc-format` 或 workspace 公共依赖。
- 无法在不暴露 provider 专属结构的情况下表达生成请求/响应。
- create/regen 无法遵守“失败无落地副作用”的命令边界。
- 需要新增数据库、守护进程、消息队列或其他基础设施。

