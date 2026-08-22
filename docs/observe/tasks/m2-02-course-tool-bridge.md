# M2-02：桥接 MCP、authoring command 与原子文件

## 状态

done

## 目标

让四个 MCP 调用加载课程快照、执行 M1 tool，并在 command 成功后原子持久化 `.cr`。

## 范围

包含 request/result DTO、文件 host、四工具 dispatch、command apply、原子保存、结构化错误和
离线 fixture 测试。不包含新课程能力、模型配置或网络 MCP transport。

## 约束

- create 默认拒绝已有目标；apply 在完整批次验证成功前不得触碰目标。
- get 是只读 selector，不改变文件，不返回未请求的大对象。
- apply issues 包含 operation index/code/path/message；结果返回 revision 与受影响 scene ids。
- runtime、未知字段和非目标条目必须保留。

## 禁止

- handler 复制 batch/validation/manifest/ZIP 逻辑；先截断目标；best-effort 半批次。

## 验收

- `cargo test -p oc-mcp mcp_course_tool --offline` 通过。
- create/get/apply/validate 经真实 dispatch 生成并 reload 合法 `.cr`，含 slide/quiz/actions。
- 第二项失败的两项 batch 证明第一项未落地，原文件 hash/bytes 不变。
- replace 保留 runtime、unknown fields、其他 Scene 和条目；future format 拒写。
- workspace check/test、目标 clippy、边界脚本和 cargo-deny 通过。

## 依赖

M2-01。

## 风险等级

L3。

## 升级条件

无法复用 M1 command/apply 保证 snapshot-to-file 原子性。

## 交付

真实 dispatch/stdio 文件 host 测试覆盖 create/get/apply/validate、两项 batch 回滚、replace
保留 runtime/unknown fields/asset/其他 Scene、未来版本拒写与 EOF/shutdown，
`cargo test -p oc-mcp mcp_course_tool --offline` 8 通过。真实 `opencourse mcp <file.cr>`
smoke 已完成 initialize → create → validate → shutdown 并写出合法 `.cr`；workspace 全量
143 测试、check/clippy/fmt、边界脚本和 cargo-deny 均通过。
