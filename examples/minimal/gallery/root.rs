//! 单一组件树的演示装配根：正文与原Modal同属UiRuntime，非第二事件/绘制系统。
use super::{
    Category, controls, data, feedback, layout, snapshot,
    widgets::{Actions, SharedActions, label},
    workbench,
};
use std::sync::{Arc, Mutex};
use xor_ui::{
    Component, ComponentTransform, EventCtx, EventPropagation, LayoutContainer, LayoutProps, Modal,
    ModalAction, ModalConfig, Padding, Rect, TypographyText, UIRenderContext, UiEvent,
};

pub struct Gallery {
    pub category: Category,
    body: LayoutContainer,
    status: TypographyText,
    modal: Modal,
    actions: SharedActions,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
}

impl Gallery {
    pub fn new(category: Category) -> Self {
        let theme = xor_ui::current_theme();
        let actions = Arc::new(Mutex::new(Actions::default()));
        let mut body = LayoutContainer::new(1000.0, 688.0)
            .with_padding(Padding::all(16.0))
            .with_spacing(8.0)
            .with_background(theme.colors.bg_base);
        body.add_child(Box::new(
            label(category.title()).strong(true).font_size(18.0),
        ));
        match category {
            Category::Controls => controls::build(&mut body, &actions),
            Category::Data => data::build(&mut body),
            Category::Layout => layout::build(&mut body, &actions),
            Category::Feedback => feedback::build(&mut body, &actions),
            Category::Workbench => workbench::build(&mut body),
        }
        let modal = Modal::new(ModalConfig {
            title: "确认操作 / Confirm".into(),
            content: "这是原xor-ui模态框。确认/取消会返回实际动作；不会修改文件。".into(),
            centered: true,
            width: 520.0,
            ..Default::default()
        })
        .size(1000.0, 760.0);
        Self {
            category,
            body,
            status: label("等待操作 / Ready"),
            modal,
            actions,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (1000.0, 760.0),
        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        if self.size == (width, height) {
            return;
        }
        self.size = (width, height);
        self.body.size = (width, (height - 72.0).max(0.0));
        snapshot::resize_story(&mut self.body, width, height, self.category);
        self.status.size.0 = (width - 48.0).max(0.0);
        // Modal没有独立set_size；仅窗口真实改尺寸时沿原builder更新，不每帧重建。
        self.modal = self.modal.clone().size(width, height);
    }

    /// 在原Runtime事件派发后读取真实控件值并消费演示动作，不再次派发输入。
    pub fn synchronize(&mut self) -> String {
        let mut actions = self.actions.lock().expect("演示动作锁");
        let action = self.modal.take_action();
        if action != ModalAction::None {
            actions.last = format!("Modal: {action:?}");
            self.modal.set_open(false);
        }
        if std::mem::take(&mut actions.open_modal) {
            self.modal.set_open(true);
        }
        snapshot::apply_actions(&mut self.body, &mut actions);
        self.status.text = format!(
            "按钮动作 {} 次 · {} · 控件值见页面事件记录",
            actions.clicks, actions.last
        );
        serde_json::json!({"category": self.category.key(), "clicks": actions.clicks,
            "last_action": actions.last, "modal_open": self.modal.is_open(),
            "values": snapshot::values(&mut self.body)})
        .to_string()
    }
    pub fn measurements(&mut self) -> Vec<serde_json::Value> {
        snapshot::measurements(&mut self.body)
    }
}

impl Component for Gallery {
    xor_ui::impl_component_layout_props!();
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
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.body);
        visitor(&mut self.status);
        visitor(&mut self.modal);
    }
    fn layout(&mut self) {
        self.body.layout();
        self.status
            .transform_mut()
            .set_position(24.0, (self.size.1 - 48.0).max(0.0));
        let world = self.transform.world_transform;
        self.body.update_transform(&world);
        self.status.update_transform(&world);
        self.modal.update_transform(&world);
    }
    fn render_content(&mut self, context: &mut UIRenderContext) {
        self.body.render(context);
        self.status.render(context);
        self.modal.render(context);
    }
    fn handle_event(&mut self, context: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.modal.handle_event(context, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        self.body.handle_event(context, event)
    }
}
