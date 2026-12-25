//! Brings the window back when the Dock icon is clicked.
//!
//! winit's application delegate doesn't handle "reopen", so the method is
//! added to it here.

use objc2::{
    MainThreadMarker,
    ffi::class_addMethod,
    runtime::{AnyClass, AnyObject, Bool, Imp, Sel},
    sel,
};
use objc2_app_kit::NSApplication;
use std::sync::OnceLock;

static ON_REOPEN: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

extern "C-unwind" fn reopen(_: &AnyObject, _: Sel, _: &AnyObject, _: Bool) -> Bool {
    if let Some(callback) = ON_REOPEN.get() {
        callback();
    }
    Bool::YES
}

/// Call once, after the application delegate exists.
pub fn on_reopen(callback: impl Fn() + Send + Sync + 'static) -> Result<(), &'static str> {
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let delegate = NSApplication::sharedApplication(mtm)
        .delegate()
        .ok_or("no application delegate")?;
    let _ = ON_REOPEN.set(Box::new(callback));
    let object: &AnyObject = (*delegate).as_ref();
    let class: *const AnyClass = object.class();
    // SAFETY: the function's signature matches the type string "B@:@B", which is
    // that of applicationShouldHandleReopen:hasVisibleWindows:.
    let added = unsafe {
        let imp: Imp = std::mem::transmute::<
            extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, Bool) -> Bool,
            Imp,
        >(reopen);
        class_addMethod(
            class.cast_mut(),
            sel!(applicationShouldHandleReopen:hasVisibleWindows:),
            imp,
            c"B@:@B".as_ptr(),
        )
    };
    if added.as_bool() {
        Ok(())
    } else {
        Err("reopen is already handled")
    }
}
