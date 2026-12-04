//! 原所有者的builder职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Default)]
pub struct CardBuilder {
    pub(super) config: CardConfig,
    pub(super) content: String,
    pub(super) extra: Option<String>,
}

impl CardBuilder {
    pub fn new() -> Self {
        Self {
            config: CardConfig::default(),
            content: String::new(),
            extra: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.config.title = Some(title.into());
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.config.bordered = bordered;
        self
    }

    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.config.hoverable = hoverable;
        self
    }

    pub fn size(mut self, size: CardSize) -> Self {
        self.config.size = size;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.config.loading = loading;
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    pub fn extra(mut self, extra: impl Into<String>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    pub fn build(self) -> Card {
        let mut card = Card::new(self.config);
        card.content = self.content;
        card.extra = self.extra;
        card
    }
}

#[derive(Debug, Clone)]
pub struct CardMeta {
    pub avatar: Option<String>,
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CardGrid {
    pub hoverable: bool,
}

#[derive(Debug, Clone)]
pub struct CardTabList {
    pub key: String,
    pub tab: String,
}

#[derive(Debug, Clone)]
pub struct CardActions {
    pub actions: Vec<String>,
}
