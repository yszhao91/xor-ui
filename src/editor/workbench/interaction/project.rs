//! 项目资产面板的选择、筛选与滚动交互。

use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_asset_drag_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(point) = event.pointer_position() else {
            return EventPropagation::Continue;
        };
        if event.is_primary_pointer_event(xor_ui::core::PointerPhase::Down) {
            let Some(project_rect) = self.project_content_rect() else {
                return EventPropagation::Continue;
            };
            let asset = self.read_state(|state| {
                Self::project_asset_tiles(project_rect, state)
                    .into_iter()
                    .find(|(_, tile)| tile.contains(point))
                    .map(|(asset, _)| asset)
            });
            let Some(asset) = asset else {
                return EventPropagation::Continue;
            };
            ctx.request_focus(self.component_id);
            self.with_state(|state| {
                if state.project_browser.catalog {
                    project_browser::catalog::press(state, &asset);
                }
                state.select_asset(&asset.id);
                state.begin_asset_drag(asset.id, point);
            });
            ctx.capture_pointer(self.component_id);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        if event.is_pointer_event(xor_ui::core::PointerPhase::Move) {
            let dragging = self.with_state(|state| {
                let exists = state.asset_drag.is_some();
                state.update_asset_drag(point);
                exists
            });
            if dragging {
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }

        if event.is_primary_pointer_event(xor_ui::core::PointerPhase::Up)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
        {
            let drag = self.with_state(|state| state.asset_drag.take());
            let Some(drag) = drag else {
                return EventPropagation::Continue;
            };
            ctx.release_pointer(self.component_id);
            if drag.active {
                self.with_state(|s| s.project_browser.last_click = None);
            }
            if drag.active && self.assign_asset_drop_to_property(&drag.asset_id, point) {
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            let viewport = self
                .dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find_map(|(panel_id, panel_rect)| {
                    (panel_id == "scene").then(|| {
                        self.read_state(|state| {
                            Self::scene_viewport_rect(Self::dock_content_rect(panel_rect), state)
                        })
                    })
                });
            if drag.active
                && let Some(viewport) = viewport.filter(|viewport| viewport.contains(point))
            {
                let asset = self.read_state(|state| {
                    state
                        .assets
                        .iter()
                        .find(|asset| asset.id == drag.asset_id)
                        .cloned()
                });
                if let Some(asset) = asset {
                    let normalized = [
                        ((point.x - viewport.x) / viewport.width.max(1.0)).clamp(0.0, 1.0),
                        ((point.y - viewport.y) / viewport.height.max(1.0)).clamp(0.0, 1.0),
                    ];
                    let request = EditorAssetDropRequest {
                        asset_id: asset.id,
                        name: asset.name,
                        kind: asset.kind,
                        source_path: asset.source_path,
                        scene_position: normalized,
                    };
                    if let Some(action) = request.into_application_action() {
                        ctx.submit_action(action);
                    }
                }
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        EventPropagation::Continue
    }

    pub(in crate::editor::workbench) fn handle_project_click(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        point: Point,
        rect: Rect,
    ) -> bool {
        if self.read_state(|state| state.assets.is_empty()) {
            for (key, mut button) in
                panels::project_empty_buttons(layout::project_assets_rect(rect))
            {
                if Component::handle_event(&mut button, ctx, &UiEvent::pointer_click(point))
                    == EventPropagation::Stop
                {
                    self.queue_host_command(EditorWorkbenchCommand::new(key));
                    return true;
                }
            }
        }
        for (filter, chip) in Self::project_filter_rects(rect) {
            let active = self.read_state(|state| state.asset_filter == filter);
            let mut filter_tag = Self::project_filter_tag_for_chip(filter, chip, active);
            if Component::handle_event(&mut filter_tag, ctx, &UiEvent::pointer_click(point))
                == EventPropagation::Stop
            {
                self.dispatch_action(EditorAction::SetAssetFilter(filter));
                return true;
            }
        }

        let (tiles, selected_asset_id) = self.read_state(|state| {
            (
                Self::project_asset_tiles(rect, state),
                state.selected_asset_id.clone(),
            )
        });
        for (asset, tile) in tiles {
            let selected = selected_asset_id.as_deref() == Some(asset.id.as_str());
            let asset_id = asset.id.clone();
            let mut asset_view = Self::asset_item_view_for_tile(asset, tile, selected);
            if asset_view.handle_event(ctx, &UiEvent::pointer_click(point))
                == EventPropagation::Stop
            {
                self.dispatch_action(EditorAction::SelectAsset(asset_id));
                return true;
            }
        }

        false
    }

    pub(in crate::editor::workbench) fn handle_project_wheel(
        &self,
        point: Point,
        delta_y: f32,
        rect: Rect,
    ) -> bool {
        if !rect.contains(point) || delta_y.abs() <= f32::EPSILON {
            return false;
        }
        let columns = layout::project_tile_columns(rect);
        let visible_rows = layout::project_asset_tile_rects(rect)
            .len()
            .div_ceil(columns)
            .max(1);
        let (current, asset_count) =
            self.read_state(|state| (state.asset_scroll_row, state.visible_asset_indices.len()));
        let total_rows = asset_count.div_ceil(columns);
        let max_row = total_rows.saturating_sub(visible_rows);
        let next = if delta_y < 0.0 {
            current.saturating_add(1).min(max_row)
        } else {
            current.saturating_sub(1)
        };
        if next == current {
            return false;
        }
        self.dispatch_action(EditorAction::SetAssetScrollRow(next));
        true
    }

    pub(in crate::editor::workbench) fn handle_hierarchy_wheel(
        &self,
        point: Point,
        delta_y: f32,
        rect: Rect,
    ) -> bool {
        let tree_rect = Self::hierarchy_tree_rect(rect);
        if !tree_rect.contains(point) || delta_y.abs() <= f32::EPSILON {
            return false;
        }

        let (current, total_rows, row_height) = self.read_state(|state| {
            let tree = Self::hierarchy_tree_for_state(rect, state);
            (
                state.hierarchy_scroll_row,
                tree.visible_row_count(),
                tree.config.row_height,
            )
        });
        let visible_rows = (tree_rect.height / row_height.max(1.0)).floor().max(1.0) as usize;
        let max_row = total_rows.saturating_sub(visible_rows);
        let step = 3;
        let next = if delta_y < 0.0 {
            current.saturating_add(step).min(max_row)
        } else {
            current.saturating_sub(step)
        };
        if next == current {
            return false;
        }
        self.dispatch_action(EditorAction::SetHierarchyScrollRow(next));
        true
    }

    pub(in crate::editor::workbench) fn handle_panel_wheel(
        &self,
        point: Point,
        delta_y: f32,
    ) -> bool {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .any(|(panel_id, panel_rect)| {
                let content_rect = Self::dock_content_rect(panel_rect);
                match panel_id.as_str() {
                    "project" => self.handle_project_wheel(point, delta_y, content_rect),
                    "hierarchy" => self.handle_hierarchy_wheel(point, delta_y, content_rect),

                    // Inspector 内部的 PropertyGrid 负责实际滚动；即使当前指针落在
                    // 标题、留白或不可滚动内容上，停靠面板仍必须形成输入隔离边界，
                    // 禁止滚轮继续穿透到场景 Canvas 并改变视口缩放。
                    "inspector" => content_rect.contains(point),
                    _ => false,
                }
            })
    }
}
