//! xor-ui 稳定公共 API 的集中导出。
//!
//! crate 根只负责模块声明与轻量装配，公共契约集中在本文件。

// Stable general components.
pub use crate::general::{
    AssetField, AssetFieldAction, AssetItem, AssetItemView, AssetItemViewConfig, AssetPicker,
    AssetPickerEntry, AssetPickerResult, AssetPreview, AssetPreviewView, AssetReference, AssetType,
    Button, ButtonConfig, ButtonGroup, ButtonGroupConfig, ButtonGroupMode, ButtonShape,
    ButtonState, ButtonStyle, ButtonType, ButtonVariant, Canvas, Canvas2DContext, Canvas2DStats,
    CanvasColorStop, CanvasConfig, CanvasDrawFn, CanvasEventFn, CanvasFillRule, CanvasGradient,
    CanvasInteractionEvent, CanvasInteractionFn, CanvasLineCap, CanvasLineJoin, CanvasPaint,
    CanvasPath, CanvasPathQueryError, CanvasPointerEvent, CanvasPointerPhase, CanvasRenderProfile,
    CanvasRenderRequest, CanvasSelectionMarqueeMode, CanvasSubpath, CanvasViewport,
    CanvasViewportFn, CommandShelf, ContextMenu, ContextMenuConfig, ContextMenuItem, GameHudModel,
    Icon, Link, Paragraph, PropertyEditError, PropertyEditorKind, PropertyGrid, PropertyGridAction,
    PropertyGridConfig, PropertyGridGroup, PropertyGridItem, PropertyGridSection,
    PropertyGridValue, StatusBar, StatusBarConfig, StatusBarItem, StatusBarItemPlacement,
    StatusBarItemTone, TerminalHandle, TerminalRequest, TerminalView, Text as TypographyText,
    Title, TitleLevel, ToolGroupInfo, ToolGroupStyleChange, Toolbar, ToolbarActionRole,
    ToolbarActionSemantics, ToolbarAppearance, ToolbarConfig, ToolbarGroupFallback,
    ToolbarGroupPresentation, ToolbarGroupStyle, ToolbarItem, ToolbarItemKind,
    ToolbarItemPlacement, TypographyType,
};

// Stable layout components.
pub use crate::layout::{
    Affix, AffixConfig, AlignContent, AlignItems, Alignment, Border, Container as LayoutContainer,
    Content, ContentConfig, ContentStyle, Dimension, Divider, DividerConfig, DividerDirection,
    DividerOrientation, DividerType, FlexBox, FlexDirection, FlexWrap, Footer, FooterConfig,
    FooterStyle, Grid, GridAlign, GridItem, GridJustify, HBox, Header, HeaderConfig, HeaderStyle,
    JustifyContent, Layout, LayoutConfig, LayoutDirection, LayoutMode, LayoutSide, LayoutStyle,
    LayoutTheme, Padding, Position, PositionConfig, PositionOffset, ScrollBarConfig,
    ScrollDirection, ScrollView, ScrollViewConfig, Sider, SiderConfig, SiderStyle, Space,
    SpaceAlign, SpaceCompact, SpaceConfig, SpaceDirection, VBox, WindowDragEvent,
};

// Stable navigation components.
pub use crate::navigation::{
    AnimatedConfig, CommandPalette, CommandPaletteConfig, CommandPaletteItem, Dropdown,
    DropdownConfig, DropdownItem, DropdownPlacement, DropdownTrigger, EditAction, IndicatorAlign,
    IndicatorConfig, IndicatorSize, Menu, MenuConfig, MenuItem, MenuItemGroup, MenuMode, MenuTheme,
    MoreProps, MoreTrigger, NavigationRail, SubMenu, Tab, TabAnimation, TabBarExtraContent,
    TabBarStyle, TabEvent, TabPlacement, TabScrollDirection, TabType, Tabs, TabsConfig, TabsTheme,
};

// Stable data-entry components.
pub use crate::data_entry::{
    Checkbox, CheckboxConfig, CheckboxGroup, CheckboxGroupDirection, CheckboxOption, ColorPicker,
    ColorPickerConfig, ColorPickerResult, ImeState, Input, InputConfig, InputGroup, InputNumber,
    InputPassword, InputSearch, InputState, InputStatus, InputStyle, InputType, InputVariant,
    InputWithAddOns, Radio, RadioButton, RadioButtonStyle, RadioConfig, RadioGroup,
    RadioGroupDirection, RadioGroupOptionType, RadioOption, Select, SelectConfig, SelectMode,
    SelectOption, SelectType, Slider, SliderConfig, Switch, SwitchConfig,
};

