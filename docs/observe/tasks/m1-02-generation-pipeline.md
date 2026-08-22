# M1-02：实现课程生成与 Scene 重生成状态机

## 状态

completed

## 目标

使用 Provider 接缝把主题生成成可通过 `oc-dsl` 校验的 Course，并支持保留场景身份的
单 Scene 重生成；每次运行同时产出实际使用的 prompt 快照和可诊断的阶段事件。

## 范围

包含：

- topic → outline → slide/quiz scenes → actions 的显式、有限状态生成流程；
- M1 所需的内部 outline 契约；
- slide、quiz 两种 MVP scene 的生成和单 Scene regeneration；
- prompt 模板、来源/许可证记录、版本标识和快照产物；
- 模型 JSON 提取、反序列化、validate、repair prompt 和有限重试；
- 结构化阶段事件、尝试次数和最终 typed error；
- fake provider 驱动的确定性测试。

不包含：

- `.cr` 打包、manifest 变更或文件 IO；
- MCP/CLI 接口；
- interactive/PBL、媒体生成、viewer、导出或并发批量生成。

## 约束

- 状态机输入输出是 `oc-dsl` 领域类型或 `oc-generate` 自有中间类型，不依赖
  `oc-format`。
- Provider 返回值在进入 Course 前始终视为不可信；每个阶段都必须解析并校验。
- repair 只能修当前失败阶段，重试上限由调用参数显式给出并有安全默认值。
- 重生成保留原 scene id、stageId、order，成功时 `contentRev` 精确加一；失败时原 Scene
  不变。
- ID、时间和确定性参数由请求或可替换接缝提供，测试不依赖系统时钟或随机顺序。
- Prompt 快照不得含 API key；错误默认不回显完整模型响应。

## 禁止

- 对坏 scene 静默丢弃后返回“成功”的 Course。
- 用无限循环、递归重试或 sleep 掩盖 provider/解析失败。
- 在生产代码中硬编码一门示例课程作为 fallback。
- 复制 `oc-dsl` 的校验规则或在生成层放宽其结果。
- 未核实许可证与来源就复制上游 prompt 资产。

## 验收

- `cargo test -p oc-generate pipeline --offline` 通过。
- happy path 使用 fake provider 生成至少一节 slide 和一节 quiz，所得 Course
  `validate().valid == true`，并包含 MVP actions。
- 测试覆盖：首轮坏 JSON 后 repair 成功、结构合法但 DSL 校验失败后 repair 成功、重试
  耗尽、provider 中途失败、空 topic、重复 scene id。
- regeneration 测试证明仅目标 Scene 内容变化，身份字段稳定且 `contentRev + 1`；失败
  返回错误且原值保持不变。
- 同一请求与同一 fake 脚本产生相同 Course、prompt 快照和阶段事件。
- 每个实际 provider 调用都有对应 prompt 快照，且 snapshot 中不含 secret。
- `cargo check --workspace --offline`、
  `cargo clippy -p oc-generate --offline -- -D warnings` 和 `tools/check-all.sh` 通过。

## 依赖

- M1-01。

## 风险等级

L3（模型不可信输入、状态机与 DSL 契约）。

## 调查提示

- `crates/oc-dsl/src/course.rs`
- `oc-dsl` 的 validate/normalize API
- `docs/design.md` §8、§10、§12
- OpenMAIC generation prompt 资产，仅作已核实 MIT 来源参考

## 升级条件

- 完成 slide/quiz 生成必须修改 M0 DSL schema 或校验语义。
- Prompt 来源或许可证无法可靠固定。
- regeneration 需要改变 `.cr`/manifest 契约才能表达结果。

## 交付

报告状态机阶段、retry/repair 规则、prompt 来源、公开生成产物、确定性证据和测试结果；
不得提交或 push，除非用户另行授权。

## 完成证据（2026-08-22）

- `CourseGenerator` 以 outline → scene 的有限顺序调用 Provider；每次调用保存 prompt
  snapshot 与阶段/尝试事件，模型 JSON 只在解析并通过 `oc-dsl` 校验后进入 Course。
- scene 解析或 DSL 校验失败时仅重试该 scene 阶段，次数由请求显式控制（默认一次 repair）。
- `regenerate_scene` 以不可变输入运行；成功时固定 `id`、`stageId`、`order` 并精确递增
  `contentRev`，失败不可能改写输入 Scene。
- 通过：`cargo test -p oc-generate pipeline --offline`（4 passed）、
  `cargo check --workspace --offline`、
  `cargo clippy -p oc-generate --all-targets --offline -- -D warnings`、
  `cargo test --workspace --offline`（112 passed）、`tools/check-all.sh`。
