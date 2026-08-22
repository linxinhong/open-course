# open-course 设计文档

> 版本：v0.2（草案，参考 openpencil 工程体系重写）
> 状态：设计阶段
> 日期：2026-08-21

## 1. 一句话定位

**open-course 是一个单文件 Rust 程序，是 agent 的课程创作伙伴：把任意主题变成一门 `.cr`（classroom）单文件课程，agent 拿着它就能备课、上课、辅导。**

类比：OpenPencil 之于 UI 设计 = open-course 之于课程。

## 2. 为什么做

OpenMAIC 是一个"平台"：Next.js 应用 + 多 provider 配置 + 可选 Postgres + 可选渲染容器（Chromium + FFmpeg）。对"agent 帮我建一门课"这个场景，部署面全是摩擦。

open-course 砍掉多人实时课堂运行时，只保留 **生成 → 校验 → 导出 → 离线授课/辅导** 的链路，把体验压缩成：

```bash
export OPENAI_API_KEY=sk-...
opencourse create "量子物理入门" -o quantum-basics.cr
opencourse open quantum-basics.cr   # agent 进入备课/上课/辅导模式
```

设计原则：

- **单静态二进制**：配置只有一个 TOML（或纯环境变量），不依赖 Node、数据库、守护进程。状态落在本地文件。
- **LLM key 是唯一硬依赖**：一个环境变量即可；provider 配置为可选覆盖项。
- **重能力全部可选外挂**：TTS 是 HTTP 调用可内置；视频导出（Chromium + FFmpeg）不做核心依赖，缺依赖时明确提示而非要求装齐。
- **分发**：GitHub Releases 预编译包 + `cargo install`，macOS / Linux / Windows 各一个文件。

## 3. `.cr` 文件格式

学 `.pptx` / `.docx` 惯例：**ZIP 容器**，不用自定义二进制格式。通用工具可解包、agent 可直接读写内部 JSON、损坏可诊断。

```
quantum-basics.cr  (zip)
├── manifest.json        # 格式版本、dslVersion、创建者、课程元数据
├── stage.json           # 课程骨架元数据：Stage（对齐 @openmaic/dsl stage.schema.json）
├── scenes/              # 每个 Scene 一个 JSON 文档（含 Action 与 slide/quiz 内容，对齐 scene.schema.json）
├── assets/              # 图片、音频（TTS 缓存）、交互挂件 HTML
├── prompts/             # 生成时的 prompt 快照（复现与续备课的上下文）
├── runtime/             # 学习记录：session/scene_visit/playback/chat/quiz_attempt 等 JSONL（append-only）
├── analytics/           # 可选：物化的行为分析报告缓存（单一事实源仍是 runtime/）
└── viewer.html          # 内嵌预构建 renderer 的自包含播放器
```

关键决策：

- **契约直接认领 OpenMAIC 的 JSON Schema**。`@openmaic/dsl` 构建期产出 `stage.schema.json` / `scene.schema.json` / `action.schema.json`，明确标注为"非 TS 消费方的语言中立镜像"。Rust 侧用 serde 类型对齐它，与 OpenMAIC 生态 wire-compatible。上游 `Stage` 定义是 `additionalProperties: false` 的纯元数据类型，因此 Scene 各自成文件放 `scenes/`（每个文件都能直接通过上游 schema 校验），而不是嵌进 stage.json（2026-08-22 修订：原布局注释曾写 stage.json 承载 Stage/Scene/Action 聚合）。
- **不用 SQLite**。ZIP 对 agent 和人类都更透明；runtime 数据用 JSONL 追加写即可，无需索引。
- **viewer.html 打进文件**。每门课增加几百 KB～几 MB，换来"文件即课堂"：双击就能上，零依赖，文件永不过时。这是和平台形态拉开差异的核心。
- **写入 raw-preserving**（借鉴 openpencil `op-pen-loader`）：在解析后的 JSON DOM 上修已知形态、**保留未知字段**；遇到本 build 不认识的更新版本，阻止改写而不是静默降级。版本兼容是显式、可报告的修复（`CompatibilityReport`：做了什么归一化、从哪个版本提升上来），需要一次性迁移写入时由用户/agent 显式批准。

