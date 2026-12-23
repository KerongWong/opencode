# 阶段 8：独立渠道与打包

**状态：待开始，实施前需确认仍需要独立安装包**  
**依赖：阶段 1～6 行为稳定；以新 Rune 打包链现状为前提重新设计**  
**行为来源：** 原文第 3.8、3.9 节；推荐切片七的打包部分。

## 目标

在确有需要时，将 fork 构建为可与官方安装并存的独立 Rune 桌面应用，隔离应用身份、后台服务、端口和数据库，不复活旧 Electron 打包链。

## 范围

- `projects` 渠道：`OpenCode Projects`、`ai.opencode.desktop.projects`、`opencode-projects`，无自动更新源。
- `test` 渠道：`OpenCode Test`、`ai.opencode.desktop.test`，独立身份且无更新源。
- 默认渠道未设置或无法识别时选择 `projects`，避免本机误产出 dev 身份。
- CLI 编译期按 channel 派生注册文件、端口和数据库；捆绑 CLI 也必须使用同一 channel 构建。
- 构建期校验实际 CLI 版本与预期一致，注册文件和服务探测遵循同一命名规则。
- 无 publish 配置时不生成更新配置；图标、安装器、协议注册和包产物均使用当前渠道身份。
- 在新 Rune 脚本和 Windows installer 中确定对应落点，并记录与旧 Electron 不同的实现选择。
- 验证 Registry 重命名不会写 `project` 表的 `name` / `icon`。

## 非目标

- 不恢复 Electron 配置、脚本、主进程或旧 12 目标 CLI 打包顺序。
- 不迁移旧 `opencode-packaging` skill 和旧打包文档作为新实现。
- 未经用户确认，不改变发布流程、更新源或生产签名配置。

## 完成标准与验收

- `projects` / `test` 与官方版本可并存，应用 ID、协议、快捷方式和卸载身份互不覆盖。
- 各渠道发现各自服务注册文件，使用独立端口和数据库。
- 无更新源配置，版本和 channel 守护在构建期生效。
- 按新架构实际支持的平台执行构建和安装/启动人工验收；不具备条件的项目明确标记未验证。
