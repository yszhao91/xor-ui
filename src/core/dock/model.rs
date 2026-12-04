//! Dock 公共树模型与停靠区域。

use super::DockContainerMetadata;
use crate::core::{Point, Rect, UIRenderContext};
use serde::{Deserialize, Serialize};

/// 标签页脱离主 Dock 后交给宿主创建原生窗口的请求。
#[derive(Debug)]
pub struct DockDetachRequest {
    pub tab: PanelTab,
    pub screen_position: Point,
    /// 来源容器资格由宿主传递，不从标签键重建。
    pub container: DockContainerMetadata,
    pub(in crate::core::dock) origin: super::detach::DockDetachOrigin,
}

/// Dock 标签拖动的生命周期事件，供原生多窗口宿主协调跨窗口停靠。
#[derive(Debug, Clone)]
pub enum DockDragEvent {
    Started { tab: PanelTab, position: Point },
    Moved { position: Point },
    Ended,
    Cancelled,
}

/// 标签页相对目标面板的停靠方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockDirection {
    Left,
    Right,
    Top,
    Bottom,
    Center,
}

/// 拖动标签时显示的可停靠区域。
#[derive(Debug, Clone)]
pub struct DockZone {
    pub rect: Rect,
    pub preview_rect: Rect,
    pub direction: DockDirection,
    pub target_node_id: String,
    pub highlight: bool,
}

impl DockZone {
    pub fn new(rect: Rect, direction: DockDirection, target_node_id: String) -> Self {
        Self {
            rect,
            preview_rect: rect,
            direction,
            target_node_id,
            highlight: false,
        }
    }

    pub fn with_preview_rect(mut self, preview_rect: Rect) -> Self {
        self.preview_rect = preview_rect;
        self
    }

    pub fn contains(&self, point: Point) -> bool {
        self.rect.contains(point)
    }

    pub(super) fn render(&self, ctx: &mut UIRenderContext) {
        let primary = ctx.theme.colors.primary;
        let indicator_fill = if self.highlight {
            [primary[0], primary[1], primary[2], 0.92]
        } else {
            [primary[0], primary[1], primary[2], 0.18]
        };
        let indicator_border = if self.highlight {
            [primary[0], primary[1], primary[2], 1.0]
        } else {
            [primary[0], primary[1], primary[2], 0.62]
        };

        if self.highlight {
            ctx.fill_rounded_rect(
                self.preview_rect,
                self.preview_rect.width,
                self.preview_rect.height,
                4.0,
                [primary[0], primary[1], primary[2], 0.20],
            );
            ctx.stroke_rounded_rect(
                self.preview_rect,
                4.0,
                2.0,
                [primary[0], primary[1], primary[2], 0.92],
                None,
            );
        }

        ctx.fill_rounded_rect(
            self.rect,
            self.rect.width,
            self.rect.height,
            7.0,
            indicator_fill,
        );
        ctx.stroke_rounded_rect(self.rect, 7.0, 1.5, indicator_border, None);

        let inset = 8.0;
        let icon = Rect::new(
            self.rect.x + inset,
            self.rect.y + inset,
            (self.rect.width - inset * 2.0).max(1.0),
            (self.rect.height - inset * 2.0).max(1.0),
        );
        let pane = match self.direction {
            DockDirection::Left => Rect::new(icon.x, icon.y, icon.width * 0.42, icon.height),
            DockDirection::Right => Rect::new(
                icon.x + icon.width * 0.58,
                icon.y,
                icon.width * 0.42,
                icon.height,
            ),
            DockDirection::Top => Rect::new(icon.x, icon.y, icon.width, icon.height * 0.42),
            DockDirection::Bottom => Rect::new(
                icon.x,
                icon.y + icon.height * 0.58,
                icon.width,
                icon.height * 0.42,
            ),
            DockDirection::Center => icon,
        };
        ctx.fill_rounded_rect(
            pane,
            pane.width,
            pane.height,
            2.0,
            ctx.theme.colors.text_on_primary,
        );
    }
}

/// Dock 树节点：叶节点承载标签，分割节点定义二维布局。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DockNode {
    Panel {
        id: String,
        tabs: Vec<PanelTab>,
        active_tab: usize,
        /// 容器自身的中立资格；内容变化不能改变其角色。
        #[serde(default)]
        container: DockContainerMetadata,
    },
    Split {
        id: String,
        direction: SplitDirection,
        ratio: f32,
        first: Box<DockNode>,
        second: Box<DockNode>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

// 复用 navigation::Tab，避免维护第二套标签模型。
pub use crate::navigation::Tab as PanelTab;

impl DockNode {
    pub fn new_panel(id: String, tab: PanelTab) -> Self {
        Self::Panel {
            id,
            tabs: vec![tab],
            active_tab: 0,
            container: DockContainerMetadata::default(),
        }
    }

    pub fn new_split(
        id: String,
        direction: SplitDirection,
        ratio: f32,
        first: DockNode,
        second: DockNode,
    ) -> Self {
        Self::Split {
            id,
            direction,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    pub fn get_id(&self) -> &str {
        match self {
            Self::Panel { id, .. } | Self::Split { id, .. } => id,
        }
    }

    pub fn find_node(&self, target_id: &str) -> Option<&DockNode> {
        if self.get_id() == target_id {
            return Some(self);
        }
        match self {
            Self::Split { first, second, .. } => first
                .find_node(target_id)
                .or_else(|| second.find_node(target_id)),
            Self::Panel { .. } => None,
        }
    }

    pub fn find_node_mut(&mut self, target_id: &str) -> Option<&mut DockNode> {
        if self.get_id() == target_id {
            return Some(self);
        }
        match self {
            Self::Split { first, second, .. } => first
                .find_node_mut(target_id)
                .or_else(|| second.find_node_mut(target_id)),
            Self::Panel { .. } => None,
        }
    }
}