## 4. 三种 agent 模式

三种模式是对同一 `.cr` 文件的三组操作，全部以 MCP 工具为一等接口，CLI 共享同一能力集。

### 4.1 备课（prepare）

编辑 + 生成，全部离线可做（除 LLM 调用）：

- 改大纲、增删 scene、对单个 scene 重新生成
- `validate` 结构校验 / `normalize` 自动修复（移植自 `@openmaic/dsl` 的纯函数族）
- 导出 pptx / html

### 4.2 上课（teach）

DSL 的 Action 流（speech、spotlight、laser、whiteboard、discussion…）已经是完整的"授课脚本"。播放状态机逐动作推进：

- speech 动作调 TTS 出声 / 出字幕
- 本地开端口伺服 viewer.html 渲染画面
- 对 agent 暴露离散操作：`teach_next` / `teach_goto(scene)` / `teach_pause`

### 4.3 辅导（tutor）

课程内容 + 运行时数据的问答，这是 `.cr` 最独特的价值：

- 学习者问过什么、测验错在哪（`runtime/*.jsonl`）都在文件里
- tutor prompt 携带完整上下文，辅导不是从零开始
- 学生换设备、换 agent，文件拷走，辅导记录跟着走

### 4.4 学习记录与学习行为分析

`.cr` 不只是课程内容容器，也是**学习过程档案**：内容会更新，过程数据持续沉淀，两者靠版本号解耦。

**学习记录（runtime/，append-only JSONL）**——事件类型：

| 事件 | 内容 | 来源模式 |
|---|---|---|
| `session` | 一次学习会话的开始/结束 | 上课/辅导 |
| `scene_visit` | 进入/离开 scene、停留时长 | 上课 |
| `playback` | 播放/暂停/跳转/倍速 | 上课 |
| `chat` / `tutor_qa` | 课堂讨论与辅导问答 | 上课/辅导 |
| `quiz_attempt` | 答题记录：选项、对错、耗时 | 上课/自学 |

每条事件携带 `sceneId` + `contentRev`（内容版本号），保证内容更新后旧记录仍然可解释。

**内容更新（content update）**——备课重新生成某个 scene 时：

- 该 scene 的 `contentRev` +1，manifest 维护全局 `revision` 与变更历史（谁、何时、改了哪个 scene、为什么）
- 学习记录只追加、不修改；旧 `contentRev` 的记录自动标记为"对应旧版内容"
- 分析时可选"只看当前内容版本"或"包含历史版本"两种口径

**行为分析（analytics/）**——从 JSONL 按需计算，不落预聚合数据（单一事实源是 runtime/）；报告可物化到 `analytics/report.json` 作缓存，内容过时即重算：

- **完成度**：scene 覆盖率、课程进度、未学内容清单
- **投入度**：停留时长分布、会话频率、连续学习天数
- **掌握度**：测验正确率（按 scene / 按知识点）、错误聚类、薄弱点定位
- **参与度**：提问数量与主题分布、讨论轮次、辅导求助热点

产出两种形态：`analytics_report` MCP 工具（结构化数据，供 agent 做辅导决策——"他第三章错了 60%，先回炉再往下"）+ 人类可读 Markdown 摘要导出。

**隐私**：所有学习数据只存在 `.cr` 文件里，本地持有，不上报、不联网。

## 5. 项目骨架（cargo workspace，参考 openpencil）

