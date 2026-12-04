// 组件基础系统 - 层级坐标系统
//
// 核心概念：
// 1. 本地坐标 (Local Space): 组件相对于父容器的位置
// 2. 世界坐标 (World Space): 组件在窗口中的绝对位置
// 3. 脏标记 (Dirty Flag): 只在变换改变时重新计算

use crate::core::ComponentId;
use crate::core::interaction::UiEvent;
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::runtime::EventCtx;
use crate::core::transform::Transform2D;
use serde::{Deserialize, Serialize};

/// 组件基础 trait
///
/// 所有 UI 组件都应该实现这个 trait
pub trait Component {
    /// 获取组件的变换状态
    fn transform(&self) -> &ComponentTransform;

    /// 获取组件的变换状态（可变）
    fn transform_mut(&mut self) -> &mut ComponentTransform;

    /// 获取组件的布局属性
    fn layout_props(&self) -> &LayoutProps;

    /// 获取组件的布局属性（可变）
    fn layout_props_mut(&mut self) -> &mut LayoutProps;

    /// 获取组件的本地边界（相对于自身坐标系的 0,0）
    fn local_bounds(&self) -> Rect;

    /// 返回组件在当前层叠上下文中的逻辑 z-index。
    ///
    /// 容器必须同时使用该值决定绘制顺序与事件命中顺序，避免“画在上面、
    /// 点到下面”的双重语义。未显式定位的组件处于基础层。
    fn z_index(&self) -> i32 {
        self.layout_props()
            .position
            .as_ref()
            .map_or(0, |position| position.z_index)
    }

    /// 类型转换辅助方法（用于 downcast）
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    /// Returns focus metadata when this component participates in keyboard
    /// focus traversal. The runtime collects it automatically.
    fn focus_registration(&self) -> Option<FocusRegistration> {
        None
    }

    /// 当前焦点的文字编辑准入；None 保留领域动作，Some 禁止向其它作者回退。
    fn text_edit_state(&self) -> Option<crate::core::TextEditState> {
        None
    }

    /// 仅在组件当前有待确认的键盘候选时接管普通Tab；默认保留运行时焦点遍历。
    fn handles_tab_navigation(&self) -> bool {
        false
    }

    /// 返回可接收指针捕获事件的交互标识。
    ///
    /// 可聚焦控件默认复用焦点标识；不可聚焦但需要拖动的窗口等组件可以单独
    /// 覆盖此方法，避免为了指针捕获被错误加入 Tab 焦点序列。
    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        self.focus_registration()
            .map(|registration| registration.id)
    }

    /// Reconcile component-owned runtime state before an event is routed.
    ///
    /// Components use this hook to declare persistent state such as an open
    /// overlay. Hosts must not call it directly; [`UiRuntime`](crate::core::UiRuntime)
    /// walks the complete component tree once per dispatch.
    fn reconcile_runtime_state(&mut self, _ctx: &mut EventCtx) {}

    /// 原Runtime消费阻挡Overlay内的Down时，只向当前原owner通知其手势已更新。
    /// 默认无副作用；不能重派普通事件、发作者命令或请求焦点，返回是否认领原owner。
    fn observe_consumed_overlay_down(&mut self, _owner: ComponentId, _event: &UiEvent) -> bool {
        false
    }

    /// 原子树取消交互并完成Blur后，按子到父顺序消费已经产生的作者事务。
    ///
    /// 仅由原Runtime停用流程调用；不得激活新输入、请求焦点或打开overlay，
    /// 不替代普通reconcile，也不创建/清除FocusManager资格。
    fn finish_suspension(&mut self, _ctx: &mut EventCtx) {}

    /// 取消窗口失焦前尚未结束的瞬态指针交互。
    ///
    /// 默认向控件发送一次 `Leave`，统一清除 hover/pressed。持有拖拽、数值预览
    /// 等事务状态的控件应覆盖本方法，并显式回滚事务与释放指针捕获。
    fn clear_hover_state(&mut self, ctx: &mut EventCtx) {
        let _ = self.handle_event(ctx, &UiEvent::pointer_leave());
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.clear_hover_state(ctx);
    }

    /// 捕获事件由后代处理后沿组件路径向上通知复合控件。
    ///
    /// 该钩子只用于提交复合控件事务、同步宿主模型等后处理，不能再次把同一
    /// 事件派发给后代，否则会造成双击和重复输入。
    fn handle_captured_descendant_event(
        &mut self,
        _ctx: &mut EventCtx,
        _target: ComponentId,
        _event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        propagation
    }

    /// Exposes direct children to the runtime without leaking their storage
    /// representation into the public API.
    fn visit_children_mut(&mut self, _visitor: &mut dyn FnMut(&mut dyn Component)) {}

    /// 用原 Runtime 的单调时间推进自身动画；默认无动作，不自行访问子组件。
    /// 返回本帧外观已改变或动画仍需后续帧。结束且外观不变时必须返回 false，
    /// 避免稳定界面持续重绘。运行时沿 visit_children_mut 统一遍历，不创建计时器。
    fn advance_animation(&mut self, _now: web_time::Instant) -> bool {
        false
    }

    /// 布局子组件（容器组件需要实现）
    ///
    /// 这个方法会在渲染前自动调用，用于计算子组件的位置
    /// 默认实现：什么都不做（叶子组件）
    fn layout(&mut self) {
        // 默认实现：叶子组件不需要布局
    }

    /// 更新世界变换（递归更新子组件）
    /// parent_world: 父组件的世界变换
    /// 返回 true 表示变换发生了变化
    fn update_transform(&mut self, parent_world: &Transform2D) -> bool {
        self.transform_mut().update_world_transform(parent_world)
    }

    /// 渲染组件内容（使用本地坐标系）
    ///
    /// 重要：此方法内部应该使用本地坐标 (0, 0) 开始绘制
    /// 变换已经由框架自动应用
    fn render_content(&mut self, ctx: &mut UIRenderContext);

    /// 渲染组件（框架调用，自动处理布局和变换）
    ///
    /// 默认实现：
    /// 1. 调用 layout() 计算子组件位置
    /// 2. 应用本地变换到 transform stack
    /// 3. 调用 render_content
    /// 4. 恢复 transform stack
    fn render(&mut self, ctx: &mut UIRenderContext) {
        // 1. 自动布局（在渲染前计算子组件位置）
        self.layout();

        // 2. 获取本地变换的偏移量
        let local = self.transform().local_transform;

        // 3. Push 本地变换到 stack（保持层级结构）
        ctx.push_transform(local.m13, local.m23);

        // 4. 渲染内容（使用本地坐标）
        self.render_content(ctx);

        // 5. Pop 恢复之前的 transform
        ctx.pop_transform();
    }

    /// 处理事件（坐标已转换为本地坐标）
    fn handle_event(&mut self, _ctx: &mut EventCtx, _event: &UiEvent) -> EventPropagation {
        EventPropagation::Continue
    }

    /// 命中测试（世界坐标）
    fn hit_test(&self, world_x: f32, world_y: f32) -> bool {
        // 转换到本地坐标
        if let Some((local_x, local_y)) = self.transform().world_to_local(world_x, world_y) {
            let bounds = self.local_bounds();
            local_x >= 0.0 && local_x <= bounds.width && local_y >= 0.0 && local_y <= bounds.height
        } else {
            false
        }
    }
}

