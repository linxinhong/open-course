# M0-06：补齐边界脚本与 CI 基线

## 目标

把文档中已经承诺的架构不变量转成可执行门禁，并建立无发布副作用的三平台 CI。

## 前置条件

- 无；可与 M0-01 并行。
- 脚本必须兼容当前空壳和后续合理模块拆分，不能只为当前文件清单写死。

## 文件所有权

允许新增或修改：

- `tools/check-dsl-deps.sh`
- `tools/check-cli-thin.sh`
- `tools/check-file-size.sh`
- `tools/check-version-sync.sh`
- 必要且小范围的 `tools/check-typed-errors.sh`
- `tools/check-all.sh`
- `.github/workflows/ci.yml`
- `crates/CLAUDE.md`（只建立 `AGENTS.md`/`docs/design.md` 的薄导航和 crate map）

默认不修改 Rust 业务源码、Cargo manifest、`deny.toml`、`AGENTS.md`、`docs/design.md`。
若门禁设计需要改变 canonical 规则，先报告，由协调者更新文档。

## 门禁要求

1. `check-dsl-deps.sh` 解析 `crates/oc-dsl/Cargo.toml`，只允许
   serde/serde_json/thiserror；同时拒绝 `std::fs`、`std::net` 和常见 async 标记进入
   `oc-dsl/src`。不要用一个容易被注释绕过的单一 grep 作为全部检查。
2. `check-cli-thin.sh` 至少检查：CLI 只直接依赖 `oc-mcp`、源码行数上限、没有其他
   workspace crate 直连。业务逻辑判定以可解释的保守规则实现，避免误报正常参数解析。
3. `check-file-size.sh` 检查所有受版本控制的 `.rs` 文件，每个不超过 800 行；错误列出
   路径和行数。
4. `check-version-sync.sh` 以根 `[workspace.package].version` 为唯一真相，检查 package、
   CLI 输出和 release note 文件中实际需要同步的位置；workspace 继承版本应视为通过。
5. typed-error 门禁至少阻止受版本控制 Rust 源码新增明显的 `Result<_, String>`；说明
   静态文本检查的边界，不冒充完整 Rust lint。
6. `check-all.sh` 顺序运行全部边界脚本，失败即停，并保持可读输出。

## CI 要求

- 三 OS 矩阵：Linux、macOS、Windows。
- 执行 fmt、build、workspace test、clippy `-D warnings`。
- 边界 shell 脚本至少在 Linux 执行；如果 Windows runner 无可靠 Bash，不复制一套
  PowerShell 业务规则。
- `cargo deny check` 可放 Linux 独立 job，并固定安装方式/版本策略。
- 只做验证，不上传 release、不 push、不写 secrets、不执行网络部署。
- 使用 toolchain 文件，不在 workflow 另写漂移的 Rust 版本。

## 自测试要求

每个脚本至少用临时 fixture 或可逆测试方式证明成功和失败路径。不得为了测试修改后
再恢复用户工作区文件。可以新增 `tools/tests/` 中的 shell 测试脚本。

## 验收标准

- [ ] 本地 `tools/check-all.sh` 在当前仓库通过。
- [ ] 对每项门禁注入一个临时违规样例时会非零退出并指出原因。
- [ ] CI YAML 可解析，命令与 `AGENTS.md` 一致。
- [ ] CI 没有 commit、push、release 或部署权限。
- [ ] `crates/CLAUDE.md` 不复制一份会漂移的完整规则。

## 验证

```bash
tools/check-all.sh
cargo fmt --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo deny check
```

若 `cargo-deny` 未安装或网络不可用，必须明确标记“未验证”，不能删除 CI gate。

## 建议提交

用户批准后可拆为：

```text
ci: enforce workspace architecture boundaries
ci: add cross-platform verification workflow
```

## 交付说明

报告每个脚本实际检查什么/不检查什么、CI job 矩阵、cargo-deny 结果和平台未验证项。

