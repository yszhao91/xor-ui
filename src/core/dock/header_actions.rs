//! Panel标题操作只改变原布局或回送原命令；隐藏不结束终端进程。
use super::*;
impl DockLayout {
    pub(super) fn render_header_tooltip(&self, ctx: &mut UIRenderContext) {
        let Some((id, index)) = self.header_hovered.as_ref() else {
            return;
        };
        let Some(panel) = self.panel(id) else {
            return;
        };
        let Some(rect) = self.panel_rect(id) else {
            return;
        };
        let actions = self.header_buttons(panel, rect);
        let Some((bounds, action)) = actions.get(*index) else {
            return;
        };
        let mut tooltip = crate::Tooltip::new("", action.tooltip)
            .trigger(crate::TooltipTrigger::Hover)
            .show_trigger(false)
            .placement(crate::TooltipPlacement::Bottom)
            .position(bounds.x, bounds.y)
            .size(bounds.width, bounds.height);
        // 原 Tooltip 用世界变换避让窗口；不能只设置局部位置后按 identity 裁切。
        tooltip.update_transform(&self.transform.world_transform);
        tooltip.set_open(true);
        ctx.with_render_layer(RenderLayer::POPOVER, |ctx| {
            Component::render(&mut tooltip, ctx)
        });
    }
    pub(super) fn header_buttons(
        &self,
        panel: DockPanelRef<'_>,
        rect: Rect,
    ) -> Vec<(Rect, DockHeaderAction)> {
        let mut actions = self.view_header_actions(panel.tabs, panel.active_tab);
        if self.tab_presentation(panel) == DockTabPresentation::Panel {
            actions.extend([
                DockHeaderAction {
                    command: "dock/maximize",
                    icon: "codicon:chevron-up",
                    tooltip: "最大化/还原面板",
                    source_token: None,
                },
                DockHeaderAction {
                    command: "dock/hide",
                    icon: "codicon:close",
                    tooltip: "隐藏面板",
                    source_token: None,
                },
            ]);
        }
        let count = actions.len();
        actions
            .into_iter()
            .enumerate()
            .map(|(i, action)| {
                (
                    Rect::new(
                        rect.right() - 32.0 - (count - i - 1) as f32 * 30.0,
                        rect.y + 4.0,
                        26.0,
                        26.0,
                    ),
                    action,
                )
            })
            .collect()
    }
    pub(super) fn header_action_at(&self, point: Point) -> Option<(String, usize)> {
        self.get_panel_rects().into_iter().find_map(|(id, rect)| {
            if !rect.contains(point) {
                return None;
            }
            let panel = self.panel(&id)?;
            self.header_buttons(panel, rect)
                .iter()
                .position(|(bounds, _)| bounds.contains(point))
                .map(|i| (id, i))
        })
    }
    pub(super) fn update_header_hover(&mut self, ctx: &mut crate::core::EventCtx, event: &UiEvent) {
        if !event.is_pointer_event(PointerPhase::Move)
            && !event.is_pointer_event(PointerPhase::Leave)
        {
            return;
        }
        let next = if event.is_pointer_event(PointerPhase::Leave) {
            None
        } else {
            event
                .pointer_position()
                .and_then(|p| self.header_action_at(p))
        };
        if next != self.header_hovered {
            self.header_hovered = next;
            ctx.request_redraw();
        }
        if self.header_hovered.is_some() {
            ctx.set_cursor(crate::core::CursorIcon::Pointer);
        }
    }
    pub(super) fn render_header_actions(
        &self,
        panel: DockPanelRef<'_>,
        rect: Rect,
        ctx: &mut UIRenderContext,
    ) {
        let tabs = panel.tabs;
        let active = panel.active_tab;
        let id = Some(panel.id);
        ctx.push_clip(Rect::new(rect.x, rect.y, rect.width, DOCK_TAB_BAR_HEIGHT));
        for (index, (bounds, action)) in self.header_buttons(panel, rect).into_iter().enumerate() {
            let pressed = self.header_pressed.as_ref().is_some_and(|press| {
                Some(press.panel.as_str()) == id
                    && tabs.get(active).is_some_and(|tab| {
                        tab.key == press.tab && Some(tab.instance_id()) == press.tab_instance
                    })
                    && press.panel_bounds == rect
                    && press.maximized == (self.maximized_panel.as_deref() == id)
                    && press.bounds == bounds
                    && press.command == action.command
                    && press.source_token == action.source_token
            });
            if pressed
                || self
                    .header_hovered
                    .as_ref()
                    .is_some_and(|(hover, i)| Some(hover.as_str()) == id && *i == index)
            {
                ctx.fill_rounded_rect(
                    bounds,
                    bounds.width,
                    bounds.height,
                    3.0,
                    if pressed {
                        ctx.theme.colors.component_active
                    } else {
                        ctx.theme.colors.component_hover
                    },
                );
            }
            let icon = if action.command == "dock/maximize" && self.maximized_panel.as_deref() == id
            {
                "codicon:chevron-down"
            } else {
                action.icon
            };
            let _ = ctx.draw_icon_key(
                icon,
                Point::new(bounds.x + 5.0, bounds.y + 5.0),
                16.0,
                ctx.theme.colors.text_secondary,
            );
        }
        ctx.pop_clip();
    }
}
