//! 替换活动组件树前释放控件私有捕获与焦点；窗口运行时随后同步新注册集合。
use super::*;

impl UiRuntime {
    /// 停用原组件树并完成既有作者事务；原FocusManager注册集合仍由宿主随后同步。
    pub fn suspend_component(component: &mut dyn Component) {
        let mut ctx = EventCtx::new(None, None, Vec::new(), Vec::new());
        cancel_component_interactions(component, &mut ctx);
        clear_component_hover_subtree(component, &mut ctx);
        blur_tree(component, &mut ctx);
    }
}

fn blur_tree(component: &mut dyn Component, ctx: &mut EventCtx) {
    if let Some(registration) = component.focus_registration() {
        component.handle_event(
            ctx,
            &UiEvent::Blur(BlurEvent {
                target_id: registration.id.to_string(),
            }),
        );
    }
    component.visit_children_mut(&mut |child| blur_tree(child, ctx));
    component.finish_suspension(ctx);
}

#[cfg(test)]
#[path = "suspension/finish_tests.rs"]
mod finish_tests;
