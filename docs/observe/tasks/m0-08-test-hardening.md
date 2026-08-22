# M0-08：独立测试审计与回归加固

## 目标

由不承担生产实现的测试 agent 对 M0 做独立、黑盒优先的测试审计，补齐正常路径、
边界条件、损坏输入、安全限制和架构不变量回归，并产出可追踪的测试矩阵。该任务不是
替实现 agent 补“同款单元测试”，而是尝试证明实现在哪些情况下会失败。

## 与 M0-07 的区别

- M0-08 负责广度和对抗性：逐模块盘点现有测试、发现遗漏、补失败路径并提交缺陷。
- M0-07 负责最终纵向冒烟：把已通过独立测试的模块串成一条 M0 兼容链。
- M0-08 未通过时，不得用 M0-07 的少量 happy-path 测试替代。

## 前置条件

- M0-03、M0-04、M0-05、M0-06 已完成或公开 API 已由协调者冻结。
- M0-01 的上游 schema、真实 fixture、来源和许可证已经核实。
- 现有实现 agent 已停止修改对应测试目录，避免同一文件并发编辑。
- API 冻结前允许只读盘点和起草矩阵，不允许提前写依赖猜测型测试。

## 当前已知测试现场

2026-08-21 已观察到并发中的：

- `crates/oc-dsl/tests/core_types.rs`
- `crates/oc-dsl/tests/fixtures/dsl/*.json`
- `crates/oc-dsl/src/version/version_tests.rs`

测试 agent 必须先审阅并复用这些资产，不得删除或机械重写。它们目前不等同于
M0-01 要求的“已核实 OpenMAIC 上游 fixture”；来源未核实前只能视为项目 fixture。

## 文件所有权

API 冻结并完成交接后，允许新增或修改：

- `crates/oc-dsl/tests/**`
- `crates/oc-format/tests/**`
- 各 crate 的 `*_tests.rs`（仅在确实需要访问私有实现时）
- `tools/tests/**`
- `docs/observe/test-matrix.md`

默认禁止修改：

- `crates/*/src/` 中的生产实现
- 各 `Cargo.toml`、`Cargo.lock`
- 上游原始 fixture 内容
- `AGENTS.md`、`docs/design.md`

如果测试必须新增 dev-dependency，先提交理由、MSRV/许可证影响和无依赖替代方案，由
协调者批准后再改 manifest。

## 工作步骤

### 1. 建立测试矩阵

创建 `docs/observe/test-matrix.md`，每个行为包含：

- 不变量/需求来源；
- 被测公开 API；
- 正常、边界、损坏和更新版本用例；
- 对应测试文件与测试名；
- 当前结果：Pass / Fail / Blocked / Missing；
- 缺陷 owner 或阻塞原因。

不要把代码覆盖率百分比当作需求覆盖。可以附加 coverage 报告，但完成标准以行为矩阵
和风险覆盖为准。

### 2. DSL 契约测试

- 使用 M0-01 的固定上游 fixture 验证 Stage、slide、quiz、MVP Action wire shape。
- 测试必填字段缺失、错误 enum tag、重复 scene ID、空 ID、非法 `contentRev`。
- 测试未知字段/未知合法类型的既定降级策略，不擅自改变兼容策略。
- 版本测试覆盖：无 stamp、当前、旧版、更新版、格式错误、跨 version line、超大数字
  段和迁移路径缺口；任何输入都不得 panic。
- validate 应稳定返回多 issue；normalize/migrate 应纯函数、确定且幂等。

### 3. `.cr` 容器测试

- manifest/stage 的多层未知字段 round-trip。
- 未修改 ZIP entry、asset 和 prompt 字节保真。
- 更新 `formatVersion` 只读诊断可用、保存被拒绝。
- 缺失/重复核心 entry、坏 ZIP、坏 JSON、重复/危险 entry name。
- entry 数、单 entry 大小、总解压大小和高压缩比输入的限制。
- 路径保存失败时原文件不被半覆盖；错误均为 typed enum 且不泄露 entry 内容。

### 4. Runtime JSONL 测试

- 六类事件 serde round-trip 和必填字段。
- 连续 append 保持已有行字节、顺序和末尾换行。
- 不同 `contentRev` 的历史记录同时可读且旧记录不被改写。
- 空文件、最后一行无换行、坏行、超大行、混合版本；错误定位使用 1-based 行号。
- 公共 API 不暴露 update/delete/replace runtime record 能力。

### 5. 工程门禁负例测试

使用临时 fixture/workspace 验证 M0-06 的每个脚本既能放行合法情况，也能拦截：

- `oc-dsl` 非白名单依赖或 IO/async 泄漏；
- `oc-cli` 直连其他 crate；
- 超过 800 行的 `.rs`；
- 版本漂移；
- 明显的 `Result<_, String>`。

不得在测试过程中修改再恢复真实工作区文件。

## 缺陷处理协议

1. 先用最小测试稳定复现，再记录期望与实际结果。
2. 不在测试任务中顺手修生产代码；将缺陷交回对应任务 owner。
3. 不通过删断言、扩大容差、`#[ignore]` 或吞错让测试变绿。
4. 若修复尚未合并，测试提交保持独立；协调者决定合并顺序，主分支不得留下无说明的
   永久失败测试。
5. 发现设计/上游契约冲突时标 `Blocked`，由协调者作决策，不由测试 agent 发明规则。

## 明确不做

- 不测试 M1+ 的生成、viewer、播放、tutor、analytics、MCP 或完整 CLI 能力。
- 不调用真实网络、LLM、系统时钟或随机外部状态。
- 不引入快照测试来掩盖缺少语义断言的问题。
- 不追求任意覆盖率阈值，不为覆盖私有分支而破坏模块边界。

## 验收标准

- [ ] `docs/observe/test-matrix.md` 覆盖上述五个测试域，所有项可追溯到需求/不变量。
- [ ] 现有测试已盘点复用，没有重复测试同一 happy path 而遗漏失败路径。
- [ ] 不变量 1、3、4、7、8 均至少有自动化正例和负例证据。
- [ ] 发现的缺陷都有最小复现、owner 和状态；无静默忽略测试。
- [ ] 全部非阻塞测试确定、离线、可重复，不依赖执行顺序。
- [ ] 所有阻塞缺陷关闭后，workspace 全量测试和工程门禁通过。

## 验证

```bash
cargo fmt --check
cargo check --workspace --offline
cargo test --workspace --offline
cargo clippy --workspace --offline -- -D warnings
tools/check-all.sh
```

若 CI 使用正常 registry，应额外确认不带 `--offline` 的同一命令集通过。
`cargo deny check` 按 M0-06 的 CI 配置执行；本机缺工具时明确标记未验证。

## 建议提交

用户批准后按测试域拆成小提交，例如：

```text
test(dsl): cover contract failure paths
test(format): harden classroom round-trip cases
test(format): exercise append-only runtime records
test(ci): cover architecture gate violations
docs: record M0 test matrix
```

## 交付说明

报告新增/复用的测试清单、Pass/Fail/Blocked 数量、发现的缺陷及 owner、未覆盖风险、
验证命令与结果、是否请求新增 dev-dependency。只有测试矩阵无未解释 Missing、阻塞缺陷
关闭且全量命令通过后，才建议启动 M0-07。
