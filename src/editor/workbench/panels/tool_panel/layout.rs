//! 工具面板纯布局计算。

use xor_ui::core::Rect;

use crate::editor::workbench::host::{
    EditorToolActionId, EditorToolFieldKind, EditorToolPanelItem, EditorToolPanelModel,
    EditorToolRowId, EditorToolSectionId, EditorToolTableId, EditorToolValueId,
};

const INSET: f32 = 7.0;
const HEADER_HEIGHT: f32 = 48.0;
const SECTION_HEADER: f32 = 30.0;
const FIELD_HEIGHT: f32 = 54.0;
const STACKED_FIELD_HEIGHT: f32 = 72.0;
const READONLY_HEIGHT: f32 = 46.0;
const TASK_HEIGHT: f32 = 76.0;
const TABLE_HEADER: f32 = 28.0;
const TABLE_ROW: f32 = 26.0;
const DIAGNOSTIC_HEIGHT: f32 = 42.0;
const ACTION_HEIGHT: f32 = 48.0;
const GAP: f32 = 6.0;

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) enum ToolPanelHit {
    Section(EditorToolSectionId),
    Boolean(EditorToolValueId),
    Enumeration(EditorToolValueId),
    TableRow(EditorToolTableId, EditorToolRowId),
    Action(EditorToolActionId),
    TableAction(
        EditorToolTableId,
        Option<EditorToolRowId>,
        EditorToolActionId,
    ),
}

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct ToolPanelLayout {
    pub header: Rect,
    pub content_clip: Rect,
    pub section_headers: Vec<(EditorToolSectionId, Rect)>,
    pub items: Vec<(usize, usize, Rect)>,
    pub input_rects: Vec<(EditorToolValueId, Rect)>,
    pub table_headers: Vec<(usize, usize, Rect)>,
    pub table_rows: Vec<(EditorToolTableId, usize, Rect)>,
    pub diagnostic_rows: Vec<(usize, usize, usize, Rect)>,
    pub actions: Vec<(EditorToolActionId, Rect)>,
    pub hits: Vec<(ToolPanelHit, Rect)>,
    pub max_scroll: f32,
}

