//! 引擎宿主与编辑器工作台之间的数据交换契约。

use super::{
    EditorWorkbench, SceneEditModeDescriptor, SceneEditModeId, SceneToolMode, SceneViewMode,
};

mod ai;
mod assets;
mod catalogs;
mod console;
mod documents;
mod menu;
pub use menu::EditorMenuItemState;
mod panels;
mod profile;
mod project_dialog;
mod scene;
mod settings;
mod tool_panel;
mod viewport_chrome;

pub use ai::{
    EditorAiActivity, EditorAiConversationSummary, EditorAiMessage, EditorAiModel, EditorAiPhase,
    EditorAiProposal, EditorAiRole, EditorAiSuggestion, EditorAiSuggestionKind,
    EditorAiToolActivity, EditorAiToolState,
};
pub use assets::{
    EDITOR_ASSET_DROP_ACTION, EditorAsset, EditorAssetDropRequest, EditorAssetKind,
    EditorAssetModel, EditorAssetStatus,
};
pub use catalogs::{
    EditorCatalogItem, EditorComponentCatalog, EditorObjectCatalog, EditorPanelDescriptor,
};
pub(super) use catalogs::{reference_component_catalog, reference_object_catalog};
pub use console::{EditorConsoleEntry, EditorConsoleEntryKind, EditorConsoleLevel};
pub use documents::{EditorSceneDocument, EditorSceneDocumentModel};
pub(super) use panels::RegisteredHostPanel;
pub use panels::{EditorHostPanelItem, EditorHostPanelModel};
pub use profile::{
    EditorCommandShortcut, EditorContextArea, EditorContextMenuFactory, EditorMenuFactory,
    EditorScenePresentationProfile, EditorStatusPresentationProfile, EditorToolbarGroupResolver,
    EditorToolbarIconResolver, EditorWorkbenchBootstrapProfile, EditorWorkbenchDockLabels,
    EditorWorkbenchInteractionProfile, EditorWorkbenchLayoutProfile, EditorWorkbenchProfile,
};
pub use project_dialog::{
    EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION, EditorProjectFileDialogOperation,
    EditorProjectFileDialogRequest,
};
pub use scene::{
    EditorHierarchyPatch, EditorInspectorDocumentsPatch, EditorInspectorUpdate, EditorSceneModel,
    EditorScenePatch, EditorSceneRevisions, EditorSelectionPatch,
};
pub use settings::{
    EditorSettingField, EditorSettingKind, EditorSettingValue, EditorSettingsModel,
    EditorSettingsSection,
};
pub use tool_panel::*;
pub use viewport_chrome::{
    ViewportChromeAction, ViewportChromeAxis, ViewportChromeLegend, ViewportChromeModel,
    ViewportChromeSelection,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorRuntimeState {
    Editing,
    Initializing,
    Playing,
    Paused,
}

mod command;
pub use command::{
    EditorWorkbenchCommand, EditorWorkbenchCommandOrigin, EditorWorkbenchCommandScope,
};

mod output;
mod state_exchange;

#[cfg(test)]
mod tests;
