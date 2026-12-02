# tp-b5b：生命周期收尾（动作分发、发起方令牌、多窗口激活、入口文件生成）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L1 第 4 张，分支 `tp/b5b`）。Linux。**新增公共项。**

## 为什么

`reports/tp-b5.md` §四：`ActivateAction` 只记日志；应用拉起别的程序（「用默认程序打开」「在新窗口打开」）时
不能申请激活令牌，被拉起的窗口在 GNOME / KDE 上拿不到焦点；浮层 / 多窗口只激活主表面；
`DBusActivatable=true` 所需的 `.desktop` 与 D-Bus service 文件只写在 DEV_GUIDE 里，开发者要手抄。

## 做什么

1. **动作分发**：`ActivateAction(name, params, platform_data)` 转成应用事件（动作名 + 参数），
   应用注册过的动作才分发，未注册的写日志并忽略。参数先只支持 GVariant 的字符串 / 布尔 / 整数，其余记未支持。
2. **发起方令牌**：`xdg_activation_v1.get_activation_token` 申请令牌（带当前 serial 与表面），结果走事件；
   应用拿令牌后经环境变量 `XDG_ACTIVATION_TOKEN` 或门户 `activation_token` 选项交给被拉起方。
   tp-b6 的 `open_uri` 自动带上令牌。
3. **多窗口**：激活请求指向哪个窗口就激活哪个表面，不再固定主表面。
4. **入口文件生成**：`kanesumi-cli` 加子命令（命名照现有子命令风格），按 `app_id` 生成
   `<app_id>.desktop`（含 `DBusActivatable=true`）与 `<app_id>.service`，只写到指定目录，不装进系统。
5. 无会话总线时（单实例开启）：降级为普通多实例启动并写一条诊断，不崩溃。实跑一次。

## 允许改动

`kanesumi-platform/src/app/`、`kanesumi-platform/src/portal/`（仅带令牌）、`kanesumi-harness/src/platform.rs`（激活部分）、
`kanesumi-harness/src/app.rs`、`kanesumi-harness/src/tree_host.rs`、`kanesumi-cli/src/`、`docs/DEV_GUIDE.md`（平台服务小节）。

## 验收

```text
cargo test -p kanesumi-platform --lib
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-cli
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-cli --all-targets
```

- 实跑（`dbus-run-session` 下，照 tp-b5 报告的方式）：`gdbus call ... ActivateAction 'quit' [] {}` 到达应用事件；
  无总线环境（`env -u DBUS_SESSION_BUS_ADDRESS`）启动单实例 Gallery 不崩，贴诊断行。
- 生成的 `.desktop` 过 `desktop-file-validate`（没装就写「未运行」）。
