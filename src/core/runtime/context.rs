//! 单次事件派发上下文与宿主输出。

use super::super::editing::EditCommand;
use super::super::focus::ComponentId;
use super::super::renderer::{Point, Rect};
use super::overlay::{OverlayId, OverlaySpec};
mod focus_lifecycle;
use focus_lifecycle::FocusLifecycleReceipt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorIcon {
    #[default]
    Default,
    Pointer,
    Text,
    Crosshair,
    Move,
    Grab,
    Grabbing,
    ResizeHorizontal,
    ResizeVertical,
    NotAllowed,
}

/// 逻辑像素表示的 IME 候选窗区域；宿主只在应用输出时转换一次物理像素。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImeCandidateArea {
    pub position: Point,
    pub size: (f32, f32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationAction {
    pub name: String,
    pub payload: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardCommand {
    Read,
    Write(String),
}

impl ApplicationAction {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            payload: None,
        }
    }

    pub fn with_payload(mut self, payload: impl Into<String>) -> Self {
        self.payload = Some(payload.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CaptureRequest {
    Capture(ComponentId),
    Release(ComponentId),
}

/// 组件在一次派发内提交的能力请求；传播结束后由运行时原子应用。
#[derive(Debug)]
pub struct EventCtx {
    runtime_focus_lifecycle: Option<FocusLifecycleReceipt>,
    pub(super) focused: Option<ComponentId>,
    pub(super) pointer_capture: Option<ComponentId>,
    pub(super) focus_request: Option<Option<ComponentId>>,
    pub(super) capture_request: Option<CaptureRequest>,
    pub(super) overlays_to_open: Vec<OverlaySpec>,
    pub(super) overlay_bounds_to_update: Vec<(OverlayId, Rect)>,
    pub(super) overlays_to_close: Vec<OverlayId>,
    pub(super) overlay_edit: Option<(OverlayId, EditCommand)>,
    /// 仅Runtime校验过的本次模态关闭递归可设置；不是事件队列或焦点副本。
    pub(super) deferred_edit_origin: Option<OverlayId>,
    active_overlays: Vec<OverlayId>,
    closed_overlays: Vec<OverlayId>,
    pub(super) cursor: Option<CursorIcon>,
    pub(super) ime_candidate_area: Option<Option<ImeCandidateArea>>,
    pub(super) redraw_requested: bool,
    pub(super) actions: Vec<ApplicationAction>,
    pub(super) clipboard: Vec<ClipboardCommand>,
}

impl EventCtx {
    pub(super) fn new(
        focused: Option<ComponentId>,
        pointer_capture: Option<ComponentId>,
        active_overlays: Vec<OverlayId>,
        closed_overlays: Vec<OverlayId>,
    ) -> Self {
        Self {
            runtime_focus_lifecycle: None,
            focused,
            pointer_capture,
            focus_request: None,
            capture_request: None,
            overlays_to_open: Vec::new(),
            overlay_bounds_to_update: Vec::new(),
            overlays_to_close: Vec::new(),
            overlay_edit: None,
            deferred_edit_origin: None,
            active_overlays,
            closed_overlays,
            cursor: None,
            ime_candidate_area: None,
            redraw_requested: false,
            actions: Vec::new(),
            clipboard: Vec::new(),
        }
    }

    /// 本次Edit是否来自同栈中已校验并关闭的原模态；普通事件始终为空。
    pub(crate) fn deferred_edit_origin(&self) -> Option<OverlayId> {
        self.deferred_edit_origin
    }

    pub fn focused(&self) -> Option<ComponentId> {
        self.focused
    }

    pub fn has_focus(&self, id: ComponentId) -> bool {
        self.focused == Some(id)
    }

    pub fn request_focus(&mut self, id: ComponentId) {
        self.focus_request = Some(Some(id));
    }

    pub fn clear_focus(&mut self) {
        self.focus_request = Some(None);
    }

    pub fn captured_pointer(&self) -> Option<ComponentId> {
        self.pointer_capture
    }

    pub fn capture_pointer(&mut self, id: ComponentId) {
        self.capture_request = Some(CaptureRequest::Capture(id));
    }

    pub fn release_pointer(&mut self, id: ComponentId) {
        self.capture_request = Some(CaptureRequest::Release(id));
    }

    pub fn open_overlay(&mut self, overlay: OverlaySpec) -> OverlayId {
        let id = overlay.id;
        self.overlays_to_open.push(overlay);
        id
    }

    pub fn close_overlay(&mut self, id: OverlayId) {
        self.overlays_to_close.push(id);
    }

    pub fn update_overlay_bounds(&mut self, id: OverlayId, bounds: Rect) {
        self.overlay_bounds_to_update.push((id, bounds));
    }

    pub fn is_overlay_open(&self, id: OverlayId) -> bool {
        self.active_overlays.contains(&id) && !self.closed_overlays.contains(&id)
    }

    pub fn was_overlay_closed(&self, id: OverlayId) -> bool {
        self.closed_overlays.contains(&id)
    }

    /// 当前模态在同次派发关闭后，向原焦点恢复目标发送文字意图。
    /// 只接受第一次请求；Runtime 校验原陷阱及恢复后目标，失效时丢弃。
    pub fn edit_after_overlay_close(&mut self, id: OverlayId, command: EditCommand) {
        self.overlay_edit.get_or_insert((id, command));
    }

    pub fn set_cursor(&mut self, cursor: CursorIcon) {
        self.cursor = Some(cursor);
    }

    pub fn set_ime_candidate_area(&mut self, area: ImeCandidateArea) {
        self.ime_candidate_area = Some(Some(area));
    }

    pub fn clear_ime_candidate_area(&mut self) {
        self.ime_candidate_area = Some(None);
    }

    pub fn request_redraw(&mut self) {
        self.redraw_requested = true;
    }

    pub fn submit_action(&mut self, action: ApplicationAction) {
        self.actions.push(action);
    }

    pub fn request_clipboard_text(&mut self) {
        self.clipboard.push(ClipboardCommand::Read);
    }

    pub fn write_clipboard_text(&mut self, text: impl Into<String>) {
        self.clipboard.push(ClipboardCommand::Write(text.into()));
    }
}

impl Default for EventCtx {
    fn default() -> Self {
        Self::new(None, None, Vec::new(), Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeOutcome {
    pub consumed: bool,
    pub redraw_requested: bool,
    pub cursor: CursorIcon,
    pub ime_candidate_area: Option<ImeCandidateArea>,
    pub focused: Option<ComponentId>,
    pub pointer_capture: Option<ComponentId>,
    pub closed_overlays: Vec<OverlayId>,
    pub application_actions: Vec<ApplicationAction>,
    pub clipboard_commands: Vec<ClipboardCommand>,
}
