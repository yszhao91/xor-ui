//! List 项目与呈现数据。

#[derive(Debug, Clone)]
pub struct ListItem {
    pub key: String,
    pub content: String,
    pub meta: Option<ListItemMeta>,
    pub disabled: bool,
}

impl ListItem {
    pub fn new(key: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            content: content.into(),
            meta: None,
            disabled: false,
        }
    }

    pub fn meta(key: impl Into<String>, meta: ListItemMeta) -> Self {
        let key = key.into();
        Self {
            key,
            content: String::new(),
            meta: Some(meta),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ListItemMeta {
    pub avatar: Option<String>,
    pub title: String,
    pub description: Option<String>,
}

impl ListItemMeta {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            avatar: None,
            title: title.into(),
            description: None,
        }
    }

    pub fn avatar(mut self, avatar: impl Into<String>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct ListGrid {
    pub gutter: f32,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct ListPagination {
    pub current: usize,
    pub page_size: usize,
    pub total: usize,
}
