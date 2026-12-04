//! 作者值、资产引用、编辑器类型与解析错误的原序列化合同。
use super::*;

/// Renderer- and platform-independent reference to an engine or application asset.
///
/// `id` is an opaque host identifier. It can name an Xor asset, a desktop
/// database entry, or a Web URL-backed resource without coupling the UI layer
/// to files, GPU handles, or a particular asset registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetReference {
    pub id: Option<String>,
    pub asset_type: String,
    pub display_name: String,
}

impl AssetReference {
    pub fn new(
        asset_type: impl Into<String>,
        id: impl Into<String>,
        display_name: impl Into<String>,
    ) -> Self {
        Self {
            id: Some(id.into()),
            asset_type: asset_type.into(),
            display_name: display_name.into(),
        }
    }

    pub fn empty(asset_type: impl Into<String>) -> Self {
        Self {
            id: None,
            asset_type: asset_type.into(),
            display_name: String::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.id.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum PropertyGridValue {
    Text(String),
    Number(f64),
    Bool(bool),
    Color([f32; 4]),
    Select {
        selected: String,
        options: Vec<String>,
    },
    Vector(Vec<f64>),
    Asset(AssetReference),
    /// Multiple selected objects expose different values for the same property.
    Mixed,
    Empty,
}

impl PropertyGridValue {
    pub fn display_text(&self) -> String {
        match self {
            Self::Text(value) => value.clone(),
            Self::Number(value) => format_number(*value),
            Self::Bool(value) => value.to_string(),
            Self::Color(color) => format!(
                "rgba({:.0}, {:.0}, {:.0}, {:.2})",
                color[0] * 255.0,
                color[1] * 255.0,
                color[2] * 255.0,
                color[3]
            ),
            Self::Select { selected, .. } => selected.clone(),
            Self::Vector(values) => values
                .iter()
                .map(|value| format_number(*value))
                .collect::<Vec<_>>()
                .join(", "),
            Self::Asset(reference) if reference.is_empty() => {
                format!("None ({})", reference.asset_type)
            }
            Self::Asset(reference) => reference.display_name.clone(),
            Self::Mixed => "—".to_string(),
            Self::Empty => String::new(),
        }
    }

    pub fn is_mixed(&self) -> bool {
        matches!(self, Self::Mixed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertyEditorKind {
    Auto,
    Text,
    Number,
    Checkbox,
    Color,
    Select,
    Vector,
    Asset,
    /// 一次性动作按钮。触发时提交布尔脉冲，不修改 PropertyGrid 内部值。
    Action,
    Readonly,
}

impl PropertyEditorKind {
    pub fn parse(
        self,
        source: &str,
        template: &PropertyGridValue,
    ) -> Result<PropertyGridValue, PropertyEditError> {
        let text = source.trim();
        match self {
            Self::Auto => editor_kind_for_value(template).parse(source, template),
            Self::Text => Ok(PropertyGridValue::Text(source.to_string())),
            Self::Number => super::parse::parse_finite_number(text).map(PropertyGridValue::Number),
            Self::Checkbox => match text.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Ok(PropertyGridValue::Bool(true)),
                "false" | "0" | "no" | "off" => Ok(PropertyGridValue::Bool(false)),
                _ => Err(PropertyEditError::InvalidBoolean(source.to_string())),
            },
            Self::Color => parse_numbers(text, 4).and_then(|values| {
                let color = [
                    values[0] as f32,
                    values[1] as f32,
                    values[2] as f32,
                    values[3] as f32,
                ];
                if color.iter().all(|value| value.is_finite()) {
                    Ok(PropertyGridValue::Color(color))
                } else {
                    Err(PropertyEditError::InvalidNumber(source.to_string()))
                }
            }),
            Self::Select => {
                let PropertyGridValue::Select { options, .. } = template else {
                    return Err(PropertyEditError::IncompatibleEditor);
                };
                options
                    .iter()
                    .find(|option| option.eq_ignore_ascii_case(text))
                    .cloned()
                    .map(|selected| PropertyGridValue::Select {
                        selected,
                        options: options.clone(),
                    })
                    .ok_or_else(|| PropertyEditError::UnknownOption(source.to_string()))
            }
            Self::Vector => {
                let expected = match template {
                    PropertyGridValue::Vector(values) => values.len(),
                    _ => text.split(',').count(),
                };
                parse_numbers(text, expected).map(PropertyGridValue::Vector)
            }
            Self::Asset => Err(PropertyEditError::PickerRequired),
            Self::Action => Err(PropertyEditError::ReadOnly),
            Self::Readonly => Err(PropertyEditError::ReadOnly),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyEditError {
    ReadOnly,
    InvalidNumber(String),
    InvalidBoolean(String),
    InvalidVector { expected: usize, actual: usize },
    UnknownOption(String),
    IncompatibleEditor,
    PickerRequired,
}

impl fmt::Display for PropertyEditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnly => formatter.write_str("property is read-only"),
            Self::InvalidNumber(value) => write!(formatter, "invalid number: {value}"),
            Self::InvalidBoolean(value) => write!(formatter, "invalid boolean: {value}"),
            Self::InvalidVector { expected, actual } => {
                write!(
                    formatter,
                    "vector requires {expected} values but received {actual}"
                )
            }
            Self::UnknownOption(value) => write!(formatter, "unknown option: {value}"),
            Self::IncompatibleEditor => {
                formatter.write_str("editor kind is incompatible with the property value")
            }
            Self::PickerRequired => formatter.write_str("property requires a picker"),
        }
    }
}

impl Error for PropertyEditError {}
