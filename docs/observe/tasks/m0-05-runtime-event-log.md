# M0-05：实现 Runtime Append-only 事件流

## 目标

在 `oc-format` 中实现 runtime 学习记录的 typed JSONL 模型、读取和只追加 API，保证
记录带 `sceneId` + `contentRev`，且公开 API 不提供 update/delete。

## 前置条件

- M0-04 的容器模型和保存策略已固定。
- 使用 M0-02 的 Scene ID/content revision 类型；不要复制一套字符串/整数语义。

## 文件所有权

允许修改：

- `crates/oc-format/src/runtime.rs`
- 对应 `runtime_error.rs`、`runtime_tests.rs` 或测试目录
- `crates/oc-format/src/lib.rs` 的必要 module/re-export 行
- `crates/oc-format/tests/**` 中 runtime 专属集成测试

原则上不改 M0-04 的容器核心；确有 API 缺口先报告。

## 数据契约

1. 支持设计中的事件类型：`session`、`scene_visit`、`playback`、`chat`、`tutor_qa`、
   `quiz_attempt`。
2. 每条与内容相关的记录包含 `sceneId` + `contentRev`；若 session 事件没有自然 scene，
   在模块级文档中明确其例外，而不是填假 ID。
3. 事件 envelope 至少有稳定事件 ID、事件类型和发生时间；时间值由调用方注入，格式层
   不读取系统时钟。
4. JSONL 一行一个 JSON 对象；append 后保持旧行字节和顺序不变，并以换行结束。
5. 读取 API 能按文件顺序流式/迭代解析；坏行错误包含行号但不泄露整行内容。
6. 公开写 API 只出现 `append` 语义，不提供 update/delete/replace runtime record。
7. 容器内部如需重写 ZIP，只能追加到逻辑 JSONL 内容，不能修改已有记录。

## 最小事件字段

字段细节以 `docs/design.md` §4.4 为下限，并在 rustdoc 中固定：

- session：开始/结束或对应 phase。
- scene_visit：进入/离开、停留时长。
- playback：播放/暂停/跳转/倍速。
- chat/tutor_qa：角色、问题/回答内容或安全的内容引用。
- quiz_attempt：选择、正确性、耗时；知识点字段可选。

不要在 M0 中设计学习者账号、云同步 ID 或数据库主键。

## 明确不做

- 不计算 analytics。
- 不修改旧记录以标记“旧内容”；版本解释由查询/analytics 完成。
- 不自动采集用户身份、机器信息或遥测。
- 不实现加密、压缩日志轮换或跨文件数据库索引。

## 验收标准

- [ ] 六类事件均有 serde round-trip 测试。
- [ ] 内容相关事件缺失 `sceneId` 或 `contentRev` 时反序列化/构造失败。
- [ ] 连续 append 保持旧行完全不变、顺序稳定、末尾换行正确。
- [ ] 坏 JSONL 的错误带文件/stream 标识和 1-based 行号，不 panic。
- [ ] 更新 scene revision 后，旧 revision 记录仍可读且未被修改。
- [ ] 公共 API 搜索不到 update/delete/replace runtime record 能力。

## 验证

```bash
cargo test -p oc-format runtime
cargo test -p oc-format
cargo check --workspace
cargo clippy -p oc-format -- -D warnings
cargo fmt --check
```

## 建议提交

用户批准后单独提交：

```text
feat(format): add append-only runtime records
```

## 交付说明

报告事件字段表、session 的 scene 例外、append API、错误类型、旧行保真测试和任何格式
层限制。

