# M0-07：M0 集成与兼容验收

## 目标

把 M0-01～M0-06 的成果合并成一条可重复证明的契约链：真实 OpenMAIC fixture 能被
DSL 读取/校验，能装入 `.cr` 并 raw-preserving round-trip，runtime 只能追加，所有
架构门禁通过。

## 前置条件

- M0-01～M0-06 已由协调者整合，M0-08 的独立测试审计已经通过。
- 工作树冲突已解决；不要在集成卡中顺手重写各模块实现。

## 文件所有权

允许修改：

- `crates/oc-format/tests/m0_round_trip.rs` 或等价跨层集成测试
- 必要的测试 helper/fixture 引用
- `docs/observe/current-state.md`
- `docs/observe/handoff.md`
- `docs/observe/tasks/README.md` 的状态

发现实现缺陷时优先退回对应任务卡 owner；只有小型接线修复才在本任务完成，并在交付
中明确归属。

## 集成场景

1. 从 M0-01 的真实 fixture 反序列化 Stage，执行 validate。
2. 将同一 Stage 与最小 Manifest 打包为 `.cr`，加入：
   - manifest/stage 多层未知字段；
   - 未知普通 ZIP entry；
   - 至少一个 asset 字节条目。
3. 加载、读取、追加两条不同 `contentRev` 的 runtime 记录、保存、再次加载。
4. 断言：
   - 已知 DSL 数据语义不变；
   - 所有未知 JSON 字段保留；
   - 未触碰 ZIP entry/asset 字节保留；
   - 两条 runtime 记录顺序和旧行字节不变；
   - 更新格式版本输入可以读诊断但保存被拒绝。
5. 针对旧 DSL 版本执行显式 migrate，检查 `CompatibilityReport`，只有调用方明确选择
   保存时才产生新 `.cr`；没有隐式落盘路径。

## 全量验收

```bash
cargo fmt --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
tools/check-all.sh
cargo deny check
```

## 完成标准

- [ ] 集成场景全部自动化且通过。
- [ ] M0-08 测试矩阵中的阻塞缺陷已关闭，未通过项没有被 ignore/弱化。
- [ ] `cargo test --workspace` 不再是 0 tests，并能明确覆盖不变量 1、3、4、7、8。
- [ ] 所有命令通过；无法执行项有环境原因和复现说明。
- [ ] `docs/observe/current-state.md` 如实标记 M0 完成项、剩余缺口和验证日期。
- [ ] `docs/observe/handoff.md` 指向下一阶段，但不提前宣称 M1 已开始。
- [ ] 任务索引状态由协调者更新，未通过的卡不得标 Completed。

## 明确不做

- 不实现生成、viewer、播放、tutor、analytics、MCP server 或完整 CLI。
- 不为了“让集成测试通过”放宽 schema、版本门禁或 raw-preserving 断言。
- 不创建 release/tag，不 commit/push。

## 建议提交

用户批准后单独提交：

```text
test(format): prove M0 classroom compatibility
```

状态文档如需遵守“文档决策独立提交”，由协调者另提：

```text
docs: record M0 acceptance state
```

## 交付说明

给出每条命令的结果摘要、测试数量、覆盖的不变量、任何平台/工具缺口，以及是否已经
具备拆分 M1 任务卡的稳定接口条件。
