# tp-b4：freedesktop 图标主题查找（2026-11-28）

> 分支 `tp/b4`（自 main `32e56d7`）。Windows 完成（夹具驱动）；Linux 实机路径表在 Linux 批次执行后回填（见四态）。

## 结论

`kanesumi-platform::icons` 落地：Icon Theme Specification 0.13 的 FindIcon / LookupIcon / DirectoryMatchesSize / DirectorySizeDistance / LookupFallbackIcon 逐条实现（含 Inherits 链、hicolor、平铺兜底、Scale 目录、三种目录类型），18 条集成测试逐分支对照；`MetroIconButton::with_theme_icon` 为控件侧最小落点。

## 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform icons` | 0 | ⚠ `icons` 是**测试名过滤器**：单测匹配 2 条（`icons::tests::name_chain…`、`icons::ini::tests::…`）通过；同名的集成测试二进制里 18 条**被过滤跳过**。为验证意图补跑了无过滤全量（下行）。 |
| （补）`CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform` | 0 | `6 passed`（单测）+ `18 passed`（icons 集成）+ 0 doc-test，全绿 |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface` | 0 | 快照已重生成，含 icons 新公共项 |
| （补）`cargo clippy -p kanesumi-platform -p kanesumi-controls`（Windows） | 0 | 新代码零告警；既有告警全在未触碰文件 |
| （补）`cargo test -p kanesumi-controls icon` | 0 | 43 passed + `icon_theme_source` 1 passed |

## 规范分支 → 测试名对照

| 规范分支（0.13 §5 伪代码） | 测试 |
|---|---|
| FindIcon：用户主题内命中（LookupIcon 精确 / Fixed） | `find_hits_selected_theme_exact_fixed` |
| FindIconHelper：Inherits 递归 | `find_walks_inherits_chain` |
| FindIcon：hicolor 顶层兜底（继承链全 miss 后） | `find_falls_back_to_hicolor_after_parents_miss` |
| FindIcon：`LookupFallbackIcon` 平铺兜底 | `find_falls_back_to_flat_base_dir_last` |
| 选中主题目录缺失 → 直走 hicolor | `theme_missing_directly_walks_hicolor` |
| LookupIcon：精确匹配 / Scalable（Min≤size≤Max） | `scalable_exact_match_within_min_max` |
| DirectoryMatchesSize：Type 缺省 Threshold、Threshold 缺省 2 | `threshold_default_is_two_and_type_defaults_to_threshold` |
| LookupIcon：最接近匹配（DirectorySizeDistance 最小） | `closest_match_picks_smallest_distance` |
| LookupIcon：「主题内有任意尺寸命中即停」（继承链序） | `any_icon_in_theme_stops_the_search_before_inherits` |
| DirectoryMatchesSize / Distance：Scale 目录只配同倍率 | `scale_directory_matches_only_its_scale` |
| 名字回退链 `a-b-c → a-b → a`（任务书契约） | `name_fallback_chain_splits_dashes` |
| `prefer_symbolic`（`-symbolic` 前置链） | `prefer_symbolic_tries_suffix_first` |
| 主题名来源：`KANESUMI_ICON_THEME` 覆盖 | `env_override_selects_theme` |
| 主题名来源：kdeglobals 文件回退 | `theme_resolves_from_kdeglobals_when_no_override` |
| 主题名来源：全空 → `hicolor` | `theme_resolves_to_hicolor_without_any_source` |
| 缓存：`set_theme` 推送失效 / `clear_cache` 后稳定 | `set_theme_push_invalidates_cache`、`repeated_find_is_stable_across_cache_clear` |
| 继承环防护（规范未定义，实现不得挂起） | `inheritance_cycle_terminates` |
| INI 子集解析（段 / 注释 / 重复键取末值 / 列表） | `icons::ini::tests::parses_sections_comments_and_lists`（单测） |

## 新增公共项清单

| 公共项 | 谁消费、怎么用 | 失败怎么表现 |
|---|---|---|
| `icons::IconLookup`（门面 struct） | `find(name, size_pt, scale)` / `find_ex(…, prefer_symbolic)` 查图标；`theme()` 取当前主题名；`set_theme(Option<String>)` 供外壳/设置事件推送（Ether、portal 订阅值）；`clear_cache()` 主题切换 | 查不到返回 `None`，调用方降级（框架不造占位图标） |
| `icons::IconFile { path, kind, nominal_size, scale }` | 光栅化走 `kanesumi-canvas::icon::rasterize_image`（路径已有）；`nominal_size`/`scale` 供选择渲染尺寸 | 平铺兜底图标 `nominal_size=0, scale=1` |
| `icons::IconKind { Png, Svg }` | 区分解码路径 | XPM 不产生结果（规范允许实现不支持；光栅化端不解 XPM） |
| `icons::ICON_QUERY_CACHE_CAPACITY`（=256，临时值 T30） | 查询 LRU 容量 | — |
| `MetroIconButton::with_theme_icon(name, size_pt, scale, label)`（controls） | 图标名来源：查找 → 与 `with_svg` 同一条光栅化路径 | 查不到或解码失败 → `None`，调用方降级 |

## 实现要点与取舍（报告义务）

1. **主题名来源链（任务书契约的实现形态）**：`KANESUMI_ICON_THEME` → `set_theme` 推送（Ether 检测与 portal Settings 订阅值由此进入；**b4 未接 portal 实连**——portal 读数走 tp-a4 的设置来源与平台服务事件，届时调 `IconLookup::set_theme`）→ `$XDG_CONFIG_HOME/kdeglobals` `[Icons] Theme`（KDE 文件回退，**已实现**）→ `hicolor`。KDE 是否经 portal 暴露 `[Icons] Theme` 的核对随 tp-a4 在 Linux 实机做（报告届时回填结论）。
2. **规范笔误三处照实处理**（0.13 原文）：伪代码把 Scalable 误写作 `Scaled`（键值以正文表 2 为准）；Threshold 距离式中 `iconsize*iconsize` 为明显复制错误，改按 `iconsize*iconscale`；Threshold 匹配分支照抄原文 `Size ± Threshold`（非 MinSize/MaxSize）。均写在 `lookup.rs` 头注释。
3. **搜索路径顺序**照规范 §3：`$HOME/.icons` → `$XDG_DATA_HOME/icons`（缺省 `~/.local/share/icons`）→ `$XDG_DATA_DIRS/icons`（缺省 `/usr/local/share`、`/usr/share`）→ `/usr/share/pixmaps`（平铺兜底）。
4. **扩展名**取规范序 `("png","svg","xpm")` 的子集 `("png","svg")`：光栅化端不解 XPM（规范 §2 允许忽略）。
5. **缓存**：index.theme 解析按主题缓存；查询 LRU（T30=256）；base 目录 mtime 代际失效（规范 §8 的最低要求，不做 inotify）。锁粒度：查/写各持锁一次，实际查找不持锁（Mutex 不可重入）。
6. **夹具**：`tests/fixtures/home/` 三层主题（zeta→beta→alpha + hicolor）+ 平铺兜底 + kdeglobals，PNG 为 1×1 占位、SVG 为真实可光栅文本。
7. **控件落点**（任务书 §3 要求写明）：读现状后选 `MetroIconButton`——它已有 `with_svg(path)` 的「路径 → 光栅化位图」构造，`with_theme_icon` 是同构的「名字 → 查找 → 同一条光栅化路径」，一个构造器落地、不动渲染路径。`MetroIconSlot` 是 Copy 几何控件（调用方给已光栅化位图），不适合挂查找。

## Linux 真机路径表补记（2026-11-28，e495）

临时探针（`examples/icon_probe.rs`，跑完即删）三主题 × `folder` / `text-x-generic` / `document-save` × 16/32/48pt × 1/2x：

| 主题 | 结果 |
|---|---|
| 缺省链（→ hicolor） | 全部 MISS——本机 hicolor 的 `16x16/places` 只有 evolution 残留图标，无 folder / text-x-generic；无文件可查即 `None`，符合规范语义 |
| `KANESUMI_ICON_THEME=Adwaita` | `folder` 16@1x 命中 `16x16/places/folder.png`（nominal 16）；更大尺寸与 @2x 落 `scalable/places/folder.svg`（nominal 128）——本机 Adwaita 只有 16x16 / scalable / symbolic 三档（Debian 包裁剪），降级路径正确。`text-x-generic` 同构。`document-save` 全 MISS：该主题只有 `document-save-symbolic`（`find_ex(prefer_symbolic)` 可命中，全彩版不存在） |
| `KANESUMI_ICON_THEME=Ether` | `folder` / `text-x-generic` 全部命中 `scalable/*.svg`（nominal 32）——用户自有主题经规范查找解析成功；`document-save` MISS（主题未收录） |

- Breeze 未装（KDE 不在本机），如实记录。
- ❌ 残留：② KDE portal 是否暴露图标主题键的核对——归 tp-a4 在 Linux 实机做。

## 四态

- ✅ 实测通过：Windows 夹具全链（上表 24 条测试）、api_surface 闸门、clippy 无新增；Linux 真机（e495）18 条 icons 测试全绿 + 三主题真机路径表（上节）。
- ⚠️ 只编译或没测：无。
- ❌ 没做：KDE portal 是否暴露图标主题键的核对（归 tp-a4 实机做）。
- 🚫 已知不做：inotify 监听（主题切换走 `set_theme` + `clear_cache`，任务书明定）。
