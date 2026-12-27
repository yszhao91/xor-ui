//! 原按钮Component、坐标命中、Focus与点击生命周期。
use super::metrics::*;
use super::{Button, ButtonState};
use crate::core::{
    component::{Component, ComponentTransform, EventPropagation},
    interaction::{PointerPhase, UiEvent},
    renderer::{Rect, UIRenderContext},
    theme::current_theme,
};
use crate::impl_component_layout_props;
impl Button {
    fn contains_event_point(&self, event: &UiEvent) -> bool {
        self.transform
            .event_point_to_local(event)
            .is_some_and(|local| self.local_bounds().contains(local))
    }

    fn emit_click(&mut self) -> EventPropagation {
        self.clicked = true;
        self.state = ButtonState::Hover;
        if let Some(ref callback) = self.config.on_click {
            callback();
        }
        EventPropagation::Stop
    }
}

impl Component for Button {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        (!self.config.disabled && !self.config.loading)
            .then(|| crate::core::FocusRegistration::new(self.component_id))
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        // 计算实际尺寸（考虑自定义样式）
        let theme = current_theme();
        let style = &self.config.style;

        // 计算默认宽度：block 模式使用父容器宽度，否则根据内容计算
        let default_width = if self.config.block || self.explicit_size {
            self.size.0
        } else {
            // 使用缓存的内容宽度，如果没有缓存则使用估算值
            let padding_x = get_button_padding_x(self.config.size) * 2.0;

            if let Some(content_width) = self.cached_content_width {
                // 使用缓存的精确测量值
                padding_x + content_width
            } else {
                // 首次调用，使用估算值（会在首次渲染时更新）
                let icon_gap = if self.config.icon.is_some() || self.config.loading {
                    get_button_icon_gap(self.config.size)
                } else {
                    0.0
                };

                // 使用缓存的图标宽度或估算值
                let icon_width = self.cached_icon_width.unwrap_or_else(|| {
                    if self.config.icon.is_some() || self.config.loading {
                        // 根据字体大小估算图标宽度
                        style
                            .as_ref()
                            .and_then(|s| s.text.font_size)
                            .unwrap_or_else(|| get_button_font_size(self.config.size))
                    } else {
                        0.0
                    }
                });

                // 使用缓存的文本宽度或估算值
                let text_width = self.cached_text_width.unwrap_or({
                    // 粗略估算：每个字符约 8 像素
                    self.config.text.chars().count() as f32 * 8.0
                });

                let content_width = if self.config.icon.is_some() || self.config.loading {
                    icon_width + icon_gap + text_width
                } else {
                    text_width
                };

                padding_x + content_width
            }
        };

        let default_height = if self.explicit_size {
            self.size.1
        } else {
            get_button_height(self.config.size, &theme)
        };

        let width = style
            .as_ref()
            .and_then(|s| s.width)
            .unwrap_or(default_width);
        let height = style
            .as_ref()
            .and_then(|s| s.height)
            .unwrap_or(default_height);

        Rect::new(0.0, 0.0, width, height)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_button_content(ctx);
    }

    fn advance_animation(&mut self, now: web_time::Instant) -> bool {
        if !self.config.loading {
            self.loading_phase = 0.;
            return self.loading_start.take().is_some();
        }
        let start = *self.loading_start.get_or_insert(now);
        // 每秒一圈，先取亚秒部分再转 f32，长时间运行仍可分辨相邻帧。
        self.loading_phase = now.saturating_duration_since(start).subsec_nanos() as f32 / 1e9;
        true
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if (self.config.disabled || self.config.loading)
            && !matches!(event, UiEvent::Blur(_))
            && !event.is_pointer_event(PointerPhase::Leave)
        {
            return EventPropagation::Continue;
        }

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let was_hovered = self.hovered;
                self.hovered = self.contains_event_point(event);

                if self.hovered != was_hovered {
                    if self.state != ButtonState::Active || !self.hovered {
                        self.state = if self.hovered {
                            ButtonState::Hover
                        } else {
                            ButtonState::Default
                        };
                    }
                    ctx.request_redraw();
                    if self.hovered {
                        if let Some(ref callback) = self.config.on_mouse_enter {
                            callback();
                        }
                    } else {
                        if let Some(ref callback) = self.config.on_mouse_leave {
                            callback();
                        }
                    }
                }
                EventPropagation::Continue
            }

            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                if self.contains_event_point(event) {
                    ctx.request_focus(self.component_id);
                    self.state = ButtonState::Active;
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
                EventPropagation::Continue
            }

            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                if self.state == ButtonState::Active {
                    ctx.request_redraw();
                    if self.contains_event_point(event) {
                        return self.emit_click();
                    }
                    self.state = ButtonState::Default;
                }
                EventPropagation::Continue
            }

            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if self.contains_event_point(event) {
                    ctx.request_focus(self.component_id);
                    ctx.request_redraw();
                    self.emit_click()
                } else {
                    EventPropagation::Continue
                }
            }

            _ if event.is_primary_pointer_event(PointerPhase::DoubleClick) => {
                if self.contains_event_point(event) {
                    if let Some(ref callback) = self.config.on_double_click {
                        callback();
                    }
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }

            _ if event.is_pointer_event(PointerPhase::Enter) => {
                if self.hovered {
                    return EventPropagation::Continue;
                }
                self.hovered = true;
                ctx.request_redraw();
                if self.state != ButtonState::Active {
                    self.state = ButtonState::Hover;
                }
                if let Some(ref callback) = self.config.on_mouse_enter {
                    callback();
                }
                EventPropagation::Stop
            }

            _ if event.is_pointer_event(PointerPhase::Leave) => {
                if !self.hovered && !matches!(self.state, ButtonState::Active | ButtonState::Hover)
                {
                    return EventPropagation::Continue;
                }
                let was_hovered = std::mem::take(&mut self.hovered);
                self.state = ButtonState::Default;
                ctx.request_redraw();
                if was_hovered && let Some(ref callback) = self.config.on_mouse_leave {
                    callback();
                }
                EventPropagation::Stop
            }

            UiEvent::Keyboard(keyboard)
                if keyboard.is_down()
                    && ctx.has_focus(self.component_id)
                    && matches!(
                        keyboard.key,
                        crate::core::KeyCode::Enter | crate::core::KeyCode::Space
                    ) =>
            {
                ctx.request_redraw();
                self.emit_click()
            }

            UiEvent::Focus(event) if event.target_id == self.component_id.to_string() => {
                self.focused = true;
                // 运行时在 Down 后同步派发 Focus，按下尚未结束。
                if self.state != ButtonState::Active {
                    self.state = ButtonState::Focus;
                }
                if let Some(ref callback) = self.config.on_focus {
                    callback();
                }
                EventPropagation::Stop
            }

            UiEvent::Blur(event) if event.target_id == self.component_id.to_string() => {
                self.focused = false;
                self.hovered = false;
                self.state = ButtonState::Default;
                if let Some(ref callback) = self.config.on_blur {
                    callback();
                }
                EventPropagation::Stop
            }

            _ => EventPropagation::Continue,
        }
    }
}
