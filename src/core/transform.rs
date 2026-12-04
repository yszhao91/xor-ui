//! 层级变换系统
//!
//! 类似3D渲染的坐标系统：
//! - 本地坐标 (Local Space): 组件相对于父容器的坐标
//! - 父坐标 (Parent Space): 父容器的坐标系
//! - 世界坐标 (World Space): 窗口的绝对坐标
//!
//! 变换链：Local -> Parent -> World

use serde::{Deserialize, Serialize};
use std::ops::Mul;

/// 2D变换矩阵 (3x3，用于2D仿射变换)
///
/// 矩阵布局：
/// ```text
/// | m11  m12  m13 |   | scale_x  0        tx |
/// | m21  m22  m23 | = | 0        scale_y  ty |
/// | 0    0    1   |   | 0        0        1  |
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform2D {
    /// 第一行第一列 (通常是 scale_x)
    pub m11: f32,
    /// 第一行第二列 (通常是 0)
    pub m12: f32,
    /// 第一行第三列 (x平移)
    pub m13: f32,
    /// 第二行第一列 (通常是 0)
    pub m21: f32,
    /// 第二行第二列 (通常是 scale_y)
    pub m22: f32,
    /// 第二行第三列 (y平移)
    pub m23: f32,
}

impl Transform2D {
    /// 单位矩阵（无变换）
    pub fn identity() -> Self {
        Self {
            m11: 1.0,
            m12: 0.0,
            m13: 0.0,
            m21: 0.0,
            m22: 1.0,
            m23: 0.0,
        }
    }

    /// 创建平移变换
    pub fn translate(x: f32, y: f32) -> Self {
        Self {
            m11: 1.0,
            m12: 0.0,
            m13: x,
            m21: 0.0,
            m22: 1.0,
            m23: y,
        }
    }

    /// 创建缩放变换
    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            m11: sx,
            m12: 0.0,
            m13: 0.0,
            m21: 0.0,
            m22: sy,
            m23: 0.0,
        }
    }

    /// 创建旋转变换（弧度）
    pub fn rotate(angle: f32) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self {
            m11: cos,
            m12: -sin,
            m13: 0.0,
            m21: sin,
            m22: cos,
            m23: 0.0,
        }
    }

    /// 变换点（从本地坐标到父坐标）
    pub fn transform_point(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.m11 * x + self.m12 * y + self.m13,
            self.m21 * x + self.m22 * y + self.m23,
        )
    }

    /// 变换向量（不包含平移）
    pub fn transform_vector(&self, x: f32, y: f32) -> (f32, f32) {
        (self.m11 * x + self.m12 * y, self.m21 * x + self.m22 * y)
    }

    /// 逆变换（从父坐标到本地坐标）
    pub fn inverse(&self) -> Option<Self> {
        let det = self.m11 * self.m22 - self.m12 * self.m21;

        if det.abs() < 1e-6 {
            return None; // 矩阵不可逆
        }

        let inv_det = 1.0 / det;

        Some(Self {
            m11: self.m22 * inv_det,
            m12: -self.m12 * inv_det,
            m13: (self.m12 * self.m23 - self.m22 * self.m13) * inv_det,
            m21: -self.m21 * inv_det,
            m22: self.m11 * inv_det,
            m23: (self.m21 * self.m13 - self.m11 * self.m23) * inv_det,
        })
    }

    /// 提取平移分量
    pub fn translation(&self) -> (f32, f32) {
        (self.m13, self.m23)
    }

    /// 提取缩放分量（假设没有旋转）
    pub fn get_scale(&self) -> (f32, f32) {
        (self.m11, self.m22)
    }
}

/// 矩阵乘法：组合变换
///
/// 顺序很重要！
/// `parent * local` 表示先应用 local 变换，再应用 parent 变换
impl Mul for Transform2D {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            m11: self.m11 * rhs.m11 + self.m12 * rhs.m21,
            m12: self.m11 * rhs.m12 + self.m12 * rhs.m22,
            m13: self.m11 * rhs.m13 + self.m12 * rhs.m23 + self.m13,

