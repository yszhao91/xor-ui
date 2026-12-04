//! 原编辑器集成及状态合同的统一公开导出；不承载实现或装配。

pub use crate::editor::{
    AssetPickerRequest, EDITOR_ASSET_DROP_ACTION, EDITOR_SETTINGS_APPLY_ACTION,
    EDITOR_SETTINGS_CLOSE_ACTION, EDITOR_SETTINGS_OPEN_ACTION, EditorAiActivity,
    EditorAiConversationSummary, EditorAiMessage, EditorAiModel, EditorAiPhase, EditorAiProposal,
    EditorAiRole, EditorAiSuggestion, EditorAiSuggestionKind, EditorAiToolActivity,
    EditorAiToolState, EditorAsset, EditorAssetDropRequest, EditorAssetKind, EditorAssetModel,
    EditorAssetStatus, EditorCatalogItem, EditorCommandShortcut, EditorComponentCatalog,
    EditorConsoleEntry, EditorConsoleEntryKind, EditorConsoleLevel, EditorContextArea,
    EditorContextMenuFactory, EditorEntity, EditorHierarchyPatch, EditorHostPanelItem,
    EditorHostPanelModel, EditorInspector, EditorInspectorDocumentsPatch, EditorInspectorUpdate,
    EditorMenuFactory, EditorMenuItemState, EditorObjectCatalog, EditorPanelDescriptor,
    EditorProjectDirectoryPage, EditorProjectEntry, EditorRuntimeState,
    EditorSavedTextCloseQualification, EditorSceneDocument, EditorSceneDocumentModel,
    EditorSceneModel, EditorScenePatch, EditorScenePresentationProfile, EditorSceneRevisions,
    EditorSecretEdit, EditorSelectionPatch, EditorSettingField, EditorSettingKind,
    EditorSettingValue, EditorSettingsModel, EditorSettingsSection, EditorSettingsWindow,
    EditorSettingsWindowRequest, EditorStatusPresentationProfile, EditorTextCloseRequest,
    EditorTextSurface, EditorToolActionId, EditorToolActionRequest, EditorToolActionSpec,
    EditorToolActionStyle, EditorToolColumnId, EditorToolDiagnostic, EditorToolDiagnosticSeverity,
    EditorToolEnumField, EditorToolEnumOption, EditorToolField, EditorToolFieldKind,
    EditorToolNumberField, EditorToolPanelContractError, EditorToolPanelId, EditorToolPanelItem,
    EditorToolPanelModel, EditorToolPanelPresentation, EditorToolPanelRequest,
    EditorToolReadOnlyText, EditorToolRowId, EditorToolSection, EditorToolSectionId,
    EditorToolTable, EditorToolTableAlign, EditorToolTableColumn, EditorToolTableId,
    EditorToolTableRow, EditorToolTableSelection, EditorToolTableSelectionMode,
    EditorToolTableSelectionRequest, EditorToolTableSelections, EditorToolTask,
    EditorToolTaskState, EditorToolTextField, EditorToolTextStyle, EditorToolValue,
    EditorToolValueChangeRequest, EditorToolValueId, EditorToolValues, EditorToolbarGroupResolver,
    EditorToolbarIconResolver, EditorWorkbench, EditorWorkbenchBootstrapProfile,
    EditorWorkbenchCommand, EditorWorkbenchCommandOrigin, EditorWorkbenchCommandScope,
    EditorWorkbenchDockLabels, EditorWorkbenchInteractionProfile, EditorWorkbenchLayoutProfile,
    EditorWorkbenchProfile, EditorWorkspaceSessionTab, INSPECTOR_ASSET_LOCATE_ACTION,
    INSPECTOR_ASSET_PICKER_ACTION, INSPECTOR_SCHEMA_VERSION, InspectorComponent, InspectorDocument,
    InspectorDocumentScope, InspectorEditError, InspectorEditorKind, InspectorProperty,
    InspectorSerializationError, InspectorSession, InspectorValue, SceneEditCapability,
    SceneEditModeDescriptor, SceneEditModeId, SceneEditToolDescriptor, SceneToolMode,
    SceneViewMode, ToolbarButtonSpec, ViewportChromeAction, ViewportChromeAxis,
    ViewportChromeLegend, ViewportChromeModel, ViewportChromeSelection, editor_dark_theme,
    editor_light_theme, editor_theme,
};

#[cfg(feature = "wgpu-backend")]
pub use crate::editor::{
    PreparedWorkbenchDocument, WorkbenchDocumentEditor, WorkbenchDocumentProvider,
    WorkbenchDocumentProviders,
};

pub use crate::editor::{DockLayoutPreparation, DockRestorePolicy};
pub use crate::editor::{DocumentCommandAccess, DocumentCommandError, DocumentCommandOutcome};
