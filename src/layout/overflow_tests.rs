//! 公共容器真实 Runtime 合同：默认溢出可见、滚轮、捕获、裁切和内容收缩。
use super::*;
use crate::core::{
    Component, ComponentTransform, EventCtx, EventPropagation, KeyCode, LayoutProps, Point, Rect,
    Theme, Transform2D, UIRenderContext, UiEvent, WheelEvent, WheelType,
};
use std::{cell::Cell, rc::Rc};

const FILL: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
mod alignment;
mod focus_drag;

struct Row {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    height: Rc<Cell<f32>>,
    clicks: Rc<Cell<u32>>,
}
impl Component for Row {
    crate::impl_component_layout_props!();
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, 180.0, self.height.get())
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let rect = self.local_bounds();
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, FILL);
    }
    fn handle_event(&mut self, _ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if event.is_primary_pointer_event(crate::core::PointerPhase::Click)
            && event
                .pointer_position()
                .is_some_and(|point| self.hit_test(point.x, point.y))
        {
            self.clicks.set(self.clicks.get() + 1);
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

fn row(height: Rc<Cell<f32>>, clicks: Rc<Cell<u32>>) -> Box<dyn Component> {
    Box::new(Row {
        transform: ComponentTransform::default(),
        layout_props: LayoutProps::new().flex_shrink(0.0),
        height,
        clicks,
    })
}

fn container(kind: usize, height: Rc<Cell<f32>>, clicks: Rc<Cell<u32>>) -> Box<dyn Component> {
    match kind {
        0 => {
            let mut value = Container::new(200.0, 100.0);
            value.add_child(row(height, clicks));
            Box::new(value)
        }
        1 => {
            let mut value = FlexBox::vertical(200.0, 100.0);
            value.add_child(row(height, clicks));
            Box::new(value)
        }
        2 => Box::new(
            Grid::new(200.0, 100.0)
                .columns(1)
                .add_child(row(height, clicks), 1),
        ),
        3 => {
            let mut value =
                ScrollView::with_bounds(ScrollViewConfig::default(), 0.0, 0.0, 200.0, 100.0);
            value.add_child(row(height, clicks));
            Box::new(value)
        }
        4 => Box::new(
            Space::new(200.0, 100.0)
                .direction(SpaceDirection::Vertical)
                .add_child(row(height, clicks)),
        ),
        _ => unreachable!(),
    }
}

fn offset(runtime: &mut crate::UiRuntime, kind: usize) -> f32 {
    let root = runtime.root_mut().as_any_mut();
    match kind {
        0 => root.downcast_mut::<Container>().unwrap().scroll_offset(),
        1 => root.downcast_mut::<FlexBox>().unwrap().scroll_offset(),
        2 => root.downcast_mut::<Grid>().unwrap().scroll_offset(),
        3 => root.downcast_mut::<ScrollView>().unwrap().scroll_offset.y,
        4 => root.downcast_mut::<Space>().unwrap().scroll_offset(),
        _ => unreachable!(),
    }
}

fn wheel(kind: WheelType, delta: f32) -> UiEvent {
    UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        position: Point::new(40.0, 40.0),
        delta_x: 0.0,
        delta_y: delta,
        wheel_type: kind,
    })
}

