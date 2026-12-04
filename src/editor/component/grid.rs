//! 属性文档到通用控件的装配，保持原布局与滚动状态。
use super::*;

impl EditorInspector {
    /// 由宿主提交原资源目录的预览快照；只影响展示，不改变作者文档与历史。
    pub fn set_asset_previews(
        &mut self,
        previews: std::sync::Arc<std::collections::HashMap<String, crate::AssetPreview>>,
    ) {
        self.grid.set_asset_previews(previews);
    }

    /// 作者表单可按中文标签长度调整列宽；重建属性表时保持宿主布局选择。
    pub fn set_label_width(&mut self, width: f32) {
        if width.is_finite() && width > 0. {
            self.label_width = Some(width);
            self.grid.config.label_width = width;
        }
    }
    pub(super) fn grid_from_document(
        document: &InspectorDocument,
        query: &str,
        size: (f32, f32),
        scroll_offset: f32,
    ) -> PropertyGrid {
        let sections = document
            .components
            .iter()
            .map(|component| {
                let items = component
                    .properties
                    .iter()
                    .map(|property| {
                        let mut item = PropertyGridItem::new(
                            property.id.clone(),
                            property.label.clone(),
                            property.value.clone(),
                        )
                        .editor(property.editor)
                        .read_only(property.read_only);
                        item.default_value = property.default_value.clone();
                        item.group = property.group.clone();
                        item
                    })
                    .collect();
                PropertyGridSection::new(component.id.clone(), component.title.clone(), items)
                    .expanded(component.expanded)
                    .removable(component.removable && document.scope.is_selection())
                    .reorderable(document.scope.is_selection())
            })
            .collect();
        let mut grid = PropertyGrid::with_config(
            sections,
            PropertyGridConfig {
                label_width: 120.0,
                row_height: 32.0,
                section_header_height: 32.0,
                padding_x: 8.0,
                padding_y: 8.0,
                section_gap: 10.0,
                number_step: 0.5,
                vector_step: 0.1,
                drag_pixels_per_step: 4.0,
                show_surface: false,
                editable: true,
            },
        )
        .position(0.0, TOOLBAR_HEIGHT)
        .size(size.0, (size.1 - TOOLBAR_HEIGHT).max(1.0));
        grid.set_query(query);
        grid.set_scroll_offset(scroll_offset);
        grid
    }

    pub(super) fn rebuild_grid(&mut self) {
        let query = self.search.value().to_string();
        let scroll_offset = self.grid.scroll_offset();
        let groups = self.grid.group_expansion();
        let previews = self.grid.asset_preview_snapshot();
        let settings = self.grid.settings_presentation();
        self.grid =
            Self::grid_from_document(self.session.document(), &query, self.size, scroll_offset);
        self.grid.restore_group_expansion(groups);
        self.grid.set_settings_presentation(settings);
        self.grid.set_asset_previews(previews);
        if let Some(width) = self.label_width {
            self.grid.config.label_width = width;
        }
        self.grid.update_transform(&self.transform.world_transform);
    }
}
