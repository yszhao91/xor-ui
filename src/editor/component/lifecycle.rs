//! 迁出后补达原Inspector输入失焦，仍由原Grid与原InspectorSession提交事务。
use super::*;

impl EditorInspector {
    /// 作用域迁出时丢弃尚未提交的Grid/IME/action，不把旧编辑交给新宿主。
    pub(crate) fn discard_pending_author_input(&mut self) {
        self.session.cancel_continuous_edit();
        let transform = self.transform.clone();
        let layout_props = self.layout_props.clone();
        let size = self.size;
        let label = self.label_width;
        let previews = self.grid.asset_preview_snapshot();
        *self = Self::new(self.session.clone());
        self.transform = transform;
        self.layout_props = layout_props;
        self.set_size(size.0, size.1);
        if let Some(width) = label {
            self.set_label_width(width);
        }
        self.set_asset_previews(previews);
    }

    /// 同次调用读取原FocusManager投影与原Grid子树；不保存旧焦点或跨窗位置。
    pub(super) fn grid_owns_runtime_focus(&mut self, ctx: &EventCtx) -> bool {
        ctx.focused()
            .is_some_and(|target| contains_target(&mut self.grid, target))
    }

    /// 不重排几何、不生成输入副本；只接受原Runtime真实焦点转换的本次UUID。
    pub(crate) fn dispatch_runtime_input_lifecycle(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !ctx.is_runtime_focus_lifecycle(event) {
            return false;
        }
        let target = match event {
            UiEvent::Focus(value) => &value.target_id,
            UiEvent::Blur(value) => &value.target_id,
            _ => return false,
        };
        let Ok(target) = crate::ComponentId::parse_str(target) else {
            return false;
        };
        if !contains_target(self, target) {
            return false;
        }
        // Grid本身的数值/滚动捕获不能越窗延续；内联Input仍沿原Blur提交路径。
        if matches!(event, UiEvent::Blur(_))
            && self
                .grid
                .focus_registration()
                .is_some_and(|value| value.id == target)
        {
            Component::cancel_pointer_interaction(&mut self.grid, ctx);
        }
        Component::handle_event(self, ctx, event);
        true
    }
}

fn contains_target(component: &mut dyn Component, target: crate::ComponentId) -> bool {
    // 已禁用的原Input可能正在从FocusManager移除，不能仅依赖其当前注册资格。
    if component
        .as_any_mut()
        .downcast_mut::<Input>()
        .is_some_and(|input| input.id() == target)
        || component
            .focus_registration()
            .is_some_and(|value| value.id == target)
    {
        return true;
    }
    let mut found = false;
    component.visit_children_mut(&mut |child| {
        if !found {
            found = contains_target(child, target);
        }
    });
    found
}
