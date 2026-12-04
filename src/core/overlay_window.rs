//! 可拖动覆盖窗口的统一交互契约。
//!
//! Modal、选择器和设置窗口共享本控制器，避免每个组件分别实现指针捕获、
//! 边界约束和关闭清理。控制器只管理窗口几何与拖动状态，不拥有弹层生命周期。

use uuid::Uuid;

use super::{ComponentId, CursorIcon, EventCtx, Point, PointerPhase, Rect, UiEvent};

const VIEWPORT_MARGIN: f32 = 8.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverlayWindowEvent {
    /// 本事件是否由窗口拖动交互消费。
    pub consumed: bool,
    /// 窗口几何是否发生变化，宿主应同步子组件和弹层边界。
    pub geometry_changed: bool,
}

#[derive(Debug, Clone, Copy)]
struct DragState {
    pointer_start: Point,
    offset_start: Point,
}

/// 可复用的覆盖窗口几何与拖动控制器。
#[derive(Debug, Clone)]
pub struct OverlayWindowController {
    capture_id: ComponentId,
    offset: Point,
    drag: Option<DragState>,
}

impl Default for OverlayWindowController {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayWindowController {
    pub fn new() -> Self {
        Self {
            capture_id: Uuid::new_v4(),
            offset: Point::default(),
            drag: None,
        }
    }

    pub fn capture_id(&self) -> ComponentId {
        self.capture_id
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// 新一轮打开时恢复宿主给出的初始位置。
    pub fn reset_position(&mut self) {
        self.offset = Point::default();
        self.drag = None;
    }

    /// 在当前视口中应用拖动偏移并约束窗口。
    pub fn placed_rect(&self, initial: Rect, viewport: (f32, f32)) -> Rect {
        let mut rect = Rect::new(
            initial.x + self.offset.x,
            initial.y + self.offset.y,
            initial.width,
            initial.height,
        );
        rect.x = clamp_axis(rect.x, rect.width, viewport.0);
        rect.y = clamp_axis(rect.y, rect.height, viewport.1);
        rect
    }

    /// 处理标题栏拖动。坐标与 `drag_region`、`initial` 必须处于同一局部空间。
    pub fn handle_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        point: Option<Point>,
        drag_region: Rect,
        initial: Rect,
        viewport: (f32, f32),
    ) -> OverlayWindowEvent {
        let Some(point) = point else {
            return OverlayWindowEvent::default();
        };

        if event.is_primary_pointer_event(PointerPhase::Down) && drag_region.contains(point) {
            self.drag = Some(DragState {
                pointer_start: point,
                offset_start: self.offset,
            });
            ctx.capture_pointer(self.capture_id);
            ctx.set_cursor(CursorIcon::Grabbing);
            ctx.request_redraw();
            return OverlayWindowEvent {
                consumed: true,
                geometry_changed: false,
            };
        }

        if event.is_pointer_event(PointerPhase::Move) {
            if let Some(drag) = self.drag {
                self.offset = Point::new(
                    drag.offset_start.x + point.x - drag.pointer_start.x,
                    drag.offset_start.y + point.y - drag.pointer_start.y,
                );
                let placed = self.placed_rect(initial, viewport);
                self.offset = Point::new(placed.x - initial.x, placed.y - initial.y);
                ctx.set_cursor(CursorIcon::Grabbing);
                ctx.request_redraw();
                return OverlayWindowEvent {
                    consumed: true,
                    geometry_changed: true,
                };
            }
            if drag_region.contains(point) {
                ctx.set_cursor(CursorIcon::Grab);
            }
        }

        // winit 适配器把原生鼠标释放归一化为 Click；直接构造的测试和触摸
        // 桥接仍可能发送 Up。两种结束语义都必须释放捕获。
        let primary_release = event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click);
        if primary_release && self.drag.take().is_some() {
            ctx.release_pointer(self.capture_id);
            ctx.set_cursor(CursorIcon::Grab);
            ctx.request_redraw();
            return OverlayWindowEvent {
                consumed: true,
                geometry_changed: false,
            };
        }

        OverlayWindowEvent::default()
    }

    /// 弹窗被键盘或宿主关闭时终止未完成的拖动。
    pub fn cancel_drag(&mut self, ctx: &mut EventCtx) {
        if self.drag.take().is_some() {
            ctx.release_pointer(self.capture_id);
            ctx.request_redraw();
        }
    }
}

fn clamp_axis(position: f32, extent: f32, viewport_extent: f32) -> f32 {
    let minimum = VIEWPORT_MARGIN;
    let maximum = (viewport_extent - extent - VIEWPORT_MARGIN).max(minimum);
    position.clamp(minimum, maximum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placed_rect_keeps_a_window_inside_the_viewport() {
        let mut controller = OverlayWindowController::new();
        controller.offset = Point::new(1_000.0, -1_000.0);

        let placed = controller.placed_rect(Rect::new(100.0, 100.0, 320.0, 200.0), (800.0, 600.0));

        assert_eq!(placed.x, 472.0);
        assert_eq!(placed.y, VIEWPORT_MARGIN);
    }

    #[test]
    fn reset_position_discards_previous_drag_offset() {
        let mut controller = OverlayWindowController::new();
        controller.offset = Point::new(42.0, 24.0);
        controller.reset_position();

        assert_eq!(
            controller.placed_rect(Rect::new(100.0, 80.0, 300.0, 200.0), (800.0, 600.0)),
            Rect::new(100.0, 80.0, 300.0, 200.0)
        );
    }
}
