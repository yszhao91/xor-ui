//! 原公开构造、查询和模型赋值接口；不另存编辑状态。
use super::*;

impl PropertyGrid {
    pub fn new(sections: Vec<PropertyGridSection>) -> Self {
        Self::with_config(sections, PropertyGridConfig::default())
    }

    pub fn with_config(sections: Vec<PropertyGridSection>, config: PropertyGridConfig) -> Self {
        let height = Self::measure_height(&sections, &config).max(1.0);
        Self {
            id: ComponentId::new_v4(),
            config,
            sections,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (320.0, height),
            query: String::new(),
            settings: None,
            scroll_offset: 0.0,
            scrollbar_drag: None,
            group_expansion: Default::default(),
            asset_previews: Default::default(),
            hovered_target: None,
            active_target: None,
            changed_key: None,
            action: None,
            edit: None,
            select_edit: None,
            color_edit: None,
            popup_viewport: None,
            drag: None,
            pressed_target: None,
            last_error: None,
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(1.0), height.max(1.0));
        self
    }

    pub fn hovered_key(&self) -> Option<&str> {
        self.item_key_for_target(self.hovered_target?)
    }

    /// 返回当前是否处于单元格内联编辑状态（搜索/输入路径正在接管键盘输入）。
    pub(crate) fn is_editing_text_field(&self) -> bool {
        self.edit.is_some()
    }

    pub(super) fn passive_value_mask(&self, target: PropertyGridTarget) -> PassiveValueMask {
        if self
            .color_edit
            .as_ref()
            .is_some_and(|e| target == PropertyGridTarget::Item(e.section, e.item))
        {
            return PassiveValueMask::EntireField;
        }
        if self.select_edit.as_ref().is_some_and(|edit| {
            target == PropertyGridTarget::Item(edit.section_index, edit.item_index)
        }) {
            return PassiveValueMask::EntireField;
        }
        let Some(edit) = self.edit.as_ref() else {
            return PassiveValueMask::None;
        };
        if target != PropertyGridTarget::Item(edit.section_index, edit.item_index) {
            return PassiveValueMask::None;
        }
        edit.vector_axis
            .map(PassiveValueMask::VectorAxis)
            .unwrap_or(PassiveValueMask::EntireField)
    }

    pub fn active_key(&self) -> Option<&str> {
        self.key_for_target(self.active_target?)
    }

    /// 返回指定属性编辑字段在 PropertyGrid 局部坐标系中的矩形。
    ///
    /// 宿主、自动化与可访问性层应通过该稳定语义接口定位字段，避免依赖
    /// 行高、分组标题和滚动偏移等内部布局常量。
    pub fn property_field_rect(&self, property_key: &str) -> Option<Rect> {
        self.rows().into_iter().find_map(|row| {
            (self.item_key_for_target(row.target) == Some(property_key))
                .then_some(row.field_rect.unwrap_or(row.rect))
        })
    }

    /// 由宿主请求指定属性进入与指针双击相同的内联编辑流程。
    pub fn begin_edit_by_key(
        &mut self,
        property_key: &str,
        ctx: &mut crate::core::EventCtx,
    ) -> bool {
        let Some(row) = self
            .rows()
            .into_iter()
            .find(|row| self.item_key_for_target(row.target) == Some(property_key))
        else {
            return false;
        };
        let field = row.field_rect.unwrap_or(row.rect);
        let activation_point = match row.target {
            PropertyGridTarget::Item(section_index, item_index) => self
                .sections
                .get(section_index)
                .and_then(|section| section.items.get(item_index))
                .and_then(|item| match &item.value {
                    PropertyGridValue::Vector(values) => {
                        vector_axis_rects(value_rect(field, item), values.len())
                            .into_iter()
                            .next()
                    }
                    _ => None,
                })
                .map(|axis| Point::new(axis.x + axis.width / 2.0, axis.y + axis.height / 2.0))
                .unwrap_or_else(|| Point::new(field.x + 4.0, field.y + 4.0)),
            PropertyGridTarget::Section(_) | PropertyGridTarget::Group(_, _) => {
                Point::new(field.x + 4.0, field.y + 4.0)
            }
        };
        let started = self.activate_row(row, activation_point, ctx) == EventPropagation::Stop;
        if started && let Some(edit) = self.edit.as_mut() {
            // 程序化编辑通常来自尺寸标注或画布标注双击。首个文本输入应替换
            // 当前值，而不是静默追加到旧值末尾；指针直接编辑仍保留精确光标语义。
            edit.input.select_all();
        }
        started
    }

    pub fn changed_key(&self) -> Option<&str> {
        self.changed_key.as_deref()
    }

    pub fn take_changed_key(&mut self) -> Option<String> {
        self.changed_key.take()
    }

    pub fn take_action(&mut self) -> Option<PropertyGridAction> {
        self.action.take()
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.scroll_offset = 0.0;
        self.clamp_scroll();
    }

    pub fn scroll_offset(&self) -> f32 {
        self.scroll_offset
    }

    pub fn set_scroll_offset(&mut self, scroll_offset: f32) {
        self.scroll_offset = scroll_offset.max(0.0);
        self.clamp_scroll();
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn section_mut(&mut self, key: &str) -> Option<&mut PropertyGridSection> {
        self.sections.iter_mut().find(|section| section.key == key)
    }

    pub fn item_mut(&mut self, key: &str) -> Option<&mut PropertyGridItem> {
        self.sections
            .iter_mut()
            .flat_map(|section| section.items.iter_mut())
            .find(|item| item.key == key)
    }

    pub fn value(&self, key: &str) -> Option<&PropertyGridValue> {
        self.sections
            .iter()
            .flat_map(|section| section.items.iter())
            .find(|item| item.key == key)
            .map(|item| &item.value)
    }

    pub fn value_in_section(
        &self,
        section_key: &str,
        property_key: &str,
    ) -> Option<&PropertyGridValue> {
        self.sections
            .iter()
            .find(|section| section.key == section_key)
            .and_then(|section| section.items.iter().find(|item| item.key == property_key))
            .map(|item| &item.value)
    }

    pub fn set_value(&mut self, key: &str, value: PropertyGridValue) -> bool {
        let Some(item) = self.item_mut(key) else {
            return false;
        };
        item.value = value;
        self.changed_key = Some(key.to_string());
        true
    }

    pub fn set_value_in_section(
        &mut self,
        section_key: &str,
        property_key: &str,
        value: PropertyGridValue,
    ) -> bool {
        let Some(item) = self
            .sections
            .iter_mut()
            .find(|section| section.key == section_key)
            .and_then(|section| {
                section
                    .items
                    .iter_mut()
                    .find(|item| item.key == property_key)
            })
        else {
            return false;
        };
        if item.value == value {
            return false;
        }
        item.value = value;
        self.changed_key = Some(property_key.to_string());
        true
    }

    pub fn set_section_expanded(&mut self, key: &str, expanded: bool) -> bool {
        let Some(section) = self.section_mut(key) else {
            return false;
        };
        if !section.collapsible {
            return false;
        }
        section.expanded = expanded;
        self.clamp_scroll();
        true
    }

    pub fn is_section_expanded(&self, key: &str) -> Option<bool> {
        self.sections
            .iter()
            .find(|section| section.key == key)
            .map(|section| section.expanded)
    }
}