```
open-course/
├── Cargo.toml              # workspace：members = ["crates/*"]（glob，新增 crate 不改清单）
├── rust-toolchain.toml     # pin channel = "1.90" + rustfmt/clippy
├── rustfmt.toml            # edition 2021, max_width 100
├── deny.toml               # cargo-deny：许可白名单 + bans
├── AGENTS.md               # canonical 规范：命令 + crate map + key invariants + agent 工作约定
├── CLAUDE.md               # 薄壳，引用 AGENTS.md
├── RELEASE_NOTES/          # 每版一个 vX.Y.Z.md，叙事性而非流水账
├── docs/                   # 只放跨版本专题（格式规范、安全），架构文档放 crates/CLAUDE.md
├── tools/                  # 边界检查脚本（check-*.sh），全部进 CI
└── crates/
    ├── oc-dsl/             # 纯契约：课程 DSL 类型 + validate/normalize/migrate，无 IO 无 async
    ├── oc-format/          # .cr ZIP 容器读写 + manifest + runtime JSONL（依赖 oc-dsl）
    ├── oc-generate/        # LLM provider trait + prompt 模板 + 生成编排状态机
    ├── oc-play/            # Action 播放状态机 + tutor 上下文组装
    ├── oc-analytics/       # 学习行为分析：runtime JSONL → 报告（完成度/投入度/掌握度/参与度）
    ├── oc-export/          # html（内嵌 viewer bundle）/ pptx（OOXML）导出
    ├── oc-mcp/             # MCP 工具层：wire + 工具注册 + 校验与执行分离
    └── oc-cli/             # 薄壳二进制 `opencourse`：参数解析 → 调能力层
```

分层纪律（对标 openpencil 的 transport-free → transport → server 分层）：

- **`oc-dsl` 是契约基石**（对标 `jian-ops-schema`）：零运行时依赖，任何 crate 都可以依赖它而不拖入累赘；它自己不依赖任何兄弟 crate。
- **`oc-mcp` 是逻辑中心，不是薄壳**（对标 `op-mcp`）：工具定义、参数校验、命令生成都住在这里。
- **`oc-cli` 是薄壳**（对标 `op-cli`）：二进制名 `opencourse`；只做参数解析和调用，不含业务逻辑。（不叫 `oc`：与 OpenShift CLI 冲突。）
- **`oc-play` / `oc-export` / `oc-generate` / `oc-analytics` 是领域能力 crate**，被 `oc-mcp` 组合，互不横向依赖。

## 6. 核心架构模式（从 openpencil 借鉴）

### 6.1 校验与执行分离（pre-validate-then-mutate）

所有写工具保持 `&self`：**只校验参数并返回 `OkWithCommand(result, command)`，由调用方显式 `apply` 落地**。坏参数不会留下半变更状态。这对 agent 场景至关重要——LLM 生成的参数经常不完整，校验失败必须是无副作用的。

### 6.2 MCP 是一等接口，CLI 是薄壳

agent 是主要用户，所以能力先长成 MCP 工具，CLI 复用同一套工具实现（本地模式直接调库；将来有 daemon 模式时 CLI 走 transport，一行代码不换业务逻辑）。

### 6.3 typed error enum

全 workspace 不用 `Result<_, String>`：一个失败域一个 `*_error.rs` sibling 文件，`thiserror` 派生 `Display`。agent 读错误信息比读源码多，错误文案是 API 的一部分。

### 6.4 文件组织纪律

- 单文件 ≤ 800 行，超限拆「spine + sibling modules」，spine re-export 保持导入路径稳定
- 测试遵守同一规则：`*_tests.rs` sibling 文件为主，超 800 行升为 `foo/tests/` 目录
- 跨 crate 集成测试放标准 `crates/<name>/tests/`
- 端到端冒烟做成**专门的可执行 crate**（`oc-smoke`，驱动一轮「生成→校验→导出」并 dump 全部事件），而不是脚本

### 6.5 Key invariants（不变量靠脚本/测试守住，不靠自觉）

每条不变量写明理由和强制执行点，进 CI 独立 step：

