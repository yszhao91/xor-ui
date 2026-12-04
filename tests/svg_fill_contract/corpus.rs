//! 原 usvg/resvg 读取未修改的 W3C 语料；只在离轮廓较远的像素取独立 oracle。
use xor_ui::{CanvasFillRule, CanvasPath, Point, Transform2D};

#[test]
fn svg_fill_w3c_corpus_matches_existing_resvg_oracle() {
    let cases: [(&[u8], [bool; 3]); 2] = [
        (
            include_bytes!("fixtures/fillrule-nonzero.svg"),
            [true, true, false],
        ),
        (
            include_bytes!("fixtures/fillrule-evenodd.svg"),
            [false, false, false],
        ),
    ];
    for (bytes, expected) in cases {
        let tree =
            usvg::Tree::from_data(bytes, &usvg::Options::default()).expect("W3C SVG 原文必须合法");
        let fit = tiny_skia::Transform::from_scale(
            1200.0 / tree.size().width(),
            400.0 / tree.size().height(),
        );
        let mut raster = tiny_skia::Pixmap::new(1200, 400).expect("原 CPU oracle 像素");
        resvg::render(&tree, fit, &mut raster.as_mut());
        let mut paths = Vec::new();
        red_paths(tree.root(), &mut paths);
        assert_eq!(
            paths.len(),
            3,
            "必须找到星形、同向双环、反向双环原三条红色路径"
        );
        for ((path, point), expected) in paths
            .into_iter()
            .zip([[250, 188], [600, 188], [950, 188]])
            .zip(expected)
        {
            let pixel = raster.pixel(point[0], point[1]).expect("取样在图内");
            let painted =
                pixel.red() > 200 && pixel.green() < 50 && pixel.blue() < 50 && pixel.alpha() > 200;
            assert_eq!(
                painted, expected,
                "独立 resvg 与 W3C 规则示例必须先一致，不能自证"
            );
            let fill = path.fill().expect("原红色填充");
            let rule = match fill.rule() {
                usvg::FillRule::NonZero => CanvasFillRule::NonZero,
                usvg::FillRule::EvenOdd => CanvasFillRule::EvenOdd,
            };
            let data = path
                .data()
                .clone()
                .transform(fit.pre_concat(path.abs_transform()))
                .expect("原 SVG 变换");
            let original = canvas_path(&data);
            assert_eq!(
                original.contains(
                    Point::new(point[0] as f32, point[1] as f32),
                    Transform2D::identity(),
                    rule
                ),
                painted,
                "原 Canvas 命中须与同语料真实填充一致；此处不宣称 Canvas GPU 自交剖分已修复"
            );
        }
    }
}
fn red_paths<'a>(group: &'a usvg::Group, output: &mut Vec<&'a usvg::Path>) {
    for node in group.children() {
        match node {
            usvg::Node::Group(group) => red_paths(group,output),
            usvg::Node::Path(path) if path.fill().is_some_and(|fill| matches!(fill.paint(),usvg::Paint::Color(color) if color.red==255 && color.green==0 && color.blue==0))=> output.push(path),
            _=>{},
        }
    }
}
fn canvas_path(path: &tiny_skia::Path) -> CanvasPath {
    let mut output = CanvasPath::new();
    for segment in path.segments() {
        match segment {
            tiny_skia::PathSegment::MoveTo(p) => output.move_to(p.x, p.y),
            tiny_skia::PathSegment::LineTo(p) => output.line_to(p.x, p.y),
            tiny_skia::PathSegment::QuadTo(c, p) => {
                output.quadratic_curve_to(Point::new(c.x, c.y), Point::new(p.x, p.y))
            }
            tiny_skia::PathSegment::CubicTo(c1, c2, p) => output.bezier_curve_to(
                Point::new(c1.x, c1.y),
                Point::new(c2.x, c2.y),
                Point::new(p.x, p.y),
            ),
            tiny_skia::PathSegment::Close => output.close_path(),
        }
    }
    output
}
