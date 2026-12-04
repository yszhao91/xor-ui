//! 数字和 HEX 输入复用原 Input；字段文本是编辑缓冲，不是第二份作者颜色。
use super::*;
impl ColorPicker {
    pub(super) fn sync_fields(&mut self, except: Option<usize>) {
        for (i, input) in self.fields.iter_mut().enumerate() {
            if except == Some(i) {
                continue;
            }
            input.set_value(if i == 0 {
                color_math::hex(self.config.color)
            } else {
                format!("{}", (self.config.color[i - 1] * 255.0).round() as u8)
            });
            input.config.status = crate::InputStatus::Normal;
        }
    }
    pub(super) fn layout_fields(&mut self) {
        for i in 0..5 {
            let r = self.field_rect(i);
            let input = &mut self.fields[i];
            input.transform.set_position(r.x, r.y);
            input.size = (r.width, r.height);
            input.update_transform(&self.transform.world_transform);
        }
    }
    pub(super) fn accept_field(&mut self, index: usize, ctx: &mut EventCtx) {
        let source = self.fields[index].value();
        let color = if index == 0 {
            color_math::parse_hex(source)
        } else {
            source
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && (0.0..=255.0).contains(v))
                .map(|v| {
                    let mut c = self.config.color;
                    c[index - 1] = v / 255.0;
                    c
                })
        };
        if let Some(color) = color {
            self.config.color = color;
            self.selected_swatch = Self::match_preset(&self.config.presets, color);
            let hsv = color_math::hsv(color);
            if hsv[1] > 0.0 && hsv[2] > 0.0 {
                self.hue = hsv[0];
            }
            self.changed_color = Some(color);
            self.sync_fields(Some(index));
            self.fields[index].config.status = crate::InputStatus::Normal;
        } else {
            self.fields[index].config.status = crate::InputStatus::Error;
        }
        ctx.request_redraw();
    }
    pub(super) fn handle_fields(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        if !self.is_open {
            return false;
        }
        self.layout_fields();
        for i in 0..5 {
            if i == 4 && !self.config.show_alpha {
                continue;
            }
            let inside = event
                .pointer_position()
                .is_some_and(|p| self.fields[i].hit_test(p.x, p.y));
            let focus_event = match event {
                UiEvent::Focus(e) => e.target_id == self.fields[i].id().to_string(),
                UiEvent::Blur(e) => e.target_id == self.fields[i].id().to_string(),
                _ => false,
            };
            let keyboard = matches!(
                event,
                UiEvent::Keyboard(_) | UiEvent::Text(_) | UiEvent::Ime(_) | UiEvent::Clipboard(_)
            );
            if !inside && !focus_event && !(keyboard && ctx.has_focus(self.fields[i].id())) {
                continue;
            }
            let before = self.fields[i].value().to_owned();
            Component::handle_event(&mut self.fields[i], ctx, event);
            if before != self.fields[i].value() {
                self.accept_field(i, ctx);
            }
            return true;
        }
        false
    }
    pub(super) fn finish(&mut self, ctx: &mut EventCtx, accept: bool) {
        if accept
            && self
                .fields
                .iter()
                .any(|f| f.config.status == crate::InputStatus::Error)
        {
            return;
        }
        self.result = Some(if accept {
            ColorPickerResult::Accepted(self.config.color)
        } else {
            ColorPickerResult::Cancelled
        });
        if !accept {
            self.restore_original_color();
        } else {
            self.original_color = None;
        }
        self.overlay.close(ctx, &mut self.is_open);
        self.drag = None;
        ctx.release_pointer(self.overlay.owner());
        ctx.request_redraw();
    }
    pub(super) fn restore_original_color(&mut self) {
        if let Some(color) = self.original_color.take() {
            self.config.color = color;
            self.sync_fields(None);
        }
    }
}
