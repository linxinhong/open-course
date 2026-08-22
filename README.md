# open-course

把一个主题变成一门可携带、可继续编辑、可供 agent 备课与授课的课程。

`open-course` 是面向 agent 的单文件课程创作工具。它生成 `.cr`（classroom）课程文件：
一份文件同时保存课程结构、幻灯片/测验内容、授课动作、生成上下文与学习过程记录。

## 为什么是单文件课程

open-course 聚焦一条直接的工作流：

```text
主题 → 生成课程 → 校验与修改 → 备课 / 上课 / 辅导
```

课程保存为标准 ZIP 容器（扩展名为 `.cr`）。其中的 JSON 可诊断、可迁移；未知字段和
学习记录在更新课程时会被保留。学习记录是 append-only JSONL，因此内容更新后，旧学习
过程仍可追溯到对应的 scene 版本。

## 开始使用

当前 M1 命令行支持创建、查看大纲与重生成单个场景：

```bash
export OPENCOURSE_PROVIDER_ENDPOINT="https://api.example.com/v1/chat/completions"
export OPENCOURSE_PROVIDER_MODEL="your-model"
export OPENCOURSE_PROVIDER_API_KEY="..."

opencourse create "量子物理入门" -o quantum-basics.cr
opencourse outline quantum-basics.cr
opencourse scene regen quantum-basics.cr scene-slide-1
```

已有目标文件默认不会被覆盖；需要覆盖时显式传入 `--force`。写入采用同目录临时文件后
原子替换，失败时保留原文件。API key 不会被写入课程文件或 CLI 错误信息。

## `.cr` 文件包含什么

```text
course.cr
├── manifest.json    # 格式版本、课程元数据、内容变更历史
├── stage.json       # 课程骨架
├── scenes/          # slide / quiz 场景及其 Action
├── prompts/         # 用于复现和续备课的生成快照
├── runtime/         # append-only 学习过程记录
├── assets/          # 可选媒体资源
└── viewer.html      # 可选自包含播放器
```

## 设计原则

- **Agent-first**：MCP 是主要接口，CLI 复用同一套课程能力。
- **本地优先**：除模型调用外，课程文件、课程上下文和学习记录都保存在本地。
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
