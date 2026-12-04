// Gallery 的侧栏亚克力只取应用内的底纹。用低色差的底纹保持 Kanesumi 的中性层级，
// 普通 Wayland 会话也能看到同样的模糊、着色和细颗粒。参 Kanesumi 设计 §Ⅵ-5。

use std::sync::Arc;

use kanesumi_canvas::{Acrylic, Icon, Scene, backdrop};
use kanesumi_core::appearance::Backdrop;
use kanesumi_core::{Color, ColorScheme, MetroTheme, Rect};

const TEXTURE_WIDTH: u32 = 192;
const TEXTURE_HEIGHT: u32 = 384;

#[derive(Clone, Copy, PartialEq)]
struct Palette {
    scheme: ColorScheme,
    backdrop: Color,
    surface: Color,
    variant: Color,
    accent: Color,
    material: Backdrop,
}

impl Palette {
    fn new(theme: &MetroTheme, material: Backdrop) -> Self {
        Self {
            scheme: theme.scheme,
            backdrop: theme.colors.background,
            surface: theme.colors.surface,
            variant: theme.colors.surface_variant,
            accent: theme.colors.primary,
            material,
        }
    }
}

#[derive(Default)]
pub(crate) struct GalleryAcrylic {
    cache: Option<(Palette, Icon)>,
}

impl GalleryAcrylic {
    pub(crate) fn paint(
        &mut self,
        scene: &mut Scene,
        theme: &MetroTheme,
        pane: Rect,
        material: Backdrop,
    ) {
        let pane = pane.normalized();
        if pane.is_empty() || !pane.size.width.is_finite() || !pane.size.height.is_finite() {
            return;
        }
        if theme.is_high_contrast() {
            scene.fill_rect(theme.colors.background, pane);
            return;
        }
        if material == Backdrop::Solid {
            scene.fill_rect(theme.colors.surface, pane);
            return;
        }

        // 固定底纹独立于窗口几何，拉伸窗口时复用同一块位图，缓存随配色与材质变化。
        let palette = Palette::new(theme, material);
        let (previous, image) = self
            .cache
            .get_or_insert_with(|| (palette, texture(palette)));
        if *previous != palette {
            *previous = palette;
            *image = texture(palette);
        }
        scene.push_clip(pane);
        scene.image(image, pane, None);
        scene.pop_clip();
    }
}

fn texture(palette: Palette) -> Icon {
    let muted = palette.surface.lerp(palette.backdrop, 0.4);
    let accent = palette.variant.lerp(palette.accent, 0.16);
    // Acrylic 是全模糊 + 细颗粒；Mica 只取轻模糊，不加颗粒（Win11 语义）。
    let (blur, grain) = match palette.material {
        Backdrop::Mica => (8.0, false),
        _ => (24.0, true),
    };
    let mut pixels = Vec::with_capacity((TEXTURE_WIDTH * TEXTURE_HEIGHT * 4) as usize);
    for y in 0..TEXTURE_HEIGHT {
        for x in 0..TEXTURE_WIDTH {
            // 底纹由三块平整的主题色组成，模糊后留下柔和的明暗层次。
            let color = match x + y / 2 {
                edge if edge < TEXTURE_WIDTH * 3 / 4 => muted,
                edge if edge < TEXTURE_WIDTH * 5 / 4 => palette.variant,
                _ => accent,
            };
            pixels
                .extend([color.r, color.g, color.b].map(|channel| (channel * 255.0).round() as u8));
            pixels.push(255);
        }
    }
    let source = Icon {
        rgba: Arc::from(pixels),
        width: TEXTURE_WIDTH,
        height: TEXTURE_HEIGHT,
    };
    let mut image = backdrop(
        &source,
        TEXTURE_WIDTH as f32,
        TEXTURE_HEIGHT as f32,
        &Acrylic::new(blur, palette.surface, Acrylic::default_tint(palette.scheme)),
    );
    if grain {
        // 细颗粒在模糊后叠入纹理，幅度限制在两个色阶并固定种子，截图可复现。
        let mut grain = 0xa511_e9b3_u32;
        for pixel in Arc::make_mut(&mut image.rgba).chunks_exact_mut(4) {
            grain ^= grain << 13;
            grain ^= grain >> 17;
            grain ^= grain << 5;
            let delta = (grain % 5) as i16 - 2;
            for channel in &mut pixel[..3] {
                *channel = (i16::from(*channel) + delta).clamp(0, 255) as u8;
            }
        }
    }
    image
}

#[cfg(test)]
mod tests {
    use kanesumi_canvas::SceneCommand;
    use kanesumi_core::HighContrastPalette;

    use super::*;

