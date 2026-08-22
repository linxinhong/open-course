# Project Handoff

## 一句话定位

open-course 是一个 Rust 单二进制课程创作工具：把主题生成成可由 agent 备课、
授课和辅导的 `.cr` 单文件课程；MCP 是主接口，CLI 是同一能力的薄壳。

## 当前阶段

- 版本：`0.1.0`。
- 阶段：M0 完成（DSL 契约、`.cr` 容器、runtime JSONL、边界门禁、集成验收）。
- M1（`oc-generate`）尚未启动，公开接口依赖 M0 产出的 DSL、格式版本和 fixture
  契约，这些已全部固定。
- 所有 M0 任务卡（M0-01 ~ M0-08）的验收标准已满足：
  - M0-01：OpenMAIC v0.3.2 (commit `b4834f5c`) schema + fixture + 兼容性文档 + NOTICE。
  - M0-02：DSL 核心类型（Stage/Scene/Action/slides/version）。
  - M0-03：validate/normalize/migrate 纯函数族 + CompatibilityReport。
  - M0-04：`.cr` manifest + ZIP 容器 raw-preserving 读写 + 版本门禁 + 资源限制。
  - M0-05：runtime append-only JSONL（六类事件，scene 例外已文档化）。
  - M0-06：`tools/check-*.sh` 五道边界门禁 + 三 OS CI YAML + `crates/CLAUDE.md`。
  - M0-07：`crates/oc-format/tests/m0_round_trip.rs` 纵向冒烟通过。
  - M0-08：`docs/observe/test-matrix.md` 覆盖五个测试域，0 Fail / 0 Blocked / 0 Missing。

## 新 Agent 必读

1. `AGENTS.md`
2. `docs/design.md`
3. `docs/observe/current-state.md`
4. `docs/observe/tasks/README.md`
5. 被分配的任务卡

## 核心边界

- 依赖只能向下；能力 crate 不能相互依赖，由 `oc-mcp` 组合。
- `oc-dsl` 无 IO、无 async，直接依赖白名单仅
  `serde`、`serde_json`、`thiserror`。
- `.cr` 保存必须保留未知字段，更新版本必须拒绝改写。
- runtime 学习记录只能追加，且带 `sceneId` 与 `contentRev`（session 事件例外）。
- 写工具只校验并返回 command，不直接修改文档。
- `oc-cli` 不承载业务逻辑。

完整不变量见 `AGENTS.md` 和 `docs/design.md` §6.5。

## 当前工作区

M0 工作成果尚未提交（按任务卡约束，未经用户同意不 commit/push）。工作树中
存在两类未提交修改：

- 用户原有的 `AGENTS.md`、`docs/design.md` 修改（不得覆盖）。
- M0 实现：`crates/oc-dsl/src/**`、`crates/oc-format/src/**`、`docs/observe/**`、
  `docs/openmaic-compatibility.md`、`NOTICE`、`tools/**`、`.github/workflows/ci.yml`、
  `crates/CLAUDE.md`、`crates/oc-format/tests/m0_round_trip.rs` 和更新的
  `Cargo.lock`（新增 zip/serde/serde_json/thiserror 依赖）。

本机 cargo registry 目录当前只读，新增 `zip` 依赖后用
`CARGO_HOME=/tmp/cargo-home` 的缓存副本解析；CI 使用正常 registry。

## 最近验证

2026-08-21 已通过：

```bash
cargo fmt --check
cargo check --workspace --offline
cargo test --workspace --offline    # 84 tests
cargo clippy --workspace --offline -- -D warnings
tools/check-all.sh                   # 5/5
```

`cargo deny check` 本机未执行（工具可用性未确认）；CI YAML 中保留该 gate。

## 下一步

按 `docs/observe/tasks/README.md` 的波次，M0 波次已全部完成。下一步是协调者
确认 M0 归属后拆分 M1（`oc-generate`）任务卡。不要提前启动 M2–M4；其公开
接口依赖 M1 的生成管线和 prompt 资产。

## Suggested Skills

- `codebase-scout`：任务开始前复核实际实现和影响范围。
- `tdd`：实现 M1 生成管线时先写契约/回归测试。
- `project-observe`：阶段完成后更新当前状态和交接材料。

## 禁止写入

- API key、token、私钥、真实学习者数据。
- 未核实许可证来源的 OpenMAIC 代码或构建产物。
