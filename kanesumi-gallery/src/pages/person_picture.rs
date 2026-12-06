// person_picture.rs —— PersonPicture 页（dg-5d）。参 CONTROL_SPEC §16。
//
// 三个示例取规范里的主要变体：默认 96 头像 + 角标、三档尺寸、首字母生成（含 CJK 不自动
// 出首字母的边界）。选项栏改角标数值与显示名，改了立即生效。示例代码用
// `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, MetroCheckBox, MetroPersonPicture};
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct PersonPictureDemo {
    /// 第一个示例的头像（两个选项都改它）。
    pub picture: Option<WidgetId>,
    /// 「角标 99+」选项。
    pub badge: Option<WidgetId>,
    /// 「改用拉丁名」选项。
    pub latin: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<PersonPictureDemo>>;

/// 头像按规格默认 96×96（§16）；不钉宽会被默认 Stretch 拉成整行。
fn sized(side: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(side))
        .with_height(Some(side))
}

/// 头像构造（`MetroPersonPicture` 是 `#[non_exhaustive]`，跨 crate 不能用结构体字面量）。
fn named_picture(name: &str, initials: Option<&str>) -> MetroPersonPicture {
    let mut picture = MetroPersonPicture::with_name(name);
    picture.initials = initials.map(str::to_string);
    picture
}

// [example:person-picture-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut picture = MetroPersonPicture::with_name("陈静");
    // 中文名不自动出首字母（§16 InitialsGenerator：CJK → 空），页面显式给姓。
    picture.initials = Some("陈".into());
    picture.badge_number = 7;
    ex.content_with(sized(96.0), picture)
}
// [/example]

// [example:person-picture-sizes]
fn sizes_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(16.0));
        for side in [96.0, 64.0, 40.0] {
            tree.insert_with(
                row,
                named_picture("李伟", Some("李")),
                LayoutProps::default()
                    .with_width(Some(side))
                    .with_height(Some(side)),
            );
        }
    })
}
// [/example]

// [example:person-picture-initials]
fn initials_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(16.0));
        for (name, initials) in [
            ("陈静", Some("陈")),
            ("李伟", Some("李")),
            ("Ada Lovelace", None),
        ] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            tree.insert_with(cell, named_picture(name, initials), sized(96.0));
            tree.insert(
                cell,
                Label::new(name).color(kanesumi_core::ThemeColor::OnSurfaceVariant),
            );
        }
    })
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-person-picture", "control-person-picture-summary");

    let d = demo.clone();
    p.example(
        "person-picture-basic",
        "person-picture-example-basic",
        |ex| {
            let picture = basic_example(ex);
            d.borrow_mut().picture = Some(picture);
            ex.options(|o| {
                let badge = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "person-picture-option-badge",
                )));
                let latin = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "person-picture-option-latin",
                )));
                d.borrow_mut().badge = Some(badge);
                d.borrow_mut().latin = Some(latin);
            });
            ex.source(snippet(
                include_str!("person_picture.rs"),
                "person-picture-basic",
            ));
        },
    );

    p.example(
        "person-picture-sizes",
        "person-picture-example-sizes",
        |ex| {
            let _ = sizes_example(ex);
            ex.source(snippet(
                include_str!("person_picture.rs"),
                "person-picture-sizes",
            ));
        },
    );

    p.example(
        "person-picture-initials",
        "person-picture-example-initials",
        |ex| {
            let _ = initials_example(ex);
            ex.source(snippet(
                include_str!("person_picture.rs"),
                "person-picture-initials",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        let Some(picture) = state.picture else { return };
        if Some(from) == state.badge {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroPersonPicture, _>(picture, |view, ctx| {
                view.badge_number = if checked { 120 } else { 7 };
                ctx.invalidate_paint();
            });
        } else if Some(from) == state.latin {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroPersonPicture, _>(picture, |view, ctx| {
                if checked {
                    view.display_name = "Ada Lovelace".into();
                    view.initials = None;
                } else {
                    view.display_name = "陈静".into();
                    view.initials = Some("陈".into());
                }
                ctx.invalidate_paint();
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroPersonPicture;
    use kanesumi_harness::element::testing::TestHarness;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 1600.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 角标选项把 7 改成 99+；拉丁名选项让自动首字母从「陈」变「AL」，再切回。
    #[test]
    fn options_change_badge_and_initials() {
        let (mut h, demo, shared) = harness();
        let (picture, badge, latin) = {
            let d = demo.borrow();
            (d.picture.unwrap(), d.badge.unwrap(), d.latin.unwrap())
        };
        assert_eq!(
            h.tree
                .get::<MetroPersonPicture>(picture)
                .unwrap()
                .badge_text()
                .as_deref(),
            Some("7")
        );

        h.click_at(h.rect(badge).center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroPersonPicture>(picture).unwrap();
        assert_eq!(view.badge_number, 120);
        assert_eq!(view.badge_text().as_deref(), Some("99+"));

        h.click_at(h.rect(latin).center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroPersonPicture>(picture).unwrap();
        assert_eq!(view.display_name, "Ada Lovelace");
        assert_eq!(view.actual_initials(), "AL");

        h.click_at(h.rect(latin).center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroPersonPicture>(picture).unwrap();
        assert_eq!(view.display_name, "陈静");
        assert_eq!(view.actual_initials(), "陈");
    }
}
