# Context

## 验证环境与隔离（RUNE_DIRS_ROOT）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_9c4k2m7q_START
  > 真实宿主验收优先使用隔离的 RUNE_DIRS_ROOT scratch 根启动；scratch 根与登记的测试目录必须位于用户个人 profile 之外的中性路径；禁止使用 C:\Users\<name>、%USERPROFILE% 或任何含用户名的路径作为 scratch 根或登记目录，不改写或删除用户已有文件，验收结束后的清理仅限该隔离 scratch 根；debug 构建默认数据目录名 rune-opencode.debug，设置 RUNE_DIRS_ROOT 后固定为 rune-opencode；记录数据库路径时只写相对于 RUNE_DIRS_ROOT 的路径或脱敏 profile 前缀，不写个人绝对路径、用户名、hostname、真实 session ID 或凭据；native 数据库为 <data>/opencode.sqlite。
  > DATA_9c4k2m7q_END

## Native SQLite 存储检查
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_3f8b1x6z_START
  > state 表结构：state(name TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, updated_at INTEGER NOT NULL, PRIMARY KEY (name, key)) WITHOUT ROWID；Registry 命名空间 name='opencode.global.dat'；local scope（ServerScope::LOCAL = "local"）key='workspace-registry.v1'；远端 scope key='<scope>' || char(0) || 'workspace-registry.v1'，分隔符 SCOPE_SEPARATOR 为 \u{0}；检查 SQL：SELECT name, hex(key) AS key_hex, key, value, updated_at FROM state WHERE name = 'opencode.global.dat'; 观察时记录 hex(key)、value（JSON）与 updated_at 及相对 RUNE_DIRS_ROOT 的数据库路径。
  > DATA_3f8b1x6z_END

## Web localStorage 存储检查
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_7p2w9r4n_START
  > Web 后端把 state 以 <name>:<key> 存进 localStorage；local scope 键为 opencode.global.dat:workspace-registry.v1；远端 scope 键为 opencode.global.dat: + scope + \u0000 + workspace-registry.v1（同 SCOPE_SEPARATOR 规则）；在浏览器 DevTools 读取 localStorage.getItem(...)，记录键与 value 字符串。
  > DATA_7p2w9r4n_END

## 写回与 flush 注意事项
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_5h6t1v8c_START
  > opencode-storage 的 state（含 Registry 的 workspace-registry.v1）与 window 写入采用约 2 秒的 write-behind coalesce；native 正常退出/关闭应用触发 flush，Web 由 pagehide/visibilitychange 触发立即 flush；禁止强制杀进程后即取观察值，必须正常退出/关闭或等待 settle 后再读取；无变化不写检查必须先等前一次真实写入 settle，记录 state 行的 updated_at 与 value，再执行无变化操作确认二者完全不变。
  > DATA_5h6t1v8c_END

## 可滚动列表设置
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_2y4d7j9s_START
  > 阶段 2 Workspaces 侧栏只渲染当前 scope 的可见登记行；仅登记两条目录不会溢出侧栏视口、scrollTop 保持 0，因此涉及滚动持久化/恢复的验收必须先让列表真实可滚动：在隔离 scratch 根下预创建 N 个中性空目录（如 scroll-01 … scroll-N，不在用户 profile 内），通过现有 Add local folder 逐个临时登记，N 取让列表实际溢出视口并可滚动到非零偏移的数量（如 20–40，以实际溢出为准）；记录所用方案、N 与全部临时目录名单；标题/重命名/移除后恢复/拖拽排序只核对目标记录 folder-a、folder-b，临时行保持不动；无重复记录检查覆盖全部 2 + N 条登记目录；滚动观察必须记录由存储文档读出的非零 scrollTop（> 0）及重启/重载后的同值恢复。
  > DATA_2y4d7j9s_END

## 观察规则与证据等级
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_8g1q5m3k_START
  > 本记录只记录实际观察值；未执行项必须明确标记「未执行」并写明阻塞原因，不得以空观察表、占位文案或推测值充当已通过；观察表实际观察值必须由人工验收填写并标记验收状态，确认前对应 REG 不得计为通过；不得用 Story 的 fixture 内存态 JSON、cargo build/clippy/Web 检查结果或静态推理填充真实宿主证据；模型/Story 证据与构建/检查证据保持各自等级，不因进入本记录而升级；记录路径统一相对于 RUNE_DIRS_ROOT 或脱敏形式。
  > DATA_8g1q5m3k_END

