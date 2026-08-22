# M1-03：实现课程创建、查看与重生成命令层

## 状态

completed

## 目标

在 `oc-mcp` 建立 transport-free 的 M1 工具逻辑：创建课程、读取 outline、重生成单个
Scene；所有写操作先返回可检查 command，只有显式 apply 才改变容器或产生 `.cr`。

## 范围

包含：

- `course_create`、`course_outline`、`course_scene_regenerate` 的请求/结果/typed error；
- `oc-generate` 与 `oc-format` 的组合边界；
- 新课程 manifest、Stage、Scene 和 prompt snapshots 的 `.cr` 映射；
- regeneration 的 scene revision、manifest revision 与 change history 更新；
- validate-then-command 与显式 apply；
- transport-free 工具注册表和精确工具数量断言。

不包含：

- MCP stdio wire/server、JSON-RPC transport；
- CLI 参数解析和路径覆盖策略；
- scene add/remove、HTML 导出、播放、tutor 或 analytics。

## 约束

- 工具参数先做本地校验；明显坏参数不得调用 Provider。
- 工具本身不直接修改现有 Container、写文件或覆盖路径；成功结果携带可显式 apply 的
  command。
- command apply 前再次验证 Course 和目标容器版本；失败不得留下部分变更。
- create 写出 stage、全部 scenes 和每次模型调用的 prompt snapshot；不写 API key 或
  provider 认证配置。
- regeneration 只替换目标 scene，manifest revision 精确加一，并追加一条可解释的
  change history；runtime 历史保持不变。
- 使用 M0 的 raw-preserving 和未来版本门禁，不复制容器实现。

## 禁止

- 在 MCP 请求处理过程中直接写磁盘或先改后验。
- 让 `oc-mcp` 复制 prompt、repair 或 DSL 校验实现。
- 为方便测试暴露 Container 私有字段或绕过 append/version gate。
- 错误后返回部分 `.cr`、部分 scenes 或模糊成功状态。

## 验收

- `cargo test -p oc-mcp course_ --offline` 通过。
- create 测试证明：工具调用前后无文件/文档副作用；apply 后 `.cr` 可由 Container
  reload，Course 校验通过，prompt snapshots 存在且内容与生成产物一致。
- outline 通过只读接口返回稳定顺序，不触发 Provider，不改变容器字节。
- regeneration 测试证明目标 Scene `contentRev + 1`、manifest revision `+1`、history
  追加、其他 scenes/runtime/未知字段保持不变。
- 测试覆盖空 topic、未知 scene、未来格式容器、provider 失败、repair 耗尽和 apply
  失败；所有路径均无半变更。
- 工具注册表有精确数量断言，且只包含本卡声明的 M1 工具。
- `cargo check --workspace --offline`、
  `cargo clippy -p oc-mcp --offline -- -D warnings` 和 `tools/check-all.sh` 通过。

## 依赖

- M1-02。

## 风险等级

L3（跨 generate/format 组合和持久化事务边界）。

## 调查提示

- `crates/oc-mcp`
- `Container::course`、`set_scene`、`set_entry_bytes` 与 manifest change history
- `AGENTS.md` 不变量 2–4、8

## 升级条件

- M0 Container 缺少安全构造/apply 接缝且补充它会改变格式契约。
- 工具命令无法同时满足 Provider 调用与失败无落地副作用。
- 需要定义 MCP wire 协议才能测试领域工具逻辑。

## 交付

报告工具清单、command/apply 边界、manifest 更新语义、无副作用证据及全量测试结果；
不得提交或 push，除非用户另行授权。

## 完成证据（2026-08-22）

- `course_create` 返回 command，apply 后可 reload 且包含 prompt snapshots；outline 是稳定、只读操作。
- scene regeneration 在 clone 上 apply，保留源容器，目标 scene revision 与 manifest revision 各加一，并追加 history。
- 通过 `cargo test -p oc-mcp course_ --offline`（4 passed）及 workspace fmt/build/check/test/clippy、5/5 边界门禁。
