//! 单次真实组件派发内隐藏、重建或替换模态，不得把编辑回退到其它所有者。
use super::*;
use crate::{CommandPalette, ComponentTransform, Input, LayoutProps, Rect};
#[path = "tests/origin.rs"]
mod origin;

#[derive(Clone, Copy)]
enum Change {
    None,
    Bubble,
    Redirect,
    Disable,
    Replace,
    Modal,
    KeepOpen,
}
struct Root {
    transform: ComponentTransform,
    layout: LayoutProps,
    input: Input,
    palette: CommandPalette,
    other: Input,
    other_overlay: crate::core::OverlayController,
    other_open: bool,
    change: Change,
    fallback_edits: usize,
    edit_origins: Vec<Option<OverlayId>>,
}
impl Root {
    fn new(change: Change) -> Self {
        let mut input = Input::with_value("原作者🧩");
        input.select_all();
        Self {
            transform: ComponentTransform::default(),
            layout: LayoutProps::default(),
            input,
            palette: CommandPalette::new(vec![]),
            other: Input::with_value("其它作者"),
            other_overlay: crate::core::OverlayController::new(),
            other_open: false,
            change,
            fallback_edits: 0,
            edit_origins: Vec::new(),
        }
    }
}
impl Component for Root {
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn layout_props(&self) -> &LayoutProps {
        &self.layout
    }
    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0., 0., 800., 600.)
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn render_content(&mut self, _: &mut UIRenderContext) {}
    fn visit_children_mut(&mut self, visit: &mut dyn FnMut(&mut dyn Component)) {
        visit(&mut self.input);
        if self.palette.is_open() {
            visit(&mut self.palette);
        }
        if self.other_open {
            visit(&mut self.other);
        }
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if event.is_key_down(KeyCode::P) {
            self.palette.open();
            self.palette.reconcile_runtime_state(ctx);
            return EventPropagation::Stop;
        }
        if self.palette.is_open() && event.is_key_down(KeyCode::Enter) {
            ctx.edit_after_overlay_close(self.palette.overlay_id(), EditCommand::Copy);
            ctx.edit_after_overlay_close(self.palette.overlay_id(), EditCommand::Delete);
            if !matches!(self.change, Change::KeepOpen) {
                self.palette.close();
                self.palette.reconcile_runtime_state(ctx);
            }
            match self.change {
                Change::Disable => self.input.config.disabled = true,
                Change::Replace => self.input = Input::with_value("新作者"),
                Change::Modal => {
                    self.other_open = true;
                    // 用原 OverlayController 建立另一个真实模态。
                    self.other_overlay = self.other_overlay.clone().modal(vec![self.other.id()]);
                    self.other_overlay.reconcile(
                        ctx,
                        &mut self.other_open,
                        Rect::new(0., 0., 300., 200.),
                        false,
                    );
                    ctx.request_focus(self.other.id());
                }
                Change::Redirect => {
                    self.other_open = true;
                    ctx.request_focus(self.other.id());
                }
                _ => {}
            }
            return if matches!(self.change, Change::Bubble) {
                EventPropagation::Continue
            } else {
                EventPropagation::Stop
            };
        }
        if matches!(event, UiEvent::Edit(_)) {
            self.edit_origins.push(ctx.deferred_edit_origin());
        }
        if matches!(event, UiEvent::Edit(_)) && ctx.focused().is_none() {
            self.fallback_edits += 1;
        }
        self.input.handle_event(ctx, event)
    }
}

#[test]
fn modal_edit_is_single_use_restores_original_selection_and_rejects_lifecycle_changes() {
    for change in [
        Change::None,
        Change::Bubble,
        Change::Redirect,
        Change::Disable,
        Change::Replace,
        Change::Modal,
        Change::KeepOpen,
    ] {
        let root = Root::new(change);
        let id = root.input.id();
        let mut runtime = UiRuntime::new(root);
        runtime.synchronize_native_focus(id, true);
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::P));
        let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        if matches!(change, Change::None | Change::Bubble) {
            assert!(
                result.consumed,
                "最终编辑消费必须回到原事件结果，避免宿主再次处理"
            );
            assert_eq!(
                result.clipboard_commands,
                vec![ClipboardCommand::Write("原作者🧩".into())]
            );
            assert_eq!(runtime.focused(), Some(id));
        } else {
            assert!(result.clipboard_commands.is_empty());
        }
        let root = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Root>()
            .unwrap();
        assert_eq!(root.fallback_edits, 0, "失效恢复目标不能回退到无焦点作者");
        if matches!(change, Change::Disable) {
            root.input.config.disabled = false;
            runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("幽灵输入")));
            let root = runtime
                .root_mut()
                .as_any_mut()
                .downcast_mut::<Root>()
                .unwrap();
            assert_eq!(
                root.input.value(),
                "原作者🧩",
                "禁用时的失焦也必须送达原 Input"
            );
        }
        let result = runtime.synchronize();
        assert!(
            result.clipboard_commands.is_empty(),
            "关闭回执不能在下一次同步重放"
        );
    }
}

#[test]
fn disabled_focused_input_receives_blur_before_it_can_be_enabled_again() {
    let root = Root::new(Change::None);
    let id = root.input.id();
    let mut runtime = UiRuntime::new(root);
    runtime.synchronize_native_focus(id, true);
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Root>()
        .unwrap()
        .input
        .config
        .disabled = true;
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Root>()
        .unwrap()
        .input
        .config
        .disabled = false;
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("幽灵输入")));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Root>()
            .unwrap()
            .input
            .value(),
        "原作者🧩"
    );
}
