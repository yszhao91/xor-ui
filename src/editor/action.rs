use crate::{ApplicationAction, AssetReference, Rect};
use serde::{Deserialize, Serialize};

/// Stable application-action name emitted when an Inspector asset field is activated.
pub const INSPECTOR_ASSET_PICKER_ACTION: &str = "xor_ui.inspector.asset_picker";
/// 资源定位只调整项目面板选择，不改作者引用。
pub const INSPECTOR_ASSET_LOCATE_ACTION: &str = "xor_ui.inspector.asset_locate";

/// Platform-neutral request for the host asset browser.
///
/// The UI owns the anchor and selection context; Xor or another host owns asset
/// discovery, permissions, loading, and the final opaque identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetPickerRequest {
    #[serde(
        default,
        skip_serializing_if = "super::InspectorDocumentScope::is_selection"
    )]
    pub scope: super::InspectorDocumentScope,
    pub selected_entity_ids: Vec<String>,
    pub component_id: String,
    pub property_id: String,
    pub current: AssetReference,
    pub anchor: Rect,
}

impl AssetPickerRequest {
    pub fn into_application_action(self) -> Result<ApplicationAction, serde_json::Error> {
        let payload = serde_json::to_string(&self)?;
        Ok(ApplicationAction::new(INSPECTOR_ASSET_PICKER_ACTION).with_payload(payload))
    }
}
