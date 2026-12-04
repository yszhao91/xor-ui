//! 原渲染器的shape buffers职责，保持原数据与算法合同。

use super::*;

impl ShapeRenderer {
    /// 更新缓冲区（优化版：复用 buffer，避免每帧重新分配）
    pub fn update_buffers(&mut self, device: &Device, queue: &Queue) {
        if self.vertices.is_empty() || self.indices.is_empty() {
            return;
        }

        let vertex_data = bytemuck::cast_slice(&self.vertices);
        let index_data = bytemuck::cast_slice(&self.indices);

        // 顶点缓冲区：复用或创建
        match &self.vertex_buffer {
            Some(buffer) if buffer.size() >= vertex_data.len() as u64 => {
                // 复用现有 buffer
                queue.write_buffer(buffer, 0, vertex_data);
            }
            _ => {
                // 需要更大的 buffer，重新分配（预留 50% 空间避免频繁重分配）
                let new_size = (vertex_data.len() as f32 * 1.5) as usize;
                self.vertex_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Shape Vertex Buffer"),
                    size: new_size as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
                if let Some(buffer) = &self.vertex_buffer {
                    queue.write_buffer(buffer, 0, vertex_data);
                }
            }
        }

        // 索引缓冲区：复用或创建
        match &self.index_buffer {
            Some(buffer) if buffer.size() >= index_data.len() as u64 => {
                // 复用现有 buffer
                queue.write_buffer(buffer, 0, index_data);
            }
            _ => {
                // 需要更大的 buffer，重新分配（预留 50% 空间）
                let new_size = (index_data.len() as f32 * 1.5) as usize;
                self.index_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Shape Index Buffer"),
                    size: new_size as u64,
                    usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
                if let Some(buffer) = &self.index_buffer {
                    queue.write_buffer(buffer, 0, index_data);
                }
            }
        }
    }
}
