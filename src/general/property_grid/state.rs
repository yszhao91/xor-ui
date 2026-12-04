//! 唯一PropertyGrid状态及原交互动作；本域实现共用同一状态。
use super::*;

#[derive(Debug, Clone)]
pub struct PropertyGrid {
    pub(super) id: ComponentId,
    pub config: PropertyGridConfig,
    pub sections: Vec<PropertyGridSection>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub(super) query: String,
    pub(crate) settings: Option<super::settings::SettingsPresentation>,
    pub(super) scroll_offset: f32,
    /// 仅保存按下原点，位置始终由原scroll_offset及同一几何推导。
    pub(super) scrollbar_drag: Option<(f32, f32)>,
    pub(super) group_expansion: std::collections::HashMap<(String, String), bool>,
    /// 宿主资产快照的只读展示索引；不进入属性值、序列化或作者历史。
    pub(super) asset_previews:
        std::sync::Arc<std::collections::HashMap<String, crate::AssetPreview>>,
    /// 悬停和激活必须绑定 section + row，属性名只要求在组件内部唯一。
    pub(super) hovered_target: Option<PropertyGridTarget>,
    pub(super) active_target: Option<PropertyGridTarget>,
    pub(super) changed_key: Option<String>,
    pub(super) action: Option<PropertyGridAction>,
    pub(super) edit: Option<PropertyGridEdit>,
    pub(super) select_edit: Option<PropertyGridSelectEdit>,
    pub(super) color_edit: Option<super::color::PropertyGridColorEdit>,
    pub(super) popup_viewport: Option<(f32, f32)>,
    pub(super) drag: Option<PropertyGridDrag>,
    pub(super) pressed_target: Option<PropertyGridTarget>,
    pub(super) last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PropertyGridAction {
    ValueChanged {
        section_key: String,
        property_key: String,
        value: PropertyGridValue,
    },
    ValuePreviewed {
        section_key: String,
        property_key: String,
        value: PropertyGridValue,
    },
    ValueDragCommitted {
        section_key: String,
        property_key: String,
        value: PropertyGridValue,
    },
    ValueDragCancelled {
        section_key: String,
        property_key: String,
    },
    AssetPickerRequested {
        section_key: String,
        property_key: String,
        current: AssetReference,
        anchor: Rect,
    },
    AssetLocateRequested {
        reference: AssetReference,
    },
    PropertyReset {
        section_key: String,
        property_key: String,
        value: PropertyGridValue,
    },
    SectionToggled {
        section_key: String,
        expanded: bool,
    },
    SectionMoveRequested {
        section_key: String,
        offset: isize,
    },
    SectionRemoveRequested {
        section_key: String,
    },
}

#[derive(Debug, Clone)]
pub(super) struct PropertyGridEdit {
    pub(super) section_index: usize,
    pub(super) item_index: usize,
    pub(super) vector_axis: Option<usize>,
    pub(super) input: Input,
}

/// 选择字段沿用共用 Select 的选项、键盘与弹层状态；此处只绑定原属性身份。
#[derive(Debug, Clone)]
pub(super) struct PropertyGridSelectEdit {
    pub(super) section_index: usize,
    pub(super) item_index: usize,
    pub(super) select: Select,
}

#[derive(Debug, Clone)]
pub(super) struct PropertyGridDrag {
    pub(super) section_index: usize,
    pub(super) item_index: usize,
    pub(super) vector_axis: Option<usize>,
    pub(super) start_point: Point,
    pub(super) start_value: PropertyGridValue,
    pub(super) active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PropertyGridTarget {
    Group(usize, usize),
    Section(usize),
    Item(usize, usize),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct PropertyGridRow {
    pub(super) target: PropertyGridTarget,
    pub(super) rect: Rect,
    pub(super) label_rect: Option<Rect>,
    pub(super) field_rect: Option<Rect>,
}

/// 内联编辑器覆盖被动值的范围。
///
/// PropertyGrid 负责决定哪些静态内容应被隐藏，Input 只负责编辑自身内容；
/// 这样不会把正确性绑定到具体输入组件的背景透明度或绘制实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PassiveValueMask {
    None,
    EntireField,
    VectorAxis(usize),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct PropertyRowRenderState {
    pub(super) hovered: bool,
    pub(super) active: bool,
    pub(super) pressed: bool,
    pub(super) passive_value_mask: PassiveValueMask,
}
