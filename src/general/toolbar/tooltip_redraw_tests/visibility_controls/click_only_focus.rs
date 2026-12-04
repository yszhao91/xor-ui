//! 首次Click-only与同栈宿主消费；不写焦点/hover/按压字段，不借clicked_key当来源。
use super::*;
use crate::{Component, EventCtx, EventPropagation};

struct Host {
    transform: crate::core::component::ComponentTransform,
    layout_props: crate::core::layout_props::LayoutProps,
    view: Toolbar,
    drain_before_focus: bool,
    deny_click_focus_once: bool,
    delivered: Vec<String>,
    trace: Vec<&'static str>,
}
impl Component for Host {
    crate::impl_component_layout_props!();
    fn transform(&self) -> &crate::core::component::ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut crate::core::component::ComponentTransform {
        &mut self.transform
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, 900.0, 400.0)
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.view);
    }
    fn update_transform(&mut self, parent: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        self.view.update_transform(&self.transform.world_transform) || changed
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.view.render(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if matches!(event, UiEvent::Focus(_)) {
            self.trace.push("focus");
        }
        let result = self.view.handle_event(ctx, event);
        // 原复合宿主可在Runtime应用ctx前同步消费动作；这是测试宿主，不是另一执行器。
        if self.drain_before_focus
            && let Some(key) = self.view.take_clicked_key()
        {
            self.trace.push("drain");
            self.delivered.push(key);
        }
        if event.is_primary_pointer_event(PointerPhase::Click)
            && std::mem::take(&mut self.deny_click_focus_once)
        {
            // 用原Host能力明确拒绝这次请求，真实FM不得发Focus；不伪造焦点事件。
            ctx.clear_focus();
        }
        result
    }
}
fn host(runtime: &mut UiRuntime) -> &mut Host {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn content(runtime: &mut UiRuntime) -> &mut Toolbar {
    &mut host(runtime).view
}
fn host_fixture(drain: bool, deny: bool) -> (UiRuntime, usize) {
    let (mut original, _) = fixture();
    // 复用原混合组模型和原变换；先销毁原Runtime，再把唯一Toolbar装入测试宿主。
    let view = toolbar(&mut original).clone();
    drop(original);
    let mut runtime = UiRuntime::new(Host {
        transform: Default::default(),
        layout_props: Default::default(),
        view,
        drain_before_focus: drain,
        deny_click_focus_once: deny,
        delivered: Vec::new(),
        trace: Vec::new(),
    });
    runtime.synchronize();
    let baseline = render(&mut runtime);
    (runtime, baseline)
}
fn point(runtime: &mut UiRuntime) -> Point {
    let view = content(runtime);
    let rect = view
        .transform
        .local_rect_to_world(view.item_rect("save").unwrap());
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
fn take_delivered(runtime: &mut UiRuntime) -> Vec<String> {
    let value = host(runtime);
    if !value.drain_before_focus
        && let Some(key) = value.view.take_clicked_key()
    {
        value.delivered.push(key);
    }
    std::mem::take(&mut value.delivered)
}

#[test]
fn click_only_first_focus_hides_short_tooltip_even_after_host_drains_action() {
    for drain in [true, false] {
        let (mut runtime, baseline) = host_fixture(drain, false);
        let point = point(&mut runtime);
        assert_eq!(runtime.focused(), None);
        assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
        assert_eq!(content(&mut runtime).tooltip_key(), Some("save"));
        visible_body(&mut runtime, baseline);
        assert!(dispatch_control(
            &mut runtime,
            UiEvent::pointer_click(point)
        ));
        assert_eq!(take_delivered(&mut runtime), ["save"]);
        let id = content(&mut runtime).focus_id();
        assert_eq!(runtime.focused(), Some(id));
        if drain {
            assert_eq!(host(&mut runtime).trace, ["drain", "focus"]);
        } else {
            assert_eq!(host(&mut runtime).trace, ["focus"]);
        }
        // 首目标在Click-only返回当帧，真实Focus和唯一动作都已到达；无额外Move/Up。
        assert_eq!(
            content(&mut runtime).tooltip_key(),
            None,
            "首Click的Focus不得重开提示"
        );
        assert_eq!(render(&mut runtime), baseline);
        host(&mut runtime).trace.clear();
        assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
        visible_body(&mut runtime, baseline);
        // 已聚焦的Click不会有新的Focus；仍须撤回且保持下一动作。
        dispatch_control(&mut runtime, UiEvent::pointer_click(point));
        assert_eq!(take_delivered(&mut runtime), ["save"]);
        assert_eq!(runtime.focused(), Some(id));
        assert!(!host(&mut runtime).trace.contains(&"focus"));
        assert_eq!(content(&mut runtime).tooltip_key(), None);
        assert_eq!(render(&mut runtime), baseline);
        dispatch_control(&mut runtime, UiEvent::Window(crate::WindowEvent::Unfocused));
        assert_eq!(runtime.focused(), None);
        assert_eq!(render(&mut runtime), baseline);
        dispatch_control(&mut runtime, UiEvent::key_down(KeyCode::Tab));
        assert_eq!(runtime.focused(), Some(id));
        assert_eq!(content(&mut runtime).tooltip_key(), Some("save"));
        visible_body(&mut runtime, baseline);
        assert!(take_delivered(&mut runtime).is_empty());
    }
}

#[test]
fn rejected_pointer_focus_and_renew_do_not_suppress_later_keyboard_tab_tooltip() {
    let (mut runtime, baseline) = host_fixture(true, true);
    let point = point(&mut runtime);
    dispatch_control(&mut runtime, UiEvent::pointer_move(point));
    visible_body(&mut runtime, baseline);
    dispatch_control(&mut runtime, UiEvent::pointer_click(point));
    assert_eq!(take_delivered(&mut runtime), ["save"]);
    assert_eq!(runtime.focused(), None, "Host已通过原ctx拒绝本次焦点请求");
    assert_eq!(host(&mut runtime).trace, ["drain"]);
    assert_eq!(content(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    dispatch_control(&mut runtime, UiEvent::key_down(KeyCode::Tab));
    let old_id = content(&mut runtime).focus_id();
    assert_eq!(runtime.focused(), Some(old_id));
    assert_eq!(content(&mut runtime).tooltip_key(), Some("save"));
    visible_body(&mut runtime, baseline);
    // 原renew换ID、清hover/焦点；不手改任何焦点字段，Runtime协调后再自然Tab。
    content(&mut runtime).renew_interaction_identity();
    let new_id = content(&mut runtime).focus_id();
    assert_ne!(old_id, new_id);
    runtime.synchronize();
    assert_eq!(runtime.focused(), None);
    assert_eq!(content(&mut runtime).tooltip_key(), None);
    dispatch_control(&mut runtime, UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(new_id));
    assert_eq!(content(&mut runtime).focused_key(), Some("move"));
    assert_eq!(content(&mut runtime).tooltip_key(), Some("move"));
    visible_body(&mut runtime, baseline);
    assert!(take_delivered(&mut runtime).is_empty());
}
