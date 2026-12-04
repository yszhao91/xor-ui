//! winit 无边框窗口的原生边角缩放；客户区边缘不引入空白装饰行。
use crate::core::Point;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::window::{CursorIcon, ResizeDirection, Window};

/// 每个原生窗口独立持有的边缘输入状态；只在未最大化时允许缩放。
#[derive(Default)]
pub struct WinitWindowChromeHost {
    pointer: Option<Point>,
}
impl WinitWindowChromeHost {
    /// 缩放开始时返回 true，宿主不得再把该按压派给正文；平台拒绝时返回上下文错误。
    pub fn handle_event(&mut self, window: &Window, event: &WindowEvent) -> Result<bool, String> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let scale = window.scale_factor() as f32;
                self.pointer = Some(Point::new(
                    position.x as f32 / scale,
                    position.y as f32 / scale,
                ));
            }
            WindowEvent::CursorLeft { .. } | WindowEvent::Focused(false) => self.pointer = None,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(edge) = self.edge(window) {
                    window
                        .drag_resize_window(edge)
                        .map_err(|error| format!("开始窗口边缘缩放失败：{error}"))?;
                    return Ok(true);
                }
            }
            _ => {}
        }
        Ok(false)
    }
    fn edge(&self, window: &Window) -> Option<ResizeDirection> {
        if window.is_maximized() || window.fullscreen().is_some() {
            return None;
        }
        let size = window.inner_size();
        let scale = window.scale_factor() as f32;
        edge_at(
            self.pointer?,
            (size.width as f32 / scale, size.height as f32 / scale),
        )
    }
    /// 在 UI 输出之后应用边缘光标，正文区域仍使用原 RuntimeHost 的光标。
    pub fn apply_cursor(&self, window: &Window) {
        if let Some(edge) = self.edge(window) {
            window.set_cursor(match edge {
                ResizeDirection::East | ResizeDirection::West => CursorIcon::EwResize,
                ResizeDirection::North | ResizeDirection::South => CursorIcon::NsResize,
                ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::NeswResize,
                ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::NwseResize,
            });
        }
    }
}
fn edge_at(point: Point, size: (f32, f32)) -> Option<ResizeDirection> {
    if point.x < 0.0 || point.y < 0.0 || point.x >= size.0 || point.y >= size.1 {
        return None;
    }
    let left = point.x < 5.0;
    let right = point.x >= size.0 - 5.0;
    let top = point.y < 5.0;
    let bottom = point.y >= size.1 - 5.0;
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, _, _, _) => ResizeDirection::West,
        (_, true, _, _) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        (_, _, _, true) => ResizeDirection::South,
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corners_edges_and_content_share_logical_pixel_boundary() {
        for (point, expected) in [
            (Point::new(1.0, 1.0), Some(ResizeDirection::NorthWest)),
            (Point::new(799.0, 599.0), Some(ResizeDirection::SouthEast)),
            (Point::new(400.0, 1.0), Some(ResizeDirection::North)),
            (Point::new(400.0, 300.0), None),
            (Point::new(800.0, 100.0), None),
        ] {
            assert_eq!(edge_at(point, (800.0, 600.0)), expected);
        }
    }
}
