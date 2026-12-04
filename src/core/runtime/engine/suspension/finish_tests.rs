//! 通用停用协议只完成已产生事务，禁止顺便运行激活协调。
use super::*;
use crate::{
    ComponentTransform, FocusRegistration, LayoutProps, Rect, impl_component_layout_props,
};
use std::sync::{Arc, Mutex};

struct PhaseNode {
    id: ComponentId,
    name: &'static str,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    children: Vec<Self>,
    phases: Arc<Mutex<Vec<(&'static str, &'static str)>>>,
}
impl PhaseNode {
    fn new(name: &'static str, phases: &Arc<Mutex<Vec<(&'static str, &'static str)>>>) -> Self {
        Self {
            id: ComponentId::new_v4(),
            name,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            children: Vec::new(),
            phases: phases.clone(),
        }
    }
}
impl Component for PhaseNode {
    impl_component_layout_props!();
    fn render_content(&mut self, _ctx: &mut crate::UIRenderContext) {}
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
        Rect::new(0., 0., 100., 20.)
    }
    fn focus_registration(&self) -> Option<FocusRegistration> {
        Some(FocusRegistration::new(self.id))
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        for child in &mut self.children {
            visitor(child);
        }
    }
    fn reconcile_runtime_state(&mut self, _ctx: &mut EventCtx) {
        panic!("停用不得调用普通reconcile来声明overlay、重新激活输入或焦点");
    }
    fn handle_event(&mut self, _ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if matches!(event, UiEvent::Blur(value) if value.target_id == self.id.to_string()) {
            self.phases.lock().unwrap().push((self.name, "blur"));
        }
        EventPropagation::Continue
    }
    fn finish_suspension(&mut self, ctx: &mut EventCtx) {
        assert_eq!(ctx.focused(), None);
        assert!(!ctx.is_runtime_focus_lifecycle(&UiEvent::Blur(BlurEvent {
            target_id: self.id.to_string()
        })));
        self.phases.lock().unwrap().push((self.name, "finish"));
    }
}

#[test]
fn runtime_suspension_finish_is_postorder_without_normal_reconcile_or_fake_receipt() {
    let phases = Arc::new(Mutex::new(Vec::new()));
    let mut root = PhaseNode::new("root", &phases);
    let mut branch = PhaseNode::new("branch", &phases);
    branch.children.push(PhaseNode::new("leaf", &phases));
    root.children.push(branch);
    UiRuntime::suspend_component(&mut root);
    assert_eq!(
        *phases.lock().unwrap(),
        vec![
            ("root", "blur"),
            ("branch", "blur"),
            ("leaf", "blur"),
            ("leaf", "finish"),
            ("branch", "finish"),
            ("root", "finish"),
        ]
    );
}
