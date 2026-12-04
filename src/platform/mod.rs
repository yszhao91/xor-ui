//! 面向桌面工具、游戏 UI 与专业工作台的通用平台能力。
//!
//! 本模块只描述 UI 机制与组件能力，不持有场景、CAD、资产或装配等应用语义。

mod registry;
mod startup_splash;
mod window_chrome;
pub use window_chrome::{WindowChrome, WindowChromeAction, WinitWindowChromeHost};

pub use startup_splash::{
    StartupProgress, StartupSplash, StartupSplashError, StartupSplashOptions,
};

pub use registry::{
    ComponentCapability, ComponentCategory, ComponentDescriptor, ComponentRegistry,
    ComponentRegistryError, ComponentRole, ComponentStability, builtin_component_descriptors,
};
