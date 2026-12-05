# de-a2b · 单行居中文字全量审计（交付）

上位：dg-1 发现 de-a2 的遗漏；用户 2026-12-05「继续做」。分支 `oc/de-a2b`。

## 根因

`TextVAlign::Center` 只在单行路径生效：`glyph_layout::text_rect_with_valign` 在
`wrap=true` 时直接返回原矩形。`Scene::text` 是 `wrap=true`，`Scene::label` 才是
`wrap=false / max_lines=1`。de-a2 把 29 处手算居中改成 Center，但 12 个控件仍调用
`scene.text`，命令里的 `v_align` 看着对，渲染实际顶对齐。

## 改动

`scene.text` + `TextVAlign::Center` 的 12 处改为 `scene.label`：

| 文件 | 控件 |
|---|---|
| `breadcrumb_bar.rs` | 面包屑项 / 省略号 |
| `calendar_view/flyout.rs` | 日历浮层月份 / 星期 |
| `check_box.rs` | 复选框标签 |
| `color_picker.rs` | 色板标签 |
| `expander.rs` | 扩展器标题 |
| `metro_tile.rs` | 磁贴标题 |
| `pager_control.rs` | 页码 |
| `person_picture.rs` | 头像首字母 |
| `swipe_control.rs` | 滑动命令 |
| `switch.rs` | 开关文案 |
| `teaching_tip.rs` | 教学提示按钮 |
| `tile_grid.rs` | 磁贴组标题 |

新增静态闸门 `kanesumi-controls/tests/label_wrap_discipline.rs`：生产段再出现
「`scene.text` 调用体内含 `TextVAlign::Center`」即红。与 `size_discipline` 同法，
只扫首个 `#[cfg(test)]` 之前。

## 验证

```
cargo test -p kanesumi-controls --lib                1166 passed
cargo test -p kanesumi-controls --test label_wrap_discipline  ok
cargo test --workspace -- --test-threads=1           ok
cargo clippy --workspace --all-targets               0 error
```

## 影响

- 这 12 个控件的单行文字下移约 2–5 px 到行中线（原先贴顶），是修复不是调样式。
- 旧 Gallery 里含这些控件的页面像素会变化；dg-1 的「旧路径截图不变」只覆盖 catalog，
  已单独核对 catalog 仍逐像素相同。
- 静态闸门能拦住同类回退；未改任何断言 / 未删测试。
