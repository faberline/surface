use crate::HostError;
use objc2::{define_class, msg_send, rc::Retained, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CALayer, CAMetalLayer, CATransaction};
use surface::Rect;
use surface_app::{Application, Runtime};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// An app-owned layer attached to the layout node with this stable ID.
/// The app must leave its layout and superlayer to the host while running.
/// Use transparent Surface backgrounds over the portions that show the layer.
pub struct NativeLayerSlot {
    id: String,
    layer: Retained<CALayer>,
}

impl NativeLayerSlot {
    pub fn new(id: impl Into<String>, layer: Retained<CALayer>) -> Self {
        Self {
            id: id.into(),
            layer,
        }
    }
}

define_class!(
    #[unsafe(super = NSView)]
    #[thread_kind = MainThreadOnly]
    #[name = "FaberlineSurfaceLayerView"]
    struct LayerView;

    impl LayerView {
        #[unsafe(method(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<&NSView> {
            // Winit keeps handling mouse, keyboard, IME and accessibility.
            None
        }
    }
);

pub(crate) struct Composition {
    parent: Retained<NSView>,
    view: Retained<LayerView>,
    tree: Retained<CALayer>,
    metal: Retained<CAMetalLayer>,
    crop: Retained<CALayer>,
    slot: NativeLayerSlot,
}

impl Composition {
    pub(crate) fn new(window: &Window, slot: NativeLayerSlot) -> Result<Self, HostError> {
        if slot.layer.superlayer().is_some() {
            return Err(HostError::new("the native slot layer already has a parent"));
        }
        let mtm = MainThreadMarker::new()
            .ok_or_else(|| HostError::new("native layers must be created on the main thread"))?;
        let handle = window
            .window_handle()
            .map_err(|error| HostError::new(error.to_string()))?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return Err(HostError::new("the native slot needs an AppKit window"));
        };
        // The handle borrows the live winit window, whose view is an NSView.
        let parent = unsafe { Retained::retain(handle.ns_view.as_ptr().cast::<NSView>()) }
            .ok_or_else(|| HostError::new("missing AppKit content view"))?;
        // SAFETY: Initialize the NSView subclass on the main thread.
        let view: Retained<LayerView> =
            unsafe { msg_send![LayerView::alloc(mtm), initWithFrame: parent.bounds()] };
        let tree = CALayer::new();
        let metal = CAMetalLayer::new();
        let crop = CALayer::new();
        crop.setMasksToBounds(true);
        tree.addSublayer(&crop);
        tree.addSublayer(&metal);
        view.setLayer(Some(&tree));
        view.setWantsLayer(true);
        parent.addSubview(&view);
        let result = Self {
            parent,
            view,
            tree,
            metal,
            crop,
            slot,
        };
        result.resize(window.scale_factor());
        Ok(result)
    }

    pub(crate) fn surface(
        &self,
        instance: &wgpu::Instance,
    ) -> Result<wgpu::Surface<'static>, HostError> {
        // The Metal backend retains this valid CAMetalLayer. The host drops
        // its surface before it detaches the view and releases the layer tree.
        unsafe {
            instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(
                Retained::as_ptr(&self.metal).cast_mut().cast(),
            ))
        }
        .map_err(|error| HostError::new(error.to_string()))
    }

    pub(crate) fn resize(&self, scale: f64) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.view.setFrame(self.parent.bounds());
        self.tree.setFrame(self.view.bounds());
        self.metal.setFrame(self.view.bounds());
        self.metal.setContentsScale(scale);
        CATransaction::commit();
    }

    pub(crate) fn update<A: Application>(
        &self,
        runtime: &Runtime<A>,
        width: f32,
        height: f32,
        scale: f32,
    ) {
        let layout = runtime
            .dom()
            .by_id(&self.slot.id)
            .and_then(|id| runtime.computed()?.nodes.get(id.index()));
        let frames = layout.and_then(|node| {
            let viewport = Rect::new(0., 0., width, height);
            slot_frames(node.bounds, node.clip.intersect(viewport), height)
        });
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        if let Some((crop, media)) = frames {
            if self.slot.layer.superlayer().is_none() {
                self.crop.addSublayer(&self.slot.layer);
            }
            self.crop.setFrame(crop);
            self.slot.layer.setFrame(media);
            self.slot.layer.setContentsScale(f64::from(scale));
        } else {
            self.slot.layer.removeFromSuperlayer();
        }
        CATransaction::commit();
    }
}

impl Drop for Composition {
    fn drop(&mut self) {
        self.slot.layer.removeFromSuperlayer();
        self.view.removeFromSuperview();
    }
}

fn ns_rect(x: f32, y: f32, width: f32, height: f32) -> NSRect {
    NSRect::new(
        NSPoint::new(f64::from(x), f64::from(y)),
        NSSize::new(f64::from(width), f64::from(height)),
    )
}

fn slot_frames(bounds: Rect, clip: Rect, height: f32) -> Option<(NSRect, NSRect)> {
    let visible = bounds.intersect(clip);
    if visible.width <= 0. || visible.height <= 0. {
        return None;
    }
    let bottom = visible.y + visible.height;
    // Core Animation positions sublayers from the bottom of their parent.
    Some((
        ns_rect(visible.x, height - bottom, visible.width, visible.height),
        ns_rect(
            bounds.x - visible.x,
            bottom - bounds.y - bounds.height,
            bounds.width,
            bounds.height,
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_preserves_unclipped_media_size_and_offsets_its_origin() {
        let bounds = Rect::new(10., 20., 100., 70.);
        let clip = Rect::new(20., 30., 70., 40.);
        assert_eq!(
            slot_frames(bounds, clip, 100.),
            Some((ns_rect(20., 30., 70., 40.), ns_rect(-10., -20., 100., 70.)))
        );
        assert_eq!(slot_frames(bounds, Rect::new(0., 0., 5., 5.), 100.), None);
    }
}
