//! 原所有者的layout职责；复用同一模型和执行合同。
use super::*;

pub(super) fn assert_close(label: &str, actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 0.001,
        "{}: expected {}, got {}",
        label,
        expected,
        actual
    );
}

pub(super) fn assert_root_children_stack_vertically(name: &str, rects: Vec<Rect>) {
    assert!(
        rects.len() >= 2,
        "{name} should render one coordinated page header and at least one section"
    );

    for pair in rects.windows(2) {
        assert!(
            pair[1].y > pair[0].y,
            "{name} root children should stack vertically: {:?} then {:?}",
            pair[0],
            pair[1]
        );
        assert_eq!(
            pair[1].x, pair[0].x,
            "{name} root children should share the same left edge"
        );
    }
}

#[test]
pub(super) fn ordinary_showcase_roots_stack_page_children_vertically() {
    let cases = vec![
        (
            "alert",
            showcase::AlertShowcase::new().container.get_child_rects(),
        ),
        (
            "button",
            showcase::ButtonShowcase::new().container.get_child_rects(),
        ),
        (
            "canvas",
            showcase::CanvasShowcase::new().container.get_child_rects(),
        ),
        (
            "card",
            showcase::CardShowcase::new().container.get_child_rects(),
        ),
        (
            "checkbox",
            showcase::CheckboxShowcase::new()
                .container
                .get_child_rects(),
        ),
        (
            "dropdown",
            showcase::DropdownShowcase::new()
                .container
                .get_child_rects(),
        ),
        (
            "drawer",
            showcase::DrawerShowcase::for_viewport(1200.0)
                .container
                .get_child_rects(),
        ),
        (
            "dock",
            showcase::DockShowcase::for_viewport(1200.0)
                .container
                .get_child_rects(),
        ),
        (
            "icon",
            showcase::IconShowcase::new().container.get_child_rects(),
        ),
        (
            "input",
            showcase::InputShowcase::new().container.get_child_rects(),
        ),
        (
            "layout",
            showcase::LayoutShowcase::new().container.get_child_rects(),
        ),
        (
            "list",
            showcase::ListShowcase::for_viewport(1200.0)
                .container
                .get_child_rects(),
        ),
        (
            "style",
            showcase::StyleShowcase::new().container.get_child_rects(),
        ),
        (
            "text",
            showcase::TextShowcase::new().container.get_child_rects(),
        ),
        (
            "menu",
            showcase::MenuShowcase::new().container.get_child_rects(),
        ),
        (
            "modal",
            showcase::ModalShowcase::new().container.get_child_rects(),
        ),
        (
            "popover",
            showcase::PopoverShowcase::for_viewport(1200.0)
                .container
                .get_child_rects(),
        ),
        (
            "radio",
            showcase::RadioShowcase::new().container.get_child_rects(),
        ),
        (
            "select",
            showcase::SelectShowcase::new().container.get_child_rects(),
        ),
        (
            "slider",
            showcase::SliderShowcase::new().container.get_child_rects(),
        ),
        (
            "scrollview",
            showcase::ScrollViewShowcase::for_viewport(1200.0)
                .container
                .get_child_rects(),
        ),
        (
            "switch",
            showcase::SwitchShowcase::new().container.get_child_rects(),
        ),
        (
            "tabs",
            showcase::TabsShowcase::new().container.get_child_rects(),
        ),
        (
            "tag",
            showcase::TagShowcase::new().container.get_child_rects(),
        ),
        (
            "table",
            showcase::TableShowcase::for_viewport(1200.0)
                .container
                .get_child_rects(),
        ),
        (
            "tooltip",
            showcase::TooltipShowcase::new().container.get_child_rects(),
        ),
        (
            "tree",
            showcase::TreeShowcase::new().container.get_child_rects(),
        ),
    ];

    for (name, rects) in cases {
        assert_root_children_stack_vertically(name, rects);
    }
}

#[test]
pub(super) fn app_shell_layout_rects_match_theory() {
    let mut app = AppState::new();
    let root =
        app.build_root_container_with_content(1200.0, 800.0, Box::new(ProbeBox::new(100.0, 200.0)));
    let rects = root.get_child_rects();

    assert_eq!(rects.len(), 2);
    assert_close("tabs x", rects[0].x, 0.0);
    assert_close("tabs y", rects[0].y, 0.0);
    assert_close("tabs width", rects[0].width, 1200.0);
    assert_close("tabs height", rects[0].height, TAB_BAR_HEIGHT);
    assert_close("content x", rects[1].x, 0.0);
    assert_close("content y", rects[1].y, TAB_BAR_HEIGHT);
    assert_close("content width", rects[1].width, 1200.0);
    assert_close("content height", rects[1].height, 750.0);
}

#[test]
pub(super) fn app_shell_final_probe_render_position_matches_theory() {
    let mut app = AppState::new();
    let mut root =
        app.build_root_container_with_content(1200.0, 800.0, Box::new(ProbeBox::new(100.0, 200.0)));
    root.transform_mut().set_position(0.0, 0.0);
    root.transform_mut()
        .update_world_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(1200, 800, Theme::light());
    root.render(&mut ctx);
    let probe_rects = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| entry.color == PROBE_FILL)
        .map(|entry| entry.rect)
        .collect::<Vec<_>>();

    assert_eq!(probe_rects.len(), 1);
    assert_close("probe x", probe_rects[0].x, 0.0);
    assert_close("probe y", probe_rects[0].y, TAB_BAR_HEIGHT);
    assert_close("probe width", probe_rects[0].width, 100.0);
    assert_close("probe height", probe_rects[0].height, 200.0);
}
