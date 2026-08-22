# Current State

## 当前版本与阶段

- workspace 版本：`0.1.0`（证据：根 `Cargo.toml`）。
- 设计阶段：M0（证据：`docs/design.md` §13）。
- 实现状态：M0-01 ~ M0-07 全部完成并通过验证；M1–M4 未启动。

## 已有内容

- Cargo workspace 使用 `crates/*`，默认只构建 `oc-cli`。
- crate 依赖方向已在各 `Cargo.toml` 中建立。
- Rust 1.90 toolchain、rustfmt、cargo-deny 基础配置已存在。
- CLI 当前只打印 `opencourse <version>`。
- 设计已覆盖 `.cr`、DSL、生成、播放、辅导、runtime、analytics、MCP/CLI 和里程碑。
- OpenMAIC v0.3.2 (commit `b4834f5c`) 契约已固定：schema、fixture、兼容性文档、NOTICE。
- `oc-dsl`：Stage/Scene/Action 类型、validate/normalize/migrate 纯函数族。
- `oc-format`：Manifest、`.cr` ZIP 容器 raw-preserving 读写、runtime JSONL append-only。
- 边界脚本 `tools/check-*.sh` 全部落地；CI YAML 三 OS 矩阵。
- M0-08 测试矩阵 `docs/observe/test-matrix.md` 已建立。
- M0-07 跨 crate 集成测试 `crates/oc-format/tests/m0_round_trip.rs` 已通过。

## 未完成

- 所有 M1–M4 能力。
- `cargo deny check` 本机验证（cargo-deny 工具可用性未确认）。
- CI workflow 尚未在真实 GitHub runner 上运行过（本地仅验证 YAML 可解析）。

## 当前风险

1. `docs/design.md` 只定义了 `.cr` 的概念结构，尚无字段级格式规范和版本常量。
   → 已部分缓解：`oc-format` 的 `FORMAT_VERSION` 与 `Manifest` 字段在
   `crates/oc-format/src/manifest.rs` 固化，但设计文档尚未回写。
2. 本机 cargo registry 目录只读，新增 `zip` 依赖后普通 `cargo` 命令需使用
   `CARGO_HOME=/tmp/cargo-home` 的缓存副本才能解析；CI 使用正常 registry
   不受影响。
3. M0-02 的“Concurrent work observed”状态尚未由协调者确认 owner。
4. `duplicate stage.json` 测试目前只有实现逻辑覆盖（与 duplicate manifest
   共用同一检测路径），没有独立 fixture。

## 下一步建议

1. 协调者确认 M0-02/M0-03 实现归属并更新任务索引状态。
2. 开始拆分 M1（`oc-generate`）任务卡，依赖 M0 的 DSL、容器、runtime 契约。
3. 在具备 cargo-deny 的环境补跑 `cargo deny check`。

## 最近验证结果

| 日期 | 验证项 | 结果 | 备注 |
|---|---|---|---|
| 2026-08-21 | `cargo fmt --check` | 通过 | M0-01~07 代码 |
| 2026-08-21 | `cargo check --workspace --offline` | 通过 | 8 个 crate |
| 2026-08-21 | `cargo test --workspace --offline` | 通过 | 84 tests |
| 2026-08-21 | `cargo clippy --workspace --offline -- -D warnings` | 通过 | |
| 2026-08-21 | `tools/check-all.sh` | 通过 | 5/5 边界脚本 |
| 2026-08-21 | `cargo deny check` | 未执行 | 本机工具可用性未确认 |

普通在线 Cargo 命令当前会尝试更新 `ustc` index，但本机代理
`127.0.0.1:1087` 不可达。依赖已缓存时可用 `--offline` 做本地复核；CI 仍应使用正常
registry 配置。
