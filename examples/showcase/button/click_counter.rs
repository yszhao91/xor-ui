//! 原所有者的click_counter职责；复用同一模型和执行合同。
use super::*;

pub(super) struct ClickCounterDemo {
    pub(super) transform: ComponentTransform,
    pub(super) layout_props: LayoutProps,
    pub(super) count: u32,
    pub(super) size: (f32, f32),
}

impl ClickCounterDemo {
    pub(super) fn new() -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            count: 0,
            size: (156.0, 32.0),
        }
    }

    pub(super) fn button(&self) -> Button {
        Button::new(
            ButtonConfig::new(format!("Clicked {}", self.count))
                .color(ComponentColor::info())
                .variant(ButtonVariant::Outlined),
        )
        .size(self.size.0, self.size.1)
    }
}

impl Component for ClickCounterDemo {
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

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn update_transform(&mut self, parent_world: &Transform2D) -> bool {
        self.transform.update_world_transform(parent_world)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let mut button = self.button();
        Component::render(&mut button, ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let mut button = self.button();
        button.update_transform(&self.transform.world_transform);

        let result = button.handle_event(ctx, event);
        if result == EventPropagation::Stop
            && (event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
                || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Up))
        {
            self.count += 1;
            EventPropagation::Stop
        } else if result == EventPropagation::Stop {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
