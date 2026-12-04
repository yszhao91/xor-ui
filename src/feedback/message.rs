// feedback/message.rs
// Ant Design 风格全局提示组件
// 顶部居中显示并自动消失的轻量级提示

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{PointerPhase, UiEvent};
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::semantic_type::SemanticType;
use crate::core::theme::current_theme;
use crate::core::{SemanticIcon, TextAlign, TextBaseline};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use web_time::{Duration, Instant};

// ============================================================================
// 消息配置
// ============================================================================

/// 消息配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageConfig {
    /// 消息类型
    pub semantic_type: SemanticType,
    /// 消息内容
    pub content: String,
    /// 持续时间（秒），0 表示不自动关闭
    pub duration: f32,
    /// 自定义图标
    pub icon: Option<String>,
    /// 唯一标识（用于更新消息）
    pub key: Option<String>,
    /// 是否在悬停时暂停计时器
    pub pause_on_hover: bool,
    /// 是否为加载状态
    pub loading: bool,
}

impl Default for MessageConfig {
    fn default() -> Self {
        Self {
            semantic_type: SemanticType::Info,
            content: String::new(),
            duration: 3.0,
            icon: None,
            key: None,
            pause_on_hover: true,
            loading: false,
        }
    }
}

// ============================================================================
// 消息组件
// ============================================================================

/// 消息状态
#[derive(Debug, Clone, Copy, PartialEq)]
enum MessageState {
    /// 进入动画
    Entering,
    /// 显示中
    Visible,
    /// 退出动画
    Exiting,
    /// 已关闭
    Closed,
}

/// 消息组件
pub struct Message {
    /// 配置
    config: MessageConfig,
    /// 状态
    state: MessageState,
    /// 创建时间
    created_at: Instant,
    /// 暂停时间（用于 pause_on_hover）
    paused_at: Option<Instant>,
    /// 已暂停的总时长
    paused_duration: Duration,
    /// 是否悬停
    hovered: bool,

    // 层级坐标系统
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),

    /// 兼容层
    /// 动画进度 (0.0 - 1.0)
    animation_progress: f32,
}

impl Message {
    /// 创建新消息
    pub fn new(config: MessageConfig) -> Self {
        Self {
            config,
            state: MessageState::Entering,
            created_at: Instant::now(),
            paused_at: None,
            paused_duration: Duration::ZERO,
            hovered: false,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (0.0, 0.0),
            animation_progress: 0.0,
        }
    }

    /// 创建信息提示
    pub fn info(content: impl Into<String>) -> Self {
        Self::new(MessageConfig {
            semantic_type: SemanticType::Info,
            content: content.into(),
            ..Default::default()
        })
    }

    /// 创建成功提示
    pub fn success(content: impl Into<String>) -> Self {
        Self::new(MessageConfig {
            semantic_type: SemanticType::Success,
            content: content.into(),
            ..Default::default()
        })
    }

    /// 创建警告提示
    pub fn warning(content: impl Into<String>) -> Self {
        Self::new(MessageConfig {
            semantic_type: SemanticType::Warning,
            content: content.into(),
            ..Default::default()
        })
    }

    /// 创建错误提示
    pub fn error(content: impl Into<String>) -> Self {
        Self::new(MessageConfig {
            semantic_type: SemanticType::Error,
            content: content.into(),
            ..Default::default()
        })
    }

    /// 创建加载提示
    pub fn loading(content: impl Into<String>) -> Self {
        Self::new(MessageConfig {
            semantic_type: SemanticType::Info,
            content: content.into(),
            duration: 0.0, // 加载提示默认不自动关闭
            loading: true,
            ..Default::default()
        })
    }

    /// 更新动画和状态
    pub fn update(&mut self, _delta_time: f32) {
        let elapsed = self.created_at.elapsed() - self.paused_duration;

        match self.state {
            MessageState::Entering => {
                // 进入动画 300ms
                self.animation_progress = (elapsed.as_millis() as f32 / 300.0).min(1.0);
                if self.animation_progress >= 1.0 {
                    self.state = MessageState::Visible;
                }
            }
            MessageState::Visible => {
                // 检查是否需要自动关闭
                if self.config.duration > 0.0 {
                    let should_close = if self.config.pause_on_hover && self.hovered {
                        // 悬停时暂停计时
                        if self.paused_at.is_none() {
                            self.paused_at = Some(Instant::now());
                        }
                        false
                    } else {
                        // 恢复计时
                        if let Some(paused_at) = self.paused_at.take() {
                            self.paused_duration += paused_at.elapsed();
                        }
                        elapsed.as_secs_f32() >= self.config.duration
                    };

                    if should_close {
                        self.state = MessageState::Exiting;
                        self.animation_progress = 0.0;
                        self.created_at = Instant::now(); // 重置时间用于退出动画
                    }
                }
            }
            MessageState::Exiting => {
                // 退出动画 300ms
                let exit_elapsed = self.created_at.elapsed();
                self.animation_progress = (exit_elapsed.as_millis() as f32 / 300.0).min(1.0);
                if self.animation_progress >= 1.0 {
                    self.state = MessageState::Closed;
                }
            }
            MessageState::Closed => {}
        }
    }

    /// 是否已关闭
    pub fn is_closed(&self) -> bool {
        self.state == MessageState::Closed
    }

    /// 手动关闭
    pub fn close(&mut self) {
        if self.state != MessageState::Closed {
            self.state = MessageState::Exiting;
            self.animation_progress = 0.0;
            self.created_at = Instant::now();
        }
    }

    fn measure(&self, ctx: &UIRenderContext) -> (f32, f32) {
        let icon_size = 14.0;
        let icon_gap = 8.0;
        let padding_x = 12.0;
        let padding_y = 9.0;
        let font_size = 14.0;
        let text_width = ctx.measure_text(&self.config.content, font_size);
        let content_width = icon_size + icon_gap + text_width;
        (
            content_width + padding_x * 2.0,
            icon_size.max(font_size) + padding_y * 2.0,
        )
    }

    fn place_in_stack(&mut self, ctx: &UIRenderContext, y_offset: f32) {
        self.size = self.measure(ctx);
        let x = (ctx.width as f32 - self.size.0) / 2.0;
        let animation_offset = if self.state == MessageState::Entering {
            -20.0 * (1.0 - self.animation_progress)
        } else {
            0.0
        };
        self.transform
            .set_position(x, 8.0 + y_offset + animation_offset);
    }
}

// ============================================================================
// Component trait 实现
// ============================================================================

// ============================================================================
// 消息管理器
// ============================================================================

#[path = "message/management.rs"]
mod management;
pub use management::MessageManager;
#[path = "message/icons.rs"]
mod icons;
use icons::draw_message_icon;
use icons::message_semantic_icon;

#[path = "message/component_contract.rs"]
mod component_contract;
