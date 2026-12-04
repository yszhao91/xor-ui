//! 通用 VT 终端组件：UI 只维护屏幕和请求，真实 PTY 由宿主拥有。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::{
    ComponentId, EventCtx, FocusRegistration, LayoutProps, Rect, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
mod input;
mod protocol;
mod rendering;
mod selection;
use selection::TerminalSelection;
#[cfg(test)]
mod resize_selection_tests;
#[cfg(test)]
mod tests;
pub const TERMINAL_CELL_WIDTH: f32 = 8.4;
pub const TERMINAL_LINE_HEIGHT: f32 = 19.0;
const MAX_INPUT_BYTES: usize = 65_536;

/// UI 发出的终端请求；Start/Stop 不代表执行任何引擎作者操作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalRequest {
    Start,
    Stop,
    Input(Vec<u8>),
    Resize { rows: u16, cols: u16 },
}
pub(super) struct TerminalBuffer {
    parser: vt100::Parser<protocol::TerminalResponses>,
    requests: VecDeque<TerminalRequest>,
    pending_input: usize,
    status: String,
    connected: bool,
    // 唯一原VT锁内推进；溢出后永久None，禁止内容见证快路。
    screen_stamp: Option<u64>,
}
impl TerminalBuffer {
    fn advance_screen_stamp(&mut self) {
        self.screen_stamp = self.screen_stamp.and_then(|stamp| stamp.checked_add(1));
    }

