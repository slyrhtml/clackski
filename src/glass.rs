//! The frosted-glass backdrop: a native blur view behind what egui draws.

use block2::RcBlock;
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained, runtime::Bool};
use objc2_app_kit::{
    NSBezierPath, NSColor, NSImage, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
    NSVisualEffectState, NSVisualEffectView, NSWindowOrderingMode,
};
use objc2_foundation::NSRect;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

fn content_view(window: &impl HasWindowHandle) -> Result<&NSView, &'static str> {
    let handle = window.window_handle().map_err(|_| "no window handle")?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err("not an AppKit window");
    };
    // SAFETY: the handle points at the window's live content view, which the
    // app only touches from the main thread.
    Ok(unsafe { handle.ns_view.cast().as_ref() })
}

fn blur_view(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSVisualEffectView> {
    let view = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), frame);
    view.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    // Stay frosted when another app is in front.
    view.setState(NSVisualEffectState::Active);
    view
}

/// Blurs whatever is behind the window, clipped to rounded corners. The window
/// must be transparent and a fixed size.
pub fn install(window: &impl HasWindowHandle, radius: f64) -> Result<(), &'static str> {
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let content = content_view(window)?;
    let frame_view = unsafe { content.superview() }.ok_or("no frame view")?;

    let bounds = content.frame();
    let effect = blur_view(mtm, bounds);
    effect.setMaterial(NSVisualEffectMaterial::HUDWindow);

    let draw = RcBlock::new(move |rect: NSRect| {
        NSColor::blackColor().setFill();
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius).fill();
        Bool::YES
    });
    let mask = NSImage::imageWithSize_flipped_drawingHandler(bounds.size, false, &draw);
    effect.setMaskImage(Some(&mask));

    frame_view.addSubview_positioned_relativeTo(
        &effect,
        NSWindowOrderingMode::Below,
        Some(content),
    );
    if let Some(window) = content.window() {
        window.invalidateShadow();
    }
    Ok(())
}
