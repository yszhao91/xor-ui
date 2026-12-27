//! Tree 的渲染与指针事件实现。
use super::super::collection_navigation as navigation;

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{PointerPhase, Rect, UIRenderContext, UiEvent};
use crate::general::StyledText;
use crate::{StyleProps, impl_component_layout_props};

use super::Tree;

impl Component for Tree {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn focus_registration(&self) -> Option<crate::FocusRegistration> {
        (self.visible_row_count() > 0).then(|| crate::FocusRegistration::new(self.scrollbar.id))
    }

    fn pointer_capture_registration(&self) -> Option<crate::core::ComponentId> {
        Some(self.scrollbar.id)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        self.press_handled = false;
        self.scrollbar.cancel(ctx);
        self.hovered_key = None;
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        // 虚拟化只限制行数；树内容仍须裁剪，深层缩进不能侵入相邻面板。
        self.scroll_row = self.effective_scroll_row();
        ctx.push_clip(Rect::new(0.0, 0.0, self.content_width(), self.size.1));
        let theme = current_theme();
        let visible = self.visible_nodes();
        let first_row = self.effective_scroll_row();
        let tree_style = StyleProps::new()
            .size(self.size.0, self.size.1)
            .merge(self.config.style)
            .size(self.size.0, self.size.1);
        if tree_style.background.is_some() || tree_style.border.width.unwrap_or(0.0) > 0.0 {
            Self::render_rect(
                ctx,
                Rect::new(0.0, 0.0, self.size.0, self.size.1),
                tree_style,
            );
        }

        for row in &visible {
            let y = row.row_index.saturating_sub(first_row) as f32 * self.config.row_height;
            let row_rect = Rect::new(0.0, y, self.content_width(), self.config.row_height);
            let base_row_style = StyleProps::new()
                .size(row_rect.width, row_rect.height)
                .merge(self.config.row_style)
                .size(row_rect.width, row_rect.height);
            if base_row_style.background.is_some()
                || base_row_style.border.width.unwrap_or(0.0) > 0.0
            {
                Self::render_rect(ctx, row_rect, base_row_style);
            }
            if self.hovered_key.as_deref() == Some(&row.key) {
                Self::render_rect(
                    ctx,
                    row_rect,
                    StyleProps::new()
                        .size(row_rect.width, row_rect.height)
                        .background([0.0, 0.0, 0.0, 0.04])
                        .border_radius(4.0)
                        .merge(self.config.hover_style)
                        .size(row_rect.width, row_rect.height),
                );
            }
            if self.selected_keys.contains(&row.key) {
                Self::render_rect(
                    ctx,
                    row_rect,
                    StyleProps::new()
                        .size(row_rect.width, row_rect.height)
                        .background([0.09, 0.43, 1.0, 0.12])
                        .border_radius(4.0)
                        .merge(self.config.selected_style)
                        .size(row_rect.width, row_rect.height),
                );
            }

            let switcher_x = 12.0 + row.depth as f32 * self.config.indent;
            self.render_line_guides(ctx, switcher_x, y, row);
            self.render_switcher(ctx, switcher_x, y, row);
            let mut content_x = switcher_x + 14.0;
            if self.config.checkable && row.checkable {
                let (checked, indeterminate) = self.node_check_state(&row.key);
                self.render_checkbox(ctx, content_x, y, checked, indeterminate);
                content_x += 24.0;
            }
            if let Some(key) = &row.named_icon {
                ctx.draw_icon_key(
                    key,
                    crate::core::Point::new(content_x, y + (self.config.row_height - 16.0) / 2.0),
                    16.0,
                    theme.colors.text_secondary,
                );
                content_x += 22.0;
            } else if let Some(icon) = row.icon {
                let _ = ctx.draw_semantic_icon(
                    icon,
                    crate::core::Point::new(content_x, y + (self.config.row_height - 16.0) / 2.0),
                    16.0,
                    theme.colors.text_secondary,
                );
                content_x += 22.0;
            }
            let text_style = StyleProps::new()
                .color(if row.selectable {
                    theme.colors.text_primary
                } else {
                    theme.colors.text_disabled
                })
                .font_size(14.0)
                .merge(if row.selectable {
                    self.config.text_style
                } else {
                    self.config.disabled_text_style
                });
            let label = crate::core::text_fit::fit_text(
                ctx,
                &row.title,
                (self.content_width() - content_x - 6.0).max(0.0),
                text_style.text.font_size.unwrap_or(14.0),
            );
            let mut text = StyledText::new(label)
                .position(content_x, y)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(text_style.size(
                    (self.content_width() - content_x - 6.0).max(0.0),
                    self.config.row_height,
                ));
            Component::render(&mut text, ctx);
        }
        ctx.pop_clip();
        crate::data_display::collection_scroll::CollectionScrollbar::paint(
            ctx,
            self.scrollbar_metrics(),
        );
        self.focus.paint(ctx, self.local_bounds());
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.focus.update(ctx, self.scrollbar.id, event);
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.press_handled = false;
        }
        if self.scroll_event(ctx, event) {
            return EventPropagation::Stop;
        }
        if let Some(key) = navigation::key(ctx, self.scrollbar.id, event)
            && self.navigate(key)
        {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let hovered = self
                    .transform
                    .event_point_to_local(event)
                    .and_then(|point| self.row_at(point).map(|row| row.key));
                if self.hovered_key != hovered {
                    self.hovered_key = hovered;
                    ctx.request_redraw();
                }
                EventPropagation::Continue
            }
            Some(PointerPhase::Click) | Some(PointerPhase::Down)
                if event.is_primary_pointer_event(PointerPhase::Click)
                    || event.is_primary_pointer_event(PointerPhase::Down) =>
            {
                // 工作台在 Down 就需要选区以开始拖放；独立控件的配对 Click 不可再次翻转。
                if event.is_primary_pointer_event(PointerPhase::Click)
                    && std::mem::take(&mut self.press_handled)
                {
                    ctx.request_focus(self.scrollbar.id);
                    return EventPropagation::Stop;
                }
                let Some(local_pos) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                let Some(row) = self.row_at(local_pos) else {
                    return EventPropagation::Continue;
                };
                let switcher_x = 12.0 + row.depth as f32 * self.config.indent;
                self.press_handled = event.is_primary_pointer_event(PointerPhase::Down);
                if !self.press_handled {
                    ctx.request_focus(self.scrollbar.id);
                }
                ctx.request_redraw();
                let row_y = row.row_index.saturating_sub(self.effective_scroll_row()) as f32
                    * self.config.row_height;
                let switcher_rect =
                    Rect::new(switcher_x - 8.0, row_y, 18.0, self.config.row_height);
                if row.has_children && switcher_rect.contains(local_pos) {
                    self.toggle_expand(&row.key);
                    return EventPropagation::Stop;
                }
                if self.config.checkable && row.checkable {
                    let checkbox_rect = Rect::new(switcher_x + 14.0, row_y + 4.0, 20.0, 20.0);
                    if checkbox_rect.contains(local_pos) {
                        self.toggle_checked(&row.key);
                        return EventPropagation::Stop;
                    }
                }
                if self.config.selectable && row.selectable {
                    self.apply_pointer_selection(&row.key, event.pointer_modifiers());
                    return EventPropagation::Stop;
                }
                self.press_handled = false;
                EventPropagation::Continue
            }
            Some(PointerPhase::Leave) => {
                self.press_handled = false;
                if self.hovered_key.take().is_some() {
                    ctx.request_redraw();
                }
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
