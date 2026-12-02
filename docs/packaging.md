# 从源码打包 opencode（桌面端）

本文记录从这个仓库构建可分发产物的完整流程：独立 CLI、CLI 压缩包/npm 产物、Windows 桌面 NSIS 安装包、macOS DMG 安装包，以及版本号和包名（productName / appId）的决定规则。配套的 skill 见 `.opencode/skills/opencode-packaging/SKILL.md`。

## 一、版本号是怎么来的

版本由 `packages/script/src/index.ts` 的 `Script.version` 决定：

- 设置了环境变量 `OPENCODE_VERSION` → 直接使用它（此时 channel 视为 `latest`）。
- 否则，channel 取 `OPENCODE_CHANNEL` 环境变量；没有则取 **git 分支名**（如 `workspace-registry`）。
- 非 `latest` channel 的版本号一律是 `0.0.0-<channel>-<序号/时间戳>`，例如本次构建：

  ```
  opencode v0.0.0-workspace-registry-202611190614
  ```

分支上的开发构建**永远不会**显示成 `2.3.x`（那是发布版才用的版本），这是预期行为，不要手动改版本号去"修复"它。

## 二、包名 / appId：由渠道（channel）决定

桌面端的身份不是写死的，由打包时的渠道映射（`packages/desktop/electron-builder.config.ts` 的 `APP_IDS` / `getConfig()`）：

| channel | productName | appId | 自动更新源 |
|---|---|---|---|
| `dev` | OpenCode Dev | `ai.opencode.desktop.dev` | 有（opencode.ai dev） |
| `beta` | OpenCode Beta | `ai.opencode.desktop.beta` | 有 |
| `prod` | OpenCode | `ai.opencode.desktop` | 有（latest） |
| `projects` | OpenCode Projects | `ai.opencode.desktop.projects` | **无** |
| `test` | OpenCode Test | `ai.opencode.desktop.test` | 无 |

渠道优先级：`OPENCODE_CHANNEL` 环境变量 > `packages/desktop/.env`。要指定某个 appId，设置对应 channel 即可，不要改 electron-builder 配置。

> 注意：`dev` 渠道自带官方 dev 更新源，装好后可能被 opencode.ai 的 dev 构建自动覆盖。想长期用本地这版，用 `projects`（无更新源、独立身份、与正式版共存）。

## 三、构建 CLI（桌面端的前提）

在 `packages/cli` 下：

```powershell
# Windows x64 / macOS x64（桌面端必须 baseline 目标）
bun run build -- --single --baseline --skip-install

# macOS arm64
bun run build -- --single --skip-install
```

- `--single`：只构建当前平台（例如 darwin/arm64 或 win32/x64）。
- `--baseline`：**x64 桌面端必需**。`packages/desktop/script/utils.ts` 的 `CLI_BINARIES` 把 `windows-x64` 和 `darwin-x64` 映射到 baseline 包；只构建普通版会被桌面端忽略，回退去下载已发布的 CLI（等于白打）。
- `--skip-install`：跳过跨平台原生依赖安装；当前平台的原生包（node-pty、parcel/watcher、opencode-pty、fff、ffi-rs）确认在 `node_modules` 里即可。

产物：`packages/cli/dist/cli-*/bin/opencode(.exe)`，旁边 `package.json` 的 `version` 就是可执行文件 `--version` 打印的内容。

**注意**：桌面端按 `packages/desktop/script/utils.ts` 的 `CLI_BINARIES` 找本地 CLI 目录（如 `windows-x64`/`darwin-x64` → `dist/cli-<os>-x64-baseline`），与 CLI 构建产出同名，**不需要复制或改名**。关键是目标要对上：桌面构建时 `OPENCODE_TARGET` 用不带 `-baseline` 的目标名（`windows-x64` / `darwin-x64`）；CLI 构建时要么不设它并加 `--baseline`，要么设成 `<target>-baseline`。设成不带 baseline 的目标名会覆盖 `--baseline`，产出非 baseline 目录，桌面端找不到就静默下载已发布 CLI。

## 四、桌面端安装包（两步走）

在 `packages/desktop` 下：

```powershell
# 0. 渠道必须在任何构建之前确定；首次构建需要 Electron 运行时（postinstall 被跳过的话）
$env:OPENCODE_CHANNEL = "projects"     # 选渠道 = 选 appId/包名
node node_modules\electron\install.js

# 1. 构建 baseline CLI（此时不要设 OPENCODE_TARGET，否则会覆盖 --baseline）
cd ..\cli
bun run build -- --single --baseline --skip-install

# 2. 构建应用本体（electron-vite + 把 CLI 拷入 resources/）
cd ..\desktop
$env:OPENCODE_TARGET = "windows-x64"
bun run build

# 3. 第一步 pack：产出解压版应用
bun run pack                          # -> 仓库根 dist/desktop/app（electron-builder --dir）

# 4. 复制到旁路目录（关键！见下面的坑）
Remove-Item ..\..\dist\desktop-prepackaged -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item ..\..\dist\desktop\app ..\..\dist\desktop-prepackaged -Recurse -Force

# 5. 第二步 pack：NSIS 安装程序
$env:OPENCODE_DESKTOP_APP = "D:\01-project\02-opensource\opencode\dist\desktop-prepackaged"
bun run pack                          # -> 仓库根 dist/desktop/opencode-desktop-win-x64.exe
```

### 必须知道的坑

