# dg-2 · 控件页范式 + Button 样板（交付）

上位：`docs/elegance/tasks/dg-2-control-example.md`；`GALLERY_GAP` §1.1、§三 D5。分支 `oc/dg-2`。

## 一、范式

```
PageBuilder::header(title_key, summary_key)
PageBuilder::example(id, heading_key, |ex| {
    let id = ex.content(widget);          // 示例区
    ex.options(|o| { o.add(widget); });   // 选项栏（可与 output 交错）
    let out = ex.output("key");           // 输出 Label
    let exp = ex.source(snippet(include_str!("pages/x.rs"), "id")); // 默认收起
});
PageBuilder::on_action(|tree, from, action| { ... });  // 只对当前页
```

- 卡片：`Border` surface + 1 px `control_stroke`；示例区 padding 12；选项栏 padding 16、最小宽 200。
- 宽度 < ~640 时选项栏换到下方：`AdaptiveStack`（示例区最小宽 420 + 选项栏 200）。
- 页边距：24；宽档（`WidthClass::Expanded`）56，由外壳 `on_width_class` 改页边距节点的 padding。
- 动作转发：页把 handler 放进 `PageShared`，`GalleryV2::on_action` 转发；换页时 `PageBuilder::new` 清空。
- 源码截取：`// [example:<id>]` … `// [/example]`，去公共缩进；缺标记返回固定提示、不 panic。

## 二、逻辑像素对照（960×630@1×，Auto → 48 图标栏）

| 项 | 本实现 | WinUI 参考（125% 图 ÷1.25） |
|---|---|---|
| 页标题左缘 | 128 | 380 |
| 示例卡左缘 | 128 | 386 |
| 按钮左缘 | 140 | 426 |
| 按钮高 | 32 | ≈36 |
| 选项栏宽 | 212 | ≈154 |
| 源代码行高 | 40 | ≈37 |

差异来源：参考窗口逻辑宽 1152（pane 320 展开）、本图 960（Auto 走 48 图标栏）；页边距 24 比参考约 36 更紧。
按钮高按 de-a2 的统一 32（规范值），参考图为 UWP 默认 36。

## 三、测试

```
cargo test -p kanesumi-gallery -- --test-threads=1     76 passed
cargo test --workspace -- --test-threads=1             ok
cargo clippy --workspace --all-targets                 0 error
```

新增：`snippet_extracts_marked_region` / `snippet_removes_common_indent` /
`snippet_missing_marker_returns_hint`、`example_options_beside_when_wide`（900 宽）/
`example_options_below_when_narrow`（500 宽）、`button_page_disable_option`（禁用 → 不可点；恢复 → 计数与输出）、
`source_expander_collapsed_by_default`。

## 四、截图（已看图）

- `~/.local/state/kanesumi/dg-2/button-{light,dark}-2x.png`（960×630@2×）
- `~/.local/state/kanesumi/dg-2/narrow/button-light-1x.png`（540×630@1×）

宽图：选项栏在右侧、1 px 描边分栏；窄图：选项栏换到示例区下方、无侧栏挤压（Auto → Minimal）。

## 五、发现 / 偏离

1. **页边距 24/56 是临时值**（登记 T84）；宽档未逐像素对拍。
2. **选项栏分隔是整圈 1 px 描边**，不是单边竖线：元素树 `Border` 只有整圈 stroke，缺「单边分隔线」能力。
3. **没有 monospace 标志**：`TextStyle` 无等宽字段，源代码用 `body_small`；要真等宽需字体栈 / 字形层支持。
4. **`snippet` 返回 `String`** 而非任务书写 `&'static str`：去公共缩进要逐行切片，静态切片做不到；每页一次，成本可忽略。
5. **GalleryV2 从 `Left` 改为 `Auto`**：540 截图在固定 320 pane 下只剩 164 px 内容，无法验收窄布局；
   Auto（de-a3）在 960 走 48 图标栏、540 走 Minimal，断言与截图都成立。
6. 侧栏背板宽度改为每帧跟随 `NavigationView::pane_width()`（`tick`），否则 48 图标栏下会露出 320 宽的背板。
7. `MetroExpander` 的展开箭头偏大（既有控件视觉），记入控件问题清单；未在本卡改。

## 六、给 dg-3 / dg-5 的写法

照抄 `pages/button.rs`：`page()` 只调 `install(p, SharedDemo::default())`；状态放 `Rc<RefCell<…>>`，
`example` 闭包里写 id，`on_action` 里按 id 分派；文案只加 `gallery` 域键（连字符命名，Fluent 不接受点号）。
