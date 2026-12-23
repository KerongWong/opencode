# 阶段 6：`@` 引用短路径

**状态：待开始**  
**依赖：可独立实施，默认在阶段 5 后开始**  
**行为来源：** 原文第 3.6 节；推荐切片六。

## 目标

仅在展示层缩短文件引用，在同一 draft 或同一消息内消歧；复制、正文、wire 和提交始终保留完整 `@路径`。

## 范围

- 实现 `mentionLabels(paths)` 纯函数：basename 唯一时用 basename，同名时逐级扩大到最短可区分后缀。
- 覆盖多级同名链、混合分隔符、尾分隔符和根路径；不折叠大小写，不做全局 workspace 消歧。
- 已发送消息的 file segment 显示短标签，`title` / `data-path` 保留完整路径；查不到标签时回退原文。
- file 片段身份来自原 mention 完整路径；agent/link、正文和 wire 分支保持不变。
- 消息选区复制命中 file mention 时，原子恢复完整 `@路径`，即使选区从短标签中间开始或结束。
- Composer file pill 显示 `@` + 短标签，title 为完整路径；消歧作用域为当前 draft 的非附件 file parts。
- 解析、序列化、part 匹配、长度和光标偏移均使用完整路径语义。
- 原生 undo 按 stored part、`dataset.path`、label text 的顺序恢复，避免短标签进入内容或破坏 offsets。
- Composer 复制将选区内 file/reference pill 恢复为完整路径；无命中时使用浏览器默认行为，且仅处理编辑器内选区。
- 分别落到新架构的 mentions、session-view 和 composer 模块，不照搬已删除包的结构。

## 非目标

- 不改变请求格式、模型输入、提交协议、TUI/core/server。
- 不移植 `distinguishingPathSuffixes()` 的全局消歧。
- 不把缩短后的 label 作为文件身份或持久化数据。

## 完成标准与验收

- 同名文件显示最短可区分后缀，根路径和尾分隔符不退化。
- 消息与 composer 的 title/数据路径为完整路径，显示为短标签。
- 从短标签任意位置复制都恢复完整 mention；提交和 wire 保持完整路径。
- mention 后继续输入正文不会重开 `@` 菜单，undo 和光标偏移保持正确。
- 使用构建及对应 fixture/story/live 场景验收，遵守桌面无自动化测试约束。
