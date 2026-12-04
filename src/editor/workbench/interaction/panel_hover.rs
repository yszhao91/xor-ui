//! 层级/任意宿主集合/资产的原hover值按一次原Tab实例来源更新与撤销。
use super::super::*;
use crate::editor::workbench::state::view_interaction::{self, ViewHover, ViewSource};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn update_panel_hover(
        &self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> bool {
        let Some(point) = event.pointer_position() else {
            return false;
        };
        let mut entity = None;
        let mut asset = None;
        let mut filter = None;
        for (panel, rect) in self.dock_layout.get_active_panel_rects() {
            let content = Self::dock_content_rect(rect);
            if !content.contains(point) {
                continue;
            }
            let Some(tab) = self.panel_tab_instance(&panel) else {
                continue;
            };
            let source = ViewSource {
                owner: self.component_id,
                tab,
            };
            match panel.as_str() {
                "hierarchy" => {
                    entity = self
                        .read_state(|s| Self::hierarchy_tree_for_state(content, s))
                        .key_at_point(point)
                        .map(|value| ViewHover {
                            source,
                            panel: panel.clone(),
                            value,
                        });
                }
                key if self.is_host_panel(key) => {
                    entity = self
                        .read_state(|s| Self::host_panel_tree_for_state(key, content, s))
                        .key_at_point(point)
                        .map(|value| ViewHover {
                            source,
                            panel: panel.clone(),
                            value,
                        });
                }
                "project" => {
                    filter = Self::project_filter_rects(content).into_iter().find_map(
                        |(value, bounds)| {
                            bounds.contains(point).then(|| ViewHover {
                                source,
                                panel: panel.clone(),
                                value,
                            })
                        },
                    );
                    if filter.is_none() {
                        asset = self
                            .read_state(|s| {
                                Self::project_asset_tiles(content, s).into_iter().find_map(
                                    |(asset, bounds)| bounds.contains(point).then_some(asset.id),
                                )
                            })
                            .map(|value| ViewHover {
                                source,
                                panel: panel.clone(),
                                value,
                            });
                    }
                }
                _ => {}
            }
            break;
        }
        let changed = self.with_state(|state| {
            view_interaction::replace_from(&mut state.hovered_entity_id, entity, self.component_id)
                | view_interaction::replace_from(
                    &mut state.hovered_asset_id,
                    asset,
                    self.component_id,
                )
                | view_interaction::replace_from(
                    &mut state.hovered_asset_filter,
                    filter,
                    self.component_id,
                )
        });
        if changed {
            ctx.request_redraw();
        }
        changed
    }
    pub(in crate::editor::workbench) fn clear_owned_panel_hover(
        &self,
        ctx: &mut crate::EventCtx,
    ) -> bool {
        let changed = self.with_state(|state| {
            view_interaction::clear_from(&mut state.hovered_entity_id, self.component_id)
                | view_interaction::clear_from(&mut state.hovered_asset_id, self.component_id)
                | view_interaction::clear_from(&mut state.hovered_asset_filter, self.component_id)
        });
        if changed {
            ctx.request_redraw();
        }
        changed
    }
    pub(in crate::editor::workbench) fn reconcile_panel_hover(&self, ctx: &mut crate::EventCtx) {
        let visible = self.dock_layout.get_active_panel_rects();
        let changed = self.with_state(|state| {
            self.retain_panel_hover(&mut state.hovered_entity_id, &visible)
                | self.retain_panel_hover(&mut state.hovered_asset_id, &visible)
                | self.retain_panel_hover(&mut state.hovered_asset_filter, &visible)
        });
        if changed {
            ctx.request_redraw();
        }
    }
    fn retain_panel_hover<T>(
        &self,
        value: &mut Option<ViewHover<T>>,
        visible: &[(String, Rect)],
    ) -> bool {
        let invalid = value.as_ref().is_some_and(|hover| {
            hover.source.owner == self.component_id
                && (!visible.iter().any(|(key, _)| key == &hover.panel)
                    || self.panel_tab_instance(&hover.panel) != Some(hover.source.tab))
        });
        if invalid {
            *value = None;
        }
        invalid
    }
}
