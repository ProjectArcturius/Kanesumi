# Gallery 实录宣传片 · 准备稿（2026-12-08，未开拍）

> 用户 2026-12-08：rl-2 完成后，分别在 **KDE** 与 **Ether** 上实录 Gallery，用保真的使用场景做一套宣传片；
> **现在只记录与准备材料，不开拍、不剪辑**。本稿是准备清单，不是裁定；「待用户裁」一节的项拍板前不动。
>
> **用户已定（2026-12-08 追加）**：
> 1. **只录 Gallery 窗口**，不录全屏；个别镜头给全局应用菜单（app menu）一个镜头。
> 2. **录 KDE 的目的**是表达「在其他桌面环境上的显示效果」，不是把每个镜头在 KDE 重拍一遍；主片在 Ether。
> 3. 成片 **16:9、60 fps**。

## 一、保真原则（拍摄与剪辑都遵守）

1. **真机真手**：t14p（3072×1920，120 Hz，Intel Arc 140T）上 release 构建，人手操作鼠标 / 键盘 / 触摸板。
   `KANESUMI_GALLERY_DRIVE` 之类的脚本驱动只用于彩排与性能取数，**不进成片**。
2. **不改时间**：不加速、不慢放、不插帧；转场、弹层、Reveal 跟手都按真实时长出镜。需要放大细节时只做
   原像素裁切放大，画面角标注明「原像素 ×N」。
3. **不补画**：不合成、不 CG、不后期修 UI。拍到的缺陷要么如实保留，要么整段剪掉，不在后期遮盖。
4. **字幕数字有出处**：帧时间、首帧、CPU 等只引用闸门产物（`scripts/perf/gate.sh` 的 `summary.md`），
   字幕旁注明提交号与桌面；不引用 headless 数据当真机结论。
5. **每条素材留档**：`~/.local/state/kanesumi/promo/<日期>/raw/<镜头>-<桌面>-<序号>.*`，同名 `.meta.txt` 记
   提交号、构建时间、桌面 / 合成器、缩放、刷新率、录制工具与编码参数、录制时的 CPU 负载。
6. **不泄密**（铁律 10）：画面里不出现真实用户名、主目录路径、通知内容、IP、账号头像；录前关通知、清剪贴板、
   换中性壁纸；输入框只打本稿第五节准备的样例文字。

## 二、开拍前置门（全部满足才开拍）

| # | 条件 | 现状（12-08） |
|---|---|---|
| 1 | rl-2 合入且验收过（Reveal 接线 + Gallery Reveal 页） | 在跑，第 2 次尝试 |
| 2 | 首页横幅定稿：今天截图里横幅是半屏空纯色块 | 横幅位图 vs 拼贴待用户裁（12-07 遗留） |
| 3 | 首页卡片图标无重复（今天「亚克力」与「边框」同为眼睛图标） | 未立卡 |
| 4 | 亚克力两端真机验过：Ether 实时取样身后窗口、KWin 走 kwin blur | ac-1 已合，t14p 真机项待验 |
| 5 | 两个桌面各跑一次闸门（含 Reveal），作为字幕数字的出处 | KDE 今天 13/14（未含 Reveal）；Ether 未跑 |
| 6 | **录制本身不扰动**：同一闸门「录制开 / 关」各跑一次，帧时间 p99 差 ≤ 0.5 ms、漏帧率仍 < 1% | 未测 |
| 7 | t14p 能稳定进 Ether 会话（Arch 上有 `ether.desktop`） | 未在本轮确认 |
| 8 | `wf-recorder` 已装、允许名单生效（重进 Ether 后试录 10 s 能出文件） | 名单已写；未装 |

## 三、录制链路

**画面规格（按用户 16:9 / 60 fps）**
- Gallery 窗口取 **逻辑 1280×720**（2× 下物理 2560×1440）：宽度 ≥ 1008，侧栏是展开的宽档，正好 16:9。
  母版录 2560×1440@60，成片缩到 1920×1080@60；母版留档。
  （逻辑 960×540 可以 1:1 出 1080p，但落在中档 641–1008，侧栏变紧凑，不推荐。）
- 窗口尺寸怎么固定：KDE 用 KWin 窗口规则（初始尺寸 1280×720），不改代码；Ether 没有窗口规则，Gallery 现有
  `KANESUMI_GALLERY_WINDOW` 只认 `maximized` / `fullscreen`（`kanesumi-gallery/src/env.rs:125`）——
  **待立小卡**：加 `KANESUMI_GALLERY_WINDOW=<宽>x<高>` 的初始尺寸请求（只录制用，缺省不变）。
- **app menu 镜头**：全局菜单在窗口外（Ether TopBar / KDE 面板的 Global Menu 小部件），这几个镜头改录「顶栏 + 窗口」
  的 16:9 区域，裁切在录制端完成，不在后期拼接。KDE 面板要先加 Global Menu 小部件。

**KDE（Plasma 6.8 Wayland）**——只拍「显示效果」镜头（见第四节「KDE」列）：
- OBS（已装 `/usr/bin/obs`）经 xdg-desktop-portal-kde 6.8.3 的 PipeWire ScreenCast **按窗口取**（portal 选「窗口」），dmabuf 零拷贝；
  KWin 服务端装饰随窗口一起入画，正好表达「在 KDE 上长什么样」。
- 编码走 VAAPI（ffmpeg 列出 `h264_vaapi` / `hevc_vaapi` / `av1_vaapi`）；OBS 里的 VAAPI 编码器是否可用，彩排时确认。
- 备选：Spectacle 自带录屏（kpipewire 6.8.3），适合短镜头。

