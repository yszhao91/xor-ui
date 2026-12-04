// general/mod.rs
// General 模块 - 基础组件

#[cfg(feature = "experimental-api")]
pub mod action_segment_group;
pub(crate) mod asset_directory;
pub mod asset_field;
pub mod asset_preview;
pub use asset_preview::AssetPreviewView;
pub mod asset_picker;
pub mod assetitem;
pub use asset_field::{AssetField, AssetFieldAction};
pub mod button;
pub mod buttongroup;
pub mod canvas;
pub mod command_shelf;
pub use command_shelf::{CommandShelf, ToolGroupInfo, ToolGroupStyleChange};
pub mod context_menu;
pub mod icons; // Lucide Icons (245 个图标)
pub mod property_grid;
pub mod status_bar;
pub mod styled;
pub mod terminal;
pub mod toolbar;
pub use terminal::{TerminalHandle, TerminalRequest, TerminalView};
pub mod typography;

pub use button::{
    Button, ButtonConfig, ButtonShape, ButtonState, ButtonStyle, ButtonType, ButtonVariant,
};

pub use buttongroup::{ButtonGroup, ButtonGroupConfig, ButtonGroupMode};

#[cfg(feature = "experimental-api")]
pub use action_segment_group::{ActionSegment, ActionSegmentGroup};
pub use context_menu::{ContextMenu, ContextMenuConfig, ContextMenuItem};
pub use property_grid::{
    AssetReference, PropertyEditError, PropertyEditorKind, PropertyGrid, PropertyGridAction,
    PropertyGridConfig, PropertyGridGroup, PropertyGridItem, PropertyGridSection,
    PropertyGridValue,
};
pub use status_bar::{
    StatusBar, StatusBarConfig, StatusBarItem, StatusBarItemPlacement, StatusBarItemTone,
};
pub use styled::{StyledIcon, StyledSurface, StyledText};
pub use toolbar::{
    Toolbar, ToolbarActionRole, ToolbarActionSemantics, ToolbarAppearance, ToolbarConfig,
    ToolbarGroupFallback, ToolbarGroupPresentation, ToolbarGroupStyle, ToolbarItem,
    ToolbarItemKind, ToolbarItemPlacement,
};

// Lucide Icons
pub use icons::Icon;

// Asset Picker
pub use asset_picker::{AssetPicker, AssetPickerEntry, AssetPickerResult};
pub use assetitem::{AssetItem, AssetItemView, AssetItemViewConfig, AssetPreview, AssetType};

// Typography
pub use typography::{Link, Paragraph, Text, Title, TitleLevel, TypographyType};

// Canvas
pub use canvas::{
    Canvas, Canvas2DContext, Canvas2DStats, CanvasColorStop, CanvasConfig, CanvasDrawFn,
    CanvasEventFn, CanvasFillRule, CanvasGradient, CanvasInteractionEvent, CanvasInteractionFn,
    CanvasLineCap, CanvasLineJoin, CanvasPaint, CanvasPath, CanvasPathQueryError,
    CanvasPointerEvent, CanvasPointerPhase, CanvasRenderProfile, CanvasRenderRequest,
    CanvasSelectionMarqueeMode, CanvasSubpath, CanvasViewport, CanvasViewportFn, GameHudModel,
};
