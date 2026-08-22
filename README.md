# open-course

让 Agent 创建一门可携带、可继续编辑、可用于备课与授课的课程。

`open-course` 是面向 Agent 的确定性单文件课程工具。它不内置 LLM；调用方 Agent 负责
内容推理，通过结构化工具创建和修改 `.cr`（classroom）课程文件：
一份文件同时保存课程结构、幻灯片/测验内容、授课动作、生成上下文与学习过程记录。

## 为什么是单文件课程

open-course 聚焦一条直接的工作流：

```text
Agent 推理 → 结构化课程操作 → 校验与持久化 → 备课 / 上课 / 辅导
```

课程保存为标准 ZIP 容器（扩展名为 `.cr`）。其中的 JSON 可诊断、可迁移；未知字段和
学习记录在更新课程时会被保留。学习记录是 append-only JSONL，因此内容更新后，旧学习
过程仍可追溯到对应的 scene 版本。

## 开始使用

当前 M1 命令行支持创建、定向读取、事务式批量修改和校验：

```bash
opencourse create --stage stage.json -o quantum-basics.cr
opencourse apply quantum-basics.cr --operations scenes.json
opencourse get quantum-basics.cr --outline
opencourse get quantum-basics.cr --scene scene-slide-1
opencourse validate quantum-basics.cr
```

已有目标文件默认不会被覆盖；需要覆盖时显式传入 `--force`。一批 operations 要么全部
通过并原子写入，要么完全不落地。模型与凭据属于调用 Agent，open-course 不读取它们。

`stage.json` 与 `scenes.json` 都是调用方提供的输入文件，CLI 不会替你生成它们；相对路径按
执行命令时的当前目录解析。开发时若从 `target/debug` 运行编译产物，可先验证 Stage 输入：

```bash
./opencourse create \
  --stage ../../crates/oc-dsl/tests/fixtures/dsl/stage.json \
  -o course.cr
```

文件读取或保存失败时，CLI 会显示失败动作、目标路径和操作系统原因；不会回显文件内容。

`scenes.json` 是操作数组；`scene` 使用完整的课程 DSL Scene 对象：

```json
[
  { "op": "add_scene", "scene": { "id": "scene-1", "stageId": "stage-1" } },
  {
    "op": "replace_scene",
    "scene_id": "scene-1",
    "scene": { "id": "scene-1", "stageId": "stage-1" }
  }
]
```

上例省略了 Scene 的必填内容，仅用于展示操作信封；可执行的完整对象见
[`scene-slide.json`](crates/oc-dsl/tests/fixtures/dsl/scene-slide.json) 和
[`scene-quiz.json`](crates/oc-dsl/tests/fixtures/dsl/scene-quiz.json)。

## 连接 MCP Agent

Agent 以 stdio 启动同一套课程工具；模型、提示词和凭据仍由 Agent 自己管理。以通用 MCP
配置形态表示如下（把课程路径替换为 Agent 可访问的位置）：

```json
{
  "mcpServers": {
    "open-course": {
      "command": "opencourse",
      "args": ["mcp", "path/to/course.cr"]
    }
  }
}
```

目标文件不存在时，Agent 先调用 `course_create`；之后仅通过 `course_get`、`course_apply` 和
`course_validate` 读写课程。stdout 只承载 MCP JSON-RPC frame，诊断信息写到 stderr。

## `.cr` 文件包含什么

```text
course.cr
├── manifest.json    # 格式版本、课程元数据、内容变更历史
├── stage.json       # 课程骨架
├── scenes/          # slide / quiz 场景及其 Action
├── prompts/         # 可选的 Agent 创作来源快照
├── runtime/         # append-only 学习过程记录
├── assets/          # 可选媒体资源
└── viewer.html      # 可选自包含播放器
```

## 设计原则

- **Agent-first**：MCP 是主要接口，CLI 复用同一套课程能力。
- **单一 Agent**：模型选择、提示与迭代留在调用 Agent；工具内部没有第二个 LLM 循环。
- **本地优先**：课程文件、课程上下文和学习记录都保存在本地。
- **安全更新**：未知字段不丢失；遇到更高格式版本时拒绝改写；学习记录只追加。
- **可演进**：课程内容与学习过程通过 `sceneId`、`contentRev` 和 manifest revision 关联。

## 开发

```bash
cargo build
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo deny check
```

项目结构与贡献约束见 [AGENTS.md](AGENTS.md)；完整产品设计见
[docs/design.md](docs/design.md)。
