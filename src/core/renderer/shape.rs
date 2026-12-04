//! 原渲染器的shape职责，保持原数据与算法合同。

use super::*;

#[derive(Debug)]
pub struct ShapeRenderer {
    pub(crate) vertices: Vec<ShapeVertex>,
    pub(crate) indices: Vec<u32>,
    pub(super) debug_fill_rects: Vec<DebugFillRect>,
    pub(crate) vertex_buffer: Option<wgpu::Buffer>,
    pub(crate) index_buffer: Option<wgpu::Buffer>,
}

#[derive(Clone, Copy, Debug)]
pub struct DebugFillRect {
    pub rect: Rect,
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct ShapeVertex {
    pub(super) position: [f32; 2],
    pub(super) color: [f32; 4],
    pub(super) uv: [f32; 2],
}

impl ShapeRenderer {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            debug_fill_rects: Vec::new(),
            vertex_buffer: None,
            index_buffer: None,
        }
    }

    /// 清空
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
        self.debug_fill_rects.clear();
    }

    pub fn debug_fill_rects(&self) -> &[DebugFillRect] {
        &self.debug_fill_rects
    }

    /// 测试只读原渲染片段的真实索引位置，覆盖填充和边框，不暴露可写顶点或GPU ABI。
    #[cfg(test)]
    pub(crate) fn indexed_positions_for_test(
        &self,
        range: std::ops::Range<u32>,
    ) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.indices[range.start as usize..range.end as usize]
            .iter()
            .map(|index| self.vertices[*index as usize].position)
    }

    /// 测试只读真实索引对应的顶点颜色；不记录虚构形状，也不开放可写GPU数据。
    #[cfg(test)]
    pub(crate) fn indexed_colors_for_test(
        &self,
        range: std::ops::Range<u32>,
    ) -> impl Iterator<Item = [f32; 4]> + '_ {
        self.indices[range.start as usize..range.end as usize]
            .iter()
            .map(|index| self.vertices[*index as usize].color)
    }

    /// 返回当前帧二维形状的顶点与索引数量。
    ///
    /// 该统计用于 Canvas 性能观测和无头测试，不暴露底层缓冲区。
    pub fn geometry_counts(&self) -> (usize, usize) {
        (self.vertices.len(), self.indices.len())
    }
}
impl Default for ShapeRenderer {
    fn default() -> Self {
        Self::new()
    }
}
