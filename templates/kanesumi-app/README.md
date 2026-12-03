# Kanesumi 应用模板

一个能编、能跑的完整小应用，覆盖第三方应用起步要用的全部形状：

| 位置 | 内容 |
|---|---|
| `src/main.rs` | `TreeApp` 实现：两页导航（改 `visible`，不重建树）、表单（`form::Form`）、列表（`MetroList`）、系统通知（`Platform` 请求 / 事件） |
| `Cargo.toml` | 只依赖发布名单内的 crate；`[patch.crates-io]` 指向本仓路径，模拟「已发布」 |
| `packaging/` | 由 `kanesumi entry` 生成的 `.desktop` 与 `.service`（`DBusActivatable=true`） |

## 怎么用

1. 整目录复制到仓外（例 `~/kt/tpl-test/kanesumi-app`）。
2. 改 `Cargo.toml` 里 `[patch.crates-io]` 的四个 `path`，指向你本地的 Kanesumi 检出。
3. `cargo build --release`，然后 `./target/release/kanesumi-app-template`。

完整步骤（含三个桌面上的运行与打包）见 Kanesumi 仓 `docs/GETTING_STARTED.md`。
命令里用到的 `kanesumi` 工具链从同一检出构建：`cargo run -p kanesumi-cli -- <子命令>`。

## 换成一个自己的应用

1. 改 `APP_ID` 常量与 `AppConfig` 里的标题、尺寸；
2. 改 `build_form_page` / `build_list_page` 的内容与 `on_action` 的动作分派；
3. 用新 `APP_ID` 重新生成入口文件：

   ```bash
   cargo run -p kanesumi-cli -- entry org.example.myapp \
       --exec /usr/bin/kanesumi-app-template --name "我的应用" --dir packaging
   ```