pub(in crate::editor::workbench) fn build(
    rect: Rect,
    model: &EditorToolPanelModel,
    scroll_y: f32,
) -> ToolPanelLayout {
    if model.presentation == crate::EditorToolPanelPresentation::SourceControl {
        return super::source_control::build(rect, model, scroll_y);
    }
    let inner = Rect::new(
        rect.x + INSET,
        rect.y + INSET,
        (rect.width - INSET * 2.0).max(0.0),
        (rect.height - INSET * 2.0).max(0.0),
    );
    let visible_actions = model.actions.iter().filter(|action| action.visible).count();
    let action_height = if visible_actions == 0 {
        0.0
    } else {
        ACTION_HEIGHT
    };
    let header = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        HEADER_HEIGHT.min(inner.height),
    );
    let content_clip = Rect::new(
        inner.x,
        header.bottom(),
        (inner.width - 12.0).max(0.0),
        (inner.height - header.height - action_height).max(0.0),
    );
    let mut layout = ToolPanelLayout {
        header,
        content_clip,
        section_headers: Vec::new(),
        items: Vec::new(),
        input_rects: Vec::new(),
        table_headers: Vec::new(),
        table_rows: Vec::new(),
        diagnostic_rows: Vec::new(),
        actions: Vec::new(),
        hits: Vec::new(),
        max_scroll: 0.0,
    };
    let mut y = content_clip.y - scroll_y;
    for (section_index, section) in model
        .sections
        .iter()
        .enumerate()
        .filter(|(_, item)| item.visible)
    {
        let section_rect = Rect::new(content_clip.x, y, content_clip.width, SECTION_HEADER);
        layout
            .section_headers
            .push((section.id.clone(), section_rect));
        if section.collapsible {
            layout
                .hits
                .push((ToolPanelHit::Section(section.id.clone()), section_rect));
        }
        y += SECTION_HEADER + GAP;
        if section.collapsed {
            continue;
        }
        for (item_index, item) in section.items.iter().enumerate() {
            match item {
                EditorToolPanelItem::ReadOnlyText(_) => {
                    push_item(
                        &mut layout,
                        section_index,
                        item_index,
                        &mut y,
                        READONLY_HEIGHT,
                    );
                }
                EditorToolPanelItem::Field(field) if field.visible => {
                    let height = if content_clip.width < 360.0 {
                        STACKED_FIELD_HEIGHT
                    } else {
                        FIELD_HEIGHT
                    };
                    let item_rect =
                        push_item(&mut layout, section_index, item_index, &mut y, height);
                    let control = field_control_rect(item_rect);
                    match &field.kind {
                        EditorToolFieldKind::Text(_) | EditorToolFieldKind::Number(_) => {
                            layout.input_rects.push((field.id.clone(), control));
                        }
                        EditorToolFieldKind::Enumeration(_) => {
                            layout
                                .hits
                                .push((ToolPanelHit::Enumeration(field.id.clone()), control));
                        }
                        EditorToolFieldKind::Boolean => {
                            layout
                                .hits
                                .push((ToolPanelHit::Boolean(field.id.clone()), control));
                        }
                    }
                }
                EditorToolPanelItem::Field(_) => {}
                EditorToolPanelItem::Table(table) => {
                    let header_rect =
                        push_item(&mut layout, section_index, item_index, &mut y, TABLE_HEADER);
                    layout
                        .table_headers
                        .push((section_index, item_index, header_rect));
                    for (row_index, row) in table.rows.iter().enumerate() {
                        let row_rect = Rect::new(content_clip.x, y, content_clip.width, TABLE_ROW);
                        layout
                            .table_rows
                            .push((table.id.clone(), row_index, row_rect));
                        layout.hits.push((
                            ToolPanelHit::TableRow(table.id.clone(), row.id.clone()),
                            row_rect,
                        ));
                        y += TABLE_ROW;
                    }
                    y += GAP;
                }
                EditorToolPanelItem::Diagnostics(diagnostics) => {
                    for diagnostic_index in 0..diagnostics.len() {
                        let row =
                            Rect::new(content_clip.x, y, content_clip.width, DIAGNOSTIC_HEIGHT);
                        layout.diagnostic_rows.push((
                            section_index,
                            item_index,
                            diagnostic_index,
                            row,
                        ));
                        y += DIAGNOSTIC_HEIGHT + 2.0;
                    }
                    y += GAP;
                }
                EditorToolPanelItem::Task(_) => {
                    push_item(&mut layout, section_index, item_index, &mut y, TASK_HEIGHT);
                }
            }
        }
    }
    layout.max_scroll = (y + scroll_y - content_clip.bottom()).max(0.0);
    build_actions(&mut layout, model, inner);
    layout
}

pub(super) fn field_control_rect(bounds: Rect) -> Rect {
    if bounds.width < 360.0 {
        Rect::new(
            bounds.x + 4.0,
            bounds.y + 28.0,
            (bounds.width - 8.0).max(1.0),
            34.0,
        )
    } else {
        Rect::new(
            bounds.x + bounds.width * 0.38,
            bounds.y + 10.0,
            bounds.width * 0.62 - 8.0,
            34.0,
        )
    }
}

fn push_item(
    layout: &mut ToolPanelLayout,
    section: usize,
    item: usize,
    y: &mut f32,
    height: f32,
) -> Rect {
    let rect = Rect::new(layout.content_clip.x, *y, layout.content_clip.width, height);
    layout.items.push((section, item, rect));
    *y += height + GAP;
    rect
}

fn build_actions(layout: &mut ToolPanelLayout, model: &EditorToolPanelModel, inner: Rect) {
    let visible = model
        .actions
        .iter()
        .filter(|action| action.visible)
        .collect::<Vec<_>>();
    if visible.is_empty() {
        return;
    }
    let gap = 6.0;
    let width = ((inner.width - gap * (visible.len().saturating_sub(1) as f32))
        / visible.len() as f32)
        .max(1.0);
    let y = inner.bottom() - ACTION_HEIGHT + 8.0;
    for (index, action) in visible.into_iter().enumerate() {
        let rect = Rect::new(inner.x + index as f32 * (width + gap), y, width, 34.0);
        layout.actions.push((action.id.clone(), rect));
        layout
            .hits
            .push((ToolPanelHit::Action(action.id.clone()), rect));
    }
}

use crate::editor::workbench::state::EditorWorkbenchState;
pub(in crate::editor::workbench) fn layout_for_state(
    panel_id: &str,
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Option<ToolPanelLayout> {
    let session = state.tool_panel_sessions.get(panel_id)?;
    Some(build(rect, &session.model, session.scroll_y))
}