/// 事件传播控制
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventPropagation {
    /// 继续传播到父组件
    Continue,
    /// 停止传播
    Stop,
}

/// 按组件树递归清除瞬态 hover，用于手动复合分发中的遮挡与提前消费场景。
///
/// 普通平台事件仍由 [`UiRuntime`](crate::core::UiRuntime) 统一调用；只有像
/// `Container`、编辑器工作台这样自行管理子树命中顺序的复合控件才应直接使用。
pub fn clear_component_hover_subtree(component: &mut dyn Component, ctx: &mut EventCtx) {
    component.clear_hover_state(ctx);
    component.visit_children_mut(&mut |child| clear_component_hover_subtree(child, ctx));
}

/// Contract for components that own an ordered list of child components.
pub trait ComponentContainer: Component {
    /// 获取子组件列表
    fn children(&self) -> &[Box<dyn Component>];

    /// 获取子组件列表（可变）
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Component>>;

    /// 更新变换（递归更新所有子组件）
    fn update_transform_recursive(&mut self, parent_world: &Transform2D) -> bool {
        // 更新自己的变换
        let changed = self.update_transform(parent_world);

        // 如果自己的变换改变了，所有子组件都需要更新
        if changed {
            let world = self.transform().world_transform;
            for child in self.children_mut() {
                child.update_transform(&world);
            }
        } else {
            // 只更新脏的子组件
            let world = self.transform().world_transform;
            for child in self.children_mut() {
                if child.transform().dirty {
                    child.update_transform(&world);
                }
            }
        }

        changed
    }

    /// 渲染容器和所有子组件
    fn render_with_children(&mut self, ctx: &mut UIRenderContext) {
        // 渲染自己
        self.render(ctx);

        // 渲染子组件
        for child in self.children_mut() {
            child.render(ctx);
        }
    }
}

/// 辅助宏：为组件结构体实现 layout_props 方法
///
/// 使用方式：
/// ```ignore
/// struct MyComponent {
///     transform: ComponentTransform,
///     layout_props: LayoutProps,
///     // ... 其他字段
/// }
///
/// impl Component for MyComponent {
///     impl_component_layout_props!();
///     // ... 其他方法
/// }
/// ```
#[macro_export]
macro_rules! impl_component_layout_props {
    () => {
        fn layout_props(&self) -> &$crate::LayoutProps {
            &self.layout_props
        }

        fn layout_props_mut(&mut self) -> &mut $crate::LayoutProps {
            &mut self.layout_props
        }
    };
}

#[cfg(test)]
mod tests;

#[path = "component/transform.rs"]
mod transform;
pub use transform::ComponentTransform;
pub use transform::FocusRegistration;
