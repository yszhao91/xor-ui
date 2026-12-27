// data-display/mod.rs
// Data Display 模块 - 数据展示组件

#[cfg(feature = "experimental-api")]
pub mod avatar;
#[cfg(feature = "experimental-api")]
pub mod calendar;
#[cfg(feature = "experimental-api")]
pub mod card;
#[cfg(feature = "experimental-api")]
pub mod carousel;
#[cfg(feature = "experimental-api")]
pub mod collapse;
mod collection_navigation;
pub(crate) mod collection_scroll;
#[cfg(feature = "experimental-api")]
pub mod comment;
#[cfg(feature = "experimental-api")]
pub mod descriptions;
pub mod list;
mod markdown;
pub use markdown::{
    MarkdownCache, MarkdownCopyTarget, MarkdownLayout, MarkdownSelection, MarkdownStats,
    MarkdownStyle,
};
pub mod popover;
#[cfg(feature = "experimental-api")]
pub mod statistic;
pub mod table;
pub mod tag;
#[cfg(feature = "experimental-api")]
pub mod timeline;
pub mod tree;
#[cfg(feature = "experimental-api")]
pub mod watermark;

#[cfg(feature = "experimental-api")]
pub use avatar::{Avatar, AvatarConfig, AvatarGroup, AvatarShape, AvatarSize};
#[cfg(feature = "experimental-api")]
pub use calendar::{Calendar, CalendarConfig, CalendarDate, CalendarMode};
#[cfg(feature = "experimental-api")]
pub use card::{Card, CardActions, CardConfig, CardGrid, CardMeta, CardSize, CardTabList};
#[cfg(feature = "experimental-api")]
pub use carousel::{Carousel, CarouselAction, CarouselConfig, CarouselEffect, CarouselSlide};
#[cfg(feature = "experimental-api")]
pub use collapse::{Collapse, CollapseConfig, CollapsePanel};
#[cfg(feature = "experimental-api")]
pub use comment::{Comment, CommentAction, CommentActions, CommentConfig, CommentContent};
#[cfg(feature = "experimental-api")]
pub use descriptions::{DescriptionItem, Descriptions, DescriptionsConfig, DescriptionsItem};
pub use list::{List, ListConfig, ListGrid, ListItem, ListItemMeta, ListPagination};
pub use popover::{
    Popconfirm, PopconfirmAction, PopconfirmPlacement, Popover, PopoverConfig, PopoverPlacement,
    PopoverTrigger,
};
#[cfg(feature = "experimental-api")]
pub use statistic::{Statistic, StatisticConfig, StatisticCountdown};
pub use table::{
    Column, ColumnGroup, ColumnType, Table, TableCell, TableColumn, TableConfig, TableExpandable,
    TableFilter, TablePagination, TableRow, TableSelection, TableSortOrder, TableSorter,
};
pub use tag::{CheckableTag, Tag, TagClosable, TagColor, TagConfig, TagStyle};
#[cfg(feature = "experimental-api")]
pub use timeline::{Timeline, TimelineConfig, TimelineItem, TimelineMode, TimelinePending};
pub use tree::{DirectoryTree, Tree, TreeConfig, TreeModel, TreeNode, TreeNodeDraggable, TreeView};
#[cfg(feature = "experimental-api")]
pub use watermark::{Watermark, WatermarkConfig};

#[cfg(test)]
mod scroll_tests;
