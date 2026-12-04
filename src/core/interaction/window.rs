//! 原所有者的window职责；复用同一模型和执行合同。

#[derive(Debug, Clone)]
pub enum WindowEvent {
    /// 窗口大小改变
    Resized { width: u32, height: u32 },
    /// 窗口关闭请求
    CloseRequested,
    /// 窗口已关闭
    Closed,
    /// 窗口最小化
    Minimized,
    /// 窗口最大化
    Maximized,
    /// 窗口恢复正常大小
    Restored,
    /// 窗口移动
    Moved { x: i32, y: i32 },
    /// 窗口获得焦点
    Focused,
    /// 窗口失去焦点
    Unfocused,
    /// 窗口缩放因子改变（DPI改变）
    ScaleFactorChanged { scale_factor: f64 },
}

#[derive(Debug, Clone)]
pub struct WheelEvent {
    /// 水平滚动增量，单位由wheel_type决定。
    pub delta_x: f32,
    /// 垂直滚动增量，单位由wheel_type决定。
    pub delta_y: f32,
    /// 滚轮类型
    pub wheel_type: WheelType,
    /// 鼠标位置
    pub position: crate::core::renderer::Point,
    /// 本次滚轮事件发生时的修饰键，不反查后续全局状态。
    pub modifiers: super::PointerModifiers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WheelType {
    /// 像素滚动（触摸板）
    Pixel,
    /// 行滚动（鼠标滚轮）
    Line,
    /// 页面滚动
    Page,
}

#[derive(Debug, Clone)]
pub enum ClipboardEvent {
    /// 复制
    Copy,
    /// 剪切
    Cut,
    /// 粘贴
    Paste(String),
}