1. **`OPENCODE_DESKTOP_APP` 不能指向 `dist/desktop` 里的目录**。`script/pack.ts` 每次运行先 `rm -rf` 仓库根的 `dist/desktop` 和 `packages/desktop/dist`。直接拿 `dist\desktop\app` 当预打包目录，第二步会先把它删掉，然后在拷贝 `elevate.exe` 时报 `ENOENT`。所以要先复制到 `dist/desktop-prepackaged` 这类旁路位置。
2. **GitHub 下载超时**。electron-builder 默认从 GitHub 下载 electron zip（约 158 MB）以及 DMG/NSIS 工具链，国内网络可能卡在 100% 直到 10 分钟超时。改用 npmmirror 镜像：
   ```powershell
   $env:ELECTRON_MIRROR = "https://cdn.npmmirror.com/binaries/electron/"
   $env:ELECTRON_BUILDER_BINARIES_MIRROR = "https://cdn.npmmirror.com/binaries/electron-builder-binaries/"
   ```
   `@electron/get` 读取 `ELECTRON_MIRROR`；electron-builder 的 DMG/NSIS 工具链读取 `ELECTRON_BUILDER_BINARIES_MIRROR`。
3. **electron-builder 缓存**。所有下载的工具链在 `%LOCALAPPDATA%\electron-builder\Cache`（electron zip、NSIS、winCodeSign、7zip）。失败后重试通常直接命中缓存，不用重下。
4. **签名**。本地打出来的包是自签名，Windows SmartScreen 会提示"未知发布者"，点"仍要运行"。发布 CI 才会做正式签名。
5. **`bun run` 自动加载 `.env`**。在 `packages/desktop` 下跑 pack 会读到 `packages/desktop/.env`；里面若设了 `OPENCODE_CHANNEL=dev`，你不显式覆盖就会打成 dev 渠道（OpenCode Dev + dev 更新源）。

## 五、验证产物

```powershell
# 安装程序存在且产品名正确
(Get-Item dist\desktop\opencode-desktop-win-x64.exe).VersionInfo.ProductName   # -> OpenCode Projects

# 无更新源的渠道不应有 app-update.yml
Test-Path dist\desktop-prepackaged\resources\app-update.yml                   # -> False

# 内置 CLI 版本（桌面构建时本来就会校验二者一致）
packages\desktop\resources\opencode-cli.exe --version
```

## 六、产物位置与清理

| 产物 | 位置 |
|---|---|
| Windows 安装包（NSIS） | `dist/desktop/opencode-desktop-win-x64.exe` |
| macOS 安装包（DMG） | `dist/desktop/opencode-desktop-mac-*.dmg` |
| 解压版桌面应用 | `dist/desktop/app` 或 `packages/desktop/dist/{win-unpacked,mac-*,mac-*.app}` |
| 独立 CLI 可执行文件 | `packages/cli/dist/cli-*/bin/opencode(.exe)` |
| CLI zip 包 | `dist/archives/opencode-*-*.zip` |

以上构建输出全部被 gitignore。临时目录（`dist/desktop-prepackaged`、`packages/desktop/dist`、`packages/desktop/out`）确认安装包没问题后可以删。

## 七、macOS DMG 安装包

`script/pack.ts` 的 macOS 分支固定走 `electron-builder --dir`，只产未签名的 `.app.tar`；要打 DMG，需要在桌面端构建完成后直接调用 `electron-builder`。

以 Apple Silicon 宿主上的 `projects` 渠道为例：

```bash
export OPENCODE_CHANNEL=projects
export ELECTRON_MIRROR="https://cdn.npmmirror.com/binaries/electron/"
export ELECTRON_BUILDER_BINARIES_MIRROR="https://cdn.npmmirror.com/binaries/electron-builder-binaries/"

cd packages/cli
bun run build -- --single --skip-install

cd ../desktop
export OPENCODE_TARGET=darwin-arm64
bun run build
rm -rf dist
bunx electron-builder --mac --arm64 --publish never --config electron-builder.config.ts -c.mac.identity=null -c.mac.target=dmg
mkdir -p ../../dist/desktop
cp dist/opencode-desktop-mac-arm64.dmg ../../dist/desktop/
```

验证 DMG 渠道和更新源：

```bash
hdiutil attach -nobrowse -readonly dist/desktop/opencode-desktop-mac-arm64.dmg
app="/Volumes/OpenCode Projects/OpenCode Projects.app"
plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist"   # ai.opencode.desktop.projects
test ! -e "$app/Contents/Resources/app-update.yml"                  # projects 无更新源
"$app/Contents/Resources/opencode-cli" --version                   # 0.0.0-projects-*
hdiutil detach "/Volumes/OpenCode Projects"
```

本地 DMG 未签名/未公证；分发给其他 Mac 时可能被 Gatekeeper 拦截。正式发布需要签名和公证。

macOS x64 变体使用 baseline CLI：CLI 构建设 `OPENCODE_TARGET=darwin-x64-baseline`（产出 `dist/cli-darwin-x64-baseline`，不需要改名），桌面构建设 `OPENCODE_TARGET=darwin-x64`；`pack.ts` 会按目标自动用 `--x64`，手动调 electron-builder 时显式加 `--x64`。产物为 `opencode-desktop-mac-x64.dmg`。在 Apple Silicon 上执行 x64 CLI 校验需要 Rosetta。

## 八、Linux 桌面包

`script/pack.ts` 按平台产出 AppImage/deb/rpm。流程与 Windows 类似，只是第二步（NSIS）是 Windows 独有。