#[test]
fn bounded_containers_show_idle_overflow_and_route_runtime_wheel_drag_cancel() {
    for kind in 0..5 {
        let height = Rc::new(Cell::new(400.0));
        let clicks = Rc::new(Cell::new(0));
        let mut runtime =
            crate::UiRuntime::from_boxed(container(kind, height.clone(), clicks.clone()));
        runtime
            .root_mut()
            .update_transform(&Transform2D::identity());
        let mut ctx = UIRenderContext::new_headless(200, 100, Theme::light());
        runtime.root_mut().render(&mut ctx);
        assert!(
            ctx.shape_renderer
                .debug_fill_rects()
                .iter()
                .any(|fill| fill.color != FILL && fill.rect.x >= 188.0),
            "容器 {kind} 初次绘制无可见滚动条"
        );
        if kind == 3 {
            runtime
                .root_mut()
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .unwrap()
                .update(30.0);
        }
        let mut idle = UIRenderContext::new_headless(200, 100, Theme::light());
        runtime.root_mut().render(&mut idle);
        assert!(
            idle.shape_renderer
                .debug_fill_rects()
                .iter()
                .any(|fill| fill.color != FILL && fill.rect.x >= 188.0),
            "容器 {kind} 空闲隐藏滚动条"
        );
        assert!(
            runtime
                .dispatch_event(&wheel(WheelType::Line, -1.0))
                .consumed
        );
        assert_eq!(offset(&mut runtime, kind), 40.0);
        assert!(
            runtime
                .dispatch_event(&wheel(WheelType::Pixel, -40.0))
                .redraw_requested
        );
        assert_eq!(offset(&mut runtime, kind), 80.0);
        runtime.dispatch_event(&wheel(WheelType::Page, -1.0));
        assert_eq!(offset(&mut runtime, kind), 180.0);
        // Thumb 在 y45..70，拖到容器外仍然通过唯一 Runtime capture 接收事件。
        let down = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(196.0, 55.0)));
        assert!(down.pointer_capture.is_some(), "容器 {kind} 拖动未捕获");
        assert!(down.focused.is_none(), "无文本焦点时滚动条不应新增焦点");
        runtime.dispatch_event(&UiEvent::pointer_move(Point::new(196.0, 1000.0)));
        assert_eq!(offset(&mut runtime, kind), 300.0);
        let cancel = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        assert!(cancel.pointer_capture.is_none());
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(30.0, 110.0)));
        assert_eq!(clicks.get(), 0, "容器 {kind} 正文越界仍可点击");
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(30.0, 80.0)));
        assert_eq!(clicks.get(), 1, "容器 {kind} 滚动后世界坐标未同步");
        height.set(20.0);
        runtime.root_mut().layout();
        assert_eq!(
            offset(&mut runtime, kind),
            0.0,
            "容器 {kind} 内容收缩未夹取"
        );
        let mut short = UIRenderContext::new_headless(200, 100, Theme::light());
        runtime.root_mut().render(&mut short);
        assert!(
            !short
                .shape_renderer
                .debug_fill_rects()
                .iter()
                .any(|fill| fill.color != FILL),
            "容器 {kind} 短内容仍有空滚动条"
        );
    }
}

#[test]
fn nested_containers_scroll_inner_first_then_bubble_at_its_boundary() {
    let mut outer = Container::new(200.0, 100.0);
    let mut inner = Container::new(180.0, 50.0);
    inner.add_child(row(Rc::new(Cell::new(400.0)), Rc::new(Cell::new(0))));
    outer.add_child(Box::new(inner));
    outer.add_child(row(Rc::new(Cell::new(200.0)), Rc::new(Cell::new(0))));
    let mut runtime = crate::UiRuntime::new(outer);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.root_mut().layout();
    assert!(
        runtime
            .dispatch_event(&wheel(WheelType::Pixel, -400.0))
            .consumed
    );
    assert_eq!(offset(&mut runtime, 0), 0.0);
    assert!(
        runtime
            .dispatch_event(&wheel(WheelType::Pixel, -40.0))
            .consumed
    );
    assert_eq!(offset(&mut runtime, 0), 40.0);
}

#[test]
fn overflowing_end_alignment_places_real_row_before_scrollbar_gutter() {
    let mut parent = Container::new(200.0, 100.0).with_alignment(Alignment::End);
    parent.add_child(row(Rc::new(Cell::new(400.0)), Rc::new(Cell::new(0))));
    parent.layout_children();
    let child = parent.get_child_rects()[0];
    assert_eq!(child.x, 8.0);
    assert_eq!(child.right(), 188.0);
    let mut short = Container::new(200.0, 100.0).with_alignment(Alignment::End);
    short.add_child(row(Rc::new(Cell::new(20.0)), Rc::new(Cell::new(0))));
    short.layout_children();
    assert_eq!(short.get_child_rects()[0].right(), 200.0);
}
