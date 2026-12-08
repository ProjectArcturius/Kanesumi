// settings.rs —— 设置页（dg-4）：主题 / 外观包 / 关于。
//
// 选择即时生效：本页只负责画单选组，动作由外壳接住（`RadioSelectionChanged`）并
// 重建 `MetroTheme` 推给整棵树。设置不落盘（报告「未做」已记）。

use kanesumi_controls::{MetroFormLink, MetroRadioButtons};
use kanesumi_core::{AppearanceId, ThemeColor};
use kanesumi_harness::element::widgets::Label;

use crate::page::{PageBuilder, SettingsIds};

/// Gallery 仓库地址（关于页展示；点击不打开浏览器，见报告）。
pub const REPOSITORY_URL: &str = "https://github.com/ProjectArcturius/Kanesumi";

/// 设置页。
pub fn settings(p: &mut PageBuilder<'_>) {
    // 页标题进页头带（dg-10：真机标题是页级固定行），说明留在正文首行。
    p.title("gallery-settings");
    p.summary("gallery-settings-summary");
    p.gap(32.0);

    p.section("settings-theme");
    p.gap(12.0);
    let mut theme = MetroRadioButtons::new(vec![
        kanesumi_i18n::tr("settings-theme-light"),
        kanesumi_i18n::tr("settings-theme-dark"),
        kanesumi_i18n::tr("settings-theme-system"),
    ]);
    theme.selected_index = Some(p.theme_choice().index());
    let theme_radio = p.widget(theme);

    p.gap(32.0);
    p.section("settings-appearance");
    p.gap(12.0);
    let mut appearance = MetroRadioButtons::new(vec![
        kanesumi_i18n::tr("settings-appearance-win10"),
        kanesumi_i18n::tr("settings-appearance-win11"),
    ]);
    appearance.selected_index = Some(match p.appearance() {
        AppearanceId::Win11 => 1,
        _ => 0,
    });
    let appearance_radio = p.widget(appearance);

    p.gap(32.0);
    p.section("settings-about");
    p.gap(12.0);
    let body = p.theme().typography.body;
    let mut args = kanesumi_i18n::FluentArgs::new();
    args.set("version", env!("CARGO_PKG_VERSION"));
    p.text(
        kanesumi_i18n::tr_args("settings-version", &args),
        body,
        ThemeColor::OnSurface,
    );
    p.gap(8.0);
    let caption = p.theme().typography.caption;
    p.row(move |tree, row| {
        tree.insert(
            row,
            Label::new(kanesumi_i18n::tr("settings-repository"))
                .style(caption)
                .color(ThemeColor::OnSurfaceVariant),
        );
        tree.insert(row, MetroFormLink::new(REPOSITORY_URL, "repository"));
    });

    p.shared().borrow_mut().settings_ids = Some(SettingsIds {
        theme_radio,
        appearance_radio,
    });
}
