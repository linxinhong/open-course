# M0-01：固化 OpenMAIC 契约与兼容 Fixture

## 目标

固定一个许可证合规、可复现的 OpenMAIC v0.3.0+ 上游基线，并把 M0 所需的语言中立
JSON Schema 与真实课堂 fixture 引入仓库。后续 agent 必须基于这些证据实现兼容，
不能凭设计文档猜字段。

## 为什么先做

`docs/design.md` §3、§8、§11 要求认领 OpenMAIC JSON Schema、使用真实课堂 JSON 做
兼容测试，并只从 MIT 版本移植；当前仓库没有 schema、fixture、来源 commit、NOTICE
或哈希记录。

## 前置条件

- 无代码任务依赖。
- 如无法访问或定位 OpenMAIC v0.3.0+ 的官方源码，停止复制资产，报告阻塞；不得用
  搜索摘要、旧 AGPL 版本或自行编造的 JSON 代替。

## 文件所有权

允许新增或修改：

- `crates/oc-dsl/tests/fixtures/openmaic/**`
- `docs/openmaic-compatibility.md`
- `NOTICE`

默认不修改 Rust 源码、根 `Cargo.toml`、`AGENTS.md`、`docs/design.md`。

## 实施内容

1. 固定上游仓库 URL、release/tag、commit SHA、许可证文件路径和获取日期。
2. 只从已确认 MIT 的 v0.3.0+ 基线复制：
   - `stage.schema.json`
   - `scene.schema.json`
   - `action.schema.json`
   - 至少 2 个真实课堂 JSON：一个 slide 主体、一个包含 quiz 或混合 scene。
3. fixture 必须去除真实用户信息、token、远程私有 URL 和无关大体积二进制。
4. 在 `docs/openmaic-compatibility.md` 记录：
   - 每个文件的上游相对路径与 SHA-256；
   - MVP 支持矩阵（slide、quiz、MVP action 类型）；
   - 上游存在但 M0 暂不支持的 scene/action 类型；
   - JSON 字段命名、判别字段、版本字段和必填项；
   - 本项目将如何处理未知字段与未知类型；
   - 许可证与署名要求。
5. 新建或补充 `NOTICE`，包含 `docs/design.md` §11 要求的 OpenMAIC MIT 署名；不要
   改写根 `LICENSE` 的 MIT 正文。

## 明确不做

- 不生成 Rust 类型。
- 不移植 TypeScript 校验/归一化实现。
- 不复制 renderer、prompt、字体或其他第三方资产。
- 不把 fixture 改造成只符合预想 Rust 类型的“简化样例”。

## 验收标准

- [ ] 文档能唯一定位并复现上游版本。
- [ ] 所有复制文件都有来源路径、SHA-256 和许可证证据。
- [ ] 三个 schema 是有效 JSON，所有 fixture 是有效 JSON。
- [ ] 至少一个 fixture 含 slide，至少一个含 quiz；若上游真实 fixture 无 quiz，文档
      明确记录证据和阻塞，不自行伪造“真实 fixture”。
- [ ] 支持矩阵足以让 M0-02 不需要猜测 serde tag/rename/必填字段。
- [ ] 仓库中未出现密钥、真实学习者数据或 AGPL-only 来源代码。

## 验证

```bash
find crates/oc-dsl/tests/fixtures/openmaic -name '*.json' -print0 \
  | xargs -0 -n1 jq empty
git diff --check
```

若本机无 `jq`，使用现有可信 JSON parser 做等价只读校验，并在交付中说明。

## 建议提交

用户批准后单独提交：

```text
docs(dsl): pin OpenMAIC compatibility fixtures
```

## 交付说明

列出上游 commit、许可证结论、fixture 清单、支持矩阵中的未知项，以及 M0-02 可直接
依赖的字段级结论。

