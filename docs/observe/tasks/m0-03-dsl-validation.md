# M0-03：实现 Validate / Normalize / Migrate

## 目标

为 `oc-dsl` 增加纯函数式的结构校验、确定性归一化和显式迁移梯，并用
`CompatibilityReport` 描述所有修复与版本提升。

## 前置条件

- M0-02 已合并或其公开类型/API 已由协调者固定。
- M0-01 的 schema、fixture 和支持矩阵可用。

## 文件所有权

允许修改：

- `crates/oc-dsl/src/validate.rs`
- `crates/oc-dsl/src/normalize.rs`
- `crates/oc-dsl/src/migrate.rs`
- 对应 `*_error.rs`、`*_tests.rs` 或测试子目录
- `crates/oc-dsl/src/lib.rs` 中必要的 module/re-export 行

原则上不改 M0-02 已稳定的数据结构；确需修改时先报告契约缺口。

## 行为要求

1. `validate(&Stage)` 只读、无副作用，返回所有可定位的问题，而不是只报第一个；每个
   issue 至少含稳定 code、JSON path/对象定位和 agent 可理解的 message。
2. `normalize` 必须确定、幂等：连续执行两次的文档和报告与执行一次一致。
3. `migrate` 只允许从已支持的旧 DSL 版本逐级升级到当前版本，不允许降级。
4. 更新版本输入必须返回明确 typed error，不能尝试“尽量解析后重写”。
5. 所有自动修改进入 `CompatibilityReport`：原版本、目标版本、操作 code、对象路径和
   人类可读说明。
6. 纯函数不得访问文件、环境变量、时钟、随机数或网络。
7. 校验规则以 M0-01 schema 和上游 v0.3.0+ 纯校验逻辑为依据；手写补充规则必须在
   测试或注释中说明来源/理由。

## 最小规则覆盖

- Stage/Scene/Action 必填字段和 enum 判别。
- ID 非空与 scene ID 唯一。
- `contentRev` 合法范围。
- slide/quiz 各自的结构约束。
- Action 对所属 scene 的基本引用完整性（仅 schema/设计能证明的规则）。
- 版本缺失、旧版本、当前版本、更新版本四条路径。

## 明确不做

- 不写 `.cr` 文件，不在迁移后自动落盘。
- 不实现 MCP command 或 CLI `--fix`。
- 不增加 `oc-dsl` 白名单之外的依赖。
- 不把生成模型的内容质量判断塞进结构校验。

## 验收标准

- [ ] 有效 fixture 校验通过。
- [ ] 每条最小规则至少有正反测试。
- [ ] 多错误文档一次返回多个、顺序稳定的 issue。
- [ ] normalize 幂等测试通过，且所有修改进入报告。
- [ ] migrate 的缺失/旧/当前/更新版本测试通过。
- [ ] 更新版本不会产生可供调用方落盘的“修复后文档”。
- [ ] 全部错误为 typed enum，无 IO/async。

## 验证

```bash
cargo test -p oc-dsl
cargo check --workspace
cargo clippy -p oc-dsl -- -D warnings
cargo fmt --check
```

## 建议提交

如实现较大，可在用户批准后拆成三个原子提交：

```text
feat(dsl): add structural validation
feat(dsl): add deterministic normalization
feat(dsl): add explicit version migration
```

## 交付说明

报告规则列表、issue code 列表、当前 DSL 版本、迁移路径、幂等测试结果和未移植的上游
规则。

