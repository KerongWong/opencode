# 阶段 7：独立客户端修复

**状态：待开始**  
**依赖：可独立实施，默认在阶段 6 后开始**  
**行为来源：** 原文第 3.9 节；推荐切片七的非打包部分。

## 目标

迁移仍适用于当前 `dev` 的小型独立修复，不夹带 Registry UI 或旧架构请求队列实现。

## 范围

- 在 `packages/client` 的 location 资源中补齐 canonical → requested alias 注册表。
- 为 `agent` / `vcs` 启用 alias，使客户端路径拼写与服务端 canonical 拼写分叉时仍能解析资源。
- 保留并适配旧 `solid-data` 回归测试，验证 Add-folder 自动打开草稿后 agent 可解析、分支可显示、提交不被 `agentMissing` 永久阻塞。
- 在根 `.gitignore` 补充 `.bun-cache`，避免本地缓存进入版本控制。
- 核对 `script/check-greys.ts` 已含 `path.sep` 归一，不做重复迁移。

## 非目标

- 不扩大 alias 到原文仅记录但未处理的其它资源，除非另开需求确认。
- 不移植旧 `request-queue-machine.ts`；新 Rune 是否存在等价 slow queue 另行评估。
- 不迁移旧 app e2e、调试脚本或旧插件宿主 fixture。

## 完成标准与验收

- `packages/client` 相关回归测试通过，并覆盖 canonical/requested 路径双向场景。
- 未启用 alias 的资源行为不变，客户端公开接口无无关变更。
- `.bun-cache` 被 git 正确忽略，已有用户文件不被删除。
- 若修改公共 Protocol / Server `HttpApi`，按仓库规则重新生成 client；本阶段预期不需要此类修改。
