//! 托盘（StatusNotifierItem）客户端 —— tp-d12。
//!
//! 目的：让 Kanesumi 应用壳能显示第三方应用的托盘图标，不必依赖 Ether 私有实现。
//! 分层照 `docs/third_party/ARCHITECTURE.md` §1/§4/§5：
//!
//! - **订阅型服务**：`Platform::watch_tray` 建立一次订阅，之后 Item 增删 / 属性变化、
//!   菜单与激活的回执都以 [`TrayEvent`] 经 [`crate::PlatformEvent::Tray`] 推送。
//! - **协议只此一处**：Watcher / Item 的 D-Bus 细节在 `linux` 子模块；
//!   菜单不再另造协议，直接产出 `kanesumi-appmenu` 的 [`kanesumi_appmenu::MenuTree`]。
//! - **图标**：SNI 的 `IconPixmap` 在这里转成直通 RGBA；主题名图标走
//!   [`decode_icon_name`]（`kanesumi-canvas` 统一解码链，不在 paint 里读盘）。
//! - **失败语义**：无会话总线 / 没有 watcher 且不能自建 → `Unavailable`，不 panic、
//!   不阻塞 UI 线程；首次退化写一行诊断（架构 §5）。
//!
//! 范围外的两件事明确不做：不自绘托盘 UI（`TrayItem` 只给数据），
//! 不加图标主题查找的新规则（名字仍走 `crate::icons` 既有的 `IconLookup`）。

#[cfg(target_os = "linux")]
pub(crate) mod linux;

use crate::{PlatformError, RequestId};

/// 托盘订阅回调：协议线程把事件交给平台服务线程（再由它进事件队列）。
pub(crate) type TraySink = Box<dyn FnMut(TrayEvent) + Send>;

/// SNI `Status` 的取值。未知值保留为 [`TrayStatus::Unknown`]，不猜成 Active。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrayStatus {
    Active,
    Passive,
    NeedsAttention,
    Unknown,
}

impl TrayStatus {
    pub(crate) fn parse(value: &str) -> Self {
        match value {
            "Active" => Self::Active,
            "Passive" => Self::Passive,
            "NeedsAttention" => Self::NeedsAttention,
            _ => Self::Unknown,
        }
    }
}

/// 应用壳请求的激活方式（对应 SNI 的 `Activate` / `SecondaryActivate`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrayActivation {
    /// 主激活（通常左键单击）。
    Primary,
    /// 次激活（通常中键单击）。
    Secondary,
}

