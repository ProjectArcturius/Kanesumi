// rail.rs —— 控件页宽档右栏（dg-10 §三）。
//
// 真机 XCG 1.1.1.0 宽档控件页右侧 280 宽右栏、与例列间隔 20：
// 「Documentation」小标题 + 控件文档 / 设计指南两条链接；「Related controls」小标题 +
// 图标 + 强调色链接的行（行高 ≈ 37），点击在 Gallery 内导航。
//
// 链接只发 `FormLinkClicked`（`MetroFormLink` 的既有动作）：Gallery **不打开外部程序**，
// 外壳收到 `doc:` 前缀只记一笔、不做动作；`control:` 前缀在 Gallery 内导航。
// 中 / 窄档右栏隐藏（`page::apply_width_class` 切 `visible`），与真机一致。

use kanesumi_controls::symbol::Symbol;
use kanesumi_controls::{MetroFormLink, SymbolIcon};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{Align, LayoutProps, Tree};

use crate::catalog::{self, ControlInfo};
use crate::page::PageBuilder;
use crate::rail_data;

/// 小标题与第一条链接之间的间隔（真机 88.8 → 128 = 39.2，标题 27 高）。
const HEADING_GAP: f32 = 12.0;
/// 文档链接行高（真机 UIA 40 物理 = 32 逻辑）。
const DOC_ROW_H: f32 = 32.0;
/// 文档段与「相关控件」段之间的间隔（真机 103.2 → 143.2 = 40）。
const SECTION_GAP: f32 = 40.0;
/// 相关控件行高（真机 UIA 46 物理 = 36.8，取 37）。
const RELATED_ROW_H: f32 = 37.0;
/// 相关控件图标边长（真机图形 ≈ 20）。
const RELATED_ICON: f32 = 20.0;
/// 图标与链接的间距（真机链接文字起于 rail + 40，图标 20 → 留 16）。
const RELATED_GAP: f32 = 16.0;

/// 右栏是否该建：本仓有该控件的 XCG 数据，且至少有一条文档或一个在册相关控件。
pub fn has_content(id: &str) -> bool {
    let Some(data) = rail_data::rail(id) else {
        return false;
    };
    if data.doc.is_empty() && data.guidelines.is_none() {
        return false;
    }
    !related_controls(data).is_empty() || !data.doc.is_empty()
}

/// 相关控件里本仓有页面的项（XCG 原名 → 目录项）。
fn related_controls(data: &rail_data::RailData) -> Vec<&'static ControlInfo> {
    data.related
        .iter()
        .filter_map(|name| catalog::by_english(name))
        .collect()
}

