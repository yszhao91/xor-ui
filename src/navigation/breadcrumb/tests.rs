//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn breadcrumb() -> Breadcrumb {
    Breadcrumb::with_config(BreadcrumbConfig::new().chevron_separator()).items([
        BreadcrumbItem::new("Project")
            .href("/project")
            .icon(SemanticIcon::Back),
        BreadcrumbItem::new("Scenes").href("/project/scenes"),
        BreadcrumbItem::new("SampleScene"),
    ])
}

#[test]
fn breadcrumb_renders_surface_items_and_icon_separator() {
    let mut breadcrumb = breadcrumb();
    let mut ctx = UIRenderContext::new_headless(520, 80, Theme::light());

    Component::render(&mut breadcrumb, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|fill| fill.rect.width >= DEFAULT_WIDTH));
    assert!(
        fills
            .iter()
            .any(|fill| fill.rect.height == ITEM_HEIGHT && fill.rect.width > 60.0)
    );
}

#[test]
fn clicking_item_updates_selected_and_clicked_index() {
    let mut breadcrumb = breadcrumb().position(20.0, 30.0);
    breadcrumb.update_transform(&Transform2D::translate(100.0, 200.0));
    let scenes = breadcrumb.layouts()[1].item_rect;

    assert_eq!(
        Component::handle_event(
            &mut breadcrumb,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(120.0 + scenes.x + 4.0, 230.0 + scenes.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(breadcrumb.selected_index(), Some(1));
    assert_eq!(breadcrumb.take_clicked_index(), Some(1));
}

#[test]
fn current_item_without_href_does_not_activate() {
    let mut breadcrumb = breadcrumb();
    let current = breadcrumb.layouts()[2].item_rect;

    assert_eq!(
        Component::handle_event(
            &mut breadcrumb,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(current.x + 4.0, current.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(breadcrumb.clicked_index(), None);
    assert_eq!(breadcrumb.selected_index(), Some(2));
}

#[test]
fn disabled_item_ignores_clicks() {
    let mut breadcrumb = Breadcrumb::with_items([
        BreadcrumbItem::new("Root").href("/"),
        BreadcrumbItem::new("Disabled")
            .href("/disabled")
            .disabled(true),
        BreadcrumbItem::new("Current"),
    ]);
    let disabled = breadcrumb.layouts()[1].item_rect;

    Component::handle_event(
        &mut breadcrumb,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(disabled.x + 4.0, disabled.y + 4.0)),
    );

    assert_eq!(breadcrumb.clicked_index(), None);
    assert_eq!(breadcrumb.selected_index(), Some(2));
}

#[test]
fn keyboard_navigation_focuses_and_activates_items() {
    let mut breadcrumb = breadcrumb();

    assert_eq!(
        Component::handle_event(
            &mut breadcrumb,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Home)
        ),
        EventPropagation::Stop
    );
    assert_eq!(breadcrumb.hovered_index(), Some(0));

    assert_eq!(
        Component::handle_event(
            &mut breadcrumb,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Right)
        ),
        EventPropagation::Stop
    );
    assert_eq!(breadcrumb.hovered_index(), Some(1));

    assert_eq!(
        Component::handle_event(
            &mut breadcrumb,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter)
        ),
        EventPropagation::Stop
    );
    assert_eq!(breadcrumb.take_clicked_index(), Some(1));
}

#[test]
fn empty_breadcrumb_renders_empty_background() {
    let mut breadcrumb = Breadcrumb::new();
    let mut ctx = UIRenderContext::new_headless(420, 80, Theme::light());

    Component::render(&mut breadcrumb, &mut ctx);

    assert!(ctx.shape_renderer.debug_fill_rects().len() >= 2);
}

#[test]
fn router_builds_clickable_breadcrumb() {
    let breadcrumb = BreadcrumbRouter::new(["workspace", "scene"]).into_breadcrumb();

    assert_eq!(breadcrumb.items.len(), 2);
    assert!(breadcrumb.items.iter().all(|item| item.href.is_some()));
}
