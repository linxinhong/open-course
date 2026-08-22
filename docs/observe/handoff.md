# Project Handoff

## 一句话定位

open-course 是一个 Rust 单二进制课程文档工具：外部 Agent 负责内容推理，open-course
确定性地读取、批量修改、校验并保存 `.cr`；MCP 是主接口，CLI 是同一能力的薄壳。

## 当前阶段

- 版本：`0.1.0`。
- 阶段：M0 完成（DSL 契约、`.cr` 容器、runtime JSONL、边界门禁、集成验收）。
- M1-01～03 的内置 LLM 探索路径已被 Agent-owned 决策取代。M1-04 已在本地完成
  `course_create/get/apply/validate`、事务批处理与无模型 CLI，并移除 `oc-generate`；仅待
  push 后取得三平台 CI 证据。
- 所有 M0 任务卡（M0-01 ~ M0-08）的验收标准已满足：
  - M0-01：OpenMAIC v0.3.2 (release commit `673af15`) schema + 项目兼容 fixture +
    兼容性文档 + NOTICE。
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

M0 工作成果已提交为 `20f672a`、`68e3734`、`5c15b98`。M1-04 架构修正移除
`oc-generate`，新增四项确定性 authoring 能力，并改写 CLI、测试、设计和 M2 任务卡。
`.zcode/` 是用户的无关未跟踪目录，不得纳入提交。

## 最近验证

2026-08-22 已通过：

```bash
cargo fmt --check
cargo check --workspace --offline
cargo test --workspace --offline    # 128 tests
cargo clippy --workspace --offline -- -D warnings
tools/check-all.sh                   # 5/5
cargo deny check
```

真实 CLI smoke 已在无网络、无 Provider 环境变量下完成 create/get/validate。当前变更尚未
push，因此没有对应的 GitHub 三平台 CI 结果。

## 下一步

先 push M1-04 并取得三平台 CI，再按 M2-01 → M2-02 → M2-03 接通标准 MCP stdio。
外部 Agent 是唯一推理平面；不得重新引入内置 Provider、模型 key 或 prompt repair loop。

## Suggested Skills

- `codebase-scout`：任务开始前复核实际实现和影响范围。
- `tdd`：实现 MCP transport 和工具桥接时先写契约/回归测试。
- `project-observe`：阶段完成后更新当前状态和交接材料。

## 禁止写入

- API key、token、私钥、真实学习者数据。
- 未核实许可证来源的 OpenMAIC 代码或构建产物。
