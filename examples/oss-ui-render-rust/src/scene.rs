//! 消费者自有的最小场景数据，不复制任何网格/光照算法，不读取私有资产。
use xor_render::{
    canvas::{PhysicalCanvasRect, RenderCanvasProfile, RenderCanvasRequest, RenderViewCamera},
    canvas_scene::{
        CanvasLayerMask, CanvasLightKind, CanvasProjection, CanvasSceneCamera, CanvasSceneLight,
        CanvasSceneObject, CanvasSceneShape, CanvasSceneSnapshot,
    },
};

/// 程序立方体、地面与方向光。局部长度为米，方向光照度为 lx。
pub fn demo_scene() -> CanvasSceneSnapshot {
    let mut cube = CanvasSceneObject::new("consumer-cube", CanvasSceneShape::Cube);
    cube.position = [0.0, 0.6, 0.0];
    cube.scale = [0.6; 3];
    cube.material.inline_surface.base_color = [0.08, 0.35, 0.8, 1.0];
    cube.material.inline_surface.metallic = 0.35;
    cube.material.inline_surface.roughness = 0.3;
    let mut floor = CanvasSceneObject::new("consumer-floor", CanvasSceneShape::Plane);
    floor.scale = [5.0, 1.0, 5.0];
    floor.material.inline_surface.base_color = [0.18, 0.2, 0.24, 1.0];
    floor.material.inline_surface.roughness = 0.9;
    let mut light = CanvasSceneLight::new("consumer-sun", CanvasLightKind::Directional);
    light.direction = [-0.45, -0.75, -0.48];
    light.intensity = 1500.0;
    CanvasSceneSnapshot {
        objects: vec![cube, floor],
        lights: vec![light],
        ..Default::default()
    }
}

/// 整个窗口的真实物理像素视口；相机局部坐标为米，FOV 为度。
pub fn demo_request(width: u32, height: u32) -> RenderCanvasRequest {
    RenderCanvasRequest {
        id: "ui-render-consumer".into(),
        rect: PhysicalCanvasRect::new(0, 0, width, height),
        profile: RenderCanvasProfile::Game,
        clear_color: [0.03, 0.04, 0.06, 1.0],
        view_camera: Some(RenderViewCamera {
            camera: CanvasSceneCamera {
                cull_mask: CanvasLayerMask::ALL,
                position: [3.5, 2.5, 5.0],
                target: Some([0.0, 0.5, 0.0]),
                up: Some([0.0, 1.0, 0.0]),
                rotation_degrees: [0.0; 3],
                projection: CanvasProjection::Perspective {
                    vertical_fov_degrees: 45.0,
                    near: 0.05,
                    far: 100.0,
                },
            },
            cut_revision: 1,
            visibility_distance: Default::default(),
        }),
        auxiliary_outputs: Default::default(),
    }
}
