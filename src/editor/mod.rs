//! 面向桌面工具与编辑器的可复用 UI 与状态契约。
//!
//! 该模块提供 Inspector 的显示/交互/事务状态，以及 Showcase 与 Xor
//! Editor 共同使用的工作台组件。对象、资源句柄和命令的领域语义
//! 仍由各自宿主负责，不在通用 UI 中规定 CAD 或游戏业务。

mod action;
mod component;
mod document;
mod session;
mod settings_window;
mod value;
mod workbench;

pub use action::{
    AssetPickerRequest, INSPECTOR_ASSET_LOCATE_ACTION, INSPECTOR_ASSET_PICKER_ACTION,
};
pub use component::EditorInspector;
pub use document::{
    INSPECTOR_SCHEMA_VERSION, InspectorComponent, InspectorDocument, InspectorDocumentScope,
    InspectorProperty, InspectorSerializationError,
};
pub use session::InspectorSession;
pub use settings_window::{
    EDITOR_SETTINGS_APPLY_ACTION, EDITOR_SETTINGS_CLOSE_ACTION, EDITOR_SETTINGS_OPEN_ACTION,
    EditorSecretEdit, EditorSettingsWindow, EditorSettingsWindowRequest,
};
pub use value::{InspectorEditError, InspectorEditorKind, InspectorValue};
pub use workbench::host::{
    EditorToolActionId, EditorToolActionRequest, EditorToolActionSpec, EditorToolActionStyle,
    EditorToolColumnId, EditorToolDiagnostic, EditorToolDiagnosticSeverity, EditorToolEnumField,
    EditorToolEnumOption, EditorToolField, EditorToolFieldKind, EditorToolNumberField,
    EditorToolPanelContractError, EditorToolPanelId, EditorToolPanelItem, EditorToolPanelModel,
    EditorToolPanelPresentation, EditorToolPanelRequest, EditorToolReadOnlyText, EditorToolRowId,
    EditorToolSection, EditorToolSectionId, EditorToolTable, EditorToolTableAlign,
    EditorToolTableColumn, EditorToolTableId, EditorToolTableRow, EditorToolTableSelection,
    EditorToolTableSelectionMode, EditorToolTableSelectionRequest, EditorToolTableSelections,
    EditorToolTask, EditorToolTaskState, EditorToolTextField, EditorToolTextStyle, EditorToolValue,
    EditorToolValueChangeRequest, EditorToolValueId, EditorToolValues,
};
pub use workbench::{
    DockLayoutPreparation, DockRestorePolicy, EDITOR_ASSET_DROP_ACTION, EditorAiActivity,
    EditorAiConversationSummary, EditorAiMessage, EditorAiModel, EditorAiPhase, EditorAiProposal,
    EditorAiRole, EditorAiSuggestion, EditorAiSuggestionKind, EditorAiToolActivity,
    EditorAiToolState, EditorAsset, EditorAssetDropRequest, EditorAssetKind, EditorAssetModel,
    EditorAssetStatus, EditorCatalogItem, EditorCommandShortcut, EditorComponentCatalog,
    EditorConsoleEntry, EditorConsoleEntryKind, EditorConsoleLevel, EditorContextArea,
    EditorContextMenuFactory, EditorEntity, EditorHierarchyPatch, EditorHostPanelItem,
    EditorHostPanelModel, EditorInspectorDocumentsPatch, EditorInspectorUpdate, EditorMenuFactory,
    EditorMenuItemState, EditorObjectCatalog, EditorPanelDescriptor, EditorProjectDirectoryPage,
    EditorProjectEntry, EditorRuntimeState, EditorSavedTextCloseQualification, EditorSceneDocument,
    EditorSceneDocumentModel, EditorSceneModel, EditorScenePatch, EditorScenePresentationProfile,
    EditorSceneRevisions, EditorSelectionPatch, EditorSettingField, EditorSettingKind,
    EditorSettingValue, EditorSettingsModel, EditorSettingsSection,
    EditorStatusPresentationProfile, EditorTextCloseRequest, EditorTextSurface,
    EditorToolbarGroupResolver, EditorToolbarIconResolver, EditorWorkbench,
    EditorWorkbenchBootstrapProfile, EditorWorkbenchCommand, EditorWorkbenchCommandOrigin,
    EditorWorkbenchCommandScope, EditorWorkbenchDockLabels, EditorWorkbenchInteractionProfile,
    EditorWorkbenchLayoutProfile, EditorWorkbenchProfile, EditorWorkspaceSessionTab,
    EmbeddedTextEdit, EmbeddedTextSelection, SceneEditCapability, SceneEditModeDescriptor,
    SceneEditModeId, SceneEditToolDescriptor, SceneToolMode, SceneViewMode, ToolbarButtonSpec,
    ViewportChromeAction, ViewportChromeAxis, ViewportChromeLegend, ViewportChromeModel,
    ViewportChromeSelection, editor_dark_theme, editor_light_theme, editor_theme,
};

mod document_command;
pub use document_command::{DocumentCommandAccess, DocumentCommandError, DocumentCommandOutcome};

#[cfg(feature = "wgpu-backend")]
mod document_editor;
#[cfg(feature = "wgpu-backend")]
mod document_providers;
#[cfg(feature = "wgpu-backend")]
pub use document_providers::WorkbenchDocumentProviders;
#[cfg(test)]
mod tests;
#[cfg(feature = "wgpu-backend")]
pub use document_editor::{
    PreparedWorkbenchDocument, WorkbenchDocumentEditor, WorkbenchDocumentProvider,
};
