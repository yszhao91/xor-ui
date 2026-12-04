//! Comment data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{KeyCode, Point, PointerPhase, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 420.0;
const MIN_WIDTH: f32 = 220.0;
const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 12.0;
const AVATAR_SIZE: f32 = 36.0;
const AVATAR_GAP: f32 = 12.0;
const HEADER_HEIGHT: f32 = 20.0;
const LINE_HEIGHT: f32 = 18.0;
const ACTION_HEIGHT: f32 = 24.0;
const ACTION_GAP: f32 = 8.0;
const REPLY_INDENT: f32 = 48.0;
const REPLY_GAP: f32 = 8.0;
const MIN_HEIGHT: f32 = 74.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CommentConfig {
    pub author: String,
    pub content: String,
    pub datetime: String,
}

impl CommentConfig {
    pub fn new(author: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            author: author.into(),
            content: content.into(),
            datetime: String::new(),
        }
    }

    pub fn datetime(mut self, datetime: impl Into<String>) -> Self {
        self.datetime = datetime.into();
        self
    }
}

#[derive(Debug, Clone)]
pub struct Comment {
    pub config: CommentConfig,
    pub actions: Vec<CommentAction>,
    pub replies: Vec<Comment>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
    hovered: bool,
    hovered_action: Option<String>,
    pressed_action: Option<String>,
    clicked_action: Option<String>,
}

impl Default for Comment {
    fn default() -> Self {
        Self::new(CommentConfig::default())
    }
}

impl Comment {
    pub fn new(config: CommentConfig) -> Self {
        Self {
            config,
            actions: Vec::new(),
            replies: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
            hovered: false,
            hovered_action: None,
            pressed_action: None,
            clicked_action: None,
        }
    }

    pub fn message(author: impl Into<String>, content: impl Into<String>) -> Self {
        Self::new(CommentConfig::new(author, content))
    }

    pub fn datetime(mut self, datetime: impl Into<String>) -> Self {
        self.config.datetime = datetime.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(MIN_WIDTH);
        self
    }

    pub fn action(mut self, action: CommentAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn actions(mut self, actions: impl IntoIterator<Item = CommentAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    pub fn action_labels(mut self, actions: CommentActions) -> Self {
        self.actions = actions
            .actions
            .into_iter()
            .map(CommentAction::from_label)
            .collect();
        self
    }

    pub fn reply(mut self, reply: Comment) -> Self {
        self.replies.push(reply);
        self
    }

    pub fn replies(mut self, replies: impl IntoIterator<Item = Comment>) -> Self {
        self.replies = replies.into_iter().collect();
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn hovered_action(&self) -> Option<&str> {
        self.hovered_action.as_deref()
    }

    pub fn clicked_action(&self) -> Option<&str> {
        self.clicked_action.as_deref()
    }

    pub fn take_clicked_action(&mut self) -> Option<String> {
        self.clicked_action.take()
    }

    fn action_start_y(&self) -> f32 {
        PADDING_Y + HEADER_HEIGHT + self.text_lines().len() as f32 * LINE_HEIGHT + 6.0
    }

    fn own_height(&self) -> f32 {
        let content_height = self.text_lines().len() as f32 * LINE_HEIGHT;
        let action_height = if self.actions.is_empty() {
            0.0
        } else {
            6.0 + ACTION_HEIGHT
        };
        let right_height = HEADER_HEIGHT + content_height + action_height;
        (PADDING_Y * 2.0 + AVATAR_SIZE.max(right_height)).max(MIN_HEIGHT)
    }

    fn total_height_for_width(&self, width: f32) -> f32 {
        let own = self.own_height();
        if self.replies.is_empty() {
            return own;
        }

        let reply_width = (width - REPLY_INDENT).max(MIN_WIDTH);
        own + REPLY_GAP
            + self
                .replies
                .iter()
                .map(|reply| reply.total_height_for_width(reply_width) + REPLY_GAP)
                .sum::<f32>()
    }

    fn action_rects_at(&self, origin: Point) -> Vec<(String, Rect)> {
        let mut x = origin.x + Self::content_x();
        let y = origin.y + self.action_start_y();
        self.actions
            .iter()
            .map(|action| {
                let width = action_width(&action.label);
                let rect = Rect::new(x, y, width, ACTION_HEIGHT);
                x += width + ACTION_GAP;
                (action.key(), rect)
            })
            .collect()
    }

    fn action_at(&self, point: Point) -> Option<&CommentAction> {
        self.action_rects_at(Point::new(0.0, 0.0))
            .into_iter()
            .find_map(|(key, rect)| {
                rect.contains(point)
                    .then(|| self.actions.iter().find(|action| action.key() == key))
                    .flatten()
            })
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform.event_point_to_local(event)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentAction {
    pub label: String,
    pub disabled: bool,
    pub danger: bool,
}

impl CommentAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            danger: false,
        }
    }

    pub fn from_label(label: impl Into<String>) -> Self {
        Self::new(label)
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    fn key(&self) -> String {
        self.label.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentActions {
    pub actions: Vec<String>,
}

impl CommentActions {
    pub fn new(actions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            actions: actions.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentContent {
    pub content: String,
}

impl CommentContent {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

fn action_width(label: &str) -> f32 {
    (label.chars().count() as f32 * 7.0 + 18.0).clamp(42.0, 112.0)
}

fn avatar_label(author: &str) -> String {
    author
        .chars()
        .find(|ch| !ch.is_whitespace())
        .map(|ch| ch.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "?".to_string())
}

#[cfg(test)]
mod tests;

#[path = "comment/painting.rs"]
mod painting;

#[path = "comment/component_contract.rs"]
mod component_contract;
