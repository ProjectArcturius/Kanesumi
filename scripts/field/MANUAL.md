# tp-a8 · 真会话手工清单（GNOME / KDE 各一次）

> 给**用户**看的一页。脚本 `scripts/field/run_all.sh` 只能在无头合成器里跑；
> 真会话里没有合成器级指针注入通道（GNOME/KDE Wayland 不给，ydotool 要走 root 的 uinput），
> 所以下面这些只能你亲手点一下，脚本负责在正确时刻自动截图、自动落日志。
> **全程不需要回传任何东西**：跑完把目录路径告诉维护者即可。
>
> 依据：`docs/third_party/tasks/tp-a8-field-checklist.md` §做什么 2。

## 一、跑什么

在 **GNOME（一次）** 与 **KDE Plasma（一次）** 的会话终端里各贴一次：

```bash
bash scripts/field/real_session.sh --app /path/to/kanesumi-gallery
# 应用在 PATH 里时可以省略 --app
```

产物落在 `~/.local/state/kanesumi-field/<日期>-<桌面>/`（持久路径，重启不丢）：

| 文件 | 要看什么 |
|---|---|
| `01-default-decorations.png` | 缺省外观：只有一条**系统**标题栏 |
| `02-client-side-decorations.png` | `KANESUMI_CSD=client`：Kanesumi 自绘标题栏（− □ ✕），**没有第二条**系统标题栏 |
| `03-after-drag-resize.png` | 你手动拖过 / 缩过之后：位置与尺寸真的变了 |
| `04-clipboard-pasted.png` | 文本框里出现「GTK4真机会话文本」 |
| `05-file-drop.png` | 从文件管理器拖文件进来后，状态行显示「拖入 text/uri-list: file:///…」 |
| `06-portal-file-chooser.png` | 文件选择框**挂在窗口上**（有父窗口），不是孤立窗口 |
| `env.txt` / `steps.log` / `gtk-*.log` | 桌面名、会话类型、每步证据 |

脚本会在每步先说一句「接下来 N 秒」再停住；提示「请动手」时照着做，其余时间什么都不用做。

## 二、每一项为什么脚本做不了

| 项 | 为什么必须真会话 | 这一步在截图里看什么 |
|---|---|---|
| CSD / SSD 外观 | 无头只有 sway（服务端装饰）/ weston（客户端装饰）两个样本，GNOME 与 KDE 的真实装饰策略与阴影几何不同 | 有没有**两条标题栏**、按钮是否可点 |
| 拖动 / 缩放 | 合成器级指针注入在 GNOME/KDE Wayland 下不存在；XTEST/flake 注入的替代方案都要动真实输入设备 | 拖完 / 缩完窗口是否真的动了、内容有没有错位 |
| 剪贴板 / 主选区 | 无头 sway 的 seat 需要脚本自己挂虚拟键盘才有焦点；真会话里由桌面提供，才是「正常路径」 | 粘贴出来的文字是否正确 |
| 拖放互通 | 无头对拍用的是自写 GTK4 源；真机这一步要看 **Nautilus / Dolphin 实拖** | 状态行有没有出现 uri-list |
| portal 文件选择框 | 门户对话框要会话里的用户授权，且要看**父窗口绑定**（xdg-foreign） | 对话框是否贴着窗口、Esc 能否取消 |
| 悬停关闭键 | 无头四家都没有可用注入口（tp-a7 §3 已逐条实测） | 鼠标移到 ✕ 上有没有悬停态 |

## 三、有问题怎么记

- **不要自己改代码**。截图与 `steps.log` 就是证据。
- 明显的视觉错误（两条标题栏、按钮失效、对话框悬空、粘贴乱码）记在报告
  `docs/third_party/reports/tp-a8.md` 的「真会话回填」表里，标明桌面（GNOME 51 / Plasma 6.x）
  与会话类型（Wayland / X11）。

## 四、无头那一半的结果在哪

`scripts/field/run_all.sh <持久输出目录>` 的产物（`results.tsv`、`cases/*/shots/`、`geometry.txt`）
已经由维护者跑过；本页只补「真会话才能做」的那几条，不重复无头项。
