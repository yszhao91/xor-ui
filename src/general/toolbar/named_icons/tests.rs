//! 原目录身份/构造器/整组回退与全部Toolbar图标绘制分支。
use super::*;
use crate::{Theme, ToolbarGroupFallback, ToolbarGroupStyle, Transform2D};

#[path = "interaction.rs"]
mod interaction;

#[test]
fn toolbar_catalog_keys_keep_original_constructors_and_unknown_is_not_another_icon() {
    for item in [
        ToolbarItem::button("button", "按钮", 72.0),
        ToolbarItem::toggle("toggle", "切换", 72.0),
        ToolbarItem::dropdown("dropdown", "菜单", 72.0),
        ToolbarItem::icon_button("icon", SemanticIcon::Save, 72.0),
        ToolbarItem::group_label("分组", 40.0),
        ToolbarItem::separator(),
    ] {
        assert!(item.named_icon.is_none());
        assert_eq!(item.icon_key(), item.icon.map(SemanticIcon::key));
    }
    let item = ToolbarItem::button("source", "原名称", 72.0)
        .icon(SemanticIcon::Save)
        .with_icon_key("codicon:beaker");
    assert_eq!(item.icon_key(), Some("codicon:beaker"));
    assert_eq!(item.accessible_name(), "原名称");
    assert_eq!(item.clone().with_icon_key("save").icon_key(), Some("save"));
    for missing in [
        "codicon:missing-qualified-test",
        "material:missing-qualified-test",
        "other:beaker",
        "",
    ] {
        assert!(!crate::icon_key_exists(missing));
        assert_eq!(item.clone().with_icon_key(missing).icon_key(), None);
    }
}

#[test]
fn toolbar_catalog_icons_obey_original_whole_group_fallback() {
    for key in ["save", "codicon:beaker", "material:readme"] {
        let toolbar = Toolbar::new(vec![
            ToolbarItem::group("images", "资源", ToolbarGroupStyle::IconsOnly),
            ToolbarItem::button("resource", "原名称", 90.0).with_icon_key(key),
        ]);
        assert!(toolbar.group_fallbacks().is_empty(), "{key}");
    }
    for key in [
        "fallback",
        "codicon:missing-qualified-test",
        "material:missing-qualified-test",
    ] {
        let toolbar = Toolbar::new(vec![
            ToolbarItem::group("images", "资源", ToolbarGroupStyle::IconsOnly),
            ToolbarItem::button("good", "原名称", 90.0).with_icon_key("codicon:beaker"),
            ToolbarItem::button("unknown", "未知名称", 90.0).with_icon_key(key),
        ]);
        assert_eq!(
            toolbar.group_fallbacks(),
            vec![("images".into(), ToolbarGroupFallback::MissingIcon)]
        );
        assert!(
            toolbar
                .group_styles()
                .iter()
                .all(|style| *style == ToolbarGroupStyle::IconAndText)
        );
    }
    let toolbar = Toolbar::new(vec![
        ToolbarItem::group("images", "资源", ToolbarGroupStyle::IconsOnly),
        ToolbarItem::button("unnamed", "", 90.0).with_icon_key("material:readme"),
    ]);
    assert_eq!(
        toolbar.group_fallbacks(),
        vec![("images".into(), ToolbarGroupFallback::MissingName)]
    );
}

#[test]
fn toolbar_catalog_svg_identity_reaches_every_original_render_branch() {
    let mut cases = 0;
    for appearance in [
        ToolbarAppearance::Outlined,
        ToolbarAppearance::Quiet,
        ToolbarAppearance::Primary,
        ToolbarAppearance::Grouped,
        ToolbarAppearance::Ribbon,
        ToolbarAppearance::Vertical,
        ToolbarAppearance::NavigationRail,
        ToolbarAppearance::GroupFlow,
    ] {
        for style in [ToolbarGroupStyle::IconAndText, ToolbarGroupStyle::IconsOnly] {
            for label in ["完整名称", ""] {
                for key in ["save", "codicon:beaker", "material:readme"] {
                    let mut toolbar = Toolbar::with_config(
                        vec![
                            ToolbarItem::group("images", "资源", style),
                            ToolbarItem::button("resource", label, 110.0)
                                .tooltip("完整名称 · Ctrl+K")
                                .with_icon_key(key),
                        ],
                        ToolbarConfig {
                            appearance,
                            icon_size: 24.0,
                            button_height: 40.0,
                            ..Default::default()
                        },
                    )
                    .size(480.0, 180.0);
                    toolbar.update_transform(&Transform2D::identity());
                    let item = toolbar.item_rect("resource").unwrap();
                    let mut ctx = UIRenderContext::new_headless(640, 400, Theme::dark());
                    assert!(ctx.draw_icon_key(key, Point::new(580.0, 340.0), 24.0, [1.0; 4]));
                    let expected_uv = ctx.image_renderer.data.vertices[0].uv;
                    ctx.clear();
                    Component::render(&mut toolbar, &mut ctx);
                    let actual = ctx
                        .image_renderer
                        .data
                        .vertices
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|quad| {
                            quad.iter()
                                .all(|v| item.contains(Point::new(v.position[0], v.position[1])))
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(actual.len(), 1, "{appearance:?}/{style:?}/{label:?}/{key}");
                    assert_eq!(
                        actual[0][0].uv, expected_uv,
                        "{appearance:?}/{style:?}/{label:?}/{key}"
                    );
                    if key.starts_with("material:") {
                        assert_eq!(
                            actual[0][0].color, [1.0; 4],
                            "沿原Material保色合同，不染成主题单色"
                        );
                    }
                    assert_eq!(toolbar.items[1].label, label);
                    assert_eq!(toolbar.items[1].tooltip_text(), "完整名称 · Ctrl+K");
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 96);
}
