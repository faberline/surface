//! Preserve the public renderer error types for external Glyphon consumers.
use surface_wgpu::RenderError;

#[test]
fn registry_glyphon_errors_convert_and_can_be_extracted() {
    let prepare: RenderError = glyphon_registry::PrepareError::AtlasFull.into();
    assert!(matches!(
        prepare,
        RenderError::Prepare(glyphon_registry::PrepareError::AtlasFull)
    ));
    for source in [
        glyphon_registry::RenderError::RemovedFromAtlas,
        glyphon_registry::RenderError::ScreenResolutionChanged,
    ] {
        let result: RenderError = source.into();
        let RenderError::Text(extracted) = result else {
            panic!("expected Glyphon render error")
        };
        assert_eq!(extracted, source);
    }
}
