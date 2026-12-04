//! 可复用的产品级编辑器工作台。
//!
//! Showcase 与 Xor Editor 都直接使用该组件，避免维护两套 Dock、面板和
//! Inspector 交互实现。

use self::actions::EditorAction;
use self::model::AssetFilter;
use self::state::{EditorWorkbenchState, SharedWorkbenchState};
use std::sync::{Arc, Mutex};
use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{
    ComponentId, DockDetachRequest, DockDragEvent, DockLayout, DockNode, DockPanelRenderer,
    DockPanelTab, KeyCode, KeyboardEvent, KeyboardEventType, Point, Rect, TextAlign, TextBaseline,
    UIRenderContext, UiEvent, t,
};
use xor_ui::data_display::CheckableTag;
use xor_ui::feedback::{
    FooterButton, Modal, ModalAction, ModalConfig, ModalFooter, Tooltip, TooltipPlacement,
    TooltipTrigger,
};
use xor_ui::general::{
    AssetItemView, ButtonType, ContextMenu, StatusBar, StatusBarItem, StatusBarItemPlacement,
    StatusBarItemTone, StyledSurface, StyledText, Toolbar, ToolbarConfig, ToolbarItem,
    ToolbarItemPlacement,
};
use xor_ui::impl_component_layout_props;
use xor_ui::navigation::{
    CommandPalette, Menu, MenuConfig, MenuItem, MenuMode, MenuTheme, Tab as PanelTab,
};
use xor_ui::{Canvas, StyleProps, Tree};

mod actions;
mod chat_editors;
mod component;
mod context;
mod docking;
mod document_profile;
mod document_tabs;
mod document_workflow;
mod file_context;
pub(super) mod host;
mod interaction;
mod layout;
mod model;
mod panels;
mod persistence;
pub use persistence::{DockLayoutPreparation, DockRestorePolicy};
mod picker;
mod presentation;
mod project_browser;
mod prompt_dialog;
mod prompt_workflow;
mod resource_documents;
mod shell;
mod state;
mod state_access;
mod terminal;
mod text_documents;
pub use text_documents::{
    EditorSavedTextCloseQualification, EditorTextCloseRequest, EditorTextSurface, EmbeddedTextEdit,
    EmbeddedTextSelection,
};
mod theme;
mod viewports;
mod workspace;
mod workspace_sessions;
pub use project_browser::{EditorProjectDirectoryPage, EditorProjectEntry};
pub use workspace_sessions::EditorWorkspaceSessionTab;

use self::shell::WorkbenchMode;
pub use host::{
    EDITOR_ASSET_DROP_ACTION, EditorAiActivity, EditorAiConversationSummary, EditorAiMessage,
    EditorAiModel, EditorAiPhase, EditorAiProposal, EditorAiRole, EditorAiSuggestion,
    EditorAiSuggestionKind, EditorAiToolActivity, EditorAiToolState, EditorAsset,
    EditorAssetDropRequest, EditorAssetKind, EditorAssetModel, EditorAssetStatus,
    EditorCatalogItem, EditorCommandShortcut, EditorComponentCatalog, EditorConsoleEntry,
    EditorConsoleEntryKind, EditorConsoleLevel, EditorContextArea, EditorContextMenuFactory,
    EditorHierarchyPatch, EditorHostPanelItem, EditorHostPanelModel, EditorInspectorDocumentsPatch,
    EditorInspectorUpdate, EditorMenuFactory, EditorMenuItemState, EditorObjectCatalog,
    EditorPanelDescriptor, EditorRuntimeState, EditorSceneDocument, EditorSceneDocumentModel,
    EditorSceneModel, EditorScenePatch, EditorScenePresentationProfile, EditorSceneRevisions,
    EditorSelectionPatch, EditorSettingField, EditorSettingKind, EditorSettingValue,
    EditorSettingsModel, EditorSettingsSection, EditorStatusPresentationProfile,
    EditorToolbarGroupResolver, EditorToolbarIconResolver, EditorWorkbenchBootstrapProfile,
    EditorWorkbenchCommand, EditorWorkbenchCommandOrigin, EditorWorkbenchCommandScope,
    EditorWorkbenchDockLabels, EditorWorkbenchInteractionProfile, EditorWorkbenchLayoutProfile,
    EditorWorkbenchProfile, ViewportChromeAction, ViewportChromeAxis, ViewportChromeLegend,
    ViewportChromeModel, ViewportChromeSelection,
};
pub use model::{
    EditorEntity, SceneEditCapability, SceneEditModeDescriptor, SceneEditModeId,
    SceneEditToolDescriptor, SceneToolMode, SceneViewMode, ToolbarButtonSpec,
};
pub use theme::{editor_dark_theme, editor_light_theme, editor_theme};

const MENU_BAR_HEIGHT: f32 = 30.0;
const TOOLBAR_HEIGHT: f32 = 44.0;
const STATUS_BAR_HEIGHT: f32 = 24.0;
const MIN_WORKBENCH_HEIGHT: f32 = 520.0;
const DOCK_TAB_BAR_HEIGHT: f32 = crate::core::dock::DOCK_TAB_BAR_HEIGHT;
const DOCK_CONTENT_INSET: f32 = 4.0;

mod shell_state;
pub use shell_state::EditorWorkbench;

#[cfg(test)]
mod advanced_tests;
#[cfg(test)]
mod console_tests;
#[cfg(test)]
mod tests;
