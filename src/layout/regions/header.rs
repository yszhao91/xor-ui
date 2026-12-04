//! 原所有者的header职责；复用同一模型和执行合同。
use super::*;

/// Header 配置
#[derive(Debug, Clone)]
pub struct HeaderConfig {
    pub height: f32,
    pub style: HeaderStyle,
    pub draggable: bool, // 是否可拖动窗口
}

impl Default for HeaderConfig {
    fn default() -> Self {
        Self {
            height: 64.0,
            style: HeaderStyle::default(),
            draggable: false,
        }
    }
}

/// Header 样式
#[derive(Debug, Clone)]
pub struct HeaderStyle {
    pub background: [f32; 4],
    pub color: [f32; 4],
    pub padding: f32,
}

impl Default for HeaderStyle {
    fn default() -> Self {
        Self {
            background: [0.0, 0.08, 0.16, 1.0], // #001529
            color: [1.0, 1.0, 1.0, 1.0],
            padding: 50.0,
        }
    }
}

/// Header 顶部布局
#[derive(Debug, Clone)]
pub struct Header {
    pub config: HeaderConfig,
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
    pub(super) is_dragging: bool,
    pub(super) pending_drag_start: Option<Point>,
    pub(super) drag_start: Point,
}

impl Header {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        let config = HeaderConfig::default();
        let mut transform = ComponentTransform::default();
        transform.set_position(x, y);
        Self {
            config: config.clone(),
            transform,
            size: (width, config.height),
            layout_props: LayoutProps::default(),
            is_dragging: false,
            pending_drag_start: None,
            drag_start: Point::new(0.0, 0.0),
        }
    }

    pub fn with_draggable(mut self, draggable: bool) -> Self {
        self.config.draggable = draggable;
        self
    }

    pub(super) fn window_drag_event(&mut self, event: &UiEvent) -> Option<WindowDragEvent> {
        if !self.config.draggable {
            return None;
        }

        match event {
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let point = event.pointer_position()?;
                let bounds = Rect::new(0.0, 0.0, self.size.0, self.size.1);
                if bounds.contains(point) {
                    self.is_dragging = false;
                    self.pending_drag_start = Some(point);
                    self.drag_start = point;
                }
            }
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let point = event.pointer_position()?;
                if self.is_dragging {
                    let dx = point.x - self.drag_start.x;
                    let dy = point.y - self.drag_start.y;
                    return Some(WindowDragEvent::Dragging { dx, dy });
                }
                if let Some(start) = self.pending_drag_start {
                    let dx = point.x - start.x;
                    let dy = point.y - start.y;
                    if (dx * dx + dy * dy).sqrt() >= WINDOW_DRAG_THRESHOLD {
                        self.pending_drag_start = None;
                        self.is_dragging = true;
                        self.drag_start = start;
                        return Some(WindowDragEvent::Start {
                            x: start.x,
                            y: start.y,
                        });
                    }
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click) =>
            {
                if self.is_dragging {
                    self.is_dragging = false;
                    self.pending_drag_start = None;
                    return Some(WindowDragEvent::End);
                }
                self.pending_drag_start = None;
            }
            _ => {}
        }
        None
    }
}

impl Component for Header {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(
            self.local_bounds(),
            self.size.0,
            self.size.1,
            0.0,
            self.config.style.background,
        );
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let Some(action) = self.window_drag_event(event) else {
            return EventPropagation::Continue;
        };
        let (name, payload) = match action {
            WindowDragEvent::Start { x, y } => ("window.drag.start", format!("{x},{y}")),
            WindowDragEvent::Dragging { dx, dy } => ("window.drag.update", format!("{dx},{dy}")),
            WindowDragEvent::End => ("window.drag.end", String::new()),
        };
        let action = if payload.is_empty() {
            ApplicationAction::new(name)
        } else {
            ApplicationAction::new(name).with_payload(payload)
        };
        ctx.submit_action(action);
        EventPropagation::Stop
    }
}

/// 窗口拖动事件
#[derive(Debug, Clone, PartialEq)]
pub enum WindowDragEvent {
    Start { x: f32, y: f32 },
    Dragging { dx: f32, dy: f32 },
    End,
}
