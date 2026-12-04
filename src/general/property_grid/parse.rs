//! 原编辑器类型选择、数字解析和显示格式；序列化语义不变。
use super::*;

pub(super) fn editor_kind_for_value(value: &PropertyGridValue) -> PropertyEditorKind {
    match value {
        PropertyGridValue::Text(_) | PropertyGridValue::Mixed => PropertyEditorKind::Text,
        PropertyGridValue::Number(_) => PropertyEditorKind::Number,
        PropertyGridValue::Bool(_) => PropertyEditorKind::Checkbox,
        PropertyGridValue::Color(_) => PropertyEditorKind::Color,
        PropertyGridValue::Select { .. } => PropertyEditorKind::Select,
        PropertyGridValue::Vector(_) => PropertyEditorKind::Vector,
        PropertyGridValue::Asset(_) => PropertyEditorKind::Asset,
        PropertyGridValue::Empty => PropertyEditorKind::Readonly,
    }
}

pub(super) fn parse_numbers(source: &str, expected: usize) -> Result<Vec<f64>, PropertyEditError> {
    let parts = source
        .split([',', ' '])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if parts.len() != expected {
        return Err(PropertyEditError::InvalidVector {
            expected,
            actual: parts.len(),
        });
    }
    parts.into_iter().map(parse_finite_number).collect()
}

/// 作者数值必须有限；NaN/Infinity/指数溢出不能进入颜色、TRS 或 GPU 参数。
pub(super) fn parse_finite_number(source: &str) -> Result<f64, PropertyEditError> {
    source
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| PropertyEditError::InvalidNumber(source.to_string()))
}

pub(super) fn format_number(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON {
        return format!("{value:.0}");
    }
    let mut text = format!("{value:.3}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}
