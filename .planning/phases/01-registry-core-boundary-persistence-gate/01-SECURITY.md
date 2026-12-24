---
phase: "01"
slug: "registry-core-boundary-persistence-gate"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-24"
---

# Phase 01 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Story/trigger input → model | Story 触发器与宿主传入的目录字符串跨越到纯模型 `remove`；不可登记输入不得修改状态或孤立 key | 目录字符串 |
| model → host adapter write gate | 模型返回 `changed`，`lib.rs::mutate` 决定是否调用 `storage::write_json`；错误的 `changed=true` 会把 no-op 变成真实写入 | changed 标志 |
| Stage docs / baseline → future implementers | 文档与证据等级被后续阶段与合并者信任；错误升级证据会把未验证持久化行为当作已验收 | 证据等级声明 |
| Real user profile / storage → verification | 真实运行会读写应用数据；若未隔离可能污染用户现有 profile 或误把旧数据当结论 | 本机存储与 profile |
| Observed storage → recorded evidence | 观察时机（write-behind 未 flush）或伪造观察值会破坏证据可信度 | 存储观察值 |
| Real browser localStorage → recorded evidence | 写回未 flush 的读数或错误 scope key 会让恢复/隔离结论失真 | localStorage 文档 |
| Real server scope switching → storage keys | 两个 local 端点共享 `local` scope；误用会伪造隔离证据 | server scope key |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-01-01 | Tampering | `WorkspaceRegistry::remove` / `lib.rs::mutate` | high | mitigate | 先 `registrable` 早退，再 `find`/`removed_at` 早退；仅有效移除分支清理自身 `expanded` key 并返回 `true`；保留 `changed && persists` 写入门（01-01 已实现并验证） | closed |
| T-01-02 | Tampering | `WorkspaceRegistry::from_json` / `to_json` 与 `remove` 的 `expanded` map | medium | mitigate | 不新增/不削弱 JSON 容错解码；只删除有效移除分支的目标 key，孤立 key 原样保留（01-01 实现） | closed |
| T-01-03 | Tampering | Native SQLite scope keys (`state` 表 `name='opencode.global.dat'`，local/remote key) | high | mitigate | 基线文档固定 `hex(key)` 检查方式，要求记录实际 key；不改存储层与 scope 规则（01-03 完成） | closed |
| T-01-05 | Information Disclosure | 基线记录中的本机路径/存储内容、browser/localStorage 与 server scope | medium | mitigate | 使用 profile 之外的中性 scratch/登记目录；路径相对 `RUNE_DIRS_ROOT` 或脱敏；`value` 仅记录脱敏摘要；禁止个人路径、hostname、真实 session ID、凭据（01-03/01-04 文档约束） | closed |
| T-01-06 | Tampering | `01-registry-core.md` 的 JSON 容错与 `expanded` 行为描述 | medium | mitigate | 仅校正文档语义与证据等级，不改动或削弱既有容错承诺；明确 `expanded` 真实写入留给阶段 4/5 首个折叠入口（01-02 完成） | closed |
| T-01-07 | Repudiation (evidence integrity) | 阶段 1/2 文档、README、决策记录 | medium | mitigate | 区分三类证据等级且不互相升级；保留既有 build/clippy/Web/Story 记录原等级；真实持久化以待人工验收的基线记录承载（01-02 完成） | closed |
| T-01-08 | Repudiation (evidence integrity) | 基线记录与 `<human-check>` | medium | mitigate | 明确标注 `真实宿主证据`，未执行项标记待人工验收；记录脱敏后的实际 SQLite 值与路径规则（01-03 完成） | closed |
| T-01-09 | Tampering | ServerScope → `lib.rs::storage_key` → SQLite/localStorage | high | mitigate | 文档要求使用 distinct 非本地 ServerKey 并分别检查 local 裸 key 与远端 NUL 分隔 key；不改 `storage_key`/`SCOPE_SEPARATOR`（01-04 完成） | closed |
| T-01-10 | Repudiation (evidence integrity) | Web/scope 基线记录与验收结论 | medium | mitigate | 区分真实宿主证据与模型/Story/构建检查证据；未执行项如实标记；记录实际 key 与脱敏观察值（01-04 完成） | closed |
| T-01-11 | Information Disclosure | 记录中的 browser/localStorage 数据、路径与 server scope | medium | mitigate | 使用 profile 之外隔离 scratch/browser origin；`value` 仅记录脱敏摘要；远端/tailnet 主机脱敏为 `<second-server-scope>` 或 loopback 不同端口（01-04 完成） | closed |
| T-01-SC | Tampering | cargo/npm dependency installs | high | mitigate | 本阶段未新增依赖或安装包；未修改 `Cargo.toml`/`Cargo.lock` 与 package 清单 | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-24 | 11 | 11 | 0 | gsd-secure-phase (ASVS L1 grep-depth; register authored at plan time) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-24
