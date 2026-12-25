//! The frosted glass: macOS blurs whatever is behind the window's pixels.
//!
//! This is the window-server blur that terminal apps use. Unlike
//! `NSVisualEffectView` it adds no grey of its own, so how see-through the
//! panel is depends only on the tint we paint. The call is not a public API.

use objc2_app_kit::NSView;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::c_void;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGSMainConnectionID() -> *mut c_void;
    fn CGSSetWindowBackgroundBlurRadius(connection: *mut c_void, window: isize, radius: i64)
    -> i32;
}

/// Blurs behind the window wherever it is not fully transparent, so rounded
/// corners come from what is painted. The window must be transparent.
pub fn install(window: &impl HasWindowHandle, radius: i64) -> Result<(), &'static str> {
    let handle = window.window_handle().map_err(|_| "no window handle")?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err("not an AppKit window");
    };
    // SAFETY: the handle points at the window's live content view, and this
    // runs on the main thread during setup.
    let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
    let window = view.window().ok_or("no window")?;
    // SAFETY: plain window-server calls with a valid window number.
    let status = unsafe {
        CGSSetWindowBackgroundBlurRadius(CGSMainConnectionID(), window.windowNumber(), radius)
    };
    if status == 0 {
        Ok(())
    } else {
        Err("the window server refused the blur")
    }
}
