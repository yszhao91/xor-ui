// layout/mod.rs
// Layout 模块 - 布局组件

pub mod affix;
#[cfg(feature = "experimental-api")]
pub mod anchor;
pub mod container;
pub mod dimension; // 响应式尺寸系统
pub mod divider;
pub mod flexbox; // 新的 FlexBox 布局系统
pub mod grid;
#[cfg(feature = "experimental-api")]
pub mod overflow; // 溢出处理
#[cfg(test)]
mod overflow_tests;
pub mod position; // 定位系统
pub mod regions;
pub(crate) mod scrollbar;
pub mod scrollview;
pub mod space;
mod vertical_overflow;

pub use affix::{Affix, AffixConfig};
#[cfg(feature = "experimental-api")]
pub use anchor::{Anchor, AnchorConfig, AnchorLink};
pub use container::{Alignment, Border, Container, LayoutDirection, Padding};
pub use dimension::Dimension;
pub use divider::{Divider, DividerConfig, DividerDirection, DividerOrientation, DividerType};
pub use flexbox::{
    AlignContent, AlignItems, FlexBox, FlexDirection, FlexWrap, HBox, JustifyContent, VBox,
};
pub use grid::{Grid, GridAlign, GridItem, GridJustify};
#[cfg(feature = "experimental-api")]
pub use overflow::{Axis, Overflow, OverflowConfig};
pub use position::{Position, PositionConfig, PositionOffset};
pub use regions::{
    Content, ContentConfig, ContentStyle, Footer, FooterConfig, FooterStyle, Header, HeaderConfig,
    HeaderStyle, Layout, LayoutConfig, LayoutMode, LayoutSide, LayoutStyle, LayoutTheme, Sider,
    SiderConfig, SiderStyle, WindowDragEvent,
};
pub use scrollview::{ScrollBarConfig, ScrollDirection, ScrollView, ScrollViewConfig};
pub use space::{Space, SpaceAlign, SpaceCompact, SpaceConfig, SpaceDirection};
