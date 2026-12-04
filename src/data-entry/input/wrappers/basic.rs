//! 密码、搜索与数字输入包装。

use super::super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputPassword {
    pub input: Input,
    pub visible: bool,
}

impl Default for InputPassword {
    fn default() -> Self {
        Self::new()
    }
}

impl InputPassword {
    pub fn new() -> Self {
        let mut config = InputConfig::new();
        config.input_type = InputType::Password;
        Self {
            input: Input::new(config),
            visible: false,
        }
    }

    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
        self.input.set_password_visible(self.visible);
    }
}

impl Component for InputPassword {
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
        // 显隐是呈现策略，不能临时改写真值/字符数组，使光标和选区坐标漂移。
        self.input.set_password_visible(self.visible);
        Component::render_content(&mut self.input, ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.input.set_password_visible(self.visible);
        Component::handle_event(&mut self.input, ctx, event)
    }
}

// ============================================================================
// 搜索输入

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputSearch {
    pub input: Input,
    pub search_text: String,
}

impl Default for InputSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl InputSearch {
    pub fn new() -> Self {
        let mut config = InputConfig::new();
        config.input_type = InputType::Search;
        config.allow_clear = true;
        Self {
            input: Input::new(config),
            search_text: String::new(),
        }
    }

    pub fn with_placeholder(placeholder: impl Into<String>) -> Self {
        let mut search = Self::new();
        search.input.config.placeholder = placeholder.into();
        search
    }

    pub fn search(&mut self) {
        self.search_text = self.input.config.value.clone();
    }
}

impl Component for InputSearch {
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
        self.input.config.prefix_icon = Some(crate::core::SemanticIcon::Search);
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

// ============================================================================
