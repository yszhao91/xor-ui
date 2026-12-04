//! 原渲染器的transform clip职责，保持原数据与算法合同。

use super::*;

impl UIRenderContext {
    /// 弹层脱离祖先控件裁剪，但仍受真实逻辑窗口限制，结束后恢复原裁剪链。
    /// 仅供已经在弹层渲染层内的菜单/选择/提示正文使用。
    pub fn with_popup_clip<R>(&mut self, render: impl FnOnce(&mut Self) -> R) -> R {
        self.finish_render_segment();
        let viewport = Rect::new(0.0, 0.0, self.width as f32, self.height as f32);
        let previous = std::mem::replace(&mut self.clip_stack, vec![viewport]);
        let result = render(self);
        self.finish_render_segment();
        self.clip_stack = previous;
        result
    }

    /// Push a transform offset onto the stack
    pub fn push_transform(&mut self, offset_x: f32, offset_y: f32) {
        self.transform_stack
            .push(Transform2D::translate(offset_x, offset_y));
    }

    /// Pop a transform offset from the stack
    pub fn pop_transform(&mut self) {
        self.transform_stack.pop();
    }

    /// Get the total accumulated transform
    pub fn get_current_transform(&self) -> (f32, f32) {
        let transform = self.transform_stack.current();
        (transform.m13, transform.m23)
    }

    /// Set the current transform directly (for component system)
    /// This replaces the entire transform stack with a single transform
    pub fn set_transform(&mut self, transform: Transform2D) {
        self.transform_stack.reset();
        self.transform_stack.push(transform);
    }

    /// Get the current transform matrix for GPU rendering
    pub fn get_transform_matrix(&self) -> [f32; 6] {
        let t = self.transform_stack.current();
        [t.m11, t.m12, t.m13, t.m21, t.m22, t.m23]
    }

    // ==========================================
    // 裁剪功能
    // ==========================================

    /// 推入裁剪区域（本地坐标，会自动转换为世界坐标）
    pub fn push_clip(&mut self, local_rect: Rect) {
        // 将本地坐标转换为世界坐标
        let (offset_x, offset_y) = self.get_current_transform();
        let world_rect = Rect {
            x: local_rect.x + offset_x,
            y: local_rect.y + offset_y,
            width: local_rect.width,
            height: local_rect.height,
        };

        // 如果已有裁剪区域，计算交集
        let clipped_rect = if let Some(parent_clip) = self.clip_stack.last() {
            parent_clip.intersection(world_rect)
        } else {
            world_rect
        };

        if self.current_clip() != Some(clipped_rect) {
            self.finish_render_segment();
        }
        self.clip_stack.push(clipped_rect);
    }

    /// 弹出裁剪区域
    pub fn pop_clip(&mut self) {
        if self.clip_stack.is_empty() {
            eprintln!("Warning: pop_clip called with empty clip stack");
            return;
        }
        if self.clip_stack.iter().rev().nth(1).copied() != self.current_clip() {
            self.finish_render_segment();
        }
        self.clip_stack.pop();
    }

    /// 获取当前裁剪区域（世界坐标）
    pub fn current_clip(&self) -> Option<Rect> {
        self.clip_stack.last().copied()
    }

    /// 检查点是否在裁剪区域内（世界坐标）
    pub fn is_point_clipped(&self, x: f32, y: f32) -> bool {
        if let Some(clip) = self.current_clip() {
            x < clip.x || x > clip.x + clip.width || y < clip.y || y > clip.y + clip.height
        } else {
            false
        }
    }

    /// 检查矩形是否完全在裁剪区域外（世界坐标）
    pub fn is_rect_clipped(&self, rect: Rect) -> bool {
        if let Some(clip) = self.current_clip() {
            clip.width <= 0.0
                || clip.height <= 0.0
                || rect.x + rect.width <= clip.x
                || rect.x >= clip.x + clip.width
                || rect.y + rect.height <= clip.y
                || rect.y >= clip.y + clip.height
        } else {
            false
        }
    }
}