// Stable data-display components.
pub use crate::core::font::FontTextStyle;
pub use crate::data_display::{
    CheckableTag, Column, ColumnGroup, ColumnType, DirectoryTree, List, ListConfig, ListGrid,
    ListItem, ListItemMeta, ListPagination, MarkdownCache, MarkdownCopyTarget, MarkdownLayout,
    MarkdownSelection, MarkdownStats, MarkdownStyle, Popconfirm, PopconfirmAction,
    PopconfirmPlacement, Popover, PopoverConfig, PopoverPlacement, PopoverTrigger, Table,
    TableCell, TableColumn, TableConfig, TableExpandable, TableFilter, TablePagination, TableRow,
    TableSelection, TableSortOrder, TableSorter, Tag, TagClosable, TagColor, TagConfig, TagStyle,
    Tree, TreeConfig, TreeModel, TreeNode, TreeNodeDraggable, TreeView,
};

// Stable feedback components.
pub use crate::feedback::{
    Alert, AlertConfig, AlertStyle, Drawer, DrawerAction, DrawerConfig, DrawerPlacement,
    FooterButton, Modal, ModalAction, ModalConfig, ModalFooter, ModalFuncProps, ModalType, Tooltip,
    TooltipConfig, TooltipPlacement, TooltipTrigger,
};

// 编辑器集成与状态合同沿私有叶统一导出。
mod editor;
pub use editor::*;

// Runtime, rendering, theming and component contracts.
pub use crate::core::{
    ApplicationAction, BlurEvent, BorderLineStyle, BorderRadius, BorderStyleProps, BoxShadow,
    BoxSizing, ClipboardCommand, Color, ColorPalette, Component, ComponentColor,
    ComponentContainer, ComponentId, ComponentTransform, CornerRadius, CssFontFamily, Cursor,
    CursorIcon, DebugInfo, Display, DockDetachRequest, DockDirection, DockDragEvent,
    DockHeaderAction, DockLayout, DockNode, DockPanelRenderer, DockPanelTab, DockTabPresentation,
    DockZone, EdgeInsets, EditCommand, EventCtx, EventPropagation, FillType, FlexAlign, FocusEvent,
    FocusRegistration, FontConfig, FontError, FontFamily, FontSize, FontSystem, FontWeight,
    GlyphMetrics, Gradient, I18n, IconData, IconHandle, IconPosition, IconType, ImageHandle,
    ImeCandidateArea, ImeEvent, InteractionState, KeyCode, KeyboardEvent, KeyboardEventType,
    Language, LayoutProps, ModifierKey, MotionConfig, Overflow, OverlayController, OverlayId,
    OverlaySpec, OverlayTransition, OverlayWindowController, OverlayWindowEvent, Point,
    PointerButton, PointerEvent, PointerModifiers, PointerPhase, PresetColor, Rect, RenderLayer,
    RuntimeOutcome, SemanticColor, SemanticIcon, SemanticType, ShadowConfig, ShapeRenderer,
    ShapedGlyph, ShapedText, Size, Spacing, SplitDirection, Splitter, SplitterState, StyleProps,
    TextAlign, TextBaseline, TextDecoration, TextEditState, TextEvent, TextStyle, TextStyleProps,
    TextTransform, Theme, ThemePreset, ThemeType, Touch, TouchEvent, TouchEventType, Transform2D,
    TransformStack, UIRenderContext, UiEvent, UiRuntime, Variant, Visibility, WheelEvent,
    WheelType, WindowEvent, WinitEventAdapter, WinitRuntimeHost, ZIndex, antd_icons,
    builtin_icon_names, current_language, current_theme, disable_debug_mode, enable_debug_mode,
    file_icon_key, icon_key_exists, is_debug_mode, missing_file_theme_icons,
    missing_semantic_icons, reset_theme, semantic_icon_manifest, set_language, set_theme, t,
};

#[cfg(feature = "wgpu-backend")]
pub use crate::core::{
    FrameStatus, WgpuBackend, WgpuDeviceRecoveryError, WgpuDeviceRecoveryState, WgpuExternalFrameError,
    WgpuFrameTarget, WgpuInitError, WgpuRenderError,
};

pub use crate::platform::{
    ComponentCapability, ComponentCategory, ComponentDescriptor, ComponentRegistry,
    ComponentRegistryError, ComponentRole, ComponentStability, builtin_component_descriptors,
};
pub use crate::platform::{
    StartupProgress, StartupSplash, StartupSplashError, StartupSplashOptions, WindowChrome,
    WindowChromeAction, WinitWindowChromeHost,
};

// Dock容器/恢复资格沿原公开API导出，不创建第二工作台。
pub use crate::core::{
    DockContainerIntent, DockContainerMetadata, DockEmptyBehavior, DockPanelRef,
};

// 显式诊断feature仅导出原回读适配；默认API与private core边界保持。
#[cfg(feature = "visual-test-support")]
#[doc(hidden)]
pub use crate::core::renderer::visual_test_support;
