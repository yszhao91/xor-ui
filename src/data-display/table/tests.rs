use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn table() -> Table {
    Table::new(
        TableConfig::new([
            TableColumn::new("name", "Name").width(180.0),
            TableColumn::new("status", "Status"),
            TableColumn::new("owner", "Owner"),
        ])
        .bordered(true),
    )
    .rows([
        TableRow::new("player")
            .cells([
                TableCell::keyed("name", "Player"),
                TableCell::keyed("status", "Active"),
                TableCell::keyed("owner", "Gameplay"),
            ])
            .expandable("Transform, MeshRenderer, Script"),
        TableRow::new("camera").values(["MainCamera", "Ready", "Scene"]),
        TableRow::new("light")
            .values(["DirectionalLight", "Disabled", "Scene"])
            .disabled(true),
    ])
}

#[test]
fn table_renders_header_rows_and_backgrounds() {
    let mut table = table();
    let mut ctx = UIRenderContext::new_headless(760, 260, Theme::light());

    Component::render(&mut table, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|fill| fill.rect.width >= DEFAULT_WIDTH));
    assert!(fills.iter().any(|fill| {
        (fill.rect.height - table.header_height()).abs() <= 0.01 && fill.color[3] > 0.0
    }));
    assert!(fills.len() > 8);
}

#[test]
fn click_row_toggles_selection_and_ignores_disabled_rows() {
    let mut table = table();
    table.update_transform(&Transform2D::translate(20.0, 30.0));
    let first_row_y = 30.0 + table.header_height() + 22.0;

    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(90.0, first_row_y))
        ),
        EventPropagation::Stop
    );
    assert_eq!(table.selected_keys(), &["player".to_string()]);
    assert_eq!(table.take_clicked_row_key().as_deref(), Some("player"));

    let disabled_y = 30.0 + table.header_height() + table.row_height() * 2.0 + 12.0;
    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(40.0, disabled_y))
        ),
        EventPropagation::Stop
    );
    assert_eq!(table.selected_keys(), &["player".to_string()]);
}

#[test]
fn header_click_cycles_sort_order() {
    let mut table = table();

    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(220.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        table.sorter.as_ref().map(|sorter| sorter.order),
        Some(TableSortOrder::Ascend)
    );

    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(220.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        table.sorter.as_ref().map(|sorter| sorter.order),
        Some(TableSortOrder::Descend)
    );

    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(220.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert!(table.sorter.is_none());
}

#[test]
fn expander_click_toggles_expand_content() {
    let mut table = table();
    let expander = table.expand_rect_for_row(Rect::new(0.0, table.header_height(), 720.0, 42.0));

    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(expander.x + 2.0, expander.y + 2.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(table.expandable.expanded_keys, vec!["player".to_string()]);

    let mut ctx = UIRenderContext::new_headless(760, 260, Theme::light());
    Component::render(&mut table, &mut ctx);
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| (fill.rect.height - table.expanded_height()).abs() <= 0.01)
    );
}

#[test]
fn pagination_buttons_change_page() {
    let mut table = table().pagination(TablePagination::new(1));

    let next = table.next_rect();
    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(next.x + 4.0, next.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        table
            .pagination
            .as_ref()
            .map(|pagination| pagination.current),
        Some(2)
    );

    let prev = table.prev_rect();
    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(prev.x + 4.0, prev.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        table
            .pagination
            .as_ref()
            .map(|pagination| pagination.current),
        Some(1)
    );
}

#[test]
fn keyboard_navigation_selects_hovered_row() {
    let mut table = table();

    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Down)
        ),
        EventPropagation::Stop
    );
    assert_eq!(table.hovered_row_key(), Some("player"));
    assert_eq!(
        Component::handle_event(
            &mut table,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Space)
        ),
        EventPropagation::Stop
    );
    assert_eq!(table.selected_keys(), &["player".to_string()]);
}

#[test]
fn empty_table_renders_empty_surface() {
    let mut table = Table::new(TableConfig::new([TableColumn::new("name", "Name")]));
    let mut ctx = UIRenderContext::new_headless(760, 180, Theme::light());

    Component::render(&mut table, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.height >= EMPTY_HEIGHT)
    );
}
