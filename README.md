# KOTOR 1 / KOTOR 2 现代化改造（2026-12-21）

工作区：`<WORKSPACE>\agentworkplace3\kotor-modernize`　协议：循环协议 v3.7（G0 调研→S1 候选→S3 实施→S4 验证→G1 记录）

## 结论

Steam 上原先只下载/暂存、未完成安装的 KOTOR1（appid 32370）与 KOTOR2（appid 208580）已补装完成（StateFlags=4）。已按 KOTOR Community Portal 2025-11 Rev12 推荐构建的高价值核心，为两款游戏部署现代化修复与 3440×1440 宽屏/HD UI/HD 角色贴图，并做了启动验证与完整备份。

- KOTOR1：`J:\SteamLibrary\steamapps\common\swkotor`（3.44 GB，Override 1393 文件）
- KOTOR2：`J:\SteamLibrary\steamapps\common\Knights of the Old Republic II`（4.58 GB，Override 2098 文件）
- 桌面快捷方式：`<HOME>\Desktop\KOTOR1 现代化版.lnk`（直接启动 exe）、`<HOME>\Desktop\KOTOR2 现代化版.lnk`（经 Steam 启动）

## 启动方式（重要）

- **KOTOR1 必须直接运行 `swkotor.exe`**（用桌面快捷方式或 `J:\SteamLibrary\steamapps\common\swkotor\swkotor.exe`），不要从 Steam 启动/校验文件：Steam 版原 exe 已被替换为 DeadlyStream 1.03 可编辑 exe 并施加了宽屏/HR 菜单补丁，Steam 校验会把它覆盖回去。
- **KOTOR2 必须通过 Steam 启动**（桌面快捷方式 = `steam.exe -applaunch 208580`）：保留 Steam DRM，直接运行 exe 会弹 “This game needs Steam”。当前 shell 是管理员权限，直接运行时 Steam IPC 校验失败；普通用户双击同样建议走 Steam。
- 显示器 3440×1440 @59Hz，Windows 缩放 100%（96 DPI）。若改缩放，KOTOR 老界面会错位。
- 首次进入若读档崩溃：在游戏 Advanced Graphics 里关闭 Frame Buffer Effects / Soft Shadows 再进，进入后按需重新打开（老引擎常见问题，非安装错误）。

## KOTOR1 已安装内容

| 模块 | 版本/来源 | 作用 | 安装方式/证据 |
|---|---|---|---|
| KOTOR Dialogue Fixes | 5.5 / DeadlyStream 1313（`KOTOR_Dialogue_Fixes.7z` sha256 20d58b1b…） | 修正对话拼写/语气（PC Response Moderation 版 `dialog.tlk`） | 覆盖 `dialog.tlk`（原版在备份中） |
| KOTOR Community Patch (K1CP) | 1.10.0 + 1.10.1 Starmap Hotfix / DeadlyStream 1258 | 社区大型 bug 修复合集（10293 个补丁块，0 error 0 warning） | `tools\HoloPatcher\HoloPatcher.exe` 无头安装；日志 `logs\holopatcher_k1cp.out.txt`；热修 `plc_starmap.mdl/mdx` 放 Override |
| KOTOR 1 宽屏（UnWIS 风格二进制补丁） | DeadlyStream 1320 可编辑 `swkotor.exe`（1.03，sha 761f9466…）+ `apply_k1_widescreen.py` | 解锁 3440×1440（Base resolution / Interface layout 1024 / Movies edit 1-2，全部命中原始签名） | 日志 `logs\k1_widescreen_patch.json`；exe 补丁前 sha 761f9466… → 补丁后 10a210ef… |
| HR Menus | DeadlyStream 1159 | 3440×1440（21:9）菜单/HUD 缩放 + exe 补丁 | 21-by-9\gui.3440x1440\* → Override；`hires_patcher.exe 3440 1440 no swkotor.exe` 成功（日志 `logs\k1_hires_patcher.out.txt`），最终 exe sha256 `dda60cd053fa7836c03d724166ee00cca8a045f6cf8d90b94b9d558d1b74883a` |
| HD UI Menu Pack | DeadlyStream 1226 | 高分辨率菜单 UI 素材 | `Override\*` |
| Main Menu Widescreen Fix | DeadlyStream 1173 v1.2 | 宽屏主菜单 | `For Override\*` → Override |
| Widescreen Fade Fix | DeadlyStream 1792 | 修复宽屏淡入淡出不同步 | `3440x1440\fade.gui` → Override |
| Redrob Upscale+ Character Textures & Model Fixes | v0.52 2x tpc / DeadlyStream 2659 | HD 角色贴图与模型修正（775 文件） | 按官方 cleanlist 删除 Mandatory `P_BastilaH04.tpc` 及 K1CP 冲突的 `L_Alien02/05.mdl/mdx` 后复制到 Override |
| `swkotor.ini` | 已改 | `[Graphics Options]` Width=3440 Height=1440 V-Sync=1 FullScreen=1 | 备份 `swkotor.ini.bak-mounted` |

