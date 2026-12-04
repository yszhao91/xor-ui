// navigation/mod.rs
// Navigation 模块 - 导航组件

#[cfg(feature = "experimental-api")]
pub mod breadcrumb;
pub mod command_palette;
pub mod dropdown;
pub mod menu;
mod menu_hierarchy;
pub mod navigation_rail;
#[cfg(feature = "experimental-api")]
pub mod pagination;
#[cfg(feature = "experimental-api")]
pub mod steps;
pub mod tabs;
pub use navigation_rail::NavigationRail;

#[cfg(feature = "experimental-api")]
pub use breadcrumb::{
    Breadcrumb, BreadcrumbConfig, BreadcrumbItem, BreadcrumbRouter, BreadcrumbSeparator,
};
pub use command_palette::{CommandPalette, CommandPaletteConfig, CommandPaletteItem};
pub use dropdown::{Dropdown, DropdownConfig, DropdownItem, DropdownPlacement, DropdownTrigger};
pub use menu::{Menu, MenuConfig, MenuItem, MenuItemGroup, MenuMode, MenuTheme, SubMenu};
#[cfg(feature = "experimental-api")]
pub use pagination::{Pagination, PaginationConfig, ShowSizeChanger, ShowTotal};
#[cfg(feature = "experimental-api")]
pub use steps::{
    LabelPlacement, Step, StepStatus, Steps, StepsConfig, StepsDirection, StepsStatus,
};
pub use tabs::{
    AnimatedConfig, EditAction, IndicatorAlign, IndicatorConfig, IndicatorSize, MoreProps,
    MoreTrigger, Tab, TabAnimation, TabBarExtraContent, TabBarStyle, TabEvent, TabPlacement,
    TabScrollDirection, TabType, Tabs, TabsConfig, TabsTheme,
};
