//! 独立格式合同；只验证已声明能力的选择，真实 Canvas 出图仍须浏览器验收。
use super::{SurfaceFormats, TextureFormat as F};

#[test]
fn native_srgb_keeps_original_preference_and_needs_no_extra_view_format() {
    for allow_web in [false, true] {
        let selected = SurfaceFormats::select(
            &[F::Bgra8Unorm, F::Rgba8UnormSrgb, F::Bgra8UnormSrgb],
            allow_web,
        )
        .unwrap();
        assert_eq!(
            selected,
            SurfaceFormats {
                base: F::Rgba8UnormSrgb,
                render: F::Rgba8UnormSrgb
            }
        );
        assert!(selected.view_formats().is_empty());
    }
}

#[test]
fn web_unorm_bases_require_their_exact_srgb_views() {
    for (base, render) in [
        (F::Rgba8Unorm, F::Rgba8UnormSrgb),
        (F::Bgra8Unorm, F::Bgra8UnormSrgb),
    ] {
        let selected = SurfaceFormats::select(&[base, F::Rgba16Float], true).unwrap();
        assert_eq!(selected, SurfaceFormats { base, render });
        assert_eq!(selected.view_formats(), vec![render]);
        assert!(SurfaceFormats::select(&[base, F::Rgba16Float], false).is_none());
    }
}

#[test]
fn web_preserves_reported_preference_among_supported_unorm_bases() {
    for formats in [
        [F::Bgra8Unorm, F::Rgba8Unorm],
        [F::Rgba8Unorm, F::Bgra8Unorm],
    ] {
        assert_eq!(
            SurfaceFormats::select(&formats, true).unwrap().base,
            formats[0]
        );
    }
}

#[test]
fn unsupported_or_empty_capabilities_do_not_guess_a_gamma_path() {
    for formats in [
        &[][..],
        &[F::Rgba16Float][..],
        &[F::Depth32Float, F::R32Uint][..],
    ] {
        assert!(SurfaceFormats::select(formats, false).is_none());
        assert!(SurfaceFormats::select(formats, true).is_none());
    }
}
