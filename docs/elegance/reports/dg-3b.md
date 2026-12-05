# dg-3b · 删旧即时模式外壳

上位：`reports/dg-3a.md` §八、`docs/RELEASE_0.2.0.md` §二 C。分支 `oc/dg-3b`。
**状态：旧 `App` 路径全部删除；Gallery 只剩 `TreeApp` 外壳。**

## 一、删除

| 文件 / 开关 | 说明 |
|---|---|
| `kanesumi-gallery/src/app.rs` | 旧即时模式 `GalleryApp`（约 4600 行，含 19 条旧壳结构测试与手摆几何） |
| `kanesumi-gallery/src/gallery_shell.rs` | 旧外壳几何 / 命中（`GalleryShell`） |
| `kanesumi-gallery/src/gallery_acrylic.rs` | 旧外壳假亚克力（客户端壁纸烘焙） |
| `pages/mod.rs` 的 `GalleryPage` / `page_tree` / `palette` 与两条测试 | 旧 8 页枚举与设计令牌页数据 |
| `KANESUMI_GALLERY_LEGACY` / `env::v2_enabled()` | 过渡开关；新外壳是唯一路径 |
| `main.rs` 的 `drive::ScrollDriveApp` | 旧 `App` 包装器；`DRIVE=scroll` 已由外壳 `tick` 实现 |
| `offscreen_pages` 的旧 9 页分支 | 只按目录表（home / 分类 / 控件 / settings）出图 |

保留：`demo.rs`（`render_demo_scene` 仍供 `hc_pages` 示例与非 Linux smoke 使用）、
`acrylic_pane.rs`（新外壳侧栏背板，ac-1 再改）。

## 二、同时补的缺口

`MetroTextEditor` 新增 Ctrl+C / Ctrl+X / Ctrl+V（与 `MetroTextBox` 同一份剪贴板契约：
复制 / 剪切发 `ClipboardWrite`、粘贴读 `ctx.clipboard_text`），补两条控件单测，
并把 Gallery 的 `clipboard_paste_and_copy_requests` 改回编辑器——dg-3a2 §三-1 的缺口关闭。

## 三、门

| 门 | 结果 |
|---|---|
| `cargo check --workspace --all-targets` | ✅ |
| `cargo test --workspace -- --test-threads=1` | ✅ 全绿 |
| `cargo clippy --workspace --all-targets` | ✅ 0 error |
| Gallery 离屏快照 | 页面未改，沿用 dg-3b 前一轮 150 张；`offscreen_pages` 仍可跑 |

## 四、四态

- ✅ 旧外壳、旧页面枚举、过渡开关、旧测试全部移除；`rg "GalleryApp|gallery_shell|gallery_acrylic"` 只剩测试夹具注释。
- ✅ 编辑器剪贴板快捷键进控件，旧 App 层行为有等价落点。
- 🚫 不删：`demo.rs`（独立演示 Scene）与 `acrylic_pane.rs`（ac-1 处理）。
- ⚠️ 快照未重跑（页面无改动）；下次 ac-1 改动侧栏时一并出图。
