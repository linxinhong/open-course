# M1-01：建立 LLM Provider 边界与首个生产适配器

## 状态

completed

## 目标

让 `oc-generate` 拥有稳定、provider-agnostic 的模型调用契约、typed error 分类和一个
可由 CLI 配置的 OpenAI-compatible 生产适配器，同时保持生成管线可用 fake provider
完全离线测试。

## 范围

包含：

- 文本生成请求/响应的最小领域契约；
- Provider 调用接缝与确定性 fake；
- 认证、限流、超时、transport、响应过大和 provider 响应错误的 typed error；
- OpenAI-compatible endpoint/model/API key 配置与一次文本生成调用；
- 超时、响应体大小和错误内容的安全边界；
- 新依赖的 MSRV、许可证和 `cargo-deny` 兼容性说明。

不包含：

- 课程 outline/scene prompt 和状态机；
- 多 provider 自动路由、流式输出、工具调用、图片生成；
- 配置文件格式、MCP 工具或 CLI 参数解析。

## 约束

- `oc-generate` 只能向下依赖 `oc-dsl`；HTTP/async 依赖不得进入 `oc-dsl` 或
  `oc-format`。
- 领域接口不得暴露 OpenAI-compatible JSON 类型。
- API key 只能用于认证；Debug、Display、错误和测试快照中不得出现原值。
- 调用必须有有限超时和有限响应大小；取消/超时必须返回可区分的 typed error。
- fake provider 必须能记录请求并按脚本顺序返回结果，且不访问网络或系统时钟。

## 禁止

- 用 `Result<_, String>`、字符串匹配或 panic 表示 provider 失败。
- 测试真实公网、真实模型或读取开发者机器上的 API key。
- 为一个适配器把 provider 专属字段变成公共生成契约。
- 将 key、完整敏感响应或 prompt 内容拼进错误信息。

## 验收

- `cargo test -p oc-generate provider --offline` 通过。
- fake provider 测试能断言收到的请求，并覆盖成功、认证失败、限流、超时、transport
  失败、非法响应和响应过大。
- OpenAI-compatible 适配器通过本地可控 transport/fixture 验证请求映射和响应解析，
  测试不访问公网。
- secret redaction 测试证明 API key 不出现在 `Debug`、`Display` 或错误链中。
- `cargo check --workspace --offline` 与
  `cargo clippy -p oc-generate --offline -- -D warnings` 通过。
- `tools/check-all.sh` 继续通过。

## 依赖

无；M0 已完成。

## 风险等级

L3（外部 IO、认证与运行时依赖边界）。

## 调查提示

- `crates/oc-generate`
- 根 `Cargo.toml` 的 dependency boundary 注释
- `deny.toml`、Rust 1.87 MSRV 与单二进制约束

## 升级条件

- 适配器需要 workspace-wide async runtime 或改变现有 crate 依赖方向。
- 所选 HTTP/TLS 依赖无法满足 MSRV、许可证或静态分发目标。
- Provider 契约必须支持文本以外模态才能完成本卡。

## 交付

报告公共 Provider 契约、错误分类、生产适配器配置、资源限制、新增依赖及全部验证证据；
不得提交或 push，除非用户另行授权。

## 完成证据（2026-08-22）

- `oc-generate::provider` 提供领域 `GenerationRequest` / `GenerationResponse`、
  `TextProvider`、确定性 `FakeProvider` 和类型化 `ProviderError`；OpenAI-compatible
  JSON 与 blocking HTTPS transport 限定在适配器模块内。
- 生产适配器通过 `reqwest 0.12.28` 的 `blocking` + `rustls-tls` 特性实现；该版本声明
  MSRV 1.64.0、许可证 `MIT OR Apache-2.0`，满足本项目 Rust 1.90 与许可策略。
- API key 在配置与 HTTP request 的 `Debug` 中均脱敏；错误不携带 key、prompt 或响应体。
- 通过：`cargo fmt --check`、`cargo test -p oc-generate provider --offline`、
  `cargo check --workspace --offline`、
  `cargo clippy -p oc-generate --all-targets --offline -- -D warnings`、
  `cargo test --workspace --offline`、`tools/check-all.sh`、`cargo build --offline`。
- `cargo deny check` 未完成：本机配置的代理 `127.0.0.1:1087` 不可用，且缺少部分
  Windows target crate 的本地缓存；这是环境门禁，须在可访问 registry 的 CI/开发环境重跑。
