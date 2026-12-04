//! 原Toolbar/Shelf实际几何与动作合同；问号占位不得伪装准确的纯图标工具。
use super::super::*;
use crate::{CommandPaletteItem, CommandShelf, Input, Theme, Transform2D, UiRuntime};

fn point(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
fn frame(runtime: &mut UiRuntime) {
    let mut ctx = UIRenderContext::new_headless(720, 760, Theme::dark());
    runtime.render(&mut ctx);
    assert!(!ctx.shape_renderer.vertices.is_empty());
}
fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        let outcome = runtime.dispatch_event(&event);
        assert!(outcome.application_actions.is_empty());
        assert!(outcome.clipboard_commands.is_empty());
    }
}
fn semantics(value: &Toolbar) -> Vec<(String, String, String)> {
    value
        .accessible_actions()
        .into_iter()
        .map(|action| (action.key.into(), action.name.into(), action.tooltip.into()))
        .collect()
}
fn assert_geometry(value: &Toolbar) {
    for key in ["known", "unknown"] {
        let rect = value.item_rect(key).unwrap();
        assert_eq!(rect.height, 36.0, "占位图标须整组图文，不保留28px假纯图标");
        assert!(rect.width > 28.0);
    }
    let accurate = value.item_rect("accurate").unwrap();
    assert_eq!([accurate.width, accurate.height], [28.0, 28.0]);
    assert_eq!(
        value.group_fallbacks(),
        [("uncertain".into(), ToolbarGroupFallback::MissingIcon)]
    );
}

#[test]
fn toolbar_fallback_placeholder_and_none_revert_whole_group_without_changing_actions() {
    for icon in [Some(SemanticIcon::Fallback), None] {
        let mut unknown = ToolbarItem::button("unknown", "未识别工具", 120.0)
            .tooltip("未识别工具 · 原插件完整说明");
        unknown.icon = icon;
        let mut value = Toolbar::with_config(
            vec![
                ToolbarItem::group("uncertain", "待补图标", ToolbarGroupStyle::IconsOnly),
                ToolbarItem::button("known", "准确移动", 120.0).icon(SemanticIcon::Move3D),
                unknown,
                ToolbarItem::group("exact", "准确图标组", ToolbarGroupStyle::IconsOnly),
                ToolbarItem::button("accurate", "准确线段", 120.0).icon(SemanticIcon::Line),
            ],
            ToolbarConfig {
                appearance: ToolbarAppearance::GroupFlow,
                keyboard_navigation: true,
                ..Default::default()
            },
        )
        .position(20.0, 30.0)
        .size(320.0, 500.0);
        value.update_transform(&Transform2D::identity());
        let original = value.items.clone();
        let names = semantics(&value);
        let id = value.focus_id();
        let mut runtime = UiRuntime::new(value);
        frame(&mut runtime);
        let value = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Toolbar>()
            .unwrap();
        assert_geometry(value);
        assert_eq!(semantics(value), names);
        assert_eq!(
            value.items, original,
            "回退不能换图标、名称、快捷键或原条目"
        );
        let target = value
            .transform
            .local_rect_to_world(value.item_rect("unknown").unwrap());
        click(&mut runtime, point(target));
        let value = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Toolbar>()
            .unwrap();
        assert_eq!(value.take_clicked_key().as_deref(), Some("unknown"));
        assert!(value.take_clicked_key().is_none());
        assert_eq!(value.focus_id(), id);
        assert_eq!(value.items, original);
    }
}

struct Body {
    id: crate::ComponentId,
    target: Rect,
    names: Vec<(String, String, String)>,
}
fn body(runtime: &mut UiRuntime) -> (Body, crate::ComponentId, String) {
    let (mut body, mut input) = (None, None);
    runtime.root_mut().visit_children_mut(&mut |child| {
        if let Some(value) = child.as_any_mut().downcast_mut::<Toolbar>() {
            assert_geometry(value);
            body = Some(Body {
                id: value.focus_id(),
                target: value
                    .transform
                    .local_rect_to_world(value.item_rect("unknown").unwrap()),
                names: semantics(value),
            });
        } else if let Some(value) = child.as_any_mut().downcast_mut::<Input>() {
            input = Some((value.id(), value.value().to_owned()));
        }
    });
    let (id, draft) = input.expect("原搜索Input必须仍在同一Shelf");
    (body.expect("真实原Toolbar正文"), id, draft)
}

#[test]
fn toolbar_fallback_original_shelf_uses_same_resolved_geometry_and_invokes_original_key() {
    let items = vec![
        CommandPaletteItem::new("known", "准确移动")
            .icon(SemanticIcon::Move3D)
            .tool_group("uncertain", "待补图标", ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("unknown", "未识别工具")
            .icon(SemanticIcon::Fallback)
            .tool_group("uncertain", "待补图标", ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("accurate", "准确线段")
            .icon(SemanticIcon::Line)
            .tool_group("exact", "准确图标组", ToolbarGroupStyle::IconsOnly),
    ];
    let mut value = CommandShelf::default();
    value.set_items(items.clone());
    value.set_bounds(Rect::new(20.0, 30.0, 320.0, 680.0));
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    frame(&mut runtime);
    let (original, search, draft) = body(&mut runtime);
    assert!(
        original
            .names
            .iter()
            .any(|(key, name, tip)| key == "unknown"
                && name == "未识别工具"
                && tip == "未识别工具")
    );
    click(&mut runtime, point(original.target));
    let value = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<CommandShelf>()
        .unwrap();
    assert_eq!(value.take_invoked_action().as_deref(), Some("unknown"));
    assert!(value.take_invoked_action().is_none());
    assert_eq!(value.items(), items.as_slice());
    assert_eq!(
        value.group_fallbacks(),
        [("uncertain".into(), ToolbarGroupFallback::MissingIcon)]
    );
    frame(&mut runtime);
    let (after, after_search, after_draft) = body(&mut runtime);
    assert_eq!(after.id, original.id);
    assert_eq!(after.names, original.names);
    assert_eq!(after_search, search);
    assert_eq!(after_draft, draft);
}