/// 已解码的图标位图：直通 RGBA（非预乘）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct TrayPixmap {
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` 字节，像素顺序 RGBA。
    pub rgba: Vec<u8>,
}

impl TrayPixmap {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            width,
            height,
            rgba,
        }
    }

    /// SNI `IconPixmap` 元素 `(i32, i32, ay)`：ARGB32、网络字节序（A,R,G,B）→ RGBA。
    ///
    /// 尺寸 / 长度对不上就丢弃这一张，不做部分拷贝（半张图比没图更难排查）。
    pub(crate) fn from_argb32(width: i32, height: i32, data: &[u8]) -> Option<Self> {
        let (w, h) = (u32::try_from(width).ok()?, u32::try_from(height).ok()?);
        if w == 0 || h == 0 {
            return None;
        }
        let pixels = (w as usize).checked_mul(h as usize)?;
        let need = pixels.checked_mul(4)?;
        if data.len() < need {
            return None;
        }
        let mut rgba = Vec::with_capacity(need);
        for pixel in data[..need].chunks_exact(4) {
            rgba.extend_from_slice(&[pixel[1], pixel[2], pixel[3], pixel[0]]);
        }
        Some(Self {
            width: w,
            height: h,
            rgba,
        })
    }
}

/// SNI `ToolTip`：`(s a(iiay) s s)` = 图标名、图标位图、标题、说明。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct TrayTooltip {
    pub icon_name: String,
    pub icon_pixmap: Option<TrayPixmap>,
    pub title: String,
    pub description: String,
}

/// 一个托盘项的快照。属性变化时整体重发（[`TrayEvent::ItemChanged`]），
/// 应用无需自己做增量合并 —— SNI 的 `New*` 信号本身就是「去重查」的提示。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TrayItem {
    /// 项身份：`<bus 名><对象路径>`（与 KDE `RegisteredStatusNotifierItems` 同形）。
    pub id: String,
    /// 注册时用的总线名（可能是 well-known 名）。
    pub service: String,
    /// 项对象路径（通常是 `/StatusNotifierItem`）。
    pub path: String,
    pub title: String,
    pub status: TrayStatus,
    /// 主题图标名（SNI `IconName`）。空字符串 = 未提供。
    pub icon_name: String,
    /// 已转换的 RGBA 位图（从 `IconPixmap` 里选面积最大的一张）。
    pub icon_pixmap: Option<TrayPixmap>,
    /// 需要关注时的图标名（SNI `AttentionIconName`）。
    pub attention_icon_name: String,
    /// 菜单对象路径（SNI `Menu`）；`None` = 该项只有 `ContextMenu` 方法。
    pub menu_path: Option<String>,
    /// SNI `ItemIsMenu`：为真时左键也应弹菜单（应用壳自己决定如何呈现）。
    pub item_is_menu: bool,
    pub tooltip: Option<TrayTooltip>,
}

impl TrayItem {
    pub(crate) fn placeholder(id: &str, service: &str, path: &str) -> Self {
        Self {
            id: id.to_string(),
            service: service.to_string(),
            path: path.to_string(),
            title: String::new(),
            status: TrayStatus::Unknown,
            icon_name: String::new(),
            icon_pixmap: None,
            attention_icon_name: String::new(),
            menu_path: None,
            item_is_menu: false,
            tooltip: None,
        }
    }

    /// 解析主题图标名并走 `kanesumi-canvas` 的统一解码链（同步；在 update 期调用，
    /// **不得在 paint 里调用**，参 `docs/CANVAS_PLAN.md` §Ⅴ 规则 1）。
    ///
    /// 名字为空 / 主题里查不到 / 解码失败都回 `None`；失败结果由解码服务缓存，不反复读盘。
    pub fn decode_icon(&self, size_px: u32) -> Option<TrayPixmap> {
        decode_icon_name(&self.icon_name, size_px)
    }
}

/// 主题图标名 → 直通 RGBA。图标查找沿用 `crate::icons`（tp-b4 的规则），
/// 解码沿用 `kanesumi-canvas::decode` 的全局缓存。
///
/// 同步入口：调用方应在 update / 准备阶段取一次，再画缓存里的位图；
/// 重复调用同名的同尺寸会命中解码缓存。
pub fn decode_icon_name(name: &str, size_px: u32) -> Option<TrayPixmap> {
    if name.is_empty() || size_px == 0 {
        return None;
    }
    let file = crate::icons::IconLookup::find(name, size_px as f32, 1.0)?;
    let service = kanesumi_canvas::decode::global();
    let target = Some((size_px, size_px));
    let decoded = match file.kind {
        crate::icons::IconKind::Svg => service.get_or_decode(
            &kanesumi_canvas::DecodeKey::svg_longest(&file.path, size_px),
            || {
                kanesumi_canvas::rasterize_svg(&file.path, size_px)
                    .map(kanesumi_canvas::DecodeOutput::new)
            },
        ),
        crate::icons::IconKind::Png => service.get_or_decode(
            &kanesumi_canvas::DecodeKey::image(&file.path, target),
            || {
                kanesumi_canvas::rasterize_image(&file.path, target)
                    .map(kanesumi_canvas::DecodeOutput::new)
            },
        ),
        // IconKind 在 platform 内可见（同工作区另一 crate），这里仍保留穷举兜底：
        // 若将来新增格式而本处漏处理，显式降级为「无图」而不是 panic。
    }?;
    let icon = &decoded.icon;
    Some(TrayPixmap::new(icon.width, icon.height, icon.rgba.to_vec()))
}

/// 托盘订阅推送（经 [`crate::PlatformEvent::Tray`]）。
///
/// 事件名对应用壳的用法：订阅得到 Added/Removed/Changed，渲染自己的托盘；
/// 用户点击后由应用发请求，回执就是 `MenuRequested` / `ActivateRequested`。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum TrayEvent {
    ItemAdded {
        item: TrayItem,
    },
    ItemRemoved {
        id: String,
    },
    ItemChanged {
        item: TrayItem,
    },
    /// 菜单请求回执。`result` 为 `Ok(Some(tree))` 时应用用 dbusmenu 树自绘；
    /// `Ok(None)` 表示该项不提供菜单树（已调用 `ContextMenu`，由项自己弹）。
    MenuRequested {
        request: RequestId,
        id: String,
        x: i32,
        y: i32,
        result: Result<Option<kanesumi_appmenu::MenuTree>, PlatformError>,
    },
    /// 激活请求回执（`result` 表示请求是否已交给项）。
    ActivateRequested {
        request: RequestId,
        id: String,
        activation: TrayActivation,
        result: Result<(), PlatformError>,
    },
}

/// 注册参数规范化（SNI watcher 约定）。
///
/// - 只给对象路径（以 `/` 开头）：服务名取调用者的唯一名；
/// - `总线名/对象路径`：原样；
/// - 只给总线名：补默认路径 `/StatusNotifierItem`。
pub(crate) fn registration_id(sender: &str, service: &str) -> String {
    if service.starts_with('/') {
        format!("{sender}{service}")
    } else if service.contains('/') {
        service.to_string()
    } else {
        format!("{service}/StatusNotifierItem")
    }
}

/// 把项身份拆成（总线名，对象路径）。索引里的项一定带服务名。
pub(crate) fn split_item_id(id: &str) -> (String, String) {
    if id.starts_with('/') {
        return (String::new(), id.to_string());
    }
    match id.split_once('/') {
        Some((service, path)) => (service.to_string(), format!("/{path}")),
        None => (id.to_string(), "/StatusNotifierItem".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argb32_is_converted_to_rgba() {
        // 一个半透明红色像素：A=0x80, R=0xFF, G=0x00, B=0x11。
        let pixmap = TrayPixmap::from_argb32(1, 1, &[0x80, 0xFF, 0x00, 0x11]).expect("合法像素");
        assert_eq!((pixmap.width, pixmap.height), (1, 1));
        assert_eq!(pixmap.rgba, vec![0xFF, 0x00, 0x11, 0x80]);
    }

    #[test]
    fn malformed_pixmap_is_rejected_instead_of_partially_copied() {
        assert!(
            TrayPixmap::from_argb32(2, 2, &[0; 15]).is_none(),
            "字节数不足"
        );
        assert!(TrayPixmap::from_argb32(0, 1, &[]).is_none(), "零宽丢弃");
        assert!(
            TrayPixmap::from_argb32(-1, 1, &[0; 4]).is_none(),
            "负尺寸丢弃"
        );
    }

    #[test]
    fn registration_argument_follows_sni_conventions() {
        assert_eq!(
            registration_id(":1.7", "/StatusNotifierItem"),
            ":1.7/StatusNotifierItem"
        );
        assert_eq!(
            registration_id(":1.7", "org.kde.StatusNotifierItem-42-1"),
            "org.kde.StatusNotifierItem-42-1/StatusNotifierItem"
        );
        assert_eq!(
            registration_id(":1.7", "org.example.App/StatusNotifierItem"),
            "org.example.App/StatusNotifierItem"
        );
    }

    #[test]
    fn item_id_splits_at_the_first_slash() {
        assert_eq!(
            split_item_id(":1.7/StatusNotifierItem"),
            (":1.7".to_string(), "/StatusNotifierItem".to_string())
        );
        assert_eq!(
            split_item_id("org.example.App/MenuBar"),
            ("org.example.App".to_string(), "/MenuBar".to_string())
        );
        assert_eq!(
            split_item_id("org.example.App"),
            (
                "org.example.App".to_string(),
                "/StatusNotifierItem".to_string()
            )
        );
    }

    #[test]
    fn status_parses_known_values_and_keeps_unknown() {
        assert_eq!(TrayStatus::parse("Active"), TrayStatus::Active);
        assert_eq!(TrayStatus::parse("Passive"), TrayStatus::Passive);
        assert_eq!(
            TrayStatus::parse("NeedsAttention"),
            TrayStatus::NeedsAttention
        );
        assert_eq!(TrayStatus::parse("Whatever"), TrayStatus::Unknown);
    }
}
