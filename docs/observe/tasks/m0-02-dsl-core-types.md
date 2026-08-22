# M0-02：实现 DSL 核心类型

## 目标

在 `oc-dsl` 中实现与 M0-01 固定 schema/fixture 对齐的 Stage、slide/quiz Scene、MVP
Action 和内容版本类型，形成整个 workspace 的稳定契约层。

## 前置条件

- M0-01 已完成，`docs/openmaic-compatibility.md` 和 fixture 可用。
- 若 schema 与 `docs/design.md` 冲突，先报告冲突；不得静默选择一种形态。

## 文件所有权

允许修改：

- `crates/oc-dsl/Cargo.toml`
- `crates/oc-dsl/src/**`
- `crates/oc-dsl/tests/**`（不得改写 M0-01 的上游 fixture 内容）
- `Cargo.lock`（仅依赖解析产生的机械变化）

不修改 `oc-format` 或其他 crate。

## 契约要求

1. `oc-dsl` 直接依赖只能来自白名单：`serde`、`serde_json`、`thiserror`。
2. 类型和 serde 属性以固定 schema 为准，不以 Rust 命名偏好改 wire format。
3. MVP 至少覆盖：
   - Stage 与课程元数据；
   - slide Scene；
   - quiz Scene；
   - 设计列出的 speech、spotlight、laser、whiteboard、discussion Action（若上游命名或
     字段不同，以兼容文档为准）；
   - scene 的 `contentRev`。
4. 对 MVP 外合法类型使用兼容文档确定的降级策略；未知 JSON 字段的完整保真由
   `oc-format` 的 raw DOM 负责，不能为了保真给 `oc-dsl` 引入 IO。
5. 所有失败使用 `thiserror` typed enum；禁止 `Result<_, String>`。
6. `lib.rs` 作为 spine，通过 sibling modules + re-export 保持公开入口清晰。

## 实施建议

- 先写 fixture 反序列化测试，再定义类型。
- 对 ID、revision 等语义字段优先使用透明 newtype，前提是不改变 wire format。
- 不在本任务实现业务校验、自动修复或迁移；这里只保证 serde 契约和基础构造约束。

## 明确不做

- 不引入 JSON Schema runtime validator。
- 不实现 interactive/PBL scene。
- 不实现文件读写、ZIP、HTTP、async 或生成逻辑。
- 不为了“未来扩展”引入 trait object 或通用插件系统。

## 验收标准

- [ ] M0-01 的所有 MVP fixture 能反序列化。
- [ ] 反序列化后序列化的 JSON 符合固定 schema 的字段命名和 enum tag。
- [ ] slide、quiz 和每种 MVP Action 至少有一个针对必填字段的测试。
- [ ] `contentRev` 的 wire name、数值范围和默认/必填行为由测试固定。
- [ ] 非法 enum tag/必填字段缺失产生 typed error 或 serde error，不 panic。
- [ ] `oc-dsl` 无 IO/async 依赖，公开类型有 rustdoc。

## 验证

```bash
cargo test -p oc-dsl
cargo check --workspace
cargo clippy -p oc-dsl -- -D warnings
cargo fmt --check
```

## 建议提交

用户批准后，优先保持一个原子提交：

```text
feat(dsl): add core course document types
```

## 交付说明

报告公开类型清单、fixture 覆盖、MVP 外类型的行为，以及任何 schema/设计冲突。明确
列出是否修改 `Cargo.lock`。