    fn pane_image(scene: &Scene, pane: Rect) -> &Arc<[u8]> {
        let [
            SceneCommand::PushClip { rect: clip, .. },
            SceneCommand::Image {
                rgba,
                width,
                height,
                rect,
                tint,
                opacity,
                ..
            },
            SceneCommand::PopClip,
        ] = scene.commands.as_slice()
        else {
            panic!("侧栏亚克力只能在自身裁剪内出图");
        };
        assert_eq!((*clip, *rect), (pane, pane));
        assert_eq!((*width, *height), (TEXTURE_WIDTH, TEXTURE_HEIGHT));
        assert_eq!((*tint, *opacity), (None, 1.0));
        rgba
    }

    #[test]
    fn material_is_clipped_and_reused_across_resizes() {
        let theme = MetroTheme::ether_dark();
        let mut material = GalleryAcrylic::default();
        let first_pane = Rect::new(4.0, 12.0, 240.0, 680.0);
        let resized_pane = Rect::new(4.0, 12.0, 44.0, 760.0);
        let mut first = Scene::new();
        let mut resized = Scene::new();
        material.paint(&mut first, &theme, first_pane, Backdrop::Acrylic);
        material.paint(&mut resized, &theme, resized_pane, Backdrop::Acrylic);
        assert!(Arc::ptr_eq(
            pane_image(&first, first_pane),
            pane_image(&resized, resized_pane)
        ));

        let mut light = Scene::new();
        material.paint(&mut light, &MetroTheme::ether_light(), first_pane, Backdrop::Acrylic);
        assert!(!Arc::ptr_eq(
            pane_image(&first, first_pane),
            pane_image(&light, first_pane)
        ));
    }

    #[test]
    fn solid_material_paints_surface_without_texture() {
        let theme = MetroTheme::ether_dark();
        let pane = Rect::new(4.0, 12.0, 240.0, 680.0);
        let mut material = GalleryAcrylic::default();
        let mut scene = Scene::new();
        material.paint(&mut scene, &theme, pane, Backdrop::Solid);

        assert!(material.cache.is_none());
        assert!(matches!(
            scene.commands.as_slice(),
            [SceneCommand::FillRect { rect, color, .. }]
                if *rect == pane && *color == theme.colors.surface
        ));
    }

    #[test]
    fn mica_and_acrylic_are_distinct_materials() {
        let theme = MetroTheme::ether_dark();
        let pane = Rect::new(0.0, 0.0, 240.0, 680.0);
        let mut material = GalleryAcrylic::default();
        let mut acrylic = Scene::new();
        let mut mica = Scene::new();
        material.paint(&mut acrylic, &theme, pane, Backdrop::Acrylic);
        material.paint(&mut mica, &theme, pane, Backdrop::Mica);
        assert!(!Arc::ptr_eq(
            pane_image(&acrylic, pane),
            pane_image(&mica, pane)
        ));
    }

    #[test]
    fn material_has_visible_depth_and_readable_text() {
        let pane = Rect::new(0.0, 0.0, 240.0, 680.0);
        for theme in [MetroTheme::ether_dark(), MetroTheme::ether_light()] {
            let mut scene = Scene::new();
            let mut material = GalleryAcrylic::default();
            material.paint(&mut scene, &theme, pane, Backdrop::Acrylic);
            let rgba = pane_image(&scene, pane);

            // 取侧栏上、下两角，比对高于细颗粒峰峰值的明暗差。
            let near = &rgba[..3];
            let far = &rgba[rgba.len() - 4..rgba.len() - 1];
            assert!(near.iter().zip(far).any(|(a, b)| a.abs_diff(*b) > 8));
            let min_contrast = rgba
                .chunks_exact(4)
                .map(|pixel| {
                    assert_eq!(pixel[3], 255);
                    let channel = |index: usize| f32::from(pixel[index]) / 255.0;
                    let color = Color::rgb(channel(0), channel(1), channel(2));
                    theme.colors.on_surface_variant.contrast_ratio(color)
                })
                .fold(f32::INFINITY, f32::min);
            assert!(min_contrast >= 4.5, "{:?} {min_contrast:.2}", theme.scheme);
        }
    }

    #[test]
    fn high_contrast_pane_uses_window_color_without_material() {
        let theme = MetroTheme::high_contrast(HighContrastPalette::HC_BLACK);
        let pane = Rect::new(4.0, 12.0, 240.0, 680.0);
        let mut material = GalleryAcrylic::default();
        let mut scene = Scene::new();
        material.paint(&mut scene, &theme, pane, Backdrop::Acrylic);

        assert!(material.cache.is_none());
        assert!(matches!(
            scene.commands.as_slice(),
            [SceneCommand::FillRect { rect, color, .. }]
                if *rect == pane && *color == theme.colors.background
        ));
    }
}
