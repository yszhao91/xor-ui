//! Xor UI is a native Rust UI toolkit for games and desktop applications.
//!
//! The crate root and [`prelude`] contain the supported 0.2 API. Broader
//! module paths are compatibility and experimental surfaces; they may change
//! without migration support during the 0.x series.
// 工作台、Canvas与Renderer共用Arc身份；Web运行时留在页面，不宣称原生线程能力。
#![cfg_attr(
    target_arch = "wasm32",
    allow(
        clippy::arc_with_non_send_sync,
        reason = "保留共用GPU/Canvas身份接口，不把Web运行时标成Send/Sync"
    )
)]

extern crate self as xor_ui;

#[cfg(feature = "experimental-api")]
pub mod core;
#[cfg(not(feature = "experimental-api"))]
mod core;
#[path = "data-display/mod.rs"]
#[cfg(feature = "experimental-api")]
pub mod data_display;
#[path = "data-display/mod.rs"]
#[cfg(not(feature = "experimental-api"))]
mod data_display;
#[path = "data-entry/mod.rs"]
#[cfg(feature = "experimental-api")]
pub mod data_entry;
#[path = "data-entry/mod.rs"]
#[cfg(not(feature = "experimental-api"))]
mod data_entry;
pub mod editor;
#[cfg(feature = "experimental-api")]
pub mod feedback;
#[cfg(not(feature = "experimental-api"))]
mod feedback;
#[cfg(feature = "experimental-api")]
pub mod general;
#[cfg(not(feature = "experimental-api"))]
mod general;
#[cfg(feature = "experimental-api")]
pub mod layout;
#[cfg(not(feature = "experimental-api"))]
mod layout;
#[cfg(feature = "experimental-api")]
pub mod navigation;
#[cfg(not(feature = "experimental-api"))]
mod navigation;

pub mod platform;

#[cfg(feature = "wgpu-backend")]
mod shaders;

mod api;
pub use api::*;

/// Commonly used supported Xor UI types.
pub mod prelude {
    pub use crate::{
        Button, Canvas, Canvas2DContext, CanvasPaint, Checkbox, Component, ComponentContainer,
        Drawer, Dropdown, EditorInspector, EditorWorkbench, EventCtx, EventPropagation, FlexBox,
        HBox, Input, InspectorDocument, InspectorSession, LayoutContainer, LayoutProps, List, Menu,
        Modal, Point, Popover, PropertyGrid, Radio, Rect, RuntimeOutcome, ScrollView, Select,
        Slider, Switch, Table, Tabs, Theme, Tooltip, Tree, UIRenderContext, UiEvent, UiRuntime,
        VBox,
    };
}
