//! 高频侧边工具仅投影原目录、模式资格及命令，不创建第二套编辑状态。
use super::super::super::*;

impl EditorWorkbench {
    pub(super) fn sidebar_toolbar_items(
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<ToolbarItem> {
        if profile.sidebar_toolbar_keys.is_empty() {
            return Vec::new();
        }
        let source = Self::toolbar_items(Rect::new(0.0, 0.0, 4096.0, 84.0), state, profile);
        let mut items = profile
            .sidebar_toolbar_keys
            .iter()
            .filter_map(|key| {
                let mut item = source.iter().find(|item| item.key == *key)?.clone();
                if let Some(spec) = profile.toolbar_wide.iter().find(|spec| spec.key == *key) {
                    item.tooltip = Some(if profile.toolbar_tooltips_are_literal {
                        spec.tooltip_key.into()
                    } else {
                        t(spec.tooltip_key)
                    });
                }
                // 原名称保留；狭窄文字槽由原工具栏裁剪。
                item.width = 32.0;
                item.placement = ToolbarItemPlacement::Start;
                Some(item)
            })
            .collect::<Vec<_>>();
        let contributed = source
            .into_iter()
            .filter(|item| item.key.starts_with("edit_tool/"))
            .map(|mut item| {
                // 原名称保留；狭窄文字槽由原工具栏裁剪。
                item.width = 32.0;
                item
            })
            .collect::<Vec<_>>();
        if !contributed.is_empty() {
            items.push(ToolbarItem::separator());
            items.extend(contributed);
        }
        let mut more = super::model::overflow_item(profile);
        // 更多入口保留原名称。
        more.width = 32.0;
        items.push(more);
        items
    }

    pub(in crate::editor::workbench) fn sidebar_toolbar_for_state(
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Toolbar {
        Toolbar::with_config(
            Self::sidebar_toolbar_items(state, profile),
            ToolbarConfig {
                appearance: crate::general::ToolbarAppearance::Vertical,
                padding_x: 6.0,
                gap: 5.0,
                button_height: 32.0,
                icon_size: 18.0,
                show_surface: false,
                ..Default::default()
            },
        )
    }

    pub(super) fn sidebar_rect(&self) -> Rect {
        let width = if self.mode == WorkbenchMode::Main {
            layout::sidebar_width(self.size.0, &self.profile)
        } else {
            0.0
        };
        let top = self.toolbar_rect().bottom() + self.workspace_tab_height();
        Rect::new(
            0.0,
            top,
            width,
            (self.size.1 - top - layout::status_height(&self.profile)).max(0.0),
        )
    }

    pub(super) fn layout_sidebar_toolbar(&mut self) {
        let rect = self.sidebar_rect();
        self.layout_sidebar_tabs(rect);
        self.sidebar_toolbar.transform.set_position(rect.x, rect.y);
        self.sidebar_toolbar.size = (rect.width, rect.height);
        self.sidebar_toolbar
            .update_transform(&self.transform.world_transform);
    }

    pub(in crate::editor::workbench) fn draw_sidebar_toolbar(&mut self, ctx: &mut UIRenderContext) {
        let rect = self.sidebar_rect();
        if rect.width == 0.0 {
            return;
        }
        let colors = theme::editor_colors(&ctx.theme);
        Self::draw_rect(
            ctx,
            rect,
            if self.profile.compact_shell {
                colors.menu_bar
            } else {
                colors.toolbar
            },
        );
        Self::draw_rect(
            ctx,
            Rect::new(rect.right() - 1.0, rect.y, 1.0, rect.height),
            colors.border,
        );
        if self.profile.sidebar_panel_keys.is_empty() {
            Component::render(&mut self.sidebar_toolbar, ctx);
        } else {
            Component::render(&mut self.sidebar_tabs, ctx);
        }
    }

    pub(in crate::editor::workbench) fn draw_sidebar_tooltip(&mut self, ctx: &mut UIRenderContext) {
        if !self.profile.sidebar_panel_keys.is_empty() {
            self.draw_sidebar_tabs_tooltip(ctx);
            return;
        }
        let Some(key) = self.sidebar_toolbar.hovered_key() else {
            return;
        };
        if self.sidebar_rect().width == 0.0 {
            return;
        }
        let Some(item) = self
            .sidebar_toolbar
            .items
            .iter()
            .find(|item| item.key == key)
        else {
            return;
        };
        let Some(rect) = self.sidebar_toolbar.item_rect(key) else {
            return;
        };
        let title = item.tooltip.clone().unwrap_or_else(|| item.label.clone());
        let world = self.sidebar_toolbar.transform.local_rect_to_world(rect);
        render_sidebar_tooltip(ctx, title, world);
    }

    pub(super) fn dispatch_sidebar_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let rect = self.sidebar_rect();
        if !self.profile.sidebar_panel_keys.is_empty() {
            return self.dispatch_sidebar_tabs(ctx, event);
        }
        if rect.width == 0.0 || event.pointer_phase().is_none() {
            return EventPropagation::Continue;
        }
        let inside = self
            .transform
            .event_point_to_local(event)
            .is_some_and(|point| rect.contains(point));
        let result = Component::handle_event(&mut self.sidebar_toolbar, ctx, event);
        if let Some(key) = self.sidebar_toolbar.take_clicked_key() {
            self.apply_toolbar_click(ctx, Some(&key), Rect::new(0.0, 0.0, 4096.0, 84.0));
            ctx.request_redraw();
        }
        if inside || result == EventPropagation::Stop {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

#[cfg(test)]
mod tests;

/// 两个侧栏只提供原控件世界Rect；提示大小、间距和窗口避让仍归原Tooltip。
pub(super) fn render_sidebar_tooltip(ctx: &mut UIRenderContext, title: String, world: Rect) {
    // 提示按屏幕逻辑坐标绘制；原矩阵逆变换只作一次栈桥接，不重建父变换栈。
    let Some(inverse) = ctx.transform_stack.current().inverse() else {
        return;
    };
    let mut tooltip = Tooltip::new("", title)
        .trigger(TooltipTrigger::Hover)
        .show_trigger(false)
        .placement(TooltipPlacement::Right)
        .position(world.x, world.y)
        .size(world.width, world.height);
    tooltip.update_transform(&Transform2D::identity());
    tooltip.set_open(true);
    ctx.transform_stack.push(inverse);
    Component::render(&mut tooltip, ctx);
    ctx.pop_transform();
}
