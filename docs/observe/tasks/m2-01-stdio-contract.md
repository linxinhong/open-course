# M2-01：建立 MCP stdio 生命周期与四工具契约

## 状态

ready

## 目标

让 `opencourse mcp` 完成标准 MCP 生命周期，并固定 `course_create`、`course_get`、
`course_apply`、`course_validate` 的 agent-facing schema。

## 范围

包含 stdio framing/lifecycle、server identity/capabilities、四工具 schema、nested JSON 参数、
协议 typed error、可注入 handler 和精确工具数测试。不包含文件写入、authoring 业务、任何
Provider、resources/prompts 或网络 transport。

## 约束

- stdout 只输出协议；未知方法、未知工具、坏 JSON/nested 参数返回标准错误且 server 继续。
- schema 与请求反序列化同源或由精确契约测试锁定。
- 不依赖任何模型配置即可 initialize/list tools。
- 新依赖满足 MSRV、cargo-deny 和三平台单二进制构建。

## 禁止

- 手写非标准协议；用字符串字段承载 Stage/Scene/operations；在 wire 层硬编码课程结果。

## 验收

- `cargo test -p oc-mcp mcp_wire --offline` 通过。
- 内存 stdio 测试覆盖 initialize/list/call/shutdown、EOF、坏 JSON、未知方法/工具。
- tools/list 精确返回四工具，required/optional、nested Scene 和 operations schema 有快照断言。
- `opencourse mcp --help` 可发现且无需任何 Provider 环境变量。
- workspace check、目标 clippy、边界脚本和 cargo-deny 通过。

## 依赖

M1-04 完成。

## 风险等级

L3。

## 升级条件

SDK 无法满足 nested schema、MSRV、许可或三平台要求。

## 交付

报告协议版本、capabilities、四工具 schema 和生命周期证据；未经授权不提交或 push。
