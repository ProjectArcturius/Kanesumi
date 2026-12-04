# de-a1 · 控件默认样式层 —— 交付报告

> 上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §二、§三-1；任务书 `docs/elegance/tasks/de-a1-default-style.md`。
> 分支 `oc/de-a1`。本报告只写实测结果；论证过但没跑过的一律标「未验证」。

## 结论

✅ 计划 §三-1 的「默认样式层」已落地：`Align::Auto` + `Widget::default_align()`，11 个控件按
WinUI 2 `generic.xaml` 真值覆写，`Label` 竖向 Center（有意偏离）。五条验收命令全部 exit 0；
clippy 新增告警 0（核对方法见 §三）。

## 一、改了哪些文件

### kanesumi-element（框架）

| 文件 | 改动 |
|---|---|
| `src/props.rs` | `Align` 增 `Auto` 并成为 `#[default]`；`LayoutProps::default()` 的 `h_align` / `v_align` 改 `Auto`。 |
| `src/widget.rs` | 新增 `Widget::default_align(&self) -> (Align, Align)`，缺省 `(Stretch, Stretch)`（旧行为）。 |
| `src/tree.rs` | arrange 用 `resolve_default_align` 把 `Auto` 解析成该节点控件的 `default_align()`，再传 `resolve_axis`；`resolve_axis` 对裸 `Auto` 按 `Stretch` 兜底（两处 match 各加中文注释）；从未量测过的节点（`last_available == None`）的 `Auto` 同样按 `Stretch` 兜底。 |
| `src/placement.rs` | `align_x` / `align_y` 的 `Auto` 与 `Stretch` 同臂（贴起始边），各加一行中文注释。 |
| `src/widgets/label.rs` | `default_align = (Stretch, Center)`；单行（`!wrap`）绘制矩形改为「高 = measure 同源块高、竖向居中于 `ctx.rect()`」，`wrap` 维持贴顶；`measure` 一行未动。 |

### kanesumi-controls（控件默认样式，只按下表覆写）

| 控件 | `default_align` | 文件 |
|---|---|---|
| `MetroButton` | `(Start, Center)` | `src/button.rs` |
| `MetroIconButton` | `(Start, Center)` | `src/icon_button.rs` |
| `MetroDropDownButton` | `(Start, Center)` | `src/drop_down_button.rs` |
| `MetroSplitButton` | `(Start, Center)` | `src/split_button.rs` |
| `MetroCheckBox` | `(Start, Center)` | `src/check_box.rs` |
| `MetroSwitch` | `(Start, Center)` | `src/switch.rs` |
| `MetroCalendarDatePicker` | `(Start, Center)` | `src/calendar_date_picker.rs` |
| `MetroDropdownMenu`（ComboBox） | `(Start, Start)` | `src/dropdown_menu.rs` |
| `MetroAutoSuggestBox` | `(Stretch, Start)` | `src/auto_suggest_box.rs` |
| `MetroProgressBar` | `(Stretch, Center)` | `src/progress.rs` |
| `MetroProgressRing` | `(Center, Center)` | `src/progress.rs` |

表外控件一个没动；控件的 `measure` / 内部绘制几何、主题值、`form.rs` 既有显式 `with_h_align` 均未改。

### 测试夹具显式化（断言一行未改）

见 §四：`navigation_view.rs` 与 `scroll_view.rs` 的三处旧测试原先隐含依赖「默认 Stretch」，
只把该假设写成显式 `with_h_align(Align::Stretch)` / `with_v_align(Align::Stretch)`，断言原样保留。

## 二、新增测试

| crate / 文件 | 测试名 | 断言 |
|---|---|---|
| `kanesumi-element/tests/tree.rs` | `widget_default_align_positions_child_in_column_stack` | 覆写 `(Start, Center)` 的控件在 200×100 列 Stack：宽 = 80（量测宽）、x = 0（父内容左缘）。 |
| 同上 | `widget_default_align_centers_child_in_row_stack` | 同控件在 100 高行 Stack：高 = 24、`center_y = 50`（±0.5）。 |
| 同上 | `explicit_local_align_overrides_widget_default` | 显式 `with_h_align(Stretch)` 覆盖控件默认 Start，宽 = 200（本地值优先）。 |
| 同上 | `label_defaults_to_vertical_center_in_row_stack` | Label 在 64 高行 Stack（旁有 64 高定高 Border）：`\|center_y − 32\| ≤ 0.5`。 |
| 同上 | `label_paints_single_line_centered_in_taller_slot` | 本地 Stretch 让 rect 保持 64 高时，Text 命令矩形高 < 64 且 `center_y = 32`（绘制期双保险）。 |
| `kanesumi-controls/src/button.rs` | `default_align_keeps_measured_width_and_centers_in_row` | 只 `tree.insert` 的 `MetroButton::new("确定")`：400 宽列 Stack 里宽 < 400 且 = 量测宽；64 高行 Stack 里 `center_y = 32`（±0.5）。 |

## 三、验收（任务书五条，原样执行）

