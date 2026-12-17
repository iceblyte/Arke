<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Arke 标志"></p>

<h1 align="center">Arke</h1>

<p align="center"><b>永远不卡的 Windows 文件管理器。</b><br>
GPU 渲染，用 Rust 写成，只有一个小小的 exe。</p>

<p align="center">
  <a href="https://github.com/iceblyte/portable-releases/releases/tag/arke-v0.13.2"><img src="https://img.shields.io/badge/version-0.13.2-c2410c" alt="Fork 便携版发布"></a>
  <a href="https://github.com/iceblyte/Arke/stargazers"><img src="https://img.shields.io/github/stars/iceblyte/Arke?style=flat&label=stars&color=c2410c" alt="GitHub 星标数"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 和 11">
  <a href="#linux-预览版"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux 测试版"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/358399"><picture><source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/358399/daily?language=Rust&theme=dark"><img src="https://trendshift.io/api/badge/trendshift/repositories/358399/daily?language=Rust" width="250" height="55" alt="Trendshift：Rust 项目日榜第 1"></picture></a>
  <a href="https://upstar.dev/r/Koimsurai/Arke"><picture><source media="(prefers-color-scheme: dark)" srcset="https://upstar.dev/badge/Koimsurai/Arke/award/windows-dark.svg"><img src="https://upstar.dev/badge/Koimsurai/Arke/award/windows.svg" width="250" height="55" alt="Upstar：Windows 类别上升最快周榜第 1"></picture></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>简体中文</b> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Arke 显示一个文件夹，带预览窗格和右键菜单">
</picture>

<div align="center">

### 下载