## REG-04 Native 全流程重启基线（待人工验收）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_6n3x9b2r_START
  > 证据等级：真实宿主证据（待人工验收填写）；当前执行状态：未执行（待人工验收）——executor 无法自动驱动真实 native 桌面窗口（packages/desktop 无自动化测试与 live UI harness）。步骤：packages/desktop 目录以隔离 RUNE_DIRS_ROOT 启动 cargo run -p opencode-desktop -- --live；预创建并临时登记 N 个中性滚动目录；登记 folder-a、folder-b 两个目标目录；重复登记一次确认 entries 仍只出现一次、总条目数不增加；本地重命名；移除一行后重新登记恢复原标题与原相对顺序；拖拽排序并记录完整可见行顺序；滚动到非零偏移；正常完全退出让 write-behind flush；用 Native SQLite 检查 SQL 记录相对数据库路径、hex(key)、value（确认 scrollTop > 0）与 updated_at；同环境重启核对界面与存储 JSON；人工验收确认前 REG-04 不计通过。
  > DATA_6n3x9b2r_END

## REG-07 Native 无变化不写基线（待人工验收）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_4c7f2w8h_START
  > 证据等级：真实宿主证据（待人工验收填写）；当前执行状态：未执行（待人工验收）——无法自动驱动真实 native 桌面窗口并完成 write-behind settle 前后 SQLite 行对比。步骤：隔离 RUNE_DIRS_ROOT 下临时登记 N 条目录并登记至少两个目标目录使列表可滚动；滚到某一端边界偏移，等待该次写入 settle 或正常退出重启；记录 state 行 updated_at 与 value 基线；依次执行四种无变化操作——重复登记已可见目录、空或未变化的重命名、未改变顺序的拖拽、未改变值的滚动提交（在已稳定边界偏移处继续向边界外滚动，若宿主未发出滚动回调则记为「未触发同值滚动提交」）；再次正常退出/等待 settle 后查询同一 state 行；四种操作后 updated_at 与 value 必须完全一致，任一变化即记为真实宿主写入缺陷；人工验收确认前 REG-07 不计通过。
  > DATA_4c7f2w8h_END

## REG-05 Web 全流程恢复基线（待人工验收）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_1z9s4p6v_START
  > 证据等级：真实宿主证据（待人工验收填写）；当前执行状态：未执行（待人工验收）——无法自动驱动真实浏览器 WebGPU 宿主并完成 localStorage 重载观察。启动 served Web 构建：packages/desktop 目录 pwsh scripts/web.ps1（构建 wasm32-unknown-unknown 并 serve 到 http://127.0.0.1:<Port>，默认 8790），用 Chrome 或 Edge（WebGPU）打开并用 ?server=<url> 或页面输入连接真实 server（server 须允许该 localhost 来源）；若缺 wasm-bindgen-cli（版本须与 Cargo.lock 的 wasm-bindgen 一致，scripts/web.ps1 会校验）等无法完成 served 构建，须写明阻塞原因与失败命令摘要并保持「未执行（待人工验收）」，不得以 web.ps1 -Check 代替；使用隔离浏览器 origin 与中性登记目录，键 opencode.global.dat:workspace-registry.v1；临时登记 N 条目录使列表真实溢出并滚到非零偏移；登记 folder-a/folder-b、重复登记、本地重命名、移除后重新登记恢复、拖拽排序、滚动非零；等待 write-behind 约 2 秒或 pagehide/visibilitychange flush；DevTools 读 localStorage 键确认 JSON scrollTop > 0 并记录脱敏摘要；重载/重开核对文档与界面恢复（标题、原顺序/恢复顺序、排序、非零 scrollTop 同值恢复、全部 2+N 条无重复）；人工验收确认前 REG-05 不计通过。
  > DATA_1z9s4p6v_END

## REG-07 Web 无变化不写基线（待人工验收）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_3k8m5t2y_START
  > 证据等级：真实宿主证据（待人工验收填写）；当前执行状态：未执行（待人工验收）——无法在真实浏览器 Web 宿主执行 write-behind settle 前后 localStorage 值对比。在 served Web 构建与隔离浏览器 origin/中性目录下，临时登记 N 条目录并登记至少两个目标目录使列表可滚动；滚到一端稳定边界偏移，等待约 2 秒 settle 或 pagehide/visibilitychange flush 后重开；记录 localStorage 键 opencode.global.dat:workspace-registry.v1 的脱敏摘要；依次执行重复登记已可见目录、空/未变化重命名、未改变顺序拖拽、未改变值滚动提交（稳定边界处继续向外滚；若未触发同值滚动提交则如实记录）；再次等待 settle/flush 后重读同一键，要求值字符串与操作前逐字节完全一致；任何一项变化即记为真实宿主写入缺陷；人工验收确认前 REG-07 不计通过。
  > DATA_3k8m5t2y_END

