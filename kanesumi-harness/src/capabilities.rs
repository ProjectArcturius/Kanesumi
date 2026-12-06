//! capabilities —— 启动时汇总一次的 Wayland 能力表（任务书 tp-a6 / 架构 §2）。
//!
//! 只回答「这个合成器提供什么」，不猜桌面名、不读 `XDG_CURRENT_DESKTOP`。应用经
//! `TreeApp::on_capabilities` 在首帧前拿到一份只读快照，据此决定要不要读 Ether 配置、
//! 开不开合成图层、显示哪种窗户装饰。`#[non_exhaustive]`：以后加字段不破坏匹配。
//!
//! 为什么由外壳汇总而不是让应用自己 bind：同一进程里每个 app 都去 bind 一遍全局对象，
//! 既浪费协议往返，也会让「有没有这个能力」散落在各应用里；外壳已经在 `Shell::new`
//! 里做过全部绑定，顺手记一张表最便宜。

use std::collections::HashSet;
use wayland_client::globals::GlobalList;

/// 一份只读能力快照。字段全是「有没有」，版本号只在需要时再补。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Capabilities {
    /// 合成器提供 `zxdg_decoration_manager_v1`（服务端装饰协商）。
    pub server_decorations: bool,
    /// 有 Ether 私有全局（`ether_composition_manager_v1`）。
    pub ether: bool,
    /// 合成图层 / 合成器侧动画是否可用（`ether_composition_manager_v1`）。
    /// 全局在**且**实际绑定成功才为 true：`Shell::new` 建好管理器后按 `manager.is_some()`
    /// 修正这一位，避免「全局在、bind 失败」时树侧仍去建层。参 perf-1206 §做什么-2。
    pub composition_layers: bool,
    /// 有 `ether_backdrop_v1`（合成器侧背板模糊 / 着色）。
    pub backdrop: bool,
    /// 有 `ext_background_effect_manager_v1`（合成器侧背后模糊，ac-1k）。
    /// 是否真的支持 blur 由该全局的 capabilities 事件决定，这里只表示全局在。
    pub background_effect: bool,
    /// 有 `wp_fractional_scale_manager_v1`。
    pub fractional_scale: bool,
    /// 有 `wp_viewporter`。
    pub viewporter: bool,
    /// 有 `wp_cursor_shape_manager_v1`（B 波接线前通常是 false）。
    pub cursor_shape: bool,
    /// 有 `wl_data_device_manager`（剪贴板 / 拖放的底座）。
    pub data_device: bool,
    /// 有 `zwp_primary_selection_device_manager_v1`。
    pub primary_selection: bool,
    /// 有 `xdg_activation_v1`。
    pub xdg_activation: bool,
    /// 有 `zwlr_layer_shell_v1`。
    pub layer_shell: bool,
    /// 有 `zwp_text_input_manager_v3`。
    pub text_input_v3: bool,
}

impl Capabilities {
    /// 从已完成的注册表列表汇总（`Shell::new` 调用一次）。
    pub(crate) fn from_globals(globals: &GlobalList) -> Self {
        let interfaces: Vec<String> = globals
            .contents()
            .with_list(|list| list.iter().map(|global| global.interface.clone()).collect());
        Self::from_interfaces(interfaces.iter().map(String::as_str))
    }

    /// 纯函数：从接口名集合汇总（单测用，不碰 Wayland）。
    fn from_interfaces<'a>(interfaces: impl IntoIterator<Item = &'a str>) -> Self {
        let names: HashSet<&str> = interfaces.into_iter().collect();
        let has = |name: &str| names.contains(name);
        Self {
            server_decorations: has("zxdg_decoration_manager_v1"),
            ether: has("ether_composition_manager_v1"),
            composition_layers: has("ether_composition_manager_v1"),
            backdrop: has("ether_backdrop_v1"),
            background_effect: has("ext_background_effect_manager_v1"),
            fractional_scale: has("wp_fractional_scale_manager_v1"),
            viewporter: has("wp_viewporter"),
            cursor_shape: has("wp_cursor_shape_manager_v1"),
            data_device: has("wl_data_device_manager"),
            primary_selection: has("zwp_primary_selection_device_manager_v1"),
            xdg_activation: has("xdg_activation_v1"),
            layer_shell: has("zwlr_layer_shell_v1"),
            text_input_v3: has("zwp_text_input_manager_v3"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_present_and_absent_interfaces() {
        let caps = Capabilities::from_interfaces([
            "wl_compositor",
            "wl_data_device_manager",
            "ether_composition_manager_v1",
            "ether_backdrop_v1",
            "zwlr_layer_shell_v1",
        ]);
        assert!(caps.ether);
        assert!(caps.composition_layers);
        assert!(caps.backdrop);
        assert!(!caps.background_effect);
        assert!(caps.layer_shell);
        assert!(caps.data_device);
        assert!(!caps.server_decorations);
        assert!(!caps.cursor_shape);
        assert!(!caps.xdg_activation);
        assert!(!caps.fractional_scale);
        assert!(!caps.viewporter);
        assert!(!caps.primary_selection);
        assert!(!caps.text_input_v3);
    }

    #[test]
    fn background_effect_global_is_its_own_capability() {
        let caps =
            Capabilities::from_interfaces(["wl_compositor", "ext_background_effect_manager_v1"]);
        assert!(caps.background_effect, "全局在只表示可问 capabilities，不代表 blur 位已置");
        assert!(!caps.backdrop, "合成器侧模糊不等于 Ether 背板");
    }

    #[test]
    fn non_ether_desktop_is_all_false_for_private_globals() {
        let caps = Capabilities::from_interfaces([
            "wl_compositor",
            "xdg_wm_base",
            "wl_shm",
            "wp_fractional_scale_manager_v1",
            "wp_viewporter",
            "zwp_text_input_manager_v3",
        ]);
        assert!(!caps.ether);
        assert!(!caps.composition_layers);
        assert!(!caps.backdrop);
        assert!(!caps.background_effect);
        assert!(!caps.layer_shell);
        assert!(caps.fractional_scale);
        assert!(caps.viewporter);
        assert!(caps.text_input_v3);
    }
}