    /// 必须在修改前推进；原锁恢复poison时不能沿用修改前的核验资格。
    fn screen_mut(&mut self) -> &mut vt100::Screen {
        self.advance_screen_stamp();
        self.parser.screen_mut()
    }
}
/// 终端屏幕与宿主的共享句柄；有界请求队列不阻塞 UI，所有文本采用 UTF-8。
#[derive(Clone)]
pub struct TerminalHandle(Arc<Mutex<TerminalBuffer>>);
impl std::fmt::Debug for TerminalHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TerminalHandle")
    }
}
impl Default for TerminalHandle {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(TerminalBuffer {
            parser: vt100::Parser::new_with_callbacks(
                24,
                80,
                5000,
                protocol::TerminalResponses::default(),
            ),
            requests: VecDeque::new(),
            pending_input: 0,
            status: crate::t("terminal.idle"),
            connected: false,
            screen_stamp: Some(0),
        })))
    }
}
impl TerminalHandle {
    fn lock(&self) -> std::sync::MutexGuard<'_, TerminalBuffer> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
    /// 接收原始 PTY 输出；调用方须按帧限制输入字节，解析器保留跨块 UTF-8/ANSI 状态。
    pub fn push_output(&self, bytes: &[u8]) {
        let mut buffer = self.lock();
        if !bytes.is_empty() {
            buffer.advance_screen_stamp();
        }
        buffer.parser.process(bytes);
        let response = std::mem::take(&mut buffer.parser.callbacks_mut().bytes);
        if !response.is_empty() && buffer.pending_input + response.len() <= MAX_INPUT_BYTES {
            buffer.pending_input += response.len();
            buffer.requests.push_back(TerminalRequest::Input(response));
        }
    }
    /// 更新可读连接状态；失败原因由宿主显式传入，不伪造进程成功。
    pub fn set_status(&self, connected: bool, status: impl Into<String>) {
        let mut buffer = self.lock();
        buffer.connected = connected;
        buffer.status = status.into();
    }
    /// 读取原PTY所有者发布的连接事实；不泄露终端正文、环境变量或凭据。
    pub fn connection_status(&self) -> (bool, String) {
        let buffer = self.lock();
        (buffer.connected, buffer.status.clone())
    }
    /// 返回屏幕纯文本，供诊断和自动化验证；不含转义控制序列。
    pub fn contents(&self) -> String {
        self.lock().parser.screen().contents()
    }
    /// 返回当前可见屏幕行列数；宿主 PTY 的 resize 使用同一逻辑网格。
    pub fn size(&self) -> (u16, u16) {
        self.lock().parser.screen().size()
    }
    /// 请求启动；重复请求合并，进程只能由宿主后台创建，控件本身不启动shell。
    pub fn request_start(&self) {
        let mut buffer = self.lock();
        if !buffer.connected && !buffer.requests.contains(&TerminalRequest::Start) {
            buffer.status = crate::t("terminal.starting");
            buffer.requests.push_back(TerminalRequest::Start);
        }
    }
    /// 请求结束当前会话；宿主应回收子进程与 PTY，保留屏幕供诊断。
    pub fn request_stop(&self) {
        let mut buffer = self.lock();
        if !buffer.requests.contains(&TerminalRequest::Stop) {
            buffer.requests.push_back(TerminalRequest::Stop);
        }
    }
    /// 入队原始输入；超过 64 KiB 时拒绝并返回明确错误，不截断命令。
    pub fn send_input(&self, bytes: Vec<u8>) -> Result<(), String> {
        let mut buffer = self.lock();
        if buffer.pending_input.saturating_add(bytes.len()) > MAX_INPUT_BYTES {
            return Err(crate::t("terminal.input_full"));
        }
        buffer.pending_input += bytes.len();
        buffer.requests.push_back(TerminalRequest::Input(bytes));
        Ok(())
    }
    /// 宿主每次泵调用消费一次；读取后 UI 端不再保留输入副本。
    pub fn take_requests(&self) -> Vec<TerminalRequest> {
        let mut buffer = self.lock();
        buffer.pending_input = 0;
        buffer.requests.drain(..).collect()
    }
    fn resize(&self, rows: u16, cols: u16) -> bool {
        let mut buffer = self.lock();
        if buffer.parser.screen().size() == (rows, cols) {
            return false;
        }
        buffer.screen_mut().set_size(rows, cols);
        buffer
            .requests
            .retain(|request| !matches!(request, TerminalRequest::Resize { .. }));
        buffer
            .requests
            .push_back(TerminalRequest::Resize { rows, cols });
        true
    }
}
/// 可聚焦、可滚屏和选择复制的字符网格；不加载 Shell、不解释编辑器命令。
#[derive(Debug, Clone)]
pub struct TerminalView {
    id: ComponentId,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    bounds: (f32, f32),
    handle: TerminalHandle,
    selection: Option<TerminalSelection>,
    selecting: bool,
    focused: bool,
}
impl Default for TerminalView {
    fn default() -> Self {
        Self {
            id: ComponentId::new_v4(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            bounds: (640.0, 400.0),
            handle: TerminalHandle::default(),
            selection: None,
            selecting: false,
            focused: false,
        }
    }
}
impl TerminalView {
    /// 宿主绑定的唯一屏幕/请求通道；不会复制解析器或创建第二份会话。
    pub fn handle(&self) -> TerminalHandle {
        self.handle.clone()
    }
    /// 终端的焦点身份，宿主切换面板后据此请求聚焦。
    pub fn id(&self) -> ComponentId {
        self.id
    }
    /// 根据实际内容区域计算有界网格；UTF-8 字符宽度由 VT 解析器维护。
    pub fn set_bounds(&mut self, rect: Rect) {
        self.transform.set_position(rect.x, rect.y);
        self.bounds = (rect.width, rect.height);
        let cols = ((rect.width - 16.0) / TERMINAL_CELL_WIDTH)
            .floor()
            .clamp(1.0, 400.0) as u16;
        let rows = ((rect.height - 30.0) / TERMINAL_LINE_HEIGHT)
            .floor()
            .clamp(1.0, 300.0) as u16;
        // 格子选区只属于原网格；实际行列改变后不能改指新内容。
        if self.handle.resize(rows, cols)
            && matches!(self.selection, Some(TerminalSelection::Cells { .. }))
        {
            self.selection = None;
        }
    }
}
impl Component for TerminalView {
    impl_component_layout_props!();
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.bounds.0, self.bounds.1)
    }
    fn focus_registration(&self) -> Option<FocusRegistration> {
        Some(FocusRegistration::new(self.id))
    }
    fn text_edit_state(&self) -> Option<crate::core::TextEditState> {
        Some(crate::core::TextEditState {
            copy: self.has_text_selection(),
            paste: self.handle.connection_status().0,
            select_all: true,
            ..Default::default()
        })
    }
    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        Some(self.id)
    }
    fn handles_tab_navigation(&self) -> bool {
        true
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        // 输出解析不复制选区；在原Runtime观察点只校验Cells自己的有界见证。
        if matches!(self.selection, Some(TerminalSelection::Cells { .. })) {
            let handle = self.handle.clone();
            let buffer = handle.lock();
            if self.revoke_stale_cells(&buffer) {
                ctx.request_redraw();
            }
        }
        // set_bounds/绘制没有 EventCtx；由原 Runtime 回收失效拖选的捕获。
        if self.selecting && self.selection.is_none() {
            self.cancel_pointer_interaction(ctx);
            ctx.request_redraw();
        }
        let focused = ctx.has_focus(self.id);
        if self.focused != focused {
            self.focused = focused;
            if !focused {
                ctx.clear_ime_candidate_area();
            }
            ctx.request_redraw();
        }
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_terminal(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.handle_terminal_event(ctx, event)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.selecting = false;
        ctx.release_pointer(self.id);
    }
}
