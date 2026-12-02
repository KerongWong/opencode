---
name: opencode-packaging
description: Use when the user asks to 打包 / build an installer / 出安装包 from this repo, or mentions packaging problems (版本号 0.0.0-<channel>-*, 包名 OpenCode Dev/Projects, GitHub 下载超时, NSIS/DMG pack 报错). Default action builds a host-native installer with the projects channel (appId ai.opencode.desktop.projects, no auto-update): Windows x64 NSIS on Windows, macOS arm64 DMG on macOS. Do NOT ask which channel or what to build unless the user explicitly asks for another channel, target, CLI-only build, or error diagnosis.
---

# Packaging opencode from source

**默认动作：用 projects 渠道（appId `ai.opencode.desktop.projects`，无自动更新）打当前宿主平台的安装包，代码取当前分支 HEAD。** 不要反问渠道/产物类型：

- Windows 宿主 → **Windows x64 NSIS 安装包**
- macOS 宿主 → **macOS arm64 DMG 安装包**
- 用户明确说 `Windows 安装包/NSIS` → Windows 流程
- 用户明确说 `macOS 安装包/DMG/dmg` → macOS 流程
- 用户明确说 `只构建 CLI` → CLI-only 流程

## 通用规则（所有平台）

1. **渠道必须在任何构建之前确定**：`OPENCODE_CHANNEL=projects` 会被编译进桌面端和 CLI，事后改环境变量无效。
2. **Bun 版本必须是 `^1.4.4`**。如果宿主 `bun --version` 太低，用下面方式让脚本和子进程都拿到正确版本：

   ```bash
   npm exec --yes --package=bun@1.4.4 -- sh -c 'cd packages/cli && bun run build -- --single --skip-install'
   ```

3. **Electron 或 electron-builder 工具链下载超时时设置镜像**：

   ```bash
   export ELECTRON_MIRROR=https://cdn.npmmirror.com/binaries/electron/
   export ELECTRON_BUILDER_BINARIES_MIRROR=https://cdn.npmmirror.com/binaries/electron-builder-binaries/
   ```

   `ELECTRON_MIRROR` 覆盖 Electron 运行时；`ELECTRON_BUILDER_BINARIES_MIRROR` 覆盖 DMG/NSIS 等工具链。macOS 上 electron-builder 缓存位于 `~/Library/Caches/electron-builder`；Windows 上位于 `%LOCALAPPDATA%\electron-builder\Cache`。失败后重试通常命中缓存。

4. **本地 CLI 目录名由桌面端映射决定**：`packages/desktop/script/utils.ts` 的 `CLI_BINARIES` 把 `windows-x64`/`darwin-x64` 映射到 `dist/cli-<os>-x64-baseline`，与 CLI 构建产出同名，**不要手工复制或改名**。名字对不上时桌面端不报错，会静默下载已发布 CLI。

5. **baseline 映射**：`windows-x64` 和 `darwin-x64` 桌面端使用 baseline CLI；`darwin-arm64` 不使用 baseline。

## Windows x64 NSIS 流程

```powershell
# 0. 渠道必须在任何构建之前确定
$env:OPENCODE_CHANNEL = "projects"
$env:ELECTRON_MIRROR = "https://cdn.npmmirror.com/binaries/electron/"

# 1. 构建 baseline CLI（此时不要设 OPENCODE_TARGET，否则会覆盖 --baseline）
cd packages/cli
bun run build -- --single --baseline --skip-install

# 2. 构建桌面应用本体
cd ..\desktop
$env:OPENCODE_TARGET = "windows-x64"
bun run build

# 3. 第一步 pack：解压版应用
bun run pack

# 4. 复制到旁路目录（必须，见"坑"1）。先删旧目录：Copy-Item 是合并，会残留上一个渠道的 exe
Remove-Item ..\..\dist\desktop-prepackaged -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item ..\..\dist\desktop\app ..\..\dist\desktop-prepackaged -Recurse -Force

# 5. 第二步 pack：NSIS 安装程序
$env:OPENCODE_DESKTOP_APP = (Resolve-Path ..\..\dist\desktop-prepackaged).Path
bun run pack
```

产物：**仓库根 `dist/desktop/opencode-desktop-win-x64.exe`**。

验证（全部应满足）：

```powershell
Test-Path dist\desktop\opencode-desktop-win-x64.exe                          # True
Test-Path dist\desktop-prepackaged\OpenCode Projects.exe                    # True：载荷 exe 与安装器同名
Test-Path dist\desktop-prepackaged\OpenCode Dev.exe                         # False：没有上个渠道残留
Test-Path dist\desktop-prepackaged\resources\app-update.yml                 # False：projects 无更新源
(Get-Item dist\desktop\opencode-desktop-win-x64.exe).VersionInfo.ProductName # OpenCode Projects
Get-Content dist\desktop-prepackaged\resources\opencode-cli.version          # 0.0.0-projects-*
```

安装前先卸载上一次的安装（安装目录下的 `Uninstall OpenCode Projects.exe`），否则旧渠道的 exe 会留在安装目录里。

## macOS arm64 DMG 流程

```bash
# 0. 渠道必须在任何构建之前确定
export OPENCODE_CHANNEL=projects
export ELECTRON_MIRROR=https://cdn.npmmirror.com/binaries/electron/
export ELECTRON_BUILDER_BINARIES_MIRROR=https://cdn.npmmirror.com/binaries/electron-builder-binaries/

# 1. 构建 CLI
cd packages/cli
bun run build -- --single --skip-install

# 2. 构建桌面应用本体
cd ../desktop
export OPENCODE_TARGET=darwin-arm64
bun run build

# 3. 打 DMG。bun run pack 在 macOS 只产 .app.tar，不走它。
rm -rf dist
bunx electron-builder --mac --arm64 --publish never --config electron-builder.config.ts -c.mac.identity=null -c.mac.target=dmg
mkdir -p ../../dist/desktop
cp dist/opencode-desktop-mac-arm64.dmg ../../dist/desktop/
```

