// core/mod.rs
// Core 模块 - UI 系统的核心基础设施

pub mod color_type; // 颜色类型系统
pub mod component; // 组件基础系统
pub mod debug;
pub mod dock;
mod focus; // 焦点管理系统
pub mod font;
pub mod i18n;
pub mod icon;
pub mod icon_position; // 图标位置
pub mod interaction;
pub mod layout_props; // 布局属性系统
mod overlay_window;
pub mod renderer;
pub mod runtime;
pub mod semantic_type; // 语义化类型系统
pub mod style_props;
pub mod text_fit;
mod texture_upload;
pub mod theme; // 布局调试系统
pub mod transform; // 层级变换系统
#[cfg(feature = "wgpu-backend")]
pub mod wgpu_backend;
mod winit_host;

// 重新导出常用类型
pub use theme::{
    BorderRadius, BoxShadow, Color, ColorPalette, CornerRadius, Cursor, FillType, FontConfig,
    FontFamily, FontSize, FontWeight, Gradient, MotionConfig, ShadowConfig, Size, Spacing,
    Splitter, SplitterState, TextAlign, TextBaseline, TextStyle, Theme, ThemePreset, ThemeType,
    Variant, ZIndex, current_theme, reset_theme, set_theme,
};

pub use color_type::{ComponentColor, PresetColor, SemanticColor};

pub use semantic_type::SemanticType;
pub use style_props::{
    BorderLineStyle, BorderStyleProps, BoxSizing, CssFontFamily, Display, EdgeInsets, Overflow,
    StyleProps, TextDecoration, TextStyleProps, TextTransform, Visibility,
};

pub use icon_position::IconPosition;

pub use overlay_window::{OverlayWindowController, OverlayWindowEvent};
pub use renderer::{
    IconHandle, ImageHandle, Point, Rect, RenderLayer, ShapeRenderer, UIRenderContext,
};

pub use debug::{DebugInfo, disable_debug_mode, enable_debug_mode, is_debug_mode};

pub use font::{FontError, FontSystem, GlyphMetrics, ShapedGlyph, ShapedText};

#[cfg(feature = "wgpu-backend")]
pub use wgpu_backend::{
    FrameStatus, WgpuBackend, WgpuDeviceRecoveryError, WgpuDeviceRecoveryState, WgpuExternalFrameError,
    WgpuFrameTarget, WgpuInitError, WgpuRenderError,
};

pub use transform::{Transform2D, TransformStack};

pub use icon::{
    IconData, IconType, SemanticIcon, antd_icons, builtin_icon_names, file_icon_key,
    icon_key_exists, missing_file_theme_icons, missing_semantic_icons, semantic_icon_manifest,
};

pub use i18n::{I18n, Language, current_language, set_language, t};

pub use interaction::{
    BlurEvent,
    ClipboardEvent,
    FocusEvent,
    ImeEvent, // 导出IME事件
    InteractionState,
    KeyCode,
    KeyboardEvent,
    KeyboardEventType,
    ModifierKey,
    PointerButton,
    PointerEvent,
    PointerModifiers,
    PointerPhase,
    TextEvent,
    Touch,
    TouchEvent,
    TouchEventType,
    UiEvent,
    WheelEvent,
    WheelType,
    WindowEvent,
};

pub use runtime::{
    ApplicationAction, ClipboardCommand, CursorIcon, EventCtx, ImeCandidateArea, OverlayController,
    OverlayId, OverlaySpec, OverlayTransition, RuntimeOutcome, UiRuntime, WinitEventAdapter,
};
pub use winit_host::WinitRuntimeHost;

pub use component::{
    Component, ComponentContainer, ComponentTransform, EventPropagation, FocusRegistration,
    clear_component_hover_subtree,
};

pub use layout_props::{FlexAlign, LayoutProps};

pub use focus::ComponentId;
pub(crate) mod editing;
pub use editing::{EditCommand, TextEditState};

pub use dock::{
    DockContainerIntent, DockContainerMetadata, DockDetachRequest, DockDirection, DockDragEvent,
    DockEmptyBehavior, DockHeaderAction, DockLayout, DockNode, DockPanelRef, DockPanelRenderer,
    DockTabPresentation, DockZone, PanelTab as DockPanelTab, SplitDirection,
};

// 注意：Component trait 的完整定义在 component.rs 模块中
// 这里不再重复定义，避免混淆
