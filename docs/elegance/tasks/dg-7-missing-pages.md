# dg-7 · 七个无独立页的控件补真实页

上位：0.2.0 判据 A（78 页都不是占位页）与 `docs/elegance/GALLERY_GAP_2026-12-04.md`。分支 `oc/dg-7`。
前置：dg-6 已合入（目录 / 侧栏为 1.1.1.0 形态）。

## 范围

目录里已有、但 `catalog::page_fn` 没有独立页的七个控件：

| id | 基准表对应 | 示例数 |
|---|---|---|
| `text-block` | TextBlock | 4（简单文本 / 应用样式 / 各种属性 / 内联元素） |
| `scroll-view` | ScrollViewer | 1（ScrollViewer 里的内容） |
| `dropdown-menu` | —（Kanesumi 自有） | ≥ 2 |
| `frame` | —（Kanesumi 自有） | ≥ 2 |
| `title-bar` | —（Kanesumi 自有） | ≥ 2 |
| `surface` | —（Kanesumi 自有） | ≥ 2 |
| `candidate-window` | —（Kanesumi 自有） | ≥ 2 |

TextBlock 四例照 XCG `TextBlockPage.xaml` 的 HeaderText 对齐；ScrollViewer 一例照
`ScrollViewerPage.xaml`。Kanesumi 自有页用现有控件做可交互示例（不许静态摆图充数），
每页给出该控件的真实用法与选项。

## 做法

1. `catalog.rs` 的 `page_fn` 为七个 id 接页面函数；`pages/` 下新建文件，统一 `PageBuilder` 写法。
2. 文案走 i18n（`gallery.ftl`），不硬编码中文。
3. 若页面暴露了控件缺陷：登记 `docs/VISUAL_ISSUES.md`，**不在本卡修**；页面用公开能力规避并写明。
4. 状态徽标不改（`Status` 口径待用户裁），新页一律 `None`。

## 验收

- `cargo test -p kanesumi-gallery`
- `cargo test -p kanesumi-element --test api_surface`（目录 / 页面不动公共 API）
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- `rg 'Rect::new' kanesumi-gallery/src/pages` 零命中
- 快照（960×630 @2×，亮/暗）七页；报告列出每页示例与截图文件名，调度者看图。

## 禁止

- 不改控件页版式、不动已有页示例数；不引入新依赖；不为过门改断言。
