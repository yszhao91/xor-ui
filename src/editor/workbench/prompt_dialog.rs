//! 工作台通用单行文本输入弹窗。

use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::{
    ComponentId, EventCtx, KeyCode, OverlayController, OverlayTransition, OverlayWindowController,
    Point, Rect, RenderLayer, TextAlign, TextBaseline, UIRenderContext, UiEvent, t,
};
use xor_ui::data_entry::{Input, InputConfig};
use xor_ui::general::{StyledSurface, StyledText};
use xor_ui::{StyleProps, impl_component_layout_props};

const DIALOG_WIDTH: f32 = 460.0;
const DIALOG_HEIGHT: f32 = 172.0;

pub(super) struct TextPromptResult {
    pub(super) command_key: String,
    pub(super) subject_id: String,
    pub(super) value: String,
}

pub(super) struct WorkbenchTextPrompt {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    open: bool,
    overlay: OverlayController,
    window: OverlayWindowController,
    input: Input,
    title: String,
    command_key: String,
    subject_id: String,
    result: Option<TextPromptResult>,
}

impl WorkbenchTextPrompt {
    pub(super) fn new() -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (1.0, 1.0),
            open: false,
            overlay: OverlayController::new().modal(Vec::new()),
            window: OverlayWindowController::new(),
            input: Input::new(InputConfig::new()),
            title: String::new(),
            command_key: String::new(),
            subject_id: String::new(),
            result: None,
        }
    }

    pub(super) fn set_size(&mut self, width: f32, height: f32) {
        self.size = (width.max(1.0), height.max(1.0));
        self.configure_input();
    }

    pub(super) fn open(
        &mut self,
        ctx: &mut EventCtx,
        title: impl Into<String>,
        command_key: impl Into<String>,
        subject_id: impl Into<String>,
        value: impl Into<String>,
    ) {
        self.title = title.into();
        self.command_key = command_key.into();
        self.subject_id = subject_id.into();
        self.input.set_value(value);
        self.result = None;
        self.open = true;
        self.window.reset_position();
        self.configure_input();
        let parent = self.transform.world_transform;
        self.update_transform(&parent);
        self.reconcile_runtime_state(ctx);
        ctx.request_focus(self.input.id());
        ctx.request_redraw();
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    pub(super) fn take_result(&mut self) -> Option<TextPromptResult> {
        self.result.take()
    }

    fn initial_dialog_rect(&self) -> Rect {
        let width = DIALOG_WIDTH.min((self.size.0 - 32.0).max(320.0));
        let height = DIALOG_HEIGHT.min((self.size.1 - 32.0).max(150.0));
        Rect::new(
            (self.size.0 - width) * 0.5,
            (self.size.1 - height) * 0.5,
            width,
            height,
        )
    }

    fn dialog_rect(&self) -> Rect {
        self.window
            .placed_rect(self.initial_dialog_rect(), self.size)
    }

    fn title_bar_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        Rect::new(dialog.x, dialog.y, dialog.width, 52.0)
    }

    fn input_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        Rect::new(dialog.x + 20.0, dialog.y + 58.0, dialog.width - 40.0, 34.0)
    }

    fn action_rects(&self) -> (Rect, Rect) {
        let dialog = self.dialog_rect();
        let ok = Rect::new(dialog.right() - 104.0, dialog.bottom() - 46.0, 84.0, 30.0);
        (Rect::new(ok.x - 94.0, ok.y, 84.0, 30.0), ok)
    }

    fn configure_input(&mut self) {
        let rect = self.input_rect();
        self.input.transform_mut().set_position(rect.x, rect.y);
        self.input.set_size(rect.width, rect.height);
        self.input.update_transform(&self.transform.world_transform);
    }

    fn close(&mut self, ctx: &mut EventCtx) -> EventPropagation {
        self.window.cancel_drag(ctx);
        self.overlay.close(ctx, &mut self.open);
        EventPropagation::Stop
    }

    fn confirm(&mut self, ctx: &mut EventCtx) -> EventPropagation {
        let value = self.input.value().trim().to_string();
        if value.is_empty() {
            return EventPropagation::Stop;
        }
        self.result = Some(TextPromptResult {
            command_key: self.command_key.clone(),
            subject_id: self.subject_id.clone(),
            value,
        });
        self.close(ctx)
    }
}

