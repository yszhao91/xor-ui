//! 原所有者的checkable职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckableTag {
    pub tag: Tag,
    pub checked: bool,
}

impl Default for CheckableTag {
    fn default() -> Self {
        Self::new()
    }
}

impl CheckableTag {
    pub fn new() -> Self {
        Self {
            tag: Tag::default(),
            checked: false,
        }
    }

    pub fn with_text(text: impl Into<String>) -> Self {
        Self {
            tag: Tag::with_text(text),
            checked: false,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.tag = self.tag.position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.tag = self.tag.size(width, height);
        self
    }

    pub fn toggle(&mut self) {
        self.checked = !self.checked;
    }

    pub fn is_checked(&self) -> bool {
        self.checked
    }
}

impl Component for CheckableTag {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.tag.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.tag.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.tag.size.0, self.tag.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if self.checked {
            self.tag.config.color = TagColor::Processing;
        } else {
            self.tag.config.color = TagColor::Default;
        }
        self.tag.render_content(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if event.is_primary_pointer_event(PointerPhase::Click) {
            let bounds = self.local_bounds();
            if self
                .tag
                .event_local_point(event)
                .is_some_and(|local_pos| bounds.contains(local_pos))
            {
                self.toggle();
                return EventPropagation::Stop;
            }
        }
        Component::handle_event(&mut self.tag, ctx, event)
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.tag.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.tag.layout_props
    }
}

#[derive(Debug, Clone, Default)]
pub struct TagClosable {
    pub closable: bool,
}

impl TagClosable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}
