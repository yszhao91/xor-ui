//! S1命中保持原几何、风格和单次动作；计数观察不进入本永久合同。
use super::*;
use crate::{Theme, Transform2D, UiRuntime};

pub(super) fn fixture(appearance: ToolbarAppearance, rows: usize) -> Toolbar {
    let mut items = vec![ToolbarItem::group(
        "compact",
        "纯图标组",
        ToolbarGroupStyle::IconsOnly,
    )];
    items.extend((0..rows).map(|index| {
        ToolbarItem::button(format!("item/{index}"), format!("动作{index}"), 80.0)
            .icon(SemanticIcon::Move3D)
            .disabled(index == 1)
    }));
    items.extend([
        ToolbarItem::separator(),
        ToolbarItem::group("labels", "图文组", ToolbarGroupStyle::IconAndText),
        ToolbarItem::button("label", "文字动作", 80.0).icon(SemanticIcon::Save),
        ToolbarItem::button("tail", "末尾", 80.0)
            .icon(SemanticIcon::Assistant)
            .placement(ToolbarItemPlacement::End),
    ]);
    let mut toolbar = Toolbar::with_config(
        items,
        ToolbarConfig {
            appearance,
            height: 180.0,
            padding_x: 6.0,
            gap: 3.0,
            button_height: 36.0,
            keyboard_navigation: true,
            ..Default::default()
        },
    )
    .position(20.0, 30.0)
    .size(360.0, 180.0);
    toolbar.update_transform(&Transform2D::identity());
    toolbar
}

pub(super) fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

pub(super) fn point(toolbar: &Toolbar, key: &str) -> Point {
    let rect = toolbar.item_rect(key).unwrap();
    assert!(rect.width > 0.0 && rect.height > 0.0);
    let world = toolbar.transform.local_rect_to_world(rect);
    Point::new(world.x + world.width * 0.5, world.y + world.height * 0.5)
}

pub(super) fn runtime_for(appearance: ToolbarAppearance, rows: usize) -> UiRuntime {
    let mut runtime = UiRuntime::new(fixture(appearance, rows));
    runtime.synchronize();
    let mut context = UIRenderContext::new_headless(800, 600, Theme::dark());
    runtime.render(&mut context);
    runtime
}

pub(super) fn click(runtime: &mut UiRuntime, point: Point) -> Vec<String> {
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
        if let Some(key) = toolbar(runtime).take_clicked_key() {
            actions.push(key);
        }
    }
    actions
}

#[test]
fn toolbar_s1_vertical_hit_rects_keep_original_paint_projection_and_clipping() {
    for appearance in [
        ToolbarAppearance::Vertical,
        ToolbarAppearance::NavigationRail,
    ] {
        for height in [80.0, 180.0, 440.0] {
            let mut value = fixture(appearance, 3).size(360.0, height);
            value.set_viewport(Some(Rect::new(0.0, 0.0, 360.0, height)));
            let paint: Vec<_> = value
                .item_layouts()
                .into_iter()
                .map(|(index, rect, _)| (index, rect))
                .collect();
            assert_eq!(value.item_rects(), paint, "{appearance:?}/{height}");
            assert_eq!(value.item_rects(), value.vertical_item_rects());
            let tail = value.item_rect("tail").unwrap();
            assert_eq!(tail.bottom(), height - value.config.padding_x);
            assert_eq!(tail.width, 348.0);
            assert!(
                value
                    .item_rects()
                    .iter()
                    .any(|(_, rect)| rect.height == 0.0)
                    || height == 440.0
            );
        }
    }
}

#[test]
fn toolbar_s1_horizontal_and_ribbon_keep_mixed_group_styles() {
    for appearance in [
        ToolbarAppearance::Outlined,
        ToolbarAppearance::Quiet,
        ToolbarAppearance::Grouped,
        ToolbarAppearance::GroupFlow,
        ToolbarAppearance::Ribbon,
    ] {
        let value = fixture(appearance, 2).size(800.0, 300.0);
        let paint: Vec<_> = value
            .item_layouts()
            .into_iter()
            .map(|(index, rect, _)| (index, rect))
            .collect();
        assert_eq!(value.item_rects(), paint);
        assert_eq!(value.item_rect("item/0").unwrap().width, 28.0);
        let labelled = value.item_rect("label").unwrap().width;
        if appearance == ToolbarAppearance::GroupFlow {
            assert!(labelled > 28.0, "流式图文组继续使用原列宽");
        } else {
            assert_eq!(labelled, 80.0);
        }
    }
}

#[test]
fn toolbar_s1_runtime_hit_disabled_viewport_and_tail_click_keep_one_owner() {
    for appearance in [
        ToolbarAppearance::Vertical,
        ToolbarAppearance::NavigationRail,
    ] {
        let mut runtime = runtime_for(appearance, 100);
        let identity = toolbar(&mut runtime).focus_id();
        let target = point(toolbar(&mut runtime), "item/0");
        runtime.dispatch_event(&UiEvent::pointer_move(target));
        assert_eq!(toolbar(&mut runtime).hovered_key(), Some("item/0"));
        assert_eq!(click(&mut runtime, target), ["item/0"]);
        assert_eq!(runtime.focused(), Some(identity));
        let disabled = point(toolbar(&mut runtime), "item/1");
        assert!(click(&mut runtime, disabled).is_empty());
        toolbar(&mut runtime).set_viewport(Some(Rect::new(0.0, 0.0, 2.0, 2.0)));
        assert!(click(&mut runtime, target).is_empty());
        assert_eq!(toolbar(&mut runtime).focus_id(), identity);
        assert!(toolbar(&mut runtime).items[2].disabled);
    }
}