未装：4GB Patcher（可选；Steam 版需在宽屏补丁后另行处理，本轮未加）、Cutscenes Rescaled 15GB（可选，网络/体积大）、其余 Full Build 长尾 180 项（多数需 Nexus 等账号）。

## KOTOR2 已安装内容

| 模块 | 版本/来源 | 作用 | 安装方式/证据 |
|---|---|---|---|
| 3C-FD Patcher 补丁集 | 4.1.2 / github J0-o/3C-FD-Patcher | Aspyr 补丁修复：Fog Fix、Reflections Fix、4GB Patch、Subtle Color Shift、Music Volume During Dialogue Fix（未启用实验性 Borderless） | `patcher.ps1` 对 `swkotor2.exe` 依次应用 4 个 json，共 9 块全部成功；原始 sha 6a522e71… → 最终 sha256 `4ab72fc1ab082f427e008cda32fc5602d27b4e12fef48c4a1a2c6f7b2f36fb5a`；日志 `logs\k2_3cfd_apply.txt` |
| Water Restoration | DeadlyStream 2758 | 恢复 Aspyr 更新丢失的水面效果 | 18 文件 → Override |
| Stutter Fix and Force Cage Update | DeadlyStream 2699（forcecage_updated_1.1.0） | 修复原力笼贴图属性导致的卡顿 + 新模型 | 7 文件 → Override |
| TSLRCM | 1.8.6 / DeadlyStream 578 `tslrcm2022.exe` | 《西斯领主》还原内容 + 大量修复（必装） | Inno Setup 静默安装 `/VERYSILENT /DIR=<游戏目录>` exit 0；日志 `logs\tslrcm_install.log`；registry 写入 TSLRCM 卸载项 |
| K2CP (KOTOR 2 Community Patch) | DeadlyStream 1280 | 社区 bug 修复合集（951 补丁块，0 error 1 warning：孤立 ini 节，无害） | HoloPatcher 无头安装 exit 0；日志 `logs\holopatcher_k2cp.out.txt` |
| Main Menu Fix for Widescreen | DeadlyStream 1138 v1.2 | 宽屏主菜单 + TSLRCM 版 logo | `FOR OVERRIDE FOLDER\*` + `FOR TSLRCM\*` → Override |
| Redrob Upscale+ Character Textures & Model Fixes TSL | v0.52 2x tpc / DeadlyStream 2660 | HD 角色贴图与模型修正（935 文件）+ 可选 Kreia 邪恶模型 4 文件 | 按 cleanlist 删除 `P_BastilaH04.tpc` 及 K2CP 冲突的 `N_Repsold*/N_JediMalek*` 9 文件；复制到 Override；随后删除 19 组同名 TGA/TPC 中的 TPC（官方 DelDuplicateTGA-TPC 要求，防崩溃）：`MAL_wn01/NAR_EBOHWK/P_Bao_DurA/P_Bao_DurAD01/PFBN01-15.tpc` |
| `swkotor2.ini` | 已改 | `[Display Options]` 与 `[Graphics Options]` Width=3440 Height=1440 RefreshRate=59 FullScreen=1 V-Sync=1 | 备份 `swkotor2.ini.bak-mounted` |


## 验证记录

