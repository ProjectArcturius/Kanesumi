# tp-b1 主选区（primary selection）报告（2026-12-02）

> 任务书：`docs/third_party/tasks/tp-b1-clipboard.md`。本文只记主选区切片；
> 文本剪贴板已于 2026-12-02 先行合入（`9293519` / `d3a28c3`）。

## 一、结论

`zwp_primary_selection_device_manager_v1` 端到端接通：控件选中即写主选区、
`MetroTextBox`（含密码框）中键粘贴；密码框不写主选区。用 Ether 无头会话 +
`wl-copy` / `wl-paste --primary` 双向实跑通过。

## 二、交付

| 层 | 改动 |
|---|---|
| 元素树 | `Tree::set_primary_text` / `primary_text`；`EventCtx::primary_text`；已有 `PrimarySelectionWrite` 接上宿主 |
| 旧 App / TreeApp | 新增 `primary_text` / `on_primary_text` / `take_primary_copy` 默认方法；`TreeHost` 拦截 `PrimarySelectionWrite` 并注入各树（主表面 + 浮层） |
| 控件 | `MetroTextBox`：PointerUp / KeyDown 后按当前选区写主选区；Middle 按下在指针处粘贴。`MetroTextEditor` / `MetroSelectableText` 同样选中即写。密码框经掩码分支禁止写 |
| 协议端 | `Shell` 绑定 primary manager / device / offer / source；selection 变化后台线程读管道；写出提供 `text/plain;charset=utf-8` / `text/plain` / `UTF8_STRING` |
| Gallery | Input 页 TextBox 的主选区写入与中键粘贴示范（旧 App 路径在 `update` 收口同步） |

### 新增公共项

- `kanesumi_element::Tree::set_primary_text(&mut self, impl Into<String>)`
- `kanesumi_element::Tree::primary_text(&self) -> Option<&str>`
- `kanesumi_element::EventCtx::primary_text(&self) -> Option<String>`
- `App::primary_text` / `App::on_primary_text` / `App::take_primary_copy`
- `TreeApp::primary_text` / `TreeApp::on_primary_text` / `TreeApp::take_primary_copy`

均带默认实现，旧实现者无需改动；`docs/API_SURFACE.txt` 已按闸门重新生成并逐行复核。

## 三、验收

```text
cargo test --offline --workspace
  全绿（此前恒红的 size_discipline / token_discipline 两处既有违例已各自单独提交修复）。
cargo test --offline -p kanesumi-harness --lib -- --test-threads=1
  275 passed / 0 failed（font_mmap 的硬编码 Debian 路径已改为按本机字体链解析）。
cargo test --offline -p kanesumi-controls --lib
  1075 passed / 0 failed（新增 3 条：选中写主选区 / 中键粘贴 / 密码框禁写）。
cargo test --offline -p kanesumi-element --test api_surface
  1 passed。

cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard（Ether 仓）
  Finished（五个消费方不被新增公共项破坏）。
cargo clippy -p kanesumi-gallery -p kanesumi-controls -p kanesumi-harness --all-targets
  新增行无告警（仅既有 split_button unused variable）。
```

端到端（Ether 无头，无伴生进程，`size 1536x960`）：

```text
# 写入：Gallery Input 页 TextBox 选中 “Kanesumi”
sh -c 'wl-paste --primary > …/write.txt'   →  write.txt = Kanesumi

# 读取：外部 wl-copy --primary 写入「外部主选区」，再在 TextBox 中键粘贴
截图 `middle.png` → 文本变为 Kanesu外部主选区mi
```

截图：`~/.local/state/ether/tp-b1-primary-2026-12-02/`（写入选中、中键粘贴）。

### 附带修复的既有闸门

- `tests/size_discipline.rs`：text_editor 四个裸尺寸常量收编 `kanesumi_core::sizes`（`230bc9a`）。
- `tests/token_discipline.rs`：两处 `with_alpha(0.6)` 改用 `MetroIndication::base_medium`（值相同）。
- `tests/item_order.rs`：cursor-shape Dispatch 实现移到测试模块之前。

## 四、未做 / 已知缺口

- **图片 / `text/uri-list`**：未做透传；当前 write 侧只提供文本 MIME。
- **`PlatformEvent::Selection`**：任务书要求把可用 MIME 列表推给应用；本轮只接到
  `App::on_primary_text` / `on_clipboard_text`，未新增平台事件变体（需要把 Wayland
  选择事件接进 `kanesumi-platform` 的事件队列，独立切片）。
- **无 serial 的失败语义**：当前与其他剪贴板请求一致——保留请求到下一次输入，
  没有回 `PlatformError::Failed`。
- **GTK/Qt 互转、t14p 真机**：未跑；本轮证据是 Ether 无头 + `wl-clipboard 2.3.0`。
- Gallery 的旧 `App` 路径在 `update` 里同步选区；`TreeApp` 路径由 `TreeHost` 动作拦截，
  两条路径都有单测。