## REG-06 真实 server scope 隔离基线（待人工验收）
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_7v2r6c9d_START
  > 证据等级：真实宿主证据（待人工验收填写）；当前执行状态：未执行（待人工验收）——无法自动驱动真实宿主完成两个 server scope 切换与存储文档核对。必须使用两个真实 server scope：一个 local scope（ServerScope::LOCAL / "local"，来自 sidecar 或 canonical local server），另一个是确定的非本地 server（distinct ServerKey，如独立端口 opencode serve --port <port> 并连接 http://127.0.0.1:<port>，或脱敏为 <second-server-scope>）；不可使用两个 local/sidecar 端点（ServerScope::from_key 将 is_sidecar 或 canonical local 都映射为 "local"，会共享同一 scope 与文档，无法证明隔离）；存储键：local scope native key='workspace-registry.v1' / Web opencode.global.dat:workspace-registry.v1；非本地 native key='<scope>' || char(0) || 'workspace-registry.v1' / Web opencode.global.dat:<scope>\u0000workspace-registry.v1；各 scope 分别临时登记 N_local/N_nonlocal 条目录使列表可滚动，登记目标目录并执行重命名、移除恢复、排序、滚动非零；来回切换核对各 scope 只读写自身文档，记录、标题、顺序、非零 scrollTop 互不共享，切回各自恢复，各 scope 全部 2 + N 条无重复；分别记录两 state 行 hex(key) 或两 localStorage 键的脱敏观察值；缺第二个真实非本地 server 时记为未执行并写明阻塞原因，不得用同一 local scope 或两个 local/sidecar 代替；expanded 的跨 server 隔离随阶段 5 首个真实折叠入口核对；人工验收确认前 REG-06 不计通过。
  > DATA_7v2r6c9d_END

## 真实宿主持久化验收结论
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/01-live-persistence-baseline.md
- note: > DATA_5b1n8j4x_START
  > 证据等级：真实宿主证据（待人工验收填写）；当前执行状态：未执行（待人工验收）——所有观察值与验收状态由人工验收填写并确认，人工验收确认前不得将任何需求标记为通过。汇总：REG-04（Native 全流程重启）、REG-05（Web 全流程恢复）、REG-06（真实 server scope 隔离）、REG-07（真实宿主无变化不写）均为待人工验收；本记录不升级既有模型/Story 证据与构建/检查证据等级；若缺 served Web 构建环境或第二个真实非本地 server，按原因保留未执行并写明阻塞原因，不得伪造观察值，也不得以同一 local scope 或两个 local/sidecar 端点替代。
  > DATA_5b1n8j4x_END

## Workspace Registry v2 分阶段执行索引
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md
- note: > DATA_9q3w7f2m_START
  > 本文档是执行索引，不替代 ../workspace-registry-v2.md；原文保持不变并继续作为唯一完整功能与行为基线；若阶段摘要与原文存在差异，以原文为准。拆分八个阶段：1 Registry 模型与持久化（状态：实现完成，真实持久化验收待补）；2 Workspaces 导航与侧栏（实现完成，live 验收待补，依赖阶段 1）；3 会话投影、事件与行状态（进行中，依赖 1、2）；4 添加目录后自动打开（待开始，依赖 1～3）；5 水位线与折叠持久化（待开始，依赖 1～3）；6 @ 引用短路径（待开始，可独立实施，建议侧栏稳定后）；7 独立客户端修复（待开始，可独立实施）；8 独立渠道与打包（待开始，依赖 1～6，实施前确认仍需要安装包）。
  > DATA_9q3w7f2m_END

## 执行规则与总体验收关口
- source: docs/changes/20261223-workspace-registry-v2-remake/workspace-registry-v2/README.md
- note: > DATA_2x6h4s8p_START
  > 执行规则：按阶段顺序推进，阶段 6、7 虽可独立但默认不插入当前阶段；每阶段开始前列出精确改动文件和完成标准，结束时更新状态并记录验证结果；不迁移旧 packages/app、packages/session-ui 或旧 Electron 实现，只参考最终行为；packages/desktop 不新增任何自动化测试，使用构建、fixture、story 或 live 交互验收；保留官方 Tabs/Sessions 模式及现有项目状态，不让 Registry 与官方项目排序、关闭/隐藏状态串用；不做原文第 3.10 节列出的排除、延期和废弃项，不借机进行无关重构；不修改原需求文档，若确需澄清行为，另写阶段决策记录并明确待用户确认项。总体验收关口：阶段全部完成后按原文第 7 节逐项人工验收，并额外确认原需求文档未被修改、每阶段有验证记录、Registry 模式外无行为回归、关键约束有实际运行证据、阶段 8 未获确认或打包链不支持时明确标记未实施，不以旧 Electron 结果代替。
  > DATA_2x6h4s8p_END