impl Component for WorkbenchTextPrompt {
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

    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        self.open.then_some(self.window.capture_id())
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.window.cancel_drag(ctx);
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.dialog_rect();
        if self.overlay.reconcile(ctx, &mut self.open, bounds, false) == OverlayTransition::Closed {
            self.window.cancel_drag(ctx);
        }
    }

    fn update_transform(&mut self, parent: &xor_ui::Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        if changed {
            self.configure_input();
        }
        changed
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.open {
            return;
        }
        ctx.with_render_layer(RenderLayer::MODAL, |ctx| {
            let dialog = self.dialog_rect();
            ctx.fill_rounded_rect(
                Rect::new(0.0, 0.0, self.size.0, self.size.1),
                self.size.0,
                self.size.1,
                0.0,
                [0.02, 0.03, 0.05, 0.42],
            );
            let mut surface = StyledSurface::from_rect(dialog).style(
                StyleProps::new()
                    .size(dialog.width, dialog.height)
                    .background(ctx.theme.colors.bg_elevated)
                    .border_color(ctx.theme.colors.border_primary)
                    .border_width(1.0),
            );
            Component::render(&mut surface, ctx);
            let mut title = StyledText::new(self.title.clone())
                .position(dialog.x + 20.0, dialog.y + 28.0)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(
                    StyleProps::new()
                        .font_size(15.0)
                        .color(ctx.theme.colors.text_primary),
                );
            Component::render(&mut title, ctx);
            Component::render(&mut self.input, ctx);
            let (cancel, ok) = self.action_rects();
            draw_button(ctx, cancel, &t("common.cancel"), false);
            draw_button(ctx, ok, &t("common.ok"), true);
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.overlay.synchronize(ctx, &mut self.open) == OverlayTransition::Closed {
            self.window.cancel_drag(ctx);
            return EventPropagation::Stop;
        }
        if !self.open {
            return EventPropagation::Continue;
        }
        if event.is_key_down(KeyCode::Escape) {
            return self.close(ctx);
        }
        if event.is_key_down(KeyCode::Enter) {
            return self.confirm(ctx);
        }
        let point = self.transform.event_point_to_local(event);
        let title_bar = self.title_bar_rect();
        let initial_dialog = self.initial_dialog_rect();
        let window_event =
            self.window
                .handle_event(ctx, event, point, title_bar, initial_dialog, self.size);
        if window_event.geometry_changed {
            self.configure_input();
            self.reconcile_runtime_state(ctx);
        }
        if window_event.consumed {
            return EventPropagation::Stop;
        }
        if Component::handle_event(&mut self.input, ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if event.is_primary_pointer_event(xor_ui::PointerPhase::Click)
            && let Some(point) = self.transform.event_point_to_local(event)
        {
            let (cancel, ok) = self.action_rects();
            if cancel.contains(point) {
                return self.close(ctx);
            }
            if ok.contains(point) {
                return self.confirm(ctx);
            }
        }
        EventPropagation::Stop
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.input);
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn draw_button(ctx: &mut UIRenderContext, rect: Rect, label: &str, primary: bool) {
    let background = if primary {
        ctx.theme.colors.primary
    } else {
        ctx.theme.colors.bg_container
    };
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 5.0, background);
    ctx.draw_text(
        label,
        Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5),
        TextAlign::Center,
        TextBaseline::Middle,
        if primary {
            ctx.theme.colors.text_on_primary
        } else {
            ctx.theme.colors.text_primary
        },
        13.0,
    );
}