| # | 不变量 | 理由 | 强制点 |
|---|--------|------|--------|
| 1 | `oc-dsl` 无 IO、无 async，依赖白名单仅 serde/serde_json/thiserror | 契约要被一切消费者依赖，包括将来的 wasm | `tools/check-dsl-deps.sh` + cargo-deny bans |
| 2 | 写工具 `&self`，返回 command 不落地 | 坏参数不留半变更状态 | code review + 模式内建于工具宏 |
| 3 | `.cr` 写入 raw-preserving，未知字段保留 | 新版本写的文件不能被旧版本读写后丢数据 | `oc-format` round-trip 测试（未知字段注入） |
| 4 | 未知更高版本阻止改写 | 语义未知的文件不能静默降级 | `oc-format` 版本门禁测试 |
| 5 | typed error enum，禁 `Result<_, String>` | 错误文案是 agent 的 API | clippy 自定义 lint / review |
| 6 | `oc-cli` 不含业务逻辑 | 能力单一事实源在 `oc-mcp` | `tools/check-cli-thin.sh`（行数/依赖门禁） |
| 7 | 单文件 ≤ 800 行 | agent 和人类都按文件导航 | `tools/check-file-size.sh` |
| 8 | 学习记录 append-only，只增不改 | 行为分析的审计性；内容更新后旧记录仍可解释 | `oc-format` 只暴露追加写 API（无 update/delete）+ 测试 |

### 6.6 沙箱脚本能力（v0.2 候选，照抄 openpencil `script_runner.rs` 思路）

`batch_prepare { script }`：接受一段受限 JS（rquickjs），脚本唯一副作用是调用绑定的记录器，产出与声明式操作完全相同的 program，交同一个执行器。硬限额：内存 / wall-clock / 记录行数 / 源码大小；外加一次 `repair_truncated_script` 重试挽救被 LLM 截断的脚本。这让 agent 可以用代码批量备课而不必逐条调工具。

## 7. 工程规范

- **工具链**：`rust-toolchain.toml` pin 版本；`workspace.package.rust-version` 记 MSRV 地板及原因
- **workspace 依赖管理**：`members = ["crates/*"]` glob（新增 crate 不改清单）；`default-members = ["crates/oc-cli"]`（裸 `cargo build` 只编可发布产物）；`workspace.dependencies` 刻意留白并注释黑名单（tokio/reqwest 等不进 workspace deps，防止契约 crate 误引入 IO 依赖）
- **版本单一事实源**：根 `Cargo.toml` 的 `[workspace.package].version`，`tools/check-version-sync.sh` 校验传播
- **CI**：fmt → build → test → clippy `-D warnings` → 边界脚本 → cargo-deny，三 OS 矩阵；release 由 tag `v*` 驱动，产出各平台预编译二进制
- **提交**：Conventional Commits，scope 白名单（`dsl`/`format`/`generate`/`play`/`analytics`/`export`/`mcp`/`cli`/`docs`/`ci`），subject 英文祈使句；源码注释一律英文
- **文档**：`AGENTS.md` 是 canonical 规范（命令 + crate map + invariants + agent 工作约定）；`CLAUDE.md` 是指向它的薄壳；`crates/CLAUDE.md` 是 canonical 架构文档（crate map + invariants + 「加逻辑前先查这张表」）；`docs/` 只放跨版本专题（`.cr` 格式规范放这里）；文档漂移当显式状态管理——过时段落标注新旧路径映射，不静默烂掉
- **Release notes**：`RELEASE_NOTES/vX.Y.Z.md` 每版一个文件，叙事性写「发生了什么/根因/怎么防」

## 8. 移植 vs 重写（对 OpenMAIC）

| OpenMAIC 资产 | 处置 | 原因 |
|---|---|---|
| DSL JSON Schema / 校验器 / 归一化器 / 迁移梯 | **移植**（`oc-dsl`，Rust + serde） | 纯规范、零依赖，机械但量大 |
| prompt 模板（templates/、snippets/ 下 Markdown） | **直接复用**（`oc-generate`，`include_str!` 内嵌） | 纯文本资产，生成管线最值钱的部分 |
| 生成编排（LangGraph 状态机） | **重写**为 Rust 显式状态机 | LangGraph 是 TS 专属 |
| React 渲染器（@openmaic/renderer） | **不重写**，预构建成静态 viewer bundle 内嵌 | React + Tailwind + echarts/shiki 无法也不需移植 |
| pptx 导出（pptxgenjs） | **重写**（`oc-export`，手写 OOXML = zip + XML） | Rust 无同等 crate；集中在文本/形状/图片/表格四类元素 |
| MP4 视频导出（render-service） | **不做**（远期外挂） | Chromium + FFmpeg + 沙箱隔离，太重 |

