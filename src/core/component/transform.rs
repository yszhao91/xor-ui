//! 原所有者的transform职责；复用同一模型和执行合同。
use super::*;

/// 组件变换状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentTransform {
    /// 本地变换（相对于父容器）
    /// 通常由布局系统设置：Transform2D::translate(bounds.x, bounds.y)
    pub local_transform: Transform2D,

    /// 世界变换（缓存，用于渲染）
    /// = parent.world_transform * local_transform
    pub world_transform: Transform2D,

    /// 脏标记：true 表示需要重新计算世界变换
    pub dirty: bool,
}

impl ComponentTransform {
    /// 创建新的变换状态（默认在原点）
    pub fn new() -> Self {
        Self {
            local_transform: Transform2D::identity(),
            world_transform: Transform2D::identity(),
            dirty: true,
        }
    }

    /// 创建带位置的变换状态
    pub fn at(x: f32, y: f32) -> Self {
        Self {
            local_transform: Transform2D::translate(x, y),
            world_transform: Transform2D::translate(x, y),
            dirty: true,
        }
    }

    /// 设置本地位置（标记为脏）
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.local_transform = Transform2D::translate(x, y);
        self.dirty = true;
    }

    /// 更新世界变换（从父变换）
    /// 返回 true 表示变换发生了变化
    pub fn update_world_transform(&mut self, parent_world: &Transform2D) -> bool {
        let next_world = *parent_world * self.local_transform;
        let changed = self.dirty || self.world_transform != next_world;
        self.world_transform = next_world;
        self.dirty = false;
        changed
    }

    /// 标记为脏（需要重新计算）
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// 世界坐标转本地坐标
    pub fn world_to_local(&self, world_x: f32, world_y: f32) -> Option<(f32, f32)> {
        self.world_transform
            .inverse()
            .map(|inv| inv.transform_point(world_x, world_y))
    }

    pub fn world_point_to_local(&self, point: Point) -> Option<Point> {
        self.world_to_local(point.x, point.y)
            .map(|(x, y)| Point::new(x, y))
    }

    pub fn event_point_to_local(&self, event: &UiEvent) -> Option<Point> {
        event
            .pointer_position()
            .and_then(|point| self.world_point_to_local(point))
    }

    /// 本地坐标转世界坐标
    pub fn local_to_world(&self, local_x: f32, local_y: f32) -> (f32, f32) {
        self.world_transform.transform_point(local_x, local_y)
    }

    /// Converts an axis-aligned local rectangle into its world-space bounding box.
    pub fn local_rect_to_world(&self, rect: Rect) -> Rect {
        let corners = [
            self.local_to_world(rect.x, rect.y),
            self.local_to_world(rect.x + rect.width, rect.y),
            self.local_to_world(rect.x, rect.y + rect.height),
            self.local_to_world(rect.x + rect.width, rect.y + rect.height),
        ];
        let min_x = corners
            .iter()
            .map(|(x, _)| *x)
            .fold(f32::INFINITY, f32::min);
        let max_x = corners
            .iter()
            .map(|(x, _)| *x)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_y = corners
            .iter()
            .map(|(_, y)| *y)
            .fold(f32::INFINITY, f32::min);
        let max_y = corners
            .iter()
            .map(|(_, y)| *y)
            .fold(f32::NEG_INFINITY, f32::max);
        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}

impl Default for ComponentTransform {
    fn default() -> Self {
        Self::new()
    }
}

/// Focus metadata declared by a component and collected by [`crate::UiRuntime`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusRegistration {
    pub id: ComponentId,
    pub tab_index: Option<usize>,
}

impl FocusRegistration {
    pub fn new(id: ComponentId) -> Self {
        Self {
            id,
            tab_index: None,
        }
    }

    pub fn tab_index(mut self, tab_index: usize) -> Self {
        self.tab_index = Some(tab_index);
        self
    }
}
