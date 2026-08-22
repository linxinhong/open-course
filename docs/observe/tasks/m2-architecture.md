# M2 Architecture Boundary：Agent MCP 最小集成

## Goal

让标准 MCP Agent 通过 `opencourse mcp` 定向读取课程、生成批量修改并原子应用，全程不由
open-course 调用 LLM。

## Context

- M1 authoring 内核提供 `course_create`、`course_get`、`course_apply`、
  `course_validate` 的 snapshot/command/apply 语义。
- OpenPencil 证明了 Agent 工具的有效形态：read 工具返回必要上下文，batch 工具在快照上
  事务式验证并返回 command，lint 返回结构化 issues，host 才执行 mutation。
- `oc-cli` 是发布二进制入口，stdio MCP 只是协议、文件 host 和工具注册层。

## Global Constraints

- 只实现本地 stdio、单进程、单客户端请求/响应；不引入 daemon、HTTP MCP 或远端状态。
- tools/list 精确暴露四个 M1 工具；schema 与 serde 请求类型保持同源或快照锁定。
- stdout 只承载 MCP frame，诊断写 stderr；系统不读取或需要任何模型 key。
- handler 基于目标 `.cr` 加载快照、调用 tool、成功后 apply 并原子保存，不复制业务规则。
- `course_get` 默认返回紧凑上下文；只有显式 selector 才返回完整 Stage/Scene。
- `course_apply` 的整个 operations 数组是一个事务，失败返回逐项 issue 且文件字节不变。

## Forbidden

- 不在 server 内嵌 Agent、LLM SDK、Provider adapter、prompt 或 repair loop。
- 不手写不兼容 MCP 的类 JSON-RPC 协议。
- 不让协议层直接修改 Container 私有状态或执行 best-effort 半批次。
- 不把 nested JSON 降级成双重编码字符串来规避 schema。
- 不提前实现 resources/prompts、网络 transport、播放、辅导、analytics 或导出工具。

## Global Acceptance

- `opencourse mcp` 完成 initialize → tools/list → tools/call → shutdown。
- 标准 Agent 客户端按 get → apply → validate 创建并修改真实 `.cr`，reload 后合法。
- tools/list 只含四项工具，输入/输出和 error data 均为结构化 JSON。
- 坏参数、坏批次、未来格式、目标存在和断流不产生部分文件；stdout 无协议外字节。
- 发布二进制依赖树无 HTTP/LLM Provider，全部 workspace/deny/三平台门禁通过。

## Key Risks

1. Scene 的 nested schema 体积大，schema 漂移会造成“能发现、不能调用”。
2. stdio host 的 snapshot 与 apply 顺序不严谨会破坏事务回执。
3. 返回整个课程会污染 Agent 上下文，需要 selector 和响应上限。

## Architecture Escalation Conditions

- 标准 MCP 客户端不能传递 nested Scene/operations，只能使用私有字符串协议。
- stdio host 必须引入并发 daemon、网络监听或持久会话才能完成最小链路。
- 实现要求改变 M1 tool 名称、`.cr` 格式或 batch transaction 语义。
