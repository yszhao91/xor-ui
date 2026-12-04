//! 输入组与前后附加内容包装。

use super::super::*;

#[derive(Debug, Clone)]
pub struct InputGroup {
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub inputs: Vec<Input>,
    pub compact: bool,
}

impl Default for InputGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl InputGroup {
    pub fn new() -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            inputs: Vec::new(),
            compact: false,
        }
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn add_input(&mut self, input: Input) {
        self.inputs.push(input);
    }
}

impl Component for InputGroup {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        for input in &mut self.inputs {
            visitor(input);
        }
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
        let mut width: f32 = 0.0;
        let mut height: f32 = 0.0;
        for input in &self.inputs {
            let bounds = input.local_bounds();
            width = width.max(input.transform.local_transform.m13 + bounds.width);
            height = height.max(input.transform.local_transform.m23 + bounds.height);
        }
        Rect::new(0.0, 0.0, width, height)
    }

    fn update_transform(&mut self, parent_world: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent_world);
        let world = self.transform.world_transform;
        for input in &mut self.inputs {
            input.update_transform(&world);
        }
        changed
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        for input in &mut self.inputs {
            Component::render(input, ctx);
        }
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        for input in self.inputs.iter_mut().rev() {
            if Component::handle_event(input, ctx, event) == EventPropagation::Stop {
                return EventPropagation::Stop;
            }
        }
        EventPropagation::Continue
    }
}

// ============================================================================
// 带前后附加内容的输入

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputWithAddOns {
    pub input: Input,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub addon_before: Option<String>,
    pub addon_after: Option<String>,
}

impl Default for InputWithAddOns {
    fn default() -> Self {
        Self::new()
    }
}

impl InputWithAddOns {
    pub fn new() -> Self {
        Self {
            input: Input::new(InputConfig::new()),
            prefix: None,
            suffix: None,
            addon_before: None,
            addon_after: None,
        }
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn addon_before(mut self, addon: impl Into<String>) -> Self {
        self.addon_before = Some(addon.into());
        self
    }

    pub fn addon_after(mut self, addon: impl Into<String>) -> Self {
        self.addon_after = Some(addon.into());
        self
    }
}

impl Component for InputWithAddOns {
    fn text_edit_state(&self) -> Option<crate::core::TextEditState> {
        self.input.text_edit_state()
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        self.input.visit_children_mut(visitor);
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        self.input.focus_registration()
    }

    fn transform(&self) -> &ComponentTransform {
        self.input.transform()
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        self.input.transform_mut()
    }

    fn layout_props(&self) -> &LayoutProps {
        self.input.layout_props()
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        self.input.layout_props_mut()
    }

    fn local_bounds(&self) -> Rect {
        self.input.local_bounds()
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.input.config.prefix = self.prefix.clone();
        self.input.config.suffix = self.suffix.clone();
        Component::render_content(&mut self.input, ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        Component::handle_event(&mut self.input, ctx, event)
    }
}
