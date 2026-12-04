//! 状态条目的公开数据、放置与强调语义。
use crate::core::SemanticIcon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusBarItemPlacement {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusBarItemTone {
    Normal,
    Muted,
    Accent,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct StatusBarItem {
    pub key: String,
    pub label: String,
    pub value: Option<String>,
    pub icon: Option<SemanticIcon>,
    pub placement: StatusBarItemPlacement,
    pub tone: StatusBarItemTone,
    pub min_visible_width: f32,
    pub clickable: bool,
}

impl StatusBarItem {
    pub fn text(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value: None,
            icon: None,
            placement: StatusBarItemPlacement::Left,
            tone: StatusBarItemTone::Normal,
            min_visible_width: 0.0,
            clickable: false,
        }
    }

    pub fn metric(
        key: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            value: Some(value.into()),
            ..Self::text(key, label)
        }
    }

    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn placement(mut self, placement: StatusBarItemPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn tone(mut self, tone: StatusBarItemTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn min_visible_width(mut self, width: f32) -> Self {
        self.min_visible_width = width.max(0.0);
        self
    }

    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    pub(super) fn display_text(&self) -> String {
        match &self.value {
            Some(value) => format!("{}: {}", self.label, value),
            None => self.label.clone(),
        }
    }
}
