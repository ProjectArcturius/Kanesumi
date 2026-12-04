# ic-1 · Symbol 全量自带 Ether 风格图（图标一致性）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八「完整性判据」第 2 条；Ether `docs/DECISIONS_2026-12-04.md` §8。
用户 2026-12-04 裁定：Symbol 图标按 freedesktop 名，缺的另行设计（`docs/elegance/reports/de-a4.md`）。

## 现状（调度者 2026-12-04 统计）

`Symbol` 共 197 个。按各自的 freedesktop 名查 ether-theme `icons/ether/`（含 `ALIASES`）：**90 个有 Ether 画稿，107 个没有**
（这 107 个只能退回宿主的 Breeze / Adwaita，同一界面里实心、描边两种风格混用，Gallery 截图里清楚可见）。
自带兜底只有 28 枚（`kanesumi-controls/src/symbol_icons/`），且宿主主题优先于自带。

## 分两段

### ic-1a（Kanesumi 仓，分支 `oc/ic-1a`）：把已有的 Ether 画稿全部自带，Gallery 默认用自带

1. 新脚本 `scripts/sync_symbol_icons.py <ether-theme 根>`：对每个 `Symbol` 的 freedesktop 名，按顺序在 `icons/ether/`
   找画稿（别名按 `ALIASES` 解析到画稿文件），找到第一张就**逐字节复制**到 `kanesumi-controls/src/symbol_icons/<名>.svg`；
   同时重写 `symbol.rs` 里 `BUNDLED` 表（只改表，其它代码不动），按名字排序。脚本幂等：连跑两次 `git diff` 为空。
   再输出一份缺图清单 `docs/elegance/symbol_coverage.tsv`（Symbol / freedesktop 名 / 状态：ether / missing）。
2. `symbol.rs` 文件头注释改写：真源是 ether-theme `icons/ether/`，同步靠该脚本，记 ether-theme 的提交号。
3. Gallery（过渡外壳与以后的 dg-1）缺省 `IconSource::Bundled`；`KANESUMI_GALLERY_ICON_SOURCE=host` 可切回宿主（截图对照用）。
4. 测试：`bundled_covers_every_ether_drawn_symbol`（`symbol_coverage.tsv` 里标 ether 的，`Bundled` 下全部从自带取到）；
   `bundle_is_byte_identical_to_theme`（`#[ignore]`，带 ether-theme 路径时比对字节）。
5. 体积：报告写 `symbol_icons/` 总字节数与 `kanesumi-controls` rlib 增量。

验收（原样执行，exit 0）：

```bash
export CARGO_TARGET_DIR=~/kt/targets/ic-1 CARGO_INCREMENTAL=0
# 同步结果提交后再跑一次，幂等 = 工作树无变化
python3 scripts/sync_symbol_icons.py ~/projects/Arcturius/Ether/assets/ether-theme && git diff --exit-code
cargo test -p kanesumi-controls --features theme-icons --lib symbol -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
```

截图：Gallery 亮 / 暗 2× 各一张（宿主 Breeze 与 Adwaita 下各跑一次，图标应完全相同）。

### ic-1b ~ ic-1e（ether-theme 仓，分支沿用 `feat/winui-symbol-icons`）：画缺的 107 枚

照 ether-theme `docs/ICON_DESIGN.md` 全套规矩画（32 母版、1 pt 唯一笔画、关键形与光学、§Ⅹ 工作流、§Ⅺ 反例），
写在新的 `tools/icons/set_symbols_<批>.py`；`tools/icons/kit.py` 只有调度者改。文件名用该 Symbol 的**第一个** freedesktop 名
（与 `kanesumi-controls/src/symbol.rs` 的表一致；表里该项为空切片的，按 freedesktop 命名规范新起名，报告列出）。
每批交件：`python3 tools/icons/build.py check` 全绿 + `preview.py` 出的 16 / 24 / 32 预览图路径 + 逐图走 §Ⅹ-3 人工清单。

| 批 | 图 |
|---|---|
| b（导航与常用命令，31，先做） | Home Save Accept Clear Share Print Pin Filter Sort Zoom ZoomIn ZoomOut Page Bullets Link Attach Font Library NewFolder NewWindow OpenFile SelectAll Rename View Preview FullScreen BackToWindow SolidStar OutlineStar Important ThreeBars |
| c（通讯与人，27） | Mail MailFilled MailForward MailReply MailReplyAll Send Read People Contact2 ContactInfo ContactPresence OtherUser Admin AddFriend PhoneBook Phone CellPhone HangUp VideoChat WebCam Message Comment Emoji Emoji2 PostUpdate ReShare Flag |
| d（文本、编辑与版面，26） | Bold Italic Underline FontColor FontDecrease FontIncrease Character AlignLeft AlignCenter AlignRight Highlight Caption ClosedCaption Crop Rotate TwoPage Page2 DockLeft DockRight OpenPane ClosePane SwitchApps ClearSelection MoveToFolder SyncFolder Tag |
| e（其余，23） | World PreviewLink Globe Bookmarks ProtectedDocument MapPin Import ImportAll SaveLocal CalendarDay CalendarWeek SlideShow MapDrive Priority GoToToday UnFavorite OpenLocal Street Map RepeatOne Calculator GoToStart Scan |

每批合入 ether-theme 后，在 Kanesumi 跑一次 ic-1a 的同步脚本（小提交即可，不另开卡），`symbol_coverage.tsv` 的 missing 数逐批下降到 0。

## 禁止

- 不在 Kanesumi 仓里画或改 SVG；不拿语义不对的现有图充数（宁缺，缺的留在 missing）。
- ether-theme 改动只在该子模块内提交；不推送任一远端。

## 交件

`docs/elegance/reports/ic-1a.md`；ether-theme 每批 `docs/reports/ic-1<批>.md`（该仓无此目录就建）。
