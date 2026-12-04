//! Table showcase for data-heavy editor and application workflows.

use super::layout_helpers::*;
use xor_ui::core::theme::Size;
use xor_ui::data_display::{
    Table, TableColumn, TableConfig, TablePagination, TableRow, TableSortOrder, TableSorter,
};
use xor_ui::layout::VBox;

pub struct TableShowcase {
    pub container: VBox,
}

impl TableShowcase {
    pub fn for_viewport(viewport_width: f32) -> Self {
        let width = responsive_table_width(viewport_width);
        let mut container = create_showcase_page(
            "Table · Production data",
            "Review column alignment, sorting, selection, pagination, expansion, disabled rows, and compact widths for tooling-grade data views.",
        );

        let mut assets = create_example_section(
            "Asset registry",
            "The table exposes predictable column keys and row keys so editor commands can consume selection without knowing renderer internals.",
        );
        let mut table = Table::new(TableConfig::new(asset_columns(width)).size(Size::Middle))
            .width(width)
            .rows(asset_rows())
            .pagination(TablePagination::new(4));
        table.selection.selected_keys = vec!["player_mesh".to_string()];
        table.expandable.expanded_keys = vec!["player_mesh".to_string()];
        table.sorter = Some(TableSorter {
            column_key: "size".to_string(),
            order: TableSortOrder::Descend,
        });
        let mut assets_stage = create_horizontal_example_container();
        assets_stage.add_child(Box::new(table));
        assets_stage.layout_children();
        assets.add_child(Box::new(assets_stage));
        assets.layout_children();
        container.add_child(Box::new(assets));

        let mut compact = create_example_section(
            "Compact runtime diagnostics",
            "Small density keeps high-frequency telemetry readable; disabled rows remain present without competing with actionable data.",
        );
        let compact_columns = [
            TableColumn::new("system", "System").width(width * 0.44),
            TableColumn::new("time", "Frame").width(width * 0.24),
            TableColumn::new("status", "Status"),
        ];
        let mut compact_stage = create_horizontal_example_container();
        compact_stage.add_child(Box::new(
            Table::new(
                TableConfig::new(compact_columns)
                    .size(Size::Small)
                    .bordered(true),
            )
            .width(width)
            .rows([
                TableRow::new("renderer").values(["Renderer", "4.8 ms", "Healthy"]),
                TableRow::new("ui").values(["UI layout", "0.7 ms", "Healthy"]),
                TableRow::new("nav")
                    .values(["Navigation mesh", "Paused", "Disabled"])
                    .disabled(true),
            ]),
        ));
        compact_stage.layout_children();
        compact.add_child(Box::new(compact_stage));
        compact.layout_children();
        container.add_child(Box::new(compact));

        container.layout_children();
        Self { container }
    }
}

fn asset_columns(width: f32) -> [TableColumn; 4] {
    [
        TableColumn::new("asset", "Asset").width(width * 0.35),
        TableColumn::new("type", "Type").width(width * 0.18),
        TableColumn::new("size", "Memory").width(width * 0.18),
        TableColumn::new("state", "Import state").width(width * 0.29),
    ]
}

fn asset_rows() -> [TableRow; 5] {
    [
        TableRow::new("player_mesh")
            .values(["player.mesh", "Mesh", "18.4 MB", "Ready"])
            .expandable("LOD0-3 · Nanite fallback · 3 material slots"),
        TableRow::new("player_mat").values(["player.mat", "Material", "2.1 MB", "Ready"]),
        TableRow::new("walk_anim").values(["walk.anim", "Animation", "6.8 MB", "Ready"]),
        TableRow::new("controller").values(["player_controller.rs", "Script", "42 KB", "Compiled"]),
        TableRow::new("legacy")
            .values([
                "legacy_collision.mesh",
                "Mesh",
                "9.3 MB",
                "Reimport required",
            ])
            .disabled(true),
    ]
}

fn responsive_table_width(viewport_width: f32) -> f32 {
    (viewport_width - 136.0).clamp(280.0, 1100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_showcase_is_responsive_and_contains_real_rows() {
        let showcase = TableShowcase::for_viewport(420.0);
        let rects = showcase.container.get_child_rects();

        assert_eq!(rects.len(), 3);
        assert!(rects[1].y > rects[0].y);
        assert!(rects[2].y > rects[1].y);
        assert_eq!(responsive_table_width(420.0), 284.0);
        assert_eq!(asset_rows().len(), 5);
    }
}