产物：**仓库根 `dist/desktop/opencode-desktop-mac-arm64.dmg`**。

验证（全部应满足）：

```bash
set -e
test -f dist/desktop/opencode-desktop-mac-arm64.dmg
hdiutil attach -nobrowse -readonly dist/desktop/opencode-desktop-mac-arm64.dmg
app="/Volumes/OpenCode Projects/OpenCode Projects.app"
test -d "$app"
test "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" = ai.opencode.desktop.projects
test ! -e "$app/Contents/Resources/app-update.yml"   # projects 无更新源
"$app/Contents/Resources/opencode-cli" --version    # 应打印 0.0.0-projects-*
hdiutil detach "/Volumes/OpenCode Projects"
```

本地 DMG 未签名/未公证；分发给其他 Mac 时可能被 Gatekeeper 拦截。正式发布需要签名和公证。

## 坑（按踩坑频率排序）

1. **`OPENCODE_DESKTOP_APP` 不能指向 `dist/desktop` 里的目录**（Windows NSIS）：`script/pack.ts` 每次先 `rm -rf` 仓库根 `dist/desktop`，会删掉自己的输入，第二步在拷贝 `elevate.exe` 时报 `ENOENT`。必须先复制到旁路目录（如 `dist/desktop-prepackaged`），且复制前先删掉该目录：`Copy-Item -Recurse -Force` 是合并而非替换，会留下上一个渠道的 exe。
2. **渠道不是最后一步才生效**：桌面端见 `electron.vite.config.ts`（替换 `import.meta.env.OPENCODE_CHANNEL`）→ `src/main/constants.ts` 的 `CHANNEL`/`APP_ID`，决定 app 名、userData 目录和单实例标识；CLI 见 `packages/cli/script/build.ts` 与 `packages/script/src/index.ts`，决定版本号、`opencode-<channel>.db`、service 文件名和端口。未设置时桌面端默认 `dev`、CLI 回退到 git 分支名。只在最后一步设 `projects` 会打出“载荷是 `OpenCode Dev`、安装器是 `OpenCode Projects`”的包。
3. **CLI 目标必须和桌面端一致**：`CLI_BINARIES` 把 `windows-x64`/`darwin-x64` 映射到 baseline 包，CLI 构建要用 `--baseline`（或 `OPENCODE_TARGET=<target>-baseline`），桌面构建时 `OPENCODE_TARGET` 用不带 `-baseline` 的目标名。名字对不上时桌面端静默下载已发布 CLI，等于白打。
4. **macOS `bun run pack` 不产 DMG**：`packages/desktop/script/pack.ts` 的 macOS 分支固定 `--dir`，只生成未签名 `.app.tar`。要打 DMG 必须直接调用 `electron-builder`，或先扩展 `pack.ts`。
5. **GitHub 下载超时（electron zip 或 dmg/NSIS 工具链卡 100% 十分钟）**：Electron 运行时设 `ELECTRON_MIRROR=https://cdn.npmmirror.com/binaries/electron/`；DMG/NSIS 等 electron-builder 工具链设 `ELECTRON_BUILDER_BINARIES_MIRROR=https://cdn.npmmirror.com/binaries/electron-builder-binaries/`。
6. **首次打包缺 Electron 运行时**：`node node_modules/electron/install.js`（在 `packages/desktop/node_modules/electron` 下）。
7. **本地包未正式签名**：Windows SmartScreen 报“未知发布者”，点“仍要运行”；macOS 分发 DMG 需要签名/公证，否则 Gatekeeper 可能拦截。
8. **macOS x64 是特殊目标**：CLI 用 `OPENCODE_TARGET=darwin-x64-baseline` 构建（产出 `dist/cli-darwin-x64-baseline`，不用改名），桌面构建和打包用 `OPENCODE_TARGET=darwin-x64`；在 Apple Silicon 上执行 x64 CLI 校验还需要 Rosetta。

## 版本号与包名规则（解释现象用）

- 版本来自 `packages/script/src/index.ts`：`OPENCODE_VERSION` 未设时，非 latest 渠道一律 `0.0.0-<channel|git分支名>-<序号>`。分支构建永远不会显示 2.3.x，是预期行为，不要“修”。
- productName/appId 由渠道决定：dev→OpenCode Dev、beta→OpenCode Beta、prod→OpenCode、projects→OpenCode Projects、test→OpenCode Test。只通过 `OPENCODE_CHANNEL` 切换，不改 `electron-builder.config.ts`。

## 变体（仅当用户明确要求）

- **其他渠道**：把 `projects` 换成 dev/beta/prod/test（prod 要求 CLI 已先构建，否则报错）。渠道必须在构建前改，不能用最后一步的环境变量覆盖。
- **macOS x64 DMG**：CLI 用 `OPENCODE_TARGET=darwin-x64-baseline bun run build -- --single --skip-install`；桌面构建用 `OPENCODE_TARGET=darwin-x64`，打包时用 `--x64`（`pack.ts` 按目标自动选择），产物为 `opencode-desktop-mac-x64.dmg`。
- **只构建 CLI**：只跑 CLI 构建步骤，产物在 `packages/cli/dist/cli-*/bin/`。
- **排错**：用户贴报错时按上面 8 个坑对照排查。

完整背景见 `docs/packaging.md`。
