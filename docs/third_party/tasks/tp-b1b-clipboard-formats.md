# tp-b1b：剪贴板格式补全（兼容 MIME、uri-list、图片、选择事件）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L1 第 2 张，分支 `tp/b1b`）。Linux。**新增公共项。**

## 为什么

`reports/tp-b1.md`、`reports/tp-b1-primary.md` §未做：写出只提供 `text/plain;charset=utf-8` 一种，
老 X11 应用（经 Xwayland）认 `UTF8_STRING` / `TEXT`；文件管理器复制的文件是 `text/uri-list`，读不到；
图片不能复制粘贴；应用拿不到「剪贴板里有哪些格式」，没法决定粘贴按钮是否可用。

## 做什么

1. **写出时多报格式**：文本同时 offer `text/plain;charset=utf-8`、`text/plain`、`UTF8_STRING`、`TEXT`、`STRING`，
   同一份 UTF-8 数据。剪贴板与主选区两条路径一致。
2. **读入 `text/uri-list`**：解析成 URI 列表（忽略 `#` 注释行，CRLF 分隔，照 RFC 2483）。
3. **图片**：读 / 写 `image/png` 原始字节（不解码，不新增依赖）。
4. **选择事件**：`kanesumi-platform` 新增事件变体（命名照现有事件风格，`#[non_exhaustive]`），
   携带可用 MIME 列表，剪贴板 / 主选区变化时推给应用。
5. 公共接口照架构 §6「句柄 + 属性 + 事件」：读按 MIME 请求、结果走事件，不新增同步阻塞读。

## 允许改动

`kanesumi-harness/src/clipboard.rs`、`kanesumi-harness/src/platform.rs`（剪贴板 / 主选区部分）、`kanesumi-harness/src/app.rs`、
`kanesumi-harness/src/tree_host.rs`；`kanesumi-platform/src/`（事件定义）；`kanesumi-element`（仅当剪贴板动作需要新变体）。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-platform --lib
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-harness -p kanesumi-platform --all-targets
```

- 单测：uri-list 解析（注释、空行、CRLF）；MIME 选择优先级；图片字节往返。
- 无头实跑（照 tp-b1-primary 的方式，`wl-clipboard`）：
  `wl-paste --list-types` 显示五种文本 MIME；`printf 'file:///etc/hosts\r\n' | wl-copy -t text/uri-list` 后应用收到 1 条 URI；
  `wl-copy -t image/png < x.png` 后应用读到的字节与文件一致（贴 sha256）。