## 阶段 1 设计评审：问题与约束
- source: docs/designs/workspace-registry-v2-stage1-review.md
- note: > DATA_8r1c5v7k_START
  > Generated by /office-hours on 2026-12-23；Branch: workspace-registry-v2；Repo: KerongWong/opencode；Status: APPROVED；Mode: Builder。问题：官方 OpenCode 项目列表行为不能完整满足个人工作区需求，需在官方工具上做可用版本、显式 Registry 管理个人工作区、私有功能尽量独立官方源码降低同步上游冲突成本；阶段 1 已形成独立 opencode-feature-workspace-registry crate、薄 host adapter、持久化文档模型与 Workspaces/Registry Story；当前问题在完成状态表述：Story 使用内存 fixture，真实 native SQLite、Web localStorage、实际 server 切换和 persists == true 路径尚未运行证据。约束：个人使用与长期维护，不追求商业化/发行平台；上游隔离优先于代码复用率；packages/desktop 不新增自动化测试；阶段 1 不接可见侧栏、不查询会话、不写服务端项目数据、不导入旧 Electron 数据；目录身份是显式平台词法归一，不做真实文件系统身份解析；本文档只决定阶段 1 如何校正文档与关口，不增加代码实现。
  > DATA_8r1c5v7k_END

## 阶段 1 设计评审：方案与推荐
- source: docs/designs/workspace-registry-v2-stage1-review.md
- note: > DATA_6j9m2b4t_START
  > Approaches：A 校正文档与验收关口（已选择，S，低风险，保留实现和模块边界，立即使用已落地的阶段 2 登记、重命名、移除恢复、排序与滚动入口补齐真实持久化证据，并在继续阶段 3 UI 前校正状态和关口）；B 重构模型与宿主存储边界（未选择）；C 提前做真实持久化垂直切片（未选择）。Recommended Approach：采用 Approach A；当前仓库已不是阶段 2 尚未实现的状态（README 记录阶段 2 实现完成/live 验收待补，阶段 3 进行中）；Add local folder、远端目录选择器、重命名、移除恢复、排序和滚动入口已接到真实侧栏；真实持久化关口应立即前移，不能写成未来阶段 2 才出现的条件。对阶段文档修改：阶段 1 状态改为“实现已落地；真实持久化验收待补，使用现有阶段 2 入口立即补齐”，任务索引同步为“实现完成，真实持久化验收待补”；阶段 2 保持“实现完成，live 验收待补”，把真实 native SQLite、Web localStorage、server 隔离及已接线行为明确为继续阶段 3 或新增 Registry UI 前立即前置关口；区分模型证据、实现检查与真实宿主证据；增加证据矩阵；把“重复移除是 no-op”和“移除清理孤立 expanded key”的冲突扩展到所有非实际移除，不让两种表述同时无条件成立。
  > DATA_6j9m2b4t_END

## 阶段 1 设计评审：证据矩阵与立即 live 关口
- source: docs/designs/workspace-registry-v2-stage1-review.md
- note: > DATA_4t7p1z9n_START
  > 证据矩阵项目：crate 构建/clippy/Web 检查 → 实现检查记录，不当作真实宿主验收；路径/登记/恢复/重命名/排序/滚动/折叠纯逻辑 → Story fixture、静态阅读，真实宿主写入未证明，立即用阶段 2 入口补齐；JSON 编码/解码/逐字段容错 → Workspaces/Registry Empty、Lifecycle、Damaged document 场景，真实重启时重查关键字段；native SQLite 写入及完全退出后恢复 → 无，Story persists() == false，继续阶段 3 前完成 native 完全退出重启基线以及重命名、移除恢复、排序、滚动检查；Web localStorage 水合及重载恢复 → 无，继续阶段 3 前完成 Web 重载/重开基线与对应操作检查；server scope 切换隔离 → storage_key 静态阅读，无真实切换证据，立即在两个真实 server scope 完成登记和操作并切换后核对不共享；真实宿主按变化写入 → 模型 changed 与 fixture 行为，立即通过阶段 2 操作核对 no-op 与真实变化写入；scrollTop 阶段 2 真实写入与恢复 → 阶段 2 已接线 scroll.rs，其验证记录只覆盖生产 Story，纳入立即关口；expanded 真实持久化与移除清理 → 纯逻辑与 Story 编码，阶段 5 首个真实折叠写入入口接入时验证，不得晚于依赖该字段的 UI 验收。立即执行的阶段 2 真实持久化关口包括：Native 全流程重启、Web 全流程恢复、Server 隔离、真实按变化写入、expanded 与孤立 key 后置入口（立即基线不要求操作当前 UI 无法产生的折叠或非可见记录移除，阶段 5 首个真实折叠写入入口接入时验证展开写入、折叠删除 key、移除清理、expanded 跨 server 隔离及孤立 key no-op）。
  > DATA_4t7p1z9n_END