| | Windows x64 |
| --- | --- |
| **便携版** | [arke-v0.13.2-windows-x64.zip](https://github.com/iceblyte/portable-releases/releases/download/arke-v0.13.2/arke-v0.13.2-windows-x64.zip) |
| **源码** | [arke-v0.13.2-source.zip](https://github.com/iceblyte/portable-releases/releases/download/arke-v0.13.2/arke-v0.13.2-source.zip) |

本分支只发布 Windows x64 绿色便携版（不提供安装版和 ARM64 构建）。

[Fork 发布](https://github.com/iceblyte/portable-releases/releases/tag/arke-v0.13.2) · [溯源信息](https://github.com/iceblyte/portable-releases/blob/main/apps/arke/PROVENANCE.md) · [Scoop](#安装) · [Linux 预览版（上游）](#linux-预览版)

</div>

> [!IMPORTANT]
> 本仓库是 [Koimsurai/Arke](https://github.com/Koimsurai/Arke) 的 fork，维护于 [iceblyte/Arke](https://github.com/iceblyte/Arke)。便携版产物、SHA-256 校验值、溯源信息和 AGPL-3.0 对应源码归档存放在 [iceblyte/portable-releases](https://github.com/iceblyte/portable-releases)；Scoop 清单位于 [iceblyte/scoop-bucket](https://github.com/iceblyte/scoop-bucket)。Arke 第一次启动时不会要求管理员权限。

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.2 秒</h3>两万个文件进回收站<br><sub>文件资源管理器：47 秒</sub></td>
    <td align="center" width="25%"><h3>0.7 秒</h3>打开十万个文件的文件夹<br><sub>文件资源管理器：2–3 秒</sub></td>
    <td align="center" width="25%"><h3>10 秒</h3>建好 400 万个文件的索引<br><sub>Everything：21 秒</sub></td>
    <td align="center" width="25%"><h3>0</h3>没有遥测、账号<br>和广告<br><sub>免费、开源</sub></td>
  </tr>
</table>

## 为什么用 Arke

- **不会卡住。** 列目录、排序、缩略图、搜索和文件操作全都不在界面线程上运行。离线的网络共享、十万个文件的文件夹，都不会让你滚动、打字或切换标签页时停住。
- **什么都找得到，而且马上。** Arke 为本地磁盘维护一份文件名索引，打开时就是最新的。
- **同时开很多文件夹也顺手。** 标签页放在竖排侧边栏里，可以存成工作区；两个窗格能同步浏览，或比较两边的内容。
- **不乱动你的系统。** 你没要求就不会更改 Windows（[会改动什么、怎么还原](docs/system-changes.md)，英文）。其他程序的 Shell 扩展在独立进程里运行，出问题的扩展不会让 Arke 崩溃。

如果 Arke 对你有帮助，在 GitHub 点个 ⭐，能让更多人找到它。

## 功能

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="把工具栏的删除按钮拖进布局编辑器的垃圾桶"></picture><br><b>布局编辑器</b><br>直接在窗口上拖动工具栏的按钮和侧边栏的区块，用不到的可以隐藏。</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="滚动浏览照片视图，旁边标出月份和年份"></picture><br><b>照片视图</b><br>照片按原本的长宽比排列，不裁切，旁边标出月份和年份。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="分成左右两个窗格的标签页，左边详细信息、右边图标"></picture><br><b>拆分视图</b><br>一个标签页里放两个窗格，同步浏览或比较两边的内容。</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="快速预览 Markdown 文件"></picture><br><b>快速预览</b><br>按空格键就能查看图片、相机 RAW 文件、PDF、Office、Markdown、代码、压缩包、视频和音频。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Arke 的右键菜单"></picture><br><b>快速的右键菜单</b><br>Arke 自己的菜单；完整的 Windows 菜单也只差一次点击。</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="浅色与深色的主题和强调色设置"></picture><br><b>自己的配色</b><br>浅色、深色、深灰三种主题，可以换强调色、背景色调或背景图片。</td>
  </tr>
</table>

- **搜索**：边打边找，范围可以是文件夹或整台电脑，能按类型、大小、日期筛选，也能搜索文件内容（[搜索语法](docs/search.md)，英文）。
- **视图**：详细信息、列表、图标、分栏和照片；每个文件夹会记住自己的视图、排序、分组和列。
- **文件操作**：每个任务都能单独暂停，能撤销和重做；批量重命名；用暂存架收集文件。
- **位置**：网络共享离线时马上告诉你，大量小文件会同时传输；也支持 OneDrive 状态、手机、SFTP 和 WebDAV（实验性），以及 zip、7z、tar、RAR 压缩包。
- **Windows 集成**：可以选择让文件夹改用 Arke 打开；启动器和脚本也能跟它交互（[集成说明](docs/integration.md)，英文）。
- **键盘与屏幕阅读器**：所有操作都能用键盘完成，快捷键都能更改（[键盘指南](docs/keyboard.md)，英文）；支持屏幕阅读器，已用 NVDA 检查过。

[完整功能](docs/features.md)（英文）· [更新日志](CHANGELOG.zh-CN.md)

## 性能

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke 打开十万个文件的文件夹，同时滚动、重新排序、筛选；接着连接离线的服务器，一秒内就给出提示，浏览则照常进行（真实速度）"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/search-compare.gif" alt="在文件资源管理器、Files、Arke 中搜索整个 C 盘里的一个文件（3 倍速，计时器是真实秒数）"><br>在文件资源管理器、Files 和 Arke 中查找 C 盘里的一个文件</td>
    <td width="50%" valign="top"><img src=".github/assets/delete-compare.gif" alt="把同一个 2 万个文件（2.48 GB）的文件夹删除到回收站：Arke 0.2 秒，文件资源管理器 47.3 秒，最后再从回收站还原（5 倍速，计时器是真实秒数）"><br>用 Arke 和文件资源管理器把两万个文件删除到回收站</td>
  </tr>
</table>

| | Arke | 对照 |
| --- | --- | --- |
| 从零建好全盘索引（约 400 万个文件） | 约 10 秒，建完后约占 130 MB 内存 | Everything 1.4.1：21 秒，约 400 MB |
| 在整个 C 盘找一个文件 | 边打字边出结果 | Files 4.3：约 26 秒 · 文件资源管理器：30 秒后仍没有结果* |
| 打开一个有 10 万个文件的文件夹 | 约 0.7 秒，128 MB | File Pilot 0.8.5：1.0–1.4 秒，563 MB · 文件资源管理器：2–3 秒 |
| 把 2 万个文件（2.48 GB）删除到回收站 | 0.2 秒 | 文件资源管理器：47.3 秒 |

\* 文件放在 Windows Search 没有建立索引的位置；在有索引的文件夹里，文件资源管理器会快很多。
[测量方式](docs/benchmarks.md)（英文）

## 安装

本分支提供 Windows x64 绿色便携版压缩包。解压 `arke-v0.13.2-windows-x64.zip` 后直接运行 `arke.exe`，无需安装程序，也不需要管理员权限。

- **绿色便携版**：压缩包可放在任意文件夹。`arke.exe` 旁的 `portable` 标记会让设置、日志、搜索索引、缓存、临时文件和下载的更新都留在 exe 同级的 `data\` 目录内，删除文件夹即卸载并清除数据。便携模式不会写入开始菜单快捷方式、文件夹接管、搜索服务、跳转列表、Windows 凭据管理器或注册表 Run 项，SFTP/WebDAV 的“记住密码”也会关闭。开机自启可在设置中开启，通过 Startup 文件夹中的 `Arke.lnk` 快捷方式实现，不写注册表。设置 › 通用 › 临时文件可以清理 `data\temp`。内置更新会向 `iceblyte/portable-releases` 查找新的 `arke-v<版本>` 归档，校验 `SHA256SUMS.txt` 后在重启时替换 `arke.exe` 并保留 `data`。
- **Scoop**：安装后会在 `Scoop Apps` 中创建开始菜单快捷方式，数据存放在 Scoop 的 persist 目录（`%USERPROFILE%\scoop\persist\arke\data`）：

```bash
scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket
scoop install iceblyte/arke
```

使用 `scoop update arke` 更新。内置检查更新识别到 Scoop 安装后只提示执行该命令。exe 没有 Windows 代码签名，第一次运行时 SmartScreen 可能会让你确认；请用 `SHA256SUMS.txt` 核对下载文件，或从源码自行构建。

### Linux 预览版

本分支只发布 Windows x64 构建。上游 Linux 预览版请见 [Koimsurai/Arke](https://github.com/Koimsurai/Arke/issues/65)。

## 常见问题

<details>
<summary><b>AGPL 对我有影响吗？我只是在家里或公司里用。</b></summary>

没有。许可证只在你分发修改过的 Arke（或通过网络提供它）时才有义务；单纯使用，包括在公司内部使用，都没有任何义务。

</details>

<details>
<summary><b>它会改动我的系统吗？怎么移除？</b></summary>

你不要求就不会。便携模式下 Arke 只写入自身 `data` 文件夹；可选的开机自启设置只会在 Startup 文件夹增加一个 `Arke.lnk` 快捷方式，不写注册表。便携模式下文件夹接管、搜索服务和开始菜单快捷方式保持关闭。[What Arke changes on your system](docs/system-changes.md)（英文）列出了每个文件和设置。移除便携版时关闭开机自启并删除文件夹即可；Scoop 安装版请使用 `scoop uninstall iceblyte/arke`。

</details>

<details>
<summary><b>为什么 SmartScreen 或杀毒软件会警告？</b></summary>

本分支的便携版 exe 没有 Windows 代码签名，新的未签名 exe 在 SmartScreen 那里没有信誉。每个发布版本都提供 `SHA256SUMS.txt` 和对应源码归档；可以核对下载 zip 的 SHA-256，或从源代码自行构建。

有些杀毒软件会拦截每个新版本，直到你允许为止。如果更新后新版本被拦截，Arke 会换回你原来的版本并告诉你；允许 `arke.exe` 后再更新一次即可。

</details>

<details>
<summary><b>会有 Linux 或 macOS 版吗？</b></summary>

Linux 已经有[预览版](#linux-预览版)。macOS 版会晚一些：第一轮研究确认 Arke 能在 Mac 上运行，但还没有时间表（[目前进展](https://github.com/Koimsurai/Arke/discussions/1314)）。

</details>

## Arke 不会做的事

这些需求经常被提出，答案也已经确定；[原因和替代做法](docs/what-arke-wont-do.md)（英文）。

- **在 Arke 里运行的插件。** 其他程序通过[集成 API](docs/integration.md)（英文）与它配合。
- **默认把代码放进其他程序。** 替换它们的“打开”和“保存”对话框就得这么做，[目前的情况看这里](https://github.com/Koimsurai/Arke/discussions/1288)。
- **自己以管理员身份运行。** 只有需要权限的那项操作才会询问。
- **为单个程序做专门支持。**
- **换成 Windows 原生的右键菜单。** 其他程序的项目在 Arke 的菜单里也有，想全部放在第一层，打开 设置 › 右键菜单 ›“直接在菜单中显示‘更多选项’的项目”。
- **你没要求的网络连接**，或遥测。
- **网页浏览器**。
- **每个偏好都有设置**，或**任何让 Arke 变慢的东西**。
- **Pull request**，大约到 1.0 才会开放。

## 反馈

**设置 › 关于与更新 › 反馈问题** 会填好版本信息、主要设置和最近的日志，账户、计算机、服务器和文件名都会先去掉。另外也会附上 Arke 的安装方式（文件夹名称去掉）和内存用量、Windows 安全中心列出的杀毒软件及是否开启、杀毒的文件系统筛选器，以及每个磁盘的类型、文件系统、是否为 Dev Drive、BitLocker 是否锁定和剩余空间（卷标去掉）。发送前会先看到完整内容。如果 Arke 打不开，便携版的日志在 `arke.exe` 旁的 `data\arke.log`，Scoop 安装版在 `persist\arke\data\arke.log`（其他安装方式在 `%LOCALAPPDATA%\Arke\arke.log`）。想法和翻译用词的指正也欢迎提交 [issue](https://github.com/iceblyte/Arke/issues)。

## 支持 Arke

Arke 免费、开源，没有付费版，所有功能每个人都能用。如果想表达感谢，可以通过[爱发电](https://afdian.com/a/koimsurai)（微信支付、支付宝）或 [Ko-fi](https://ko-fi.com/koimsurai) 支持。收到的钱只会花在开发用的 AI 工具和测试用的机器上。赞助不会解锁任何东西，不赞助也完全没关系。

## 从源代码编译

需要 Windows 10 或 11、MSVC 生成工具和 rustup。

```bash
cargo arke                             # 运行
cargo nextest run --workspace          # 测试
powershell -File deploy/package-windows-portable.ps1  # 生成 Windows x64 便携版 zip 和源码归档
```

便携版 zip 的版本号来自 `Cargo.toml` 的 `[workspace.package].version`。开发约定和发版流程见 [CONTRIBUTING.md](CONTRIBUTING.md)，代码结构见 [docs/architecture.md](docs/architecture.md)（均为英文）。

## 代码签名政策

本分支发布的便携版构建没有 Windows 代码签名。请用发布中的 `SHA256SUMS.txt` 核对下载文件，或从源码自行构建；上游项目的签名政策请见 [Koimsurai/Arke](https://github.com/Koimsurai/Arke)。

## 隐私

Arke 不会收集或发送任何关于你或你的文件的数据。它只会在这些时候联网：到 GitHub 检查新版本（可以关闭）、下载新版，以及连接到你自己打开的网络位置（[详细说明](docs/system-changes.md#network-access)，英文）。本分支便携版会检查 `iceblyte/portable-releases`，Scoop 安装版通过 `scoop update arke` 更新。

## 致谢

Arke 基于 Zed 编辑器的界面框架 [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui)。搜索语法参考了 [Everything](https://www.voidtools.com/)，外观深受 [Files](https://files.community/) 影响，标签页侧边栏则致敬了 Arc 浏览器。感谢 [LINUX DO](https://linux.do) 社区。

Arke 是播客 [Windows Weekly 第 1013 期](https://twit.tv/shows/windows-weekly/episodes/1013)的推荐应用，登上了[阮一峰《科技爱好者周刊》第 420 期](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)，[Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement)、[Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/)、[Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/)、日本的[窗之杜](https://forest.watch.impress.co.jp/docs/review/2163895.html)、德国的 [WinFuture](https://winfuture.de/news,163197.html) 和法国的 [IT-Connect](https://www.it-connect.fr/arke-alternative-explorateur-fichiers-windows/) 也介绍过它。Arke 还收录在 [awesome-rust](https://github.com/rust-unofficial/awesome-rust)、[awesome-gpui](https://github.com/zed-industries/awesome-gpui) 和 [AlternativeTo](https://alternativeto.net/software/arke/about/)。

## 名字的由来

在希腊神话里，Arke（读作 AR-kee）是彩虹女神、众神信使 Iris 的双胞胎姐妹。我一开始想叫它 Iris：快、漂亮，总是把东西从一个地方带到另一个地方。但 Iris 大家都认识了。Arke 原本也有闪着虹光的翅膀，后来她站到了泰坦那一边，翅膀被宙斯收走。也有人说，她就是姐妹身旁那道比较淡的第二道彩虹，下次看到双彩虹，不妨找找她。这个名字也是在向 Arc 浏览器致敬。

## Star 趋势

<a href="https://www.star-history.com/#Koimsurai/Arke&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date" alt="Arke 的 GitHub star 数变化">
  </picture>
</a>

## 许可证

[AGPL-3.0](LICENSE)。第三方声明见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)，依赖项的许可证文本见 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)。

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
