# Current State

## 当前版本与阶段

- workspace 版本：`0.1.0`（证据：根 `Cargo.toml`）。
- 设计阶段：M1-04 Agent-owned authoring 本地实现与验收已完成；状态 blocked 仅因为当前
  变更尚未 push，无法取得对应三平台 CI 证据（证据：
  `docs/observe/tasks/m1-tasks.yaml`）。
- 实现状态：M0 的 DSL/容器/runtime 实现与集成链已完成；M0-01 的“真实上游课堂
  fixture”验收因上游未提供独立 fixture 而不适用，项目 fixture 已明确分类和固定哈希；
  M1-01～03 的内置 LLM 探索实现已被 Agent-owned 架构决策取代；M1-04 已建立
  create/get/apply/validate，并移除 `oc-generate` 与发布路径中的 Provider。M2-01/02 已实现
  标准 stdio wire 与原子文件 host；M2-03 黑盒 Agent 验收已本地通过，仅待当前提交 push 后的
  三平台 CI；M3–M4 未启动。

## 已有内容

- Cargo workspace 使用 `crates/*`，默认只构建 `oc-cli`。
- crate 依赖方向已在各 `Cargo.toml` 中建立。
- Rust 1.90 toolchain、rustfmt、cargo-deny 基础配置已存在。
- CLI 已支持无模型的 create/get/apply/validate。
- 设计已覆盖 `.cr`、DSL、生成、播放、辅导、runtime、analytics、MCP/CLI 和里程碑。
- OpenMAIC v0.3.2 (release commit `673af15`) 契约已固定：schema、项目兼容 fixture、
  兼容性文档、NOTICE。
- `oc-dsl`：Stage/Scene/Action 类型、validate/normalize/migrate 纯函数族。
- `oc-format`：Manifest、`.cr` ZIP 容器 raw-preserving 读写、runtime JSONL append-only。
- 边界脚本 `tools/check-*.sh` 全部落地；CI YAML 三 OS 矩阵。
- M0-08 测试矩阵 `docs/observe/test-matrix.md` 已建立。
- M0-07 跨 crate 集成测试 `crates/oc-format/tests/m0_round_trip.rs` 已通过。

## 未完成

- M1-04 与 M2-03 当前变更的 GitHub 三平台 CI 证据；M3～M4 能力。

## 当前风险

1. `docs/design.md` 只定义了 `.cr` 的概念结构，尚无字段级格式规范和版本常量。
   → 已部分缓解：`oc-format` 的 `FORMAT_VERSION` 与 `Manifest` 字段在
   `crates/oc-format/src/manifest.rs` 固化，但设计文档尚未回写。
2. M0-02 的“Concurrent work observed”状态尚未由协调者确认 owner。
3. `runtime/*.jsonl` 单行长度目前受 ZIP entry 总大小限制，但尚未建立更小的独立行长度
   限制；M1 如需接收不可信、超大单事件，应先定义该限制和错误契约。

## 下一步建议

1. 获得 push 授权后取得当前 M1-04 的 GitHub 三平台 CI 证据并标 done。
2. 获得 push 授权后记录 M1/M2 当前提交的三平台 CI，并将 M2-03 标 done。
3. M2 完成后再按任务卡拆分 M3 runtime/tutor。

## 最近验证结果

| 日期 | 验证项 | 结果 | 备注 |
|---|---|---|---|
| 2026-08-21 | `cargo fmt --check` | 通过 | M0-01~07 代码 |
| 2026-08-21 | `cargo check --workspace --offline` | 通过 | 8 个 crate |
| 2026-08-21 | `cargo test --workspace --offline` | 通过 | 84 tests |
| 2026-08-21 | `cargo clippy --workspace --offline -- -D warnings` | 通过 | |
| 2026-08-21 | `tools/check-all.sh` | 通过 | 5/5 边界脚本 |
| 2026-08-21 | `cargo deny check` | 未执行 | 本机工具可用性未确认 |
| 2026-08-22 | M1-01 离线验证 | 通过 | fmt、check、108 tests、M1-01 clippy、build、5/5 门禁 |
| 2026-08-22 | `cargo deny check` | 环境阻塞 | 代理 `127.0.0.1:1087` 不可达，缺少目标平台缓存 |
| 2026-08-22 | M1-04 Agent-owned authoring | 本地通过 | 128 tests、fmt/build/check/clippy、5/5、cargo-deny、CLI smoke |
| 2026-08-22 | M1-05 + M2-02 | 本地通过 | 143 tests、真实 CLI/MCP smoke、fmt/check/clippy、5/5、cargo-deny |
| 2026-08-22 | M2-03 Agent 黑盒验收 | 本地通过 | 144 tests、真实 stdio child transcript、fmt/check/clippy、5/5、cargo-deny |