## 9. CLI / MCP 命令集（MVP）

```
opencourse create <topic> [-o file.cr] [--from doc.pdf]   # 生成一门课
opencourse outline <file.cr>                               # 查看/编辑大纲
opencourse scene add|rm|regen <file.cr> ...                # scene 级备课
opencourse validate <file.cr> [--fix]                      # 校验 + 可自动修复
opencourse export <file.cr> --format pptx|html             # 导出
opencourse open <file.cr>                                  # 进入交互（上课/辅导）
opencourse mcp                                             # 启动 MCP server (stdio)
```

MCP 工具与 CLI 一一对应：`course_create`、`course_outline`、`course_scene_*`、`course_validate`、`course_export`、`teach_next`、`teach_goto`、`tutor_ask`、`analytics_report`。工具总数用精确断言测试守住（openpencil 对 123+37 个工具就是这么做的）。

## 10. MVP 范围

**做：**

- `.cr` 格式读写 + manifest 版本（raw-preserving）
- DSL 核心子集：幻灯片 + 测验两种 scene 类型
- 生成管线：outline → slide-content / quiz-content → actions，带校验/修复重试
- 导出：自包含 html（viewer bundle 内嵌）
- tutor 问答（课程上下文 + runtime 记录）
- 学习记录：session / scene_visit / playback / chat / quiz_attempt 事件 append-only 写入 `runtime/`
- 行为分析报告 `analytics_report`：完成度 / 投入度 / 掌握度 / 参与度
- MCP server + 薄壳 CLI

**缓做 / 不做：**

- interactive 挂件、PBL scene（本质是存一段沙箱 HTML/配置，后续加不难）
- 沙箱脚本 `batch_prepare`（v0.2）
- pptx 导出（v0.2）
- TTS 出声（v0.2，先出字幕文本）
- MP4 导出（远期，外挂 render-service 模式）
- 多语言 i18n、协作、云同步

## 11. 许可与合规

- OpenMAIC 自 v0.3.0 起为 **MIT**（此前为 AGPL-3.0），移植务必基于 v0.3.0+ 的代码
- 本项目许可 MIT，LICENSE / NOTICE 中保留：
  `Portions derived from OpenMAIC (MIT), Copyright (c) 2026 THU-MAIC`
- MIT 不授权品牌：不使用 "OpenMAIC" 名称与 logo，可写 "compatible with the OpenMAIC DSL"
- bundled 资产（renderer 字体的各自许可、public/vendor 第三方库）搬运时逐个确认

## 12. 主要风险

1. **DSL 移植量大**：slides.ts 对象模型 + validate/normalize/migrate 是数千行 TS。缓解：JSON Schema 是单一事实来源，serde 类型可从 schema 半自动生成，校验逻辑用 schema validator crate 打底、手写补充。
2. **prompt 资产与模型行为的耦合**：OpenMAIC 的模板针对其编排调优，移植后生成质量需用真实课题回归测试。
3. **viewer bundle 的构建依赖 OpenMAIC 前端工具链**：viewer.html 需要在有 Node 的环境预构建一次再内嵌进 Rust 二进制（checkin 构建产物到 `oc-export/assets/`，不靠 build.rs 现编）。
4. **pptx OOXML 手写**：元素类型多，先做文本/形状/图片/表格覆盖大部分课程，其余降级为图片占位。

## 13. 里程碑

- **M0** — 骨架 + `oc-dsl` + `oc-format`：文档模型、`.cr` 读写、validate/normalize/migrate，用 OpenMAIC 真实课堂 JSON 做兼容测试
- **M1** — `oc-generate`：create/outline/scene regen，产出可通过校验的课程
- **M2** — viewer bundle + `oc-export` html + `oc-play` 播放（字幕模式）
- **M3** — tutor + runtime 学习记录写入
- **M4** — `oc-analytics` 行为分析报告 + `oc-mcp` 工具面打磨 + CI/分发（GitHub Releases）
- **v0.2** — pptx 导出、TTS、沙箱脚本 `batch_prepare`
