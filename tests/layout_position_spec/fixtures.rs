//! 原所有者的fixtures职责；复用同一模型和执行合同。
use super::*;

pub(super) struct FixedBox {
    pub(super) transform: ComponentTransform,
    pub(super) layout_props: LayoutProps,
    pub(super) size: (f32, f32),
}

pub(super) struct ResizableBox {
    pub(super) transform: ComponentTransform,
    pub(super) layout_props: LayoutProps,
    pub(super) size: Rc<Cell<(f32, f32)>>,
}

pub(super) struct EventProbe {
    pub(super) transform: ComponentTransform,
    pub(super) layout_props: LayoutProps,
    pub(super) size: (f32, f32),
    pub(super) hits: Rc<Cell<u32>>,
}

impl ResizableBox {
    pub(super) fn new(size: Rc<Cell<(f32, f32)>>) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size,
        }
    }
}

impl EventProbe {
    pub(super) fn new(width: f32, height: f32, hits: Rc<Cell<u32>>) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            hits,
        }
    }
}

impl Component for ResizableBox {
    impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        let (width, height) = self.size.get();
        Rect::new(0.0, 0.0, width, height)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let (width, height) = self.size.get();
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, width, height),
            width,
            height,
            0.0,
            TEST_FILL,
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut xor_ui::EventCtx,
        _event: &xor_ui::UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

impl Component for EventProbe {
    impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, self.size.0, self.size.1),
            self.size.0,
            self.size.1,
            0.0,
            TEST_FILL,
        );
    }

    fn handle_event(&mut self, _ctx: &mut xor_ui::EventCtx, event: &UiEvent) -> EventPropagation {
        if !event.is_primary_pointer_event(xor_ui::PointerPhase::Click) {
            return EventPropagation::Continue;
        }
        let Some(point) = event.pointer_position() else {
            return EventPropagation::Continue;
        };

        let Some((x, y)) = self.transform.world_to_local(point.x, point.y) else {
            return EventPropagation::Continue;
        };

        if self.local_bounds().contains(Point::new(x, y)) {
            self.hits.set(self.hits.get() + 1);
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

impl FixedBox {
    pub(super) fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
        }
    }

    pub(super) fn with_layout_props(mut self, props: LayoutProps) -> Self {
        self.layout_props = props;
        self
    }
}

impl Component for FixedBox {
    impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, self.size.0, self.size.1),
            self.size.0,
            self.size.1,
            0.0,
            TEST_FILL,
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut xor_ui::EventCtx,
        _event: &xor_ui::UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

pub(super) fn fixed(width: f32, height: f32) -> Box<dyn Component> {
    Box::new(FixedBox::new(width, height))
}

pub(super) fn fixed_with_props(width: f32, height: f32, props: LayoutProps) -> Box<dyn Component> {
    Box::new(FixedBox::new(width, height).with_layout_props(props))
}

pub(super) fn assert_rects_close(label: &str, actual: &[Rect], expected: &[Rect]) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "{}: rect count mismatch",
        label
    );

    for (index, (actual, expected)) in actual.iter().zip(expected.iter()).enumerate() {
        assert_close(&format!("{}[{}].x", label, index), actual.x, expected.x);
        assert_close(&format!("{}[{}].y", label, index), actual.y, expected.y);
        assert_close(
            &format!("{}[{}].width", label, index),
            actual.width,
            expected.width,
        );
        assert_close(
            &format!("{}[{}].height", label, index),
            actual.height,
            expected.height,
        );
    }
}

pub(super) fn assert_close(label: &str, actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= EPSILON,
        "{}: expected {}, got {}",
        label,
        expected,
        actual
    );
}

pub(super) fn rendered_test_rects(
    component: &mut dyn Component,
    width: u32,
    height: u32,
) -> Vec<Rect> {
    let mut ctx = UIRenderContext::new_headless(width, height, Theme::light());
    component.render(&mut ctx);
    ctx.shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| entry.color == TEST_FILL)
        .map(|entry| entry.rect)
        .collect()
}

pub(super) fn assert_rendered_rects_close(
    label: &str,
    component: &mut dyn Component,
    width: u32,
    height: u32,
    expected: &[Rect],
) {
    let actual = rendered_test_rects(component, width, height);
    assert_rects_close(label, &actual, expected);
}