- Steam 安装：两个 appmanifest 均 `StateFlags=4`、`SizeOnDisk` 3.60GB / 4.80GB；日志 `content_log.txt` 有 commit 记录。
- KOTOR1 启动：直接运行 `swkotor.exe` → 进程存活、`MainWindowTitle='SW Movie Player Window'`、Responding、WS 161MB（已通过开头电影播放阶段），截图 `evidence\k1_launch.png`；关闭后无残留。完整进入主菜单未逐屏人工确认（受桌面截屏焦点限制）。
- KOTOR2 启动：经 `steam://rungameid/208580` 启动 → 新进程 `swkotor2.exe` WS 167MB、42 线程、Responding、窗口标题正确，关闭正常。管理员 shell 直接运行 exe 会出现“需要 Steam”对话框（Steam 进程为普通权限），所以采用 Steam 快捷方式。截图证据受限，未做逐屏 UI 截图。
- 回滚备份（完整目录副本，可整目录覆盖）：
  - KOTOR1：`<WORKSPACE>\agentworkplace3\kotor-modernize\backups\KOTOR1_vanilla`（15385 文件，3.44GB）
  - KOTOR2：`<WORKSPACE>\agentworkplace3\kotor-modernize\backups\KOTOR2_vanilla`（18595 文件，4.58GB）
  - 恢复命令示例：`robocopy <WORKSPACE>\agentworkplace3\kotor-modernize\backups\KOTOR1_vanilla "J:\SteamLibrary\steamapps\common\swkotor" /MIR`（K2 同理）。`/MIR` 会删除目标端新增文件，仅回滚时使用。

## 调研与决策摘要

- 方案源：KOTOR Community Portal Mod Builds（Rev 12，2025-11-01，K1 Full / K2 Full；每页 2026-12-20 更新）；DeadlyStream 各 mod 页；PCGamingWiki KOTOR1 宽屏方法；GitHub `ChristopherVR/kotor-mod-manager`（需 DeadlyStream 账号 + Nexus key 的一键工具，未直接使用）；GitHub `J0-o/3C-FD-Patcher`（headless PowerShell 补丁器）；GitHub `Inas1234/kotor_one_click_patch`（UnWIS 宽屏补丁参数与可编辑 exe 来源，已移植为 Python 脚本）；GitHub `J0-o/KotorUniResPatch`（Scaled Kotor，需要 MSVC 构建，未采纳）。
- 决策：不追求 180+ mod 全量（大量 DeadlyStream/Nexus 账号交互与 15GB 过场动画，自动化成本高），选择“必装修复 + 宽屏/UI + HD 角色贴图 + 还原内容”高价值核心，全部用公开直链/watch 可复核方式部署；保留完整 vanilla 备份可一键回退。


## 追加：第二批 HD 场景/特效/UI 扩容（2026-12-21 14:20）

追加安装 DeadlyStream 可直接获取的 39 个 loose-file HD 包（全部下载→7z 解包→仅复制视觉资产 .tga/.tpc/.txi/.dds/.gui/.mdl/.mdx 到 Override，并清理同名 TGA/TPC 重复中的 TPC；明细与每个文件 sha256 见 `logs\hd_batch.json`）：
- K1（19 个）：HQ Skyboxes II、HQ Cockpit Skyboxes、Hires Beam Effects、HD Fire & Ice、Background Improvements（首批变体：HD military droid carrier & lethisk freighter）、Star Map Revamp、Pretty Good Icons、HD UI Elements、HD NPC Portraits、HD PC Portraits、HD Sign Placeable、HD Kiosk、HD Desk、HD Weapon Placeables、HD Workbench、Terminal Texture、HD Pazaak Cards、HD Stun Batons、HD Grenades & Mines。Override 2068 文件（贴图 1151，同名 TGA/TPC 重复 0）。
- K2（20 个）：Ritual and Water Textures、Backdrop Improvements、Citadel Station Backdrop、HD Cockpit Skyboxes、Hires Beam Effects、Fire and Ice HD、Blaster Visual Effects、Upscaled Icon Overhaul、Replacement Loadscreens、HD NPC Portraits、HD PC Portraits、HD Sign Placeable、HD Kiosk、HD Desk、HD Workbench、HD Terminal Texture、Neglected Computer Panel、Random Panels、Spark Effect、New Holocron Textures。Override 3624 文件（贴图 2126，同名 TGA/TPC 重复 0）。
- 扩容后启动复测：K1 直接 exe 窗口标题 `Star Wars: Knights of the Old Republic`、Responding、WS 168MB；K2 经 Steam 启动 WS 148MB、23 线程、Responding、标题正确。
