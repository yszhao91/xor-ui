//! 属性项目、分节与布局配置数据及原构造接口。
use super::*;

#[derive(Debug, Clone)]
pub struct PropertyGridItem {
    pub key: String,
    pub label: String,
    pub value: PropertyGridValue,
    pub default_value: Option<PropertyGridValue>,
    pub editor: PropertyEditorKind,
    pub disabled: bool,
    pub read_only: bool,
    pub group: Option<PropertyGridGroup>,
}

impl PropertyGridItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: PropertyGridValue) -> Self {
        let default_value = Some(value.clone());
        Self {
            key: key.into(),
            label: label.into(),
            value,
            default_value,
            editor: PropertyEditorKind::Auto,
            disabled: false,
            read_only: false,
            group: None,
        }
    }

    pub fn text(
        key: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self::new(key, label, PropertyGridValue::Text(value.into()))
            .editor(PropertyEditorKind::Text)
    }

    pub fn number(key: impl Into<String>, label: impl Into<String>, value: f64) -> Self {
        Self::new(key, label, PropertyGridValue::Number(value)).editor(PropertyEditorKind::Number)
    }

    pub fn boolean(key: impl Into<String>, label: impl Into<String>, value: bool) -> Self {
        Self::new(key, label, PropertyGridValue::Bool(value)).editor(PropertyEditorKind::Checkbox)
    }

    pub fn color(key: impl Into<String>, label: impl Into<String>, value: [f32; 4]) -> Self {
        Self::new(key, label, PropertyGridValue::Color(value)).editor(PropertyEditorKind::Color)
    }

    pub fn select<I, S>(
        key: impl Into<String>,
        label: impl Into<String>,
        selected: impl Into<String>,
        options: I,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::new(
            key,
            label,
            PropertyGridValue::Select {
                selected: selected.into(),
                options: options.into_iter().map(Into::into).collect(),
            },
        )
        .editor(PropertyEditorKind::Select)
    }

    pub fn vector<I>(key: impl Into<String>, label: impl Into<String>, values: I) -> Self
    where
        I: IntoIterator<Item = f64>,
    {
        Self::new(
            key,
            label,
            PropertyGridValue::Vector(values.into_iter().collect()),
        )
        .editor(PropertyEditorKind::Vector)
    }

    pub fn asset(
        key: impl Into<String>,
        label: impl Into<String>,
        reference: AssetReference,
    ) -> Self {
        Self::new(key, label, PropertyGridValue::Asset(reference)).editor(PropertyEditorKind::Asset)
    }

    pub fn editor(mut self, editor: PropertyEditorKind) -> Self {
        self.editor = editor;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn with_default(mut self, default_value: PropertyGridValue) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn without_default(mut self) -> Self {
        self.default_value = None;
        self
    }

    pub fn is_modified(&self) -> bool {
        self.default_value
            .as_ref()
            .is_some_and(|default| default != &self.value)
    }

    pub(super) fn reset(&mut self) -> bool {
        let Some(default) = self.default_value.clone() else {
            return false;
        };
        if self.disabled || self.read_only || self.value == default {
            return false;
        }
        self.value = default;
        true
    }

    pub(super) fn editor_kind(&self) -> PropertyEditorKind {
        if self.read_only {
            return PropertyEditorKind::Readonly;
        }
        match self.editor {
            PropertyEditorKind::Auto => match self.value {
                PropertyGridValue::Text(_) => PropertyEditorKind::Text,
                PropertyGridValue::Number(_) => PropertyEditorKind::Number,
                PropertyGridValue::Bool(_) => PropertyEditorKind::Checkbox,
                PropertyGridValue::Color(_) => PropertyEditorKind::Color,
                PropertyGridValue::Select { .. } => PropertyEditorKind::Select,
                PropertyGridValue::Vector(_) => PropertyEditorKind::Vector,
                PropertyGridValue::Asset(_) => PropertyEditorKind::Asset,
                PropertyGridValue::Mixed => PropertyEditorKind::Text,
                PropertyGridValue::Empty => PropertyEditorKind::Readonly,
            },
            kind => kind,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PropertyGridSection {
    pub key: String,
    pub title: String,
    pub items: Vec<PropertyGridItem>,
    pub collapsible: bool,
    pub expanded: bool,
    pub removable: bool,
    pub reorderable: bool,
}

impl PropertyGridSection {
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        items: Vec<PropertyGridItem>,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            items,
            collapsible: true,
            expanded: true,
            removable: false,
            reorderable: false,
        }
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn push_item(&mut self, item: PropertyGridItem) {
        self.items.push(item);
    }

    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }
}

#[derive(Debug, Clone)]
pub struct PropertyGridConfig {
    pub label_width: f32,
    pub row_height: f32,
    pub section_header_height: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub section_gap: f32,
    pub number_step: f64,
    pub vector_step: f64,
    /// Horizontal logical pixels required to advance one numeric step while scrubbing.
    pub drag_pixels_per_step: f32,
    pub show_surface: bool,
    pub editable: bool,
}

impl Default for PropertyGridConfig {
    fn default() -> Self {
        Self {
            label_width: 112.0,
            row_height: 30.0,
            section_header_height: 30.0,
            padding_x: 8.0,
            padding_y: 8.0,
            section_gap: 6.0,
            number_step: 1.0,
            vector_step: 1.0,
            drag_pixels_per_step: 4.0,
            show_surface: true,
            editable: true,
        }
    }
}
