# Development Task Cards

## 使用方式

本目录是可交给其他 agent 的开发任务包。每个 agent 开工前必须读取
`AGENTS.md`、`docs/design.md`、`docs/observe/current-state.md` 和自己的任务卡。

M0 已完成。M1 的边界见 `m1-architecture.md`。M2 的边界见 `m2-architecture.md`，三张卡
覆盖 MCP stdio 契约、课程工具桥接和真实 agent 接入验收。M3–M4 尚未拆卡。

## 依赖图

```text
M0-01 固化上游契约 ──→ M0-02 DSL 核心类型 ──┬─→ M0-03 校验/归一化/迁移 ─┐
                                               └─→ M0-04 .cr 容器 ─→ M0-05 runtime ─┤
M0-06 工程门禁（可独立并行） ───────────────────────────────────────────────┤
                                                                                ↓
                                                               M0-08 独立测试加固
                                                                                ↓
                                                                  M0-07 集成验收
```

## 任务索引

| ID | 任务 | 状态 | 前置 | 主要所有权 |
|---|---|---|---|---|
| M0-01 | [固化 OpenMAIC 契约与兼容 fixture](m0-01-freeze-upstream-contract.md) | Completed | 无 | fixture、兼容性文档、NOTICE |
| M0-02 | [实现 DSL 核心类型](m0-02-dsl-core-types.md) | Completed | M0-01 | `crates/oc-dsl` 类型模块 |
| M0-03 | [实现 validate/normalize/migrate](m0-03-dsl-validation.md) | Completed | M0-02 | `crates/oc-dsl` 纯函数模块 |
| M0-04 | [实现 `.cr` manifest 与容器读写](m0-04-format-container.md) | Completed | M0-01、M0-02 | `crates/oc-format` 容器模块 |
| M0-05 | [实现 runtime append-only 事件流](m0-05-runtime-event-log.md) | Completed | M0-04 | `crates/oc-format` runtime 模块 |
| M0-06 | [补齐边界脚本与 CI 基线](m0-06-boundary-gates.md) | Completed | 无 | `tools/`、`.github/workflows/` |
| M0-08 | [独立测试审计与回归加固](m0-08-test-hardening.md) | Completed | M0-03、04、05、06 | 各 crate 集成测试、测试矩阵 |
| M0-07 | [执行 M0 集成与兼容验收](m0-07-integration-acceptance.md) | Completed | M0-08 | 最终跨 crate 冒烟、状态文档 |

### M1

```text
M1-01~03 内置生成探索（已完成，现被架构决策取代）
  → M1-04 Agent-owned create/get/apply/validate

M1-05 CLI 文件错误可诊断（可独立领取）
```

| ID | 任务 | 状态 | 前置 | 主要所有权 |
|---|---|---|---|---|
| M1-01 | [建立 LLM Provider 边界与首个生产适配器](m1-01-provider-contract.md) | Completed | M0 | `oc-generate` Provider/transport |
| M1-02 | [实现课程生成与 Scene 重生成状态机](m1-02-generation-pipeline.md) | Completed | M1-01 | `oc-generate` pipeline/prompt |
| M1-03 | [实现课程创建、查看与重生成命令层](m1-03-mcp-course-tools.md) | Completed（探索实现） | M1-02 | `oc-mcp` 与必要 format 接缝 |
| M1-04 | [切换为 Agent-owned authoring 并完成离线验收](m1-04-cli-integration-acceptance.md) | Blocked（仅待远端 CI） | M1-03 | `oc-mcp` authoring、`oc-cli`、依赖清理 |
| M1-05 | [让 CLI 文件错误可诊断](m1-05-cli-file-diagnostics.md) | Done | 无（基于已提交 CLI） | `oc-cli` I/O 错误、回归测试、使用说明 |

M1 的领取状态、验证证据和依赖刷新以 `m1-tasks.yaml` 为单一来源；README 仅作为人工索引。

### M2

```text
M2-01 MCP stdio/wire 契约
  → M2-02 课程工具与原子文件桥接
    → M2-03 Agent 黑盒接入验收与文档
```

| ID | 任务 | 状态 | 前置 | 主要所有权 |
|---|---|---|---|---|
| M2-01 | [建立 MCP stdio 生命周期与四工具契约](m2-01-stdio-contract.md) | Done | 无 | `oc-mcp` wire/server contract |
| M2-02 | [桥接 MCP 调用、课程命令与原子文件](m2-02-course-tool-bridge.md) | Done | M2-01 | `oc-mcp` handlers/apply |
| M2-03 | [执行 Agent 接入验收并编写配置说明](m2-03-agent-acceptance.md) | Blocked（仅待远端 CI） | M2-02 | `oc-cli` stdio entry、黑盒测试/文档 |

M2 的状态与证据以 `m2-tasks.yaml` 为单一来源。

`Ready/Blocked` 是依赖状态，不表示任务已分配或正在开发。`Concurrent work observed`
表示工作区已有重叠改动、但 owner/完成度未知，禁止重复分配。任务被领取后，由协调者
在独立提交中更新本表；开发 agent 不要并发编辑本索引。

> 2026-08-21 并发提示（已解决）：扫描期间出现 `crates/oc-dsl/Cargo.toml`、
> `crates/oc-dsl/src/**` 和 `Cargo.lock` 的外部修改。该实现已作为 M0-02 的交付物
> 被确认并验证（84 tests 全通过），所有 M0 任务卡状态更新为 Completed。

## 推荐分配波次

- 波次 A（并行）：M0-01、M0-06。
- 波次 B：M0-02。
- 波次 C（并行）：M0-03、M0-04。
- 波次 D：M0-05。
- 波次 E：M0-08。实现 API 固定前，可先做只读测试盘点，不能并发改测试文件。
- 波次 F：M0-07。

## 多 Agent 协作约束

1. 每张卡的“文件所有权”是默认写入边界；超出边界前先由协调者处理。
2. `Cargo.lock` 是共享文件。开发 agent 可以因依赖变更生成它，但交付时必须明确列出；
   合并冲突由协调者统一重建，不得手工拼接 lockfile。
3. 根 `Cargo.toml`、`AGENTS.md`、`docs/design.md`、本索引和
   `docs/observe/current-state.md` 默认由协调者维护。
4. 不提交、不 push；用户明确同意后才可按任务卡建议的 Conventional Commit 提交。
5. 不做 M1+ 的顺手实现，不做无关重构，不改其他 agent 所有权下的文件。
6. 每个 agent 交付时报告：完成项、修改文件、验证命令与结果、未决问题、是否修改
   `Cargo.lock`。

## 全局完成定义

- 任务卡内验收标准全部满足。
- 至少运行 `cargo check --workspace` 和覆盖本任务的测试。
- 所有新增错误使用 typed error enum，不出现 `Result<_, String>`。
- 新增 `.rs` 文件不超过 800 行。
- 公开 API 有最小 rustdoc，源代码注释为英文。
- 不覆盖当前用户对 `AGENTS.md`、`CLAUDE.md`、`docs/design.md` 的未提交修改。
