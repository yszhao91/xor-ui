//! 原路径命中的数学适配；开放闭合、规则和变换不产生第二份路径状态。
use super::{CanvasFillRule, CanvasPath, Point, Transform2D};
use xor_math::geometry::{SignedWinding, WindingError, winding_number};

/// Canvas 路径查询无法获得可认证的本地点或绕数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasPathQueryError {
    /// 查询点、变换或逆变换后的点不是有限数。
    NonFiniteInput,
    /// 原 UI 逆变换拒绝奇异或小行列式矩阵。
    NonInvertibleTransform,
    /// 唯一数学内核拒绝数值域，或绕数合计溢出。
    Winding(WindingError),
}
impl std::fmt::Display for CanvasPathQueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NonFiniteInput => f.write_str("Canvas 命中查询包含非有限值"),
            Self::NonInvertibleTransform => f.write_str("Canvas 命中变换不可逆"),
            Self::Winding(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for CanvasPathQueryError {}
impl CanvasPath {
    /// 原布尔兼容入口：无效查询或原奇异变换不命中；数值认证请用 checked。
    /// 原有限 f32 顶点经 f64 无损提升，沿唯一二维谓词的机器准入域计算。
    pub fn contains(&self, point: Point, transform: Transform2D, rule: CanvasFillRule) -> bool {
        self.contains_checked(point, transform, rule)
            .unwrap_or(false)
    }

    /// 认证原存储折线的填充命中：开放子路径隐式闭合、轮廓含边界。
    /// 采用原 f32 逆变换后的本地点，不认证曲线离散或仿射逆运算的舍入误差；
    /// 查询不修改原描边身份。
    pub fn contains_checked(
        &self,
        point: Point,
        transform: Transform2D,
        rule: CanvasFillRule,
    ) -> Result<bool, CanvasPathQueryError> {
        if ![
            point.x,
            point.y,
            transform.m11,
            transform.m12,
            transform.m13,
            transform.m21,
            transform.m22,
            transform.m23,
        ]
        .into_iter()
        .all(f32::is_finite)
        {
            return Err(CanvasPathQueryError::NonFiniteInput);
        }
        let inverse = transform
            .inverse()
            .ok_or(CanvasPathQueryError::NonInvertibleTransform)?;
        let (x, y) = inverse.transform_point(point.x, point.y);
        if !x.is_finite() || !y.is_finite() {
            return Err(CanvasPathQueryError::NonFiniteInput);
        }
        let mut result = SignedWinding::default();
        for path in self.subpaths() {
            let winding = winding_number(
                [x as f64, y as f64],
                path.points.iter().map(|p| [p.x as f64, p.y as f64]),
            )
            .map_err(CanvasPathQueryError::Winding)?;
            result = result
                .checked_add(winding)
                .map_err(CanvasPathQueryError::Winding)?;
        }
        Ok(result.boundary
            || match rule {
                CanvasFillRule::NonZero => result.count != 0,
                CanvasFillRule::EvenOdd => result.count & 1 != 0,
            })
    }
}
