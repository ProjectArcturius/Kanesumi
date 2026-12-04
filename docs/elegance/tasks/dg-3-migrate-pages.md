# dg-3 · 现有示例迁成单控件页，翻缺省，退役旧 Gallery

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §三 D1/D2。接在 dg-2 之后。分两段：
**dg-3a**（分支 `oc/dg-3a`）迁移 + 翻缺省 + 跑门；调度者批准退役清单后 **dg-3b**（分支 `oc/dg-3b`）删旧代码。

## dg-3a · 要做的事

1. 按 dg-2 报告里的「怎么写一页」，把旧 8 页里的示例迁成单控件页（`src/pages/<id>.rs`），每页 1–3 个示例，
   每个示例都有源码标记。迁移表（旧位置 → 新页）：

   | 旧页 | 新页 |
   |---|---|
   | 设计令牌 | `color`（色板，值从主题读，不写死十六进制）、`typography`（全部 `MetroTypography` 档） |
   | 动画 | `progress-bar`、`progress-ring`、`easing`（UWP 缓动族 + `SpringAnim` 演示）、`rich-text-block` |
   | 控件 | `toggle-switch`、`app-bar-button`（旧「Share」= `MetroIconButton`）、`pivot`（**改用 `TabRowVariant::Pivot`**，V4）、`list`、`drop-down-button`、`combo-box`（`MetroSelectorFlyout`）、`context-menu`、`content-dialog` |
   | 输入 | `text-box`、`password-box`、`number-box`（给初值，V5）、`auto-suggest-box`、`items-repeater`、`check-box`、`slider` |
   | 结构 | `split-view`、`status-bar`（列表项用 `Symbol` 图标，**不要**灰方块占位，V5） |
   | 磁贴 | `tile`（翻页按钮两个都有文字或图标，V5） |
   | 窗口 | `window`（Kanesumi 类） |
   | 编辑器 | `text-editor`、`selectable-text` |

   旧页每页底部的「计数 0 · 右键任意位置试试 / 点我 +1」**不迁**；右键演示归 `context-menu` 页。
2. 环境钩子：把 dg-1 留下的五个（`DRIVE`、`DRIVE_SECS`、`EDITOR_FOCUS`、`COPY_AT_START`、`SCROLL_SNAPSHOT`）
   在新外壳里按旧语义实现（读旧 `app.rs` / `main.rs` 里它们的处理代码，逐条照搬语义，报告列「旧行号 → 新位置」）。
   `DRIVE=scroll` 驱动的滚动对象改为 `items-repeater` 页的列表，数量与速率不变。
3. 翻缺省：新外壳成为默认；`KANESUMI_GALLERY_LEGACY=1` 走旧 `App`（过渡开关，dg-3b 删）。`KANESUMI_GALLERY_V2` 废弃但仍接受。
4. 旧测试（`app.rs` 47 个、`pages.rs` 2 个）逐条分类，写进报告表格「测试名 / 测的是什么 / 处理」：
   - **行为**（开关切换、对话框按钮命中、列表滚动夹紧、下拉选中……）→ 在新页上重写**同一断言**；
   - **只测旧手摆几何 / 旧页结构** → 标「建议退役」，**本段不删**。
5. 跑两个实机门（按脚本头部注释的用法；需要的 CARGO_TARGET_DIR 指向本书目录）：
   `scripts/no_ether_env_check.sh` 与 `scripts/cross_de_gate.sh`。跑不了的写清卡在哪，不得写「通过」。

## dg-3a · 验收（原样执行，exit 0；门脚本除外，如实报告）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dg-3 CARGO_INCREMENTAL=0
cargo test -p kanesumi-gallery -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-3 KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  cargo run -p kanesumi-gallery --example offscreen_pages
rg -c "Rect::new" kanesumi-gallery/src/pages kanesumi-gallery/src/shell.rs kanesumi-gallery/src/frame.rs
```

最后一条期望无输出（0 处）。报告附全部页的截图目录与逐页一句自查（左缘对齐？单行控件同高？有无占位图？）。

## dg-3b · 要做的事（调度者在 dg-3a 报告上批过退役清单后才派）

1. 删除旧 `App` 路径（`app.rs` 里旧页面与其 `App` impl、`gallery_shell.rs`、`gallery_acrylic.rs` 若已无引用）、
   `KANESUMI_GALLERY_LEGACY` 开关，以及**清单上已批准**的测试；未批准的一个不删。
2. `docs/REPO_MAP.md`、`docs/GETTING_STARTED.md` 中描述 Gallery 结构的段落按新结构改写（只改相关段）。
3. 再跑一遍 dg-3a 的验收与两个门。

## 禁止（两段通用）

- 不改 `kanesumi-controls` / `kanesumi-element`；迁移中暴露的控件问题记进报告的「控件问题」表
  （现象 / 页 / 截图路径 / 逻辑像素），并追加到 `docs/VISUAL_ISSUES.md`，不修。
- 行为测试重写后断言必须与旧断言等价；做不到等价的停下列出，不放宽。
- 不新增依赖；不推送；只在本段分支提交。

## 交件

`docs/elegance/reports/dg-3a.md` / `dg-3b.md`：迁移表四态、钩子对照、测试分类表、门结果原文汇总行、截图目录、控件问题表。