            m21: self.m21 * rhs.m11 + self.m22 * rhs.m21,
            m22: self.m21 * rhs.m12 + self.m22 * rhs.m22,
            m23: self.m21 * rhs.m13 + self.m22 * rhs.m23 + self.m23,
        }
    }
}

/// 变换栈 - 管理层级变换
///
/// 类似OpenGL的矩阵栈：
/// - push: 进入子节点，累积变换
/// - pop: 退出子节点，恢复父变换
#[derive(Debug, Clone)]
pub struct TransformStack {
    /// 变换栈（栈顶是当前的世界变换）
    stack: Vec<Transform2D>,
}

impl TransformStack {
    /// 创建新的变换栈（初始为单位矩阵）
    pub fn new() -> Self {
        Self {
            stack: vec![Transform2D::identity()],
        }
    }

    /// 获取当前的世界变换（本地坐标 -> 世界坐标）
    pub fn current(&self) -> Transform2D {
        *self.stack.last().unwrap()
    }

    /// 压入新的本地变换
    ///
    /// 新的世界变换 = 当前世界变换 * 本地变换
    pub fn push(&mut self, local_transform: Transform2D) {
        let parent = self.current();
        let world = parent * local_transform;
        self.stack.push(world);
    }

    /// 弹出变换（返回父变换）
    pub fn pop(&mut self) -> Option<Transform2D> {
        if self.stack.len() > 1 {
            self.stack.pop()
        } else {
            None // 不能弹出根变换
        }
    }

    /// 获取栈深度
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// 重置到单位矩阵
    pub fn reset(&mut self) {
        self.stack.clear();
        self.stack.push(Transform2D::identity());
    }

    /// 将本地坐标转换为世界坐标
    pub fn local_to_world(&self, x: f32, y: f32) -> (f32, f32) {
        self.current().transform_point(x, y)
    }

    /// 将世界坐标转换为本地坐标
    pub fn world_to_local(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        self.current()
            .inverse()
            .map(|inv| inv.transform_point(x, y))
    }
}

impl Default for TransformStack {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let t = Transform2D::identity();
        let (x, y) = t.transform_point(10.0, 20.0);
        assert_eq!((x, y), (10.0, 20.0));
    }

    #[test]
    fn test_translate() {
        let t = Transform2D::translate(5.0, 10.0);
        let (x, y) = t.transform_point(10.0, 20.0);
        assert_eq!((x, y), (15.0, 30.0));
    }

    #[test]
    fn test_scale() {
        let t = Transform2D::scale(2.0, 3.0);
        let (x, y) = t.transform_point(10.0, 20.0);
        assert_eq!((x, y), (20.0, 60.0));
    }

    #[test]
    fn test_compose() {
        // 先缩放2倍，再平移(5, 10)
        let scale = Transform2D::scale(2.0, 2.0);
        let translate = Transform2D::translate(5.0, 10.0);
        let composed = translate * scale;

        let (x, y) = composed.transform_point(10.0, 20.0);
        // 10*2+5=25, 20*2+10=50
        assert_eq!((x, y), (25.0, 50.0));
    }

    #[test]
    fn test_stack() {
        let mut stack = TransformStack::new();

        // 根节点：平移(10, 20)
        stack.push(Transform2D::translate(10.0, 20.0));
        let (x, y) = stack.local_to_world(5.0, 5.0);
        assert_eq!((x, y), (15.0, 25.0));

        // 子节点：再平移(5, 10)
        stack.push(Transform2D::translate(5.0, 10.0));
        let (x, y) = stack.local_to_world(0.0, 0.0);
        assert_eq!((x, y), (15.0, 30.0)); // 累积：10+5, 20+10

        // 弹出子节点
        stack.pop();
        let (x, y) = stack.local_to_world(5.0, 5.0);
        assert_eq!((x, y), (15.0, 25.0)); // 回到父节点
    }

    #[test]
    fn test_inverse() {
        let t = Transform2D::translate(10.0, 20.0);
        let inv = t.inverse().unwrap();

        let (x, y) = t.transform_point(5.0, 5.0);
        let (x2, y2) = inv.transform_point(x, y);

        assert!((x2 - 5.0).abs() < 1e-5);
        assert!((y2 - 5.0).abs() < 1e-5);
    }
}
