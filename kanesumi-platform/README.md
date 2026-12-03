![Kanesumi — Artwork by Project Arcturius](https://raw.githubusercontent.com/ProjectArcturius/Kanesumi/main/assets/branding/kanesumi-banner.png)

# kanesumi-platform

Kanesumi（矩隅）· 平台服务层：设置来源、portal、图标、通知、应用生命周期的统一请求-事件层。

不可用时一律回 `Unavailable { reason }`，不 panic、不阻塞 UI 线程；Linux 走 D-Bus，其余平台可编译但回不可用。
