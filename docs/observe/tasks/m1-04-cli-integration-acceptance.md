# M1-04：接通薄 CLI 并执行生成链验收

## 状态

blocked（本机 cargo-deny 网络门禁）

## 目标

让用户能够通过 `opencourse create`、`outline` 和 `scene regen` 使用 M1 能力，并用
黑盒优先的测试证明真实 CLI 与 MCP 逻辑层共享同一行为、失败不会破坏文件。

## 范围

包含：

- 三个 M1 CLI 命令的参数解析、Provider 配置装配和 `oc-mcp` 调用；
- create 的目标路径创建与安全覆盖策略；
- outline 的稳定人类可读输出；
- scene regen 的显式 apply 与原子文件替换；
- fake provider 驱动的端到端、损坏输入和失败恢复测试；
- M1 测试矩阵、current-state 与 handoff 的真实状态更新。

不包含：

- 完整 MCP stdio server；
- 交互式 `open`、viewer、导出、播放、tutor、analytics；
- PDF 输入、多 provider 选择 UI 或配置向导。

## 约束

- CLI 只解析参数、读取必要环境配置并调用 `oc-mcp`；业务规则单一事实源仍在 MCP/
  capability 层。
- 默认不得覆盖已有目标；显式允许覆盖时使用同目录临时文件和原子替换，失败保留原
  文件字节。
- CLI 错误输出稳定、非零退出且不泄露 API key、完整 prompt 或完整模型响应。
- 自动化测试通过 fake provider/可控 transport，不访问公网、不要求真实 key。
- 测试 fixture、目标路径和环境变量互相隔离，可并行、离线、重复运行。

## 禁止

- 在 `oc-cli` 复制生成、校验、重试、manifest 或 ZIP 逻辑。
- 用测试专属生产分支、硬编码成功输出或预制 `.cr` 替代真实调用链。
- 失败时先截断目标文件，再尝试生成或保存。
- 为通过验收弱化 M0 版本门禁、raw-preserving 或 runtime append-only 断言。

## 验收

- `cargo test -p oc-cli --offline` 通过，并至少覆盖命令解析、退出码和错误脱敏。
- 黑盒 create 测试完成：topic → fake provider → generate → MCP command/apply → `.cr`
  → reload；Course 校验通过，包含 slide、quiz、actions 和 prompt snapshots。
- `outline` 对刚创建文件输出稳定 scene 顺序，且文件字节不变。
- `scene regen` 仅更新目标 Scene 与 manifest history/revision，保留 runtime、未知字段和
  其他条目；结果重新加载后仍通过校验。
- 对抗测试覆盖：目标已存在、不可写目录、provider 失败、坏 JSON、repair 耗尽、未知
  scene、未来格式和保存失败；原目标不存在或字节不变。
- `opencourse --help` 展示 M1 命令；无参数行为不再只是打印版本。
- 以下全量门禁通过：

  ```bash
  cargo fmt --check
  cargo build --offline
  cargo check --workspace --offline
  cargo test --workspace --offline
  cargo clippy --workspace --offline -- -D warnings
  tools/check-all.sh
  ```

- `cargo deny check` 与 GitHub 三平台 CI 有通过证据；若环境阻塞，任务不得标 Done，需在
  状态文档中记录可复现原因并标 `blocked`。

## 依赖

- M1-03。

## 风险等级

L3（真实用户入口、凭据处理和原子文件替换）。

## 调查提示

- `crates/oc-cli`
- `tools/check-cli-thin.sh`
- `crates/oc-format` 的内存 save API
- `docs/observe/test-matrix.md` 的 M0 追踪格式

## 升级条件

- 原子覆盖需要破坏跨平台单文件分发或引入平台专属行为。
- CLI 无法在不复制业务逻辑的前提下表达 Provider 配置。
- M1 验收需要启动完整 MCP stdio server 或提前实现 M2+。

## 交付

报告 CLI 命令、端到端证据、失败原子性、secret 脱敏、平台差异、文档更新和所有门禁
结果；不得提交或 push，除非用户另行授权。