**Ether（自有合成器）**——链路是本片最大的风险：
- Ether 没有 ScreenCast portal（`docs/SCREENSHOT_DESIGN.md` §Ⅴ C3「以后」），OBS 取不到屏。
- 现有 `wlr-screencopy` 只有 C0：`wl_shm` 缓冲，`copy_with_damage` 每帧整屏
  （`compositor/src/screencopy.rs:17`、`:534`）；整屏 3072×1920×4 ≈ 23.6 MB / 帧（本片只录窗口，见下条）。
- 只录窗口时可用 `capture_output_region`（合成器已实现，`screencopy.rs:476`）只拷窗口矩形：
  2560×1440×4 ≈ 14.7 MB / 帧，60 fps ≈ 0.9 GB/s 的 shm 拷贝，仍要先过前置门 6。
- **用户 12-08 定：Ether 用 `wf-recorder`**（A 外部采集、C 补录屏能力不走）。准备状态：
  - 允许名单：t14p `~/.config/ether/screencopy-allow` 已写入 `/usr/bin/wf-recorder`（`screencopy.rs:10–11`；
    合成器**启动时**读一次，写入后要重进 Ether 会话才生效）。
  - 安装：Arch `extra/wf-recorder 0.6.0` **尚未安装**，需要用户 sudo：`sudo pacman -S --needed wf-recorder`。
  - 依赖协议：`-g` 要 xdg-output，合成器已有（`compositor/src/state/mod.rs:400` `new_with_xdg_output`）；
    选区用已装的 `slurp`。
  - 命令模板（彩排时核对参数，0.6.0 的 `--help` 为准）：

    ```bash
    wf-recorder -g "$(slurp)" -r 60 -c h264_vaapi -d /dev/dri/renderD128 \
      -f ~/.local/state/kanesumi/promo/<日期>/raw/<镜头>-ether-<序号>.mkv
    ```

    `-g` 取 Gallery 窗口矩形（app menu 镜头取「顶栏 + 窗口」16:9 区域）；不录音轨（不加 `-a`）。
  - 风险：Ether 只给 `wl_shm`，每帧走 CPU 拷贝再上传 VAAPI；前置门 6 量出来如果扰动超线，停下把数字报给用户，
    不自行改合成器、不自行换录制方式。

## 四、镜头清单（主片在 Ether；「KDE」列打 ✓ 的镜头另在 KDE 录一版，表达其他桌面上的显示效果）

| # | 镜头 | 真实内容 | KDE | 依赖 |
|---|---|---|---|---|
| 1 | 冷启动 | 点图标到首帧可交互，计时字幕取 `app.log` | ✓ | — |
| 2 | 侧栏导航 | 鼠标扫过侧栏项（Reveal 悬停光）、点选切页转场 | ✓ | rl-2、dm-1 |
| 3 | Reveal 特写 | 列表 / 网格 / 菜单项的悬停光与按下光，原像素放大 |  | rl-2 |
| 4 | 亚克力 | 侧栏后面放一个在动的窗口（如视频）：Ether 实时取样模糊；KDE 走 kwin blur | ✓ | ac-1 真机 |
| 5 | 宽度三档 | 手拖窗口宽度跨过 641 / 1008，侧栏模式与边距跟着变（本镜头窗口不固定 16:9，录制区域取最大宽度那一帧的 16:9 框） |  | dv-1、dg-10 |
| 6 | 深浅主题 | 系统切换深 / 浅主题，Gallery 跟随 | ✓ | — |
| 7 | 文字与缩放 | 2× 下中文 / 英文正文原像素放大 | ✓ | — |
| 8 | 输入 | TextBox 中文输入（Ether 用 Ceyboard），ComboBox / 日期选择弹层 |  | — |
| 9 | 长页滚动 | 触摸板惯性滚动，60 fps 成片 |  | — |
| 10 | **app menu** | Ether TopBar / KDE Global Menu 显示 Gallery 菜单并点选（录「顶栏 + 窗口」区域） | ✓ | KDE 面板加 Global Menu 小部件 |
| 11 | 窗口外壳 | Ether：标题栏延伸（tb-2）；KDE：服务端装饰，不延伸（裁定 12-06 §3） | ✓ | tb-1 / tb-2 已合入 |
| 12 | 收尾字幕 | 闸门数字（帧时间 p99、首帧、漏帧率），注明桌面与提交号 |  | 前置门 5 |

## 五、要准备的材料

1. **分镜脚本**：每个镜头的起始页、点击路径、停留秒数（彩排时用秒表定，不用脚本驱动定）。
2. **录制配置**：OBS 场景与编码参数文件、Ether 侧采集方案（按第六节的选择）。
3. **会话准备清单**：中性壁纸（ether-theme `wallpapers/ether/` 内选）、Ether 光标主题两端一致、关通知、
   隐藏面板上的个人信息、窗口初始尺寸固定、缩放 2×。
4. **样例文字**：中 / 英 / 日各一段，无个人信息，放 `docs/elegance/promo/sample_text.md`（开拍前再写）。
5. **闸门产物**：两端带 Reveal 的 `summary.md`，以及「录制开 / 关」扰动对比。
6. **XCG 1.1.1.0 对照**：若成片要并排 Win10，只能用已有真机截图（`~/.local/state/kanesumi/xcg-1110-20261207/`），
   不能现拍（Windows 侧已无 Win10 桌面）。

## 六、待用户裁

1. ~~Ether 录制走哪条~~ → 用户 12-08 定 `wf-recorder`（见第三节）。
2. 成片界面语言（zh-CN / en-US / 多语分版）。
3. 是否加 XCG 1.1.1.0 并排对照段。
4. 窗口逻辑 1280×720（宽档，母版 1440p 缩 1080p）是否照准；Ether 侧要不要立「初始窗口尺寸」小卡。
5. 配乐、旁白、片长、发布渠道：本稿不涉及，等用户定。
