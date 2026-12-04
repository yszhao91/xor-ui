//! Dock 表面、标题、分隔线及拖动预览呈现。
#[path = "rendering/panel.rs"]
mod panel;
#[path = "rendering/tabs.rs"]
mod tabs;
#[path = "rendering/view_tabs.rs"]
mod view_tabs;
use super::*;

impl DockLayout {
    pub(super) fn render_dock(&mut self, ctx: &mut UIRenderContext) {
        // 重新布局
        self.compute_layout();

        // 渲染所有节点
        if let Some(root) = &self.root {
            self.render_node(root, ctx);
        }

        self.render_split_handles(ctx);
        self.render_header_tooltip(ctx);

        if !self.drop_zones.is_empty()
            || self.dragging_panel.is_some()
            || self.external_drag_preview.is_some()
        {
            ctx.with_render_layer(RenderLayer::POPOVER, |ctx| {
                for zone in &self.drop_zones {
                    zone.render(ctx);
                }
                if let Some(dragging) = &self.dragging_panel {
                    self.render_dragging_tab(&dragging.tab, dragging.current_pos, ctx);
                } else if let Some(preview) = &self.external_drag_preview {
                    self.render_dragging_tab(&preview.tab, preview.current_pos, ctx);
                }
            });
        }
    }

    fn render_node(&self, node: &DockNode, ctx: &mut UIRenderContext) {
        if !self.node_rects.contains_key(node.get_id()) {
            return;
        }
        let rect = self
            .node_rects
            .get(node.get_id())
            .copied()
            .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0));

        match node {
            DockNode::Panel { .. } => {
                self.render_panel(rect, node.panel_ref().expect("原Panel"), ctx);
            }
            DockNode::Split { first, second, .. } => {
                self.render_node(first, ctx);
                self.render_node(second, ctx);
            }
        }
    }

    fn render_split_handles(&self, ctx: &mut UIRenderContext) {
        for (split_id, handle) in &self.split_handles {
            let is_resizing = self
                .resizing_split
                .as_ref()
                .map(|resizing| resizing.node_id == *split_id)
                .unwrap_or(false);
            let color = if is_resizing {
                [
                    ctx.theme.colors.primary[0],
                    ctx.theme.colors.primary[1],
                    ctx.theme.colors.primary[2],
                    0.72,
                ]
            } else {
                ctx.theme.colors.border_secondary_structured
            };

            match handle.direction {
                SplitDirection::Horizontal => {
                    let line = Rect::new(
                        handle.rect.x + handle.rect.width / 2.0 - 0.5,
                        handle.rect.y,
                        1.0,
                        handle.rect.height,
                    );
                    ctx.fill_rounded_rect(line, line.width, line.height, 0.0, color);
                }
                SplitDirection::Vertical => {
                    let line = Rect::new(
                        handle.rect.x,
                        handle.rect.y + handle.rect.height / 2.0 - 0.5,
                        handle.rect.width,
                        1.0,
                    );
                    ctx.fill_rounded_rect(line, line.width, line.height, 0.0, color);
                }
            }
        }
    }

    fn render_dragging_tab(&self, tab: &PanelTab, position: Point, ctx: &mut UIRenderContext) {
        let width = (tab.label.len() as f32 * 8.0 + 64.0).clamp(160.0, 280.0);
        let height = 38.0;
        let x = position.x + 14.0;
        let y = position.y + 14.0;

        ctx.fill_rounded_rect(
            Rect::new(x, y, width, height),
            width,
            height,
            6.0,
            [
                ctx.theme.colors.bg_elevated[0],
                ctx.theme.colors.bg_elevated[1],
                ctx.theme.colors.bg_elevated[2],
                0.96,
            ],
        );
        ctx.stroke_rounded_rect(
            Rect::new(x, y, width, height),
            6.0,
            1.5,
            ctx.theme.colors.primary,
            None,
        );

        ctx.draw_text(
            &tab.label,
            Point::new(x + width / 2.0, y + height / 2.0),
            crate::core::TextAlign::Center,
            crate::core::TextBaseline::Middle,
            ctx.theme.colors.text_primary,
            13.0,
        );
    }
}