/// 建控件页右栏；返回是否建了（没有数据时不建，右栏整块不出现）。
pub fn build(p: &mut PageBuilder<'_>, id: &str) -> bool {
    let Some(data) = rail_data::rail(id) else {
        return false;
    };
    let Some(info) = catalog::control(id) else {
        return false;
    };
    let related = related_controls(data);
    if data.doc.is_empty() && related.is_empty() {
        return false;
    }
    let theme = *p.theme();
    // 文案在闭包外先取好：`p.rail` 期间 `PageBuilder` 被可变借用。
    let doc_title = kanesumi_i18n::tr(info.title_key);
    let guidelines_title = kanesumi_i18n::tr("gallery-rail-guidelines");
    let doc_heading = kanesumi_i18n::tr("gallery-rail-documentation");
    let related_heading = kanesumi_i18n::tr("gallery-rail-related");
    let doc_target = format!("doc:{}", data.doc);
    let guide_target = data.guidelines.map(|u| format!("doc:{u}"));
    let rows: Vec<(Symbol, String, String)> = related
        .iter()
        .map(|c| {
            (
                c.symbol,
                kanesumi_i18n::tr(c.title_key),
                format!("control:{}", c.id),
            )
        })
        .collect();

    p.rail(move |tree, rail| {
        let heading = |tree: &mut Tree, text: &str| {
            tree.insert(
                rail,
                Label::new(text.to_string())
                    .style(theme.typography.subtitle)
                    .color(ThemeColor::OnSurface),
            );
        };
        // 小标题与正文之间留 12（真机 UIA：标题 27 高，88.8 → 128）；空 Label 只占高。
        let gap = |tree: &mut Tree, height: f32| {
            tree.insert_with(
                rail,
                Label::new(String::new()),
                LayoutProps::default().with_height(Some(height)),
            );
        };
        // Documentation：控件文档 + 设计指南（真机两条；只有有文档的控件才出这段）。
        if !data.doc.is_empty() {
            heading(tree, &doc_heading);
            gap(tree, HEADING_GAP);
            for (label, target) in [
                (Some(doc_title), Some(doc_target)),
                (
                    guide_target.as_ref().map(|_| guidelines_title.clone()),
                    guide_target,
                ),
            ]
            .into_iter()
            .filter_map(|(l, t)| l.zip(t))
            {
                let link = tree.insert(rail, MetroFormLink::new(&label, &target));
                tree.update_props(link, |props| {
                    props.height = Some(DOC_ROW_H);
                    props.h_align = Align::Start;
                });
            }
        }
        // Related controls：图标 + 强调色链接，行高 37，点击在 Gallery 内导航。
        if !rows.is_empty() {
            if !data.doc.is_empty() {
                // 段间隔挂在第二段标题上，避免空段留下 40 的洞。
                let spacer = tree.insert(rail, Label::new(String::new()));
                tree.update_props(spacer, |props| props.height = Some(SECTION_GAP));
            }
            heading(tree, &related_heading);
            gap(tree, HEADING_GAP);
            for (symbol, label, target) in rows {
                let row = tree.insert(
                    rail,
                    kanesumi_harness::element::widgets::Stack::row().with_spacing(RELATED_GAP),
                );
                tree.update_props(row, |props| {
                    props.height = Some(RELATED_ROW_H);
                    props.h_align = Align::Stretch;
                });
                tree.insert_with(
                    row,
                    SymbolIcon::new(symbol)
                        .with_size(RELATED_ICON)
                        .with_color(ThemeColor::Primary),
                    LayoutProps::default().with_v_align(Align::Center),
                );
                tree.insert_with(
                    row,
                    MetroFormLink::new(&label, &target),
                    LayoutProps::default().with_v_align(Align::Center),
                );
            }
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use kanesumi_core::MetroTheme;
    use kanesumi_core::sizes::WidthClass;
    use kanesumi_harness::element::WidgetId;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;
    use crate::page::{PageBuilder, RAIL_W, SharedPage};

    /// 建一个最小页（只放页标题 + 正文一句话），再挂右栏。
    fn page(id: &str, class: WidthClass) -> (TestHarness, SharedPage) {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::with_theme(1387.0, 900.0, MetroTheme::ether_dark());
        let host = h.tree.insert(h.root(), Border::new());
        let shared = SharedPage::default();
        shared.borrow_mut().width_class = Some(class);
        {
            let mut p =
                PageBuilder::new(&mut h.tree, host, MetroTheme::ether_dark(), shared.clone());
            p.title("control-button");
            p.summary("control-button-summary");
            assert_eq!(
                build(&mut p, id),
                rail_data::rail(id).is_some(),
                "有数据就建"
            );
        }
        h.frame();
        h.frame();
        (h, shared)
    }

    fn texts(h: &TestHarness, root: WidgetId) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if let Some(label) = h.tree.get::<Label>(id) {
                out.push(label.text.clone());
            }
            if let Some(link) = h.tree.get::<MetroFormLink>(id) {
                out.push(link.text.clone());
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        out
    }

    fn find_label(h: &TestHarness, text: &str) -> WidgetId {
        h.tree
            .all_ids()
            .into_iter()
            .find(|id| {
                h.tree
                    .get::<Label>(*id)
                    .is_some_and(|label| label.text == text)
            })
            .unwrap_or_else(|| panic!("找不到小标题 {text}"))
    }

    /// 右栏里的链接（按纵向位置排序）：`(target, rect)`。
    fn links(h: &TestHarness, rail: WidgetId) -> Vec<(String, kanesumi_core::Rect)> {
        let mut out = Vec::new();
        let mut stack = vec![rail];
        while let Some(id) = stack.pop() {
            if let Some(link) = h.tree.get::<MetroFormLink>(id) {
                out.push((link.target.to_string(), h.rect(id)));
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        out.sort_by(|a, b| a.1.origin.y.total_cmp(&b.1.origin.y));
        out
    }

    /// 纵向几何照真机 UIA（L-wide-item-button.uia.tsv）：标题高 27、标题下留 12、
    /// 文档行 32、段间 40、相关行 37；右栏宽 280。
    #[test]
    fn rail_geometry_follows_xcg_uia() {
        let (h, shared) = page("button", WidthClass::Expanded);
        let rail = shared.borrow().rail.expect("右栏");
        let rr = h.rect(rail);
        assert!((rr.size.width - RAIL_W).abs() < 0.5, "右栏宽 280：{rr:?}");
        let doc = h.rect(find_label(
            &h,
            &kanesumi_i18n::tr("gallery-rail-documentation"),
        ));
        let related = h.rect(find_label(&h, &kanesumi_i18n::tr("gallery-rail-related")));
        assert!(
            (doc.origin.y - rr.origin.y).abs() < 0.5,
            "Documentation 贴正文顶：{doc:?}"
        );
        let links = links(&h, rail);
        // XCG Button 的 RelatedControls = ToggleButton / RepeatButton / HyperlinkButton /
        // AppBarButton；dn-2 补齐前三个按钮页后，四个相关项在本仓都反查得到。
        assert_eq!(
            links.len(),
            6,
            "Button：控件文档 + 设计指南 + 4 个相关控件（dn-2 已补三页）"
        );
        let first_doc = links[0].1;
        let second_doc = links[1].1;
        let related_link = links[2].1;
        assert!(
            (first_doc.origin.y - (doc.bottom() + HEADING_GAP)).abs() < 0.5,
            "标题与第一条链接间隔 12：{doc:?} → {first_doc:?}"
        );
        assert!(
            (second_doc.origin.y - (first_doc.origin.y + DOC_ROW_H)).abs() < 0.5,
            "文档行高 32：{first_doc:?} → {second_doc:?}"
        );
        assert!(
            (related.origin.y - (second_doc.bottom() + SECTION_GAP)).abs() < 0.5,
            "两段间隔 40：{second_doc:?} → {related:?}"
        );
        let row_top = related.bottom() + HEADING_GAP;
        assert!(
            (related_link.center().y - (row_top + RELATED_ROW_H / 2.0)).abs() < 0.5,
            "相关行高 37、链接居中：{related_link:?}"
        );
        assert!(
            (related_link.origin.x - (rr.origin.x + RELATED_ICON + RELATED_GAP)).abs() < 0.5,
            "图标 20 + 间距 16：{related_link:?}"
        );
    }

    /// Button 页宽档：两条文档链接 + 4 个相关控件（dn-2 补齐后本仓全部有页）。
    #[test]
    fn button_rail_lists_docs_and_known_related_controls() {
        let (h, shared) = page("button", WidthClass::Expanded);
        let rail = shared.borrow().rail.expect("宽档应有右栏");
        let texts = texts(&h, rail);
        let doc_heading = kanesumi_i18n::tr("gallery-rail-documentation");
        assert!(
            texts.iter().any(|t| *t == doc_heading),
            "缺 Documentation 标题 {doc_heading}：{texts:?}"
        );
        assert!(
            texts
                .iter()
                .any(|t| *t == kanesumi_i18n::tr("gallery-rail-guidelines")),
            "缺设计指南链接：{texts:?}"
        );
        assert!(
            texts
                .iter()
                .any(|t| *t == kanesumi_i18n::tr("gallery-rail-related")),
            "缺 Related controls 标题：{texts:?}"
        );
        // XCG RelatedControls = ToggleButton / RepeatButton / HyperlinkButton / AppBarButton。
        // dn-2 补齐前三个按钮页之前只显示 AppBarButton；现在四个都在目录里，按 target 钉住。
        let rail_links = links(&h, rail);
        let targets: Vec<&str> = rail_links.iter().map(|(t, _)| t.as_str()).collect();
        for id in [
            "toggle-button",
            "repeat-button",
            "hyperlink-button",
            "app-bar-button",
        ] {
            let target = format!("control:{id}");
            assert!(
                targets.contains(&target.as_str()),
                "缺相关控件 {target}：{targets:?}"
            );
        }
        // 不在 RelatedControls 里的项不得出现（本仓有没有页都不行）。
        assert!(
            !targets.contains(&"control:flip-view"),
            "XCG 未列的 FlipView 不应出现：{targets:?}"
        );
        assert!((h.rect(rail).size.width - RAIL_W).abs() < 0.5, "右栏宽 280");
    }

    /// 中 / 窄档右栏不参与布局（宽 0 / 不可见）。
    #[test]
    fn rail_is_hidden_below_wide() {
        for class in [WidthClass::Compact, WidthClass::Minimal] {
            let (h, shared) = page("button", class);
            let rail = shared.borrow().rail.expect("节点仍建，只是隐藏");
            assert!(
                !h.tree.props(rail).expect("右栏节点").visible,
                "{class:?} 档右栏应隐藏"
            );
            assert!(h.rect(rail).size.width < 0.5, "{class:?} 档右栏不占宽");
        }
    }

    /// 右栏四个键在四种语言文件里都在（dg-10 §四-1「四种语言文件同步」）。
    #[test]
    fn rail_and_settings_keys_exist_in_all_four_languages() {
        use kanesumi_i18n::UiLocale;
        for locale in UiLocale::ALL {
            let src = crate::GALLERY.source(locale);
            for key in [
                "gallery-settings",
                "gallery-rail-documentation",
                "gallery-rail-related",
                "gallery-rail-guidelines",
            ] {
                assert!(
                    src.contains(&format!("{key} =")),
                    "{} 缺键 {key}",
                    locale.tag()
                );
            }
        }
    }

    /// 没有 XCG 数据的控件（本仓自有页）不建右栏。
    #[test]
    fn controls_without_xcg_data_have_no_rail() {
        let (h, shared) = page("status-bar", WidthClass::Expanded);
        assert!(shared.borrow().rail.is_none());
        assert!(
            h.tree
                .all_ids()
                .iter()
                .all(|id| h.tree.get::<MetroFormLink>(*id).is_none())
        );
    }
}
