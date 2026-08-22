# M2-03：执行外部 Agent 黑盒验收并编写接入说明

## 状态

blocked（本地黑盒验收通过，仅待当前提交 push 后取得三平台 CI）

## 目标

证明一个不知道项目内部实现的标准 MCP 客户端能够读取工具 schema，自行构造课程内容，
并完成 create → get → apply → validate。

## 范围

包含发布二进制黑盒 stdio 测试、Agent 配置示例、README/接入文档、三平台差异、测试矩阵
和状态更新。不包含真实模型调用、客户端定制、marketplace、网络服务或 M3+。

## 约束

- 测试启动真实 `opencourse mcp`，客户端只通过标准 MCP 交互。
- Agent 模拟器从 fixture 提交结构化 Stage/Scene，不访问公网、不读取任何开发者 key。
- transcript 必须证明 get 的上下文用于后续 apply；测试路径可并行且无残留进程。
- 文档明确：模型能力和凭据属于调用 Agent，open-course 无 Provider 配置。

## 禁止

- 用直接 Rust 调用代替 stdio；预制 `.cr` 冒充 tool apply；加入测试专属 server 分支。

## 验收

- `cargo test -p oc-cli mcp_agent --offline` 或独立黑盒集成测试通过。
- transcript 覆盖 initialize、精确 list、create/get/apply/validate、shutdown。
- 产物合法，失败批次回滚，stdout 纯协议，stderr 可诊断，进程正常退出。
- README 能让新 Agent 仅凭 command/args 配置 MCP；不包含 Provider env 或真实绝对路径。
- 全 workspace 门禁、cargo-deny 与 GitHub 三平台 CI 通过并记录运行证据。

## 依赖

M2-02。

## 风险等级

L3。

## 升级条件

标准客户端必须依赖私有协议才能提交 structured batch。

## 交付

真实发布二进制黑盒 transcript 已覆盖 initialize、精确 tools/list、create、get、apply、validate、
失败 batch 回滚与 shutdown；stdout 仅为 JSON-RPC，成功会话 stderr 为空，进程正常退出。
README 已提供无 Provider 的 MCP stdio 配置。`cargo test -p oc-cli mcp_agent --offline`、workspace
check/test/clippy/fmt、边界脚本和 cargo-deny 均通过；当前仅待 push 后记录 GitHub 三平台 CI。
