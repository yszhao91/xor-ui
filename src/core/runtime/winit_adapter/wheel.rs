//! 原winit事件携带位置/DPI/修饰键进入唯一适配器，不另建消息队列或伪造Move。
use super::*;
use winit::event::MouseWheelPointer;
#[cfg(test)]
mod tests;

impl WinitEventAdapter {
    pub(super) fn translate_wheel(
        &self,
        delta: &MouseScrollDelta,
        pointer: Option<&MouseWheelPointer>,
    ) -> Option<UiEvent> {
        let (position, scale, modifiers) = if let Some(pointer) = pointer {
            let scale = pointer.scale_factor;
            if !scale.is_finite()
                || scale <= 0.0
                || !pointer.position.x.is_finite()
                || !pointer.position.y.is_finite()
            {
                log::error!("拒绝无效winit滚轮上下文，不使用旧光标");
                return None;
            }
            (
                Point::new(
                    (pointer.position.x / scale) as f32,
                    (pointer.position.y / scale) as f32,
                ),
                scale,
                PointerModifiers {
                    ctrl: pointer.modifiers.control_key(),
                    shift: pointer.modifiers.shift_key(),
                    alt: pointer.modifiers.alt_key(),
                    meta: pointer.modifiers.super_key(),
                },
            )
        } else {
            // 尚未增强的平台保持原winit行为；Windows捕获失败在平台入口已明确拒绝。
            (
                self.pointer_position,
                self.scale_factor,
                self.pointer_modifiers(),
            )
        };
        let (delta_x, delta_y, wheel_type) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (*x, *y, WheelType::Line),
            MouseScrollDelta::PixelDelta(delta) => (
                (delta.x / scale) as f32,
                (delta.y / scale) as f32,
                WheelType::Pixel,
            ),
        };
        if !position.x.is_finite()
            || !position.y.is_finite()
            || !delta_x.is_finite()
            || !delta_y.is_finite()
        {
            log::error!("拒绝无法表示的winit滚轮逻辑坐标或增量");
            return None;
        }
        Some(UiEvent::Wheel(WheelEvent {
            delta_x,
            delta_y,
            wheel_type,
            position,
            modifiers,
        }))
    }
}
