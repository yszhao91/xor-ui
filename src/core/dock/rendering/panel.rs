//! Dock 面板表面、标签与内容裁剪。
use super::super::*;

impl DockLayout {
    pub(super) fn render_panel(
        &self,
        rect: Rect,
        panel: DockPanelRef<'_>,
        ctx: &mut UIRenderContext,
    ) {
        let tabs = panel.tabs;
        let active_tab = panel.active_tab;
        let panel_tabs = self.tab_presentation(panel) == DockTabPresentation::Panel;
        // 背景
        ctx.fill_rounded_rect(
            rect,
            rect.width,
            rect.height,
            0.0,
            if self.title_only(panel) {
                ctx.theme.colors.component
            } else {
                ctx.theme.colors.bg_container
            },
        );

        // 标签栏
        ctx.fill_rounded_rect(
            Rect::new(rect.x, rect.y, rect.width, DOCK_TAB_BAR_HEIGHT),
            rect.width,
            DOCK_TAB_BAR_HEIGHT,
            0.0,
            ctx.theme.colors.component,
        );

        // 渲染标签页
        ctx.push_clip(Rect::new(rect.x, rect.y, rect.width, DOCK_TAB_BAR_HEIGHT));
        for layout in self.panel_tab_layouts(panel, rect) {
            let tab = &tabs[layout.index];
            let tab_rect = layout.tab_rect;
            let is_active = layout.index == active_tab;

            if is_active && (tabs.len() > 1 || panel_tabs) && !self.title_only(panel) {
                if !panel_tabs {
                    ctx.fill_rounded_rect(
                        Rect::new(
                            tab_rect.x,
                            rect.y + 2.0,
                            tab_rect.width,
                            DOCK_TAB_BAR_HEIGHT - 2.0,
                        ),
                        tab_rect.width,
                        DOCK_TAB_BAR_HEIGHT - 2.0,
                        3.0,
                        ctx.theme.colors.bg_elevated,
                    );
                }
                ctx.fill_rounded_rect(
                    Rect::new(
                        tab_rect.x + 8.0,
                        rect.y + DOCK_TAB_BAR_HEIGHT - 2.0,
                        (tab_rect.width - 16.0).max(0.0),
                        2.0,
                    ),
                    (tab_rect.width - 16.0).max(0.0),
                    2.0,
                    0.0,
                    ctx.theme.colors.primary,
                );
            }

            let icon = Self::tab_icon_key(tab)
                .filter(|_| tab_rect.width >= 36.0 && !self.title_only(panel) && !panel_tabs);
            let title_color = if is_active {
                ctx.theme.colors.text_primary
            } else {
                ctx.theme.colors.text_secondary
            };
            if let Some(icon) = icon {
                let _ = ctx.draw_icon_key(
                    icon,
                    Point::new(
                        tab_rect.x + 10.0,
                        rect.y + (DOCK_TAB_BAR_HEIGHT - 16.0) / 2.0,
                    ),
                    16.0,
                    title_color,
                );
            }

            let text_x = tab_rect.x + if icon.is_some() { 30.0 } else { 12.0 };
            let text_right = layout
                .close_rect
                .map_or(tab_rect.right() - 8.0, |close| close.x - 4.0);
            let title = Self::fitted_tab_label(ctx, &tab.label, (text_right - text_x).max(0.0));
            // 每个标签独立裁剪；全栏裁剪不能阻止长文本侵入旁边的关闭或下一个标签。
            ctx.push_clip(Rect::new(
                text_x,
                rect.y,
                (text_right - text_x).max(0.0),
                DOCK_TAB_BAR_HEIGHT,
            ));
            ctx.draw_text(
                &title,
                Point::new(text_x, rect.y + DOCK_TAB_BAR_HEIGHT / 2.0),
                crate::core::TextAlign::Left,
                crate::core::TextBaseline::Middle,
                if is_active {
                    ctx.theme.colors.text_primary
                } else {
                    ctx.theme.colors.text_secondary
                },
                13.0,
            );
            ctx.pop_clip();

            if let Some(close_rect) = layout.close_rect {
                let color = if is_active {
                    ctx.theme.colors.text_secondary
                } else {
                    ctx.theme.colors.text_tertiary
                };
                let _ = ctx.draw_semantic_icon(
                    crate::core::SemanticIcon::Close,
                    Point::new(close_rect.x + 3.0, close_rect.y + 3.0),
                    close_rect.width - 6.0,
                    color,
                );
            }
        }
        ctx.pop_clip();
        self.render_header_actions(panel, rect, ctx);

        // 内容区域边框
        ctx.fill_rounded_rect(
            Rect::new(rect.x, rect.y + DOCK_TAB_BAR_HEIGHT, rect.width, 1.0),
            rect.width,
            1.0,
            0.0,
            ctx.theme.colors.border_secondary,
        );

        // 渲染内容区域（根据面板类型）
        if let Some(active) = tabs.get(active_tab) {
            let content_rect = Rect::new(
                rect.x + DOCK_CONTENT_INSET,
                rect.y + DOCK_TAB_BAR_HEIGHT + DOCK_CONTENT_INSET,
                (rect.width - DOCK_CONTENT_INSET * 2.0).max(0.0),
                (rect.height - DOCK_TAB_BAR_HEIGHT - DOCK_CONTENT_INSET * 2.0).max(0.0),
            );
            self.render_panel_content((self.content_key_resolver)(&active.key), content_rect, ctx);
        }
    }

    fn render_panel_content(&self, panel_id: &str, rect: Rect, ctx: &mut UIRenderContext) {
        if let Some(renderer) = &self.panel_renderer {
            renderer(panel_id, rect, ctx);
            return;
        }

        // 临时渲染：显示面板 ID
        ctx.draw_text(
            &format!("{} Panel", panel_id),
            Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
            crate::core::TextAlign::Center,
            crate::core::TextBaseline::Middle,
            ctx.theme.colors.text_tertiary,
            14.0,
        );
    }
}
