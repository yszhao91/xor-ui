//! 唯一PropertyGrid的模块装配与原公开类型导出。
use crate::core::component::{Component, ComponentTransform, EventPropagation, FocusRegistration};
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::StyleProps;
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::{
    ComponentId, CursorIcon, KeyCode, Point, PointerPhase, Rect, SemanticIcon, UIRenderContext,
    UiEvent,
};
use crate::data_entry::{Input, InputConfig, Select, SelectConfig, SelectOption};
use crate::general::{StyledIcon, StyledSurface, StyledText};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

mod action;
#[cfg(test)]
mod action_tests;
mod activation;
mod color;
mod component;
mod drag;
#[cfg(test)]
mod edit_command_tests;
mod editing;
mod first_pointer;
#[cfg(test)]
mod first_pointer_tests;
#[cfg(test)]
mod group_tests;
mod groups;
mod interaction;
mod items;
mod layout;
mod model;
#[cfg(test)]
mod numeric_contract_tests;
mod parse;
mod previews;
#[cfg(test)]
mod programmatic_edit_tests;
mod render_rows;
mod render_sections;
mod render_values;
mod rendering;
mod responsive;
#[cfg(test)]
mod responsive_tests;
mod scrollbar;
#[cfg(test)]
mod scrollbar_tests;
mod selection;
#[cfg(test)]
mod selection_tests;
mod settings;
mod state;
#[cfg(test)]
pub(crate) mod test_geometry;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_bounds_tests;
#[cfg(test)]
mod text_edit_contract_tests;
#[cfg(test)]
mod text_selection_tests;
mod value;
#[cfg(test)]
mod wheel_tests;

use action::{action_trigger_value, render_action_button};
pub use groups::PropertyGridGroup;
pub use items::{PropertyGridConfig, PropertyGridItem, PropertyGridSection};
use parse::{editor_kind_for_value, format_number, parse_numbers};
use render_rows::render_property_row;
use render_sections::{render_action_icon, render_section_header, section_action_rects};
use render_values::{render_asset_value, render_text_value, render_vector_value};
use responsive::{axis_text_rects, content_rect, item_rects, value_rect, vector_axis_rects};
use state::{
    PassiveValueMask, PropertyGridDrag, PropertyGridEdit, PropertyGridRow, PropertyGridTarget,
    PropertyRowRenderState,
};
pub use state::{PropertyGrid, PropertyGridAction};
pub use value::{AssetReference, PropertyEditError, PropertyEditorKind, PropertyGridValue};