## 阶段 1 设计评审：需要确认的规格冲突与开放问题
- source: docs/designs/workspace-registry-v2-stage1-review.md
- note: > DATA_1w5k8d3q_START
  > 主规格同时写了“已移除或不可登记目录的移除为 no-op”和“remove() 同时清理该目录的折叠 key”。静态阅读 features/workspace-registry/src/model.rs::remove 发现它先计算目录 key，再判断目录是否可登记和是否存在匹配记录；即使目录不可登记、无匹配记录或记录已移除，只要存在对应孤立展开 key，函数仍删除该 key 并返回 changed，经 lib.rs::remove 进入写入路径。推荐优先级：只有对一个存在的可见记录执行第一次有效移除时，才设置 removedAt、清理它自己的展开 key、报告 changed 并写入；再次移除已移除记录、传入不可登记空/纯空白/相对路径、目录没有匹配登记记录的情况必须完全 no-op，保持时间戳和所有展开 key 不变、返回未变化、不写存储；若确实需要清理孤立展开 key，应单独定义为维护修复，不能混进普通移除语义。Open Question 1 询问是否接受该优先级，若接受后续按这些情况核对当前 remove 行为并把已移除、不可登记、未知目录及存在孤立展开 key 的组合纳入验收。
  > DATA_1w5k8d3q_END

## 阶段 1 设计评审：成功标准与后续步骤
- source: docs/designs/workspace-registry-v2-stage1-review.md
- note: > DATA_7d2n6w4r_START
  > Success Criteria：阶段 1 与 2 状态不再覆盖尚未运行的真实持久化验收；阶段 1 文档包含证据矩阵，阶段 2 文档列清已接线行为的立即 live 关口；独立 feature crate、薄 adapter 和官方项目状态隔离保留，不新增官方项目模型改动；现有 build/clippy/Web 检查和 Story 记录按真实证据等级保留不被删除、不被升级成重启证明；继续阶段 3 或新增 Registry UI 前可用现有阶段 2 侧栏指出 native 全流程重启、Web 恢复、server 切换和 no-op 写入的具体观察结果；后续每个写入行为首次接入真实宿主时都有对应持久化或清理证据，包括阶段 5 的 expanded 写入入口。Next Steps：按本文同步校正 01-registry-core.md、任务索引 README.md 和 02-workspaces-navigation.md 的状态、证据矩阵与立即 live 关口；先确认所有非实际移除的 no-op 优先级（含已移除、不可登记、无匹配记录和孤立展开 key 组合），确认后再在现有 remove 边界做最小范围校对；暂缓继续扩展阶段 3 或新增 Registry 侧栏 UI，先完成四项基线；若真实宿主暴露存储或 scope 问题，只修私有 crate、adapter 和必要的最小官方接线。
  > DATA_7d2n6w4r_END

## 评审关注项（非阻塞）
- source: docs/designs/workspace-registry-v2-stage1-review.md
- note: > DATA_3s8p1x5v_START
  > Reviewer Concerns: Disposition COMPLETED, Stop PASS, no blocking findings remain. R3-1 clarity (minor): design commits to recording resolved non-removal/expanded-key semantics but does not name repository artifact for the accepted rule; remedy name exact artifact (e.g. new stage decision record per README rule 7 plus statements to update in 01-registry-core.md) and add to Next Steps/Success Criteria. R3-2 clarity (minor): Problem Statement still states document places 模型与编码已验证 and 真实持久化已完成 too close without acknowledging 01-registry-core.md already carries explicit disclaimers; remedy narrow sentence to status label and missing closure gates and acknowledge existing disclaimers.
  > DATA_3s8p1x5v_END
