# M0-04：实现 `.cr` Manifest 与容器读写

## 目标

实现 `.cr` ZIP 容器的加载、检查和保存：支持 manifest、stage raw DOM、常规条目保留、
未知字段保真以及格式版本门禁。

## 前置条件

- M0-01 已固定格式/兼容 fixture。
- M0-02 已提供 Stage 类型；若 M0-03 尚未完成，可预留校验接缝但不得复制其规则。

## 文件所有权

允许修改：

- `crates/oc-format/Cargo.toml`
- `crates/oc-format/src/**`（`runtime` 模块留给 M0-05）
- `crates/oc-format/tests/**`
- `Cargo.lock`（仅依赖解析产生的机械变化）

不修改 `oc-dsl` 类型和其他能力 crate。

## 边界解释

`oc-format` 的职责本身包含格式 IO。本任务允许 `std::io` 和必要的 ZIP/JSON/typed-error
格式依赖；禁止引入 tokio、reqwest、HTTP client、数据库或 async runtime。若所选依赖
与 `deny.toml`/MSRV 冲突，先报告，不要绕过门禁。

## 格式要求

1. 明确定义当前 `formatVersion`，并实现 `Manifest`：至少包含 format/dsl version、课程
   元数据、全局 revision 和内容变更历史所需字段。
2. 核心 API 支持内存/stream 测试；路径型便利 API 可以有，但业务语义不依赖全局状态。
3. 加载时同时保留：
   - `manifest.json` 与 `stage.json` 的原始 JSON DOM；
   - 已解析的已知字段视图；
   - 未被本次修改的其他 ZIP 条目字节。
4. 保存时只补丁式更新已知字段，未知 JSON 字段在 load/save 后保持不变。
5. 输入 `formatVersion` 高于当前版本时允许只读诊断，但必须拒绝任何保存/改写请求，
   返回专用 typed error。
6. 对缺失/重复的 `manifest.json`、缺失/重复的 `stage.json`、非法 JSON、非法 ZIP、危险
   entry name 给出稳定错误；不得 panic。
7. 写入结果可被标准 ZIP 工具打开；输出顺序和元数据尽量确定，方便 golden test。

## 安全要求

- 不把 ZIP entry 解压到磁盘；如果提供提取 API，必须证明防 zip-slip。
- 限制或显式暴露总大小/entry 数量策略，避免无界解压；M0 至少要有可配置/常量限制和
  超限错误测试。
- 错误信息不得包含任意 entry 内容。

## 明确不做

- 不实现 runtime 事件追加（M0-05）。
- 不嵌入 viewer、不导出 HTML/PPTX。
- 不在 load 时隐式迁移并覆盖原文件。
- 不实现生成、MCP 或 CLI。

## 必测矩阵

- 最小合法 `.cr` load/save。
- `stage.json` 注入多层未知字段后 round-trip 保留。
- `manifest.json` 注入未知字段后 round-trip 保留。
- 未修改的 `assets/`、`prompts/`、`viewer.html` 字节保持一致。
- 当前版本可写，更新版本拒绝写。
- 缺失/重复核心条目、坏 JSON、坏 ZIP、危险名称、大小/数量超限。

## 验收标准

- [ ] 不变量 3、4 有明确回归测试。
- [ ] 失败路径全部 typed error，无 `Result<_, String>` 和 panic。
- [ ] 保存失败不会覆盖原输入；路径 API 如采用临时文件替换，测试原子性失败路径。
- [ ] `oc-format` 未引入 async/network/database 依赖。
- [ ] `cargo test -p oc-format` 覆盖必测矩阵。

## 验证

```bash
cargo test -p oc-format
cargo check --workspace
cargo clippy -p oc-format -- -D warnings
cargo fmt --check
```

## 建议提交

用户批准后可拆为：

```text
feat(format): add classroom manifest model
feat(format): add raw-preserving container IO
```

## 交付说明

报告格式版本、公开 load/save API、所选依赖及 MSRV、资源限制、round-trip 证据、未决的
原子写策略，并明确是否修改 `Cargo.lock`。

