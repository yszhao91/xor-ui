//! SCM表动作只持原Toolbar；输入、Git事实与动作快照仍归原会话。
use super::*;
use crate::editor::workbench::state::view_interaction::ViewSource;
use crate::{Component, ComponentId, EventCtx, Toolbar, UiEvent};
mod events;
mod painting;
mod projection;

#[derive(Debug, Clone)]
struct TableActions {
    rows: Toolbar,
    group: Toolbar,
}
impl Default for TableActions {
    fn default() -> Self {
        Self {
            rows: Toolbar::new(Vec::new()),
            group: Toolbar::new(Vec::new()),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) struct ScmActionControls {
    tables: BTreeMap<EditorToolTableId, TableActions>,
    source: Option<ViewSource>,
    revision: Option<u64>,
    /// 仅标记同原控件已接纳的投影输入；不保存第二份行/矩形或模型。
    projection_stamp: Option<ProjectionStamp>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ProjectionStamp {
    source: Option<ViewSource>,
    bounds: crate::Rect,
    scroll: f32,
    parent: crate::Transform2D,
}

impl ScmActionControls {
    pub fn invalidate_projection(&mut self) {
        self.projection_stamp = None;
    }
    fn each_mut(&mut self, mut visit: impl FnMut(&mut Toolbar)) {
        for table in self.tables.values_mut() {
            visit(&mut table.rows);
            visit(&mut table.group);
        }
    }

    pub fn owned_by(&self, owner: ComponentId) -> bool {
        self.source.is_some_and(|source| source.owner == owner)
    }

    /// 注册原控件前接纳真实原宿主/Tab；不另行注册焦点或生成作者代次。
    pub fn bind_source(&mut self, source: ViewSource) -> bool {
        if self.source == Some(source) {
            return false;
        }
        self.each_mut(Toolbar::renew_interaction_identity);
        self.invalidate_projection();
        self.source = Some(source);
        true
    }

    pub fn deactivate(&mut self, owner: ComponentId) -> bool {
        if !self.owned_by(owner) {
            return false;
        }
        self.each_mut(|toolbar| {
            toolbar.renew_interaction_identity();
            toolbar.config.keyboard_navigation = false;
        });
        self.invalidate_projection();
        self.source = None;
        true
    }

    pub fn clear_owned(&mut self, owner: ComponentId, ctx: &mut EventCtx) -> bool {
        if !self.owned_by(owner) {
            return false;
        }
        self.each_mut(|toolbar| Component::clear_hover_state(toolbar, ctx));
        true
    }

    pub fn visit_controls(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        self.each_mut(|toolbar| {
            if toolbar.config.keyboard_navigation && !toolbar.items.is_empty() {
                visitor(toolbar);
            }
        });
    }

    pub fn dispatch_lifecycle(
        &mut self,
        target: ComponentId,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !ctx.is_runtime_focus_lifecycle(event) {
            return false;
        }
        let mut delivered = false;
        self.each_mut(|toolbar| {
            if toolbar.focus_id() == target {
                Component::handle_event(toolbar, ctx, event);
                delivered = true;
            }
        });
        delivered
    }

    fn prune_retired(&mut self) {
        let previous = self.tables.len();
        self.tables.retain(|_, table| {
            [&table.rows, &table.group]
                .iter()
                .any(|toolbar| !toolbar.items.is_empty() || toolbar.has_pointer_activation())
        });
        if self.tables.len() != previous {
            self.invalidate_projection();
        }
    }
}