| 命令 | exit | 汇总行 |
|---|---|---|
| `cargo test -q -p kanesumi-element` | 0 | `169 passed`（lib）、`62 passed`（tests/tree.rs，含新增 5 条）；其余 target 全 ok |
| `cargo test -q -p kanesumi-controls` | 0 | `1115 passed`（lib）；18 个 target 全 ok |
| `cargo test -q -p kanesumi-structure -p kanesumi-gallery` | 0 | `49 passed`、`32 passed`；其余 0 测试 target 全 ok |
| `cargo test -q -p kanesumi-element --test api_surface` | 0 | `1 passed` |
| `cargo clippy -q -p kanesumi-element -p kanesumi-controls --all-targets` | 0 | 43 条告警，与基线逐条相同 → **新增告警 0** |

`api_surface` 未重新生成：扫描是**行级签名**（`docs/API_SURFACE.txt:1317` 只有 `pub enum Align { [NE]`，
不记录变体；trait 的默认方法体也不在快照里），本次只加变体与 trait 默认方法，签名行零变化。
「没红」的依据是命令 exit 0，不是「人工判断不影响」。

**新增告警 0 的核对法**：`git stash push -u` 后在基线跑同一条 clippy，再 `git stash pop`；
把两份输出按（文件, `warning:` 消息）多重集比对：基线 43、改动后 43、新增 0、消失 0。
改动文件里现存的告警（如 `kanesumi-element/tests/tree.rs` 的 `unused variable: i`、
各控件测试里的 `collapsible_if`）在基线同样存在。

## 四、受影响的旧测试（3 条；断言未改，只显式化夹具）

| 测试 | 红的原因 | 处理 |
|---|---|---|
| `kanesumi-controls::navigation_view::tree_tests::label_child_fills_content_rect` | 断言「Label 子节点铺满 content_rect」，即旧默认 `v_align = Stretch`；`Label` 现在竖向 Center，rect 高 22、居中（实测 y=331）。 | 夹具给 Label 显式 `with_v_align(Align::Stretch)`；断言原样。容器契约（子节点排进 content_rect）保持不变，Label 新默认由 §二 新测试覆盖。 |
| `kanesumi-controls::scroll_view::tree_tests::content_outside_viewport_is_neither_hit_nor_contained_violation` | 在 `(50, 5)` 命中 `items[1]`，隐含依赖按钮横向拉满；`MetroButton` 现在默认 Start，宽 = 量测宽（< 50），命中落到容器。 | 夹具给滚动项显式 `with_h_align(Align::Stretch)`（本组测滚动裁剪 / 命中换算）；断言原样。 |
| `kanesumi-controls::scroll_view::tree_tests::composed_offset_event_drives_hit_without_resubmit` | 同上，同一个 `(50, 5)` 命中点。 | 同上。 |

另有一处**框架兜底**（不是改测试）：`kanesumi-element/tests/tree.rs::click_on_child_label_is_delivered_to_interactive_ancestor`
的测试桩按钮不在 measure 步量测子节点，Label 的 `desired` 是零；`Center` 会把零期望尺寸排成零矩形
（实测 100×0，`Rect::contains` 因空矩形不命中）。处理：**从未量测过的节点**（`last_available == None`）
`Auto` 按 `Stretch` 兜底（与「拿不到 widget 默认样式 → Stretch」同一规则），不新增量测、不碰
「收起态 Expander 子节点不量测」的既有契约（`expander.rs::child_not_remeasured_during_animation` 仍绿）。

## 五、四态

- ✅ **已完成并验证**：§一 全部代码、§二 全部新增测试、§三 五条验收。
- ⚠️ **需你过目**：§四 三处夹具显式化（断言未改，但确实动了旧测试的构造）；§四末尾的「未量测 → Stretch」
  兜底是任务书字面之外的兼容决定（不加则上面那条 element 旧测试红）。
- ❌ **失败项**：无。
- 🚫 **阻塞项**：无（任务书五条验收全绿）。

## 六、还没做 / 没验证

- **没跑 `cargo test --workspace`**：`assets/kanesumi-assets` 子模块在本机未初始化（`git submodule status`
  显示 `-`），`kanesumi-anim` 的 `tokens_match_assets` 编译期读不到
  `assets/kanesumi-assets/generated/rust/tokens_generated.rs`，整个 workspace 测试跑不起来。这是环境/既有
  问题，与本改动无关；任务书五条验收不含 `kanesumi-anim`。
- **harness 全量测试 2 条红**（`errors::tests::*`，JSON 落盘用例）：在**基线提交**上同样红（`git stash` 后
  实测 1 条红、2 条红随并行度变化），是既有全局日志路径的测试串扰，与本改动无关；不在任务书验收范围。
- **没做目视 / 截图验收**：本机无合成器会话，Gallery 未跑；`Label` 居中与各控件默认摆放只有上面
  的矩形 / 命令断言，**视觉效果未验证**。
- **`Label` 绘制期「槽比块矮」分支未单测**：代码取 `max(0)` 贴顶（与省略号贴顶一致），只有论证，没有用例。
- **未量测节点的兜底只覆盖 `Auto`**：显式 `Start` / `Center` 的未量测节点仍会得到零矩形（旧行为，未改）。

## 七、需要你做的

1. 过目 §四 三处夹具改动：若你要求「旧测试一律不许动」，这三处可回退，但
   `cargo test -p kanesumi-controls` 会红 3 条 —— 需要你裁定是改测试还是改规格。
2. 决定是否 follow-up 把这三条旧测试改写成断言新默认（现在它们验的是「容器给对槽位」，不再验默认摆放）。
3. 计划 §六 的状态表仍写 de-a1「已派」，按「改计划结论要用户点头」的约定我没动它。
