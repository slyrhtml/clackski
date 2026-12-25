//! Global keyboard listener built on a listen-only CoreGraphics event tap.
//! It can observe keys but never change or block them, and nothing is stored.

use crate::keys::{self, KeyEvent};
use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicBool, AtomicPtr, Ordering},
    thread,
    time::Duration,
};

type CFMachPortRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CGEventRef = *mut c_void;
type Callback = extern "C" fn(*const c_void, u32, CGEventRef, *mut c_void) -> CGEventRef;

const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FLAGS_CHANGED: u32 = 12;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER: u32 = 0xFFFF_FFFF;
const FIELD_AUTOREPEAT: u32 = 8;
const FIELD_KEYCODE: u32 = 9;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events: u64,
        callback: Callback,
        info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: *const c_void;
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(run_loop: CFRunLoopRef, source: CFRunLoopSourceRef, mode: *const c_void);
    fn CFRunLoopRun();
}

static LISTENING: AtomicBool = AtomicBool::new(false);
static TAP: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

/// True once keystrokes can actually be received.
pub fn is_listening() -> bool {
    LISTENING.load(Ordering::Relaxed)
}

type Handler = Box<dyn Fn(KeyEvent) + Send>;

/// Listens on a background thread. If Input Monitoring permission is missing,
/// asks for it and keeps checking until it is granted.
pub fn listen(handler: impl Fn(KeyEvent) + Send + 'static) {
    let handler: Handler = Box::new(handler);
    thread::Builder::new()
        .name("keyboard".into())
        .spawn(move || unsafe { run(handler) })
        .expect("spawn keyboard thread");
}

unsafe fn run(handler: Handler) {
    unsafe {
        if !CGPreflightListenEventAccess() {
            CGRequestListenEventAccess();
            eprintln!(
                "clackski: waiting for permission. Allow it under System Settings > \
                 Privacy & Security > Input Monitoring, then restart if nothing happens."
            );
            while !CGPreflightListenEventAccess() {
                thread::sleep(Duration::from_secs(1));
            }
        }
        // Lives as long as the process.
        let info = Box::into_raw(Box::new(handler)) as *mut c_void;
        let mask = (1u64 << KEY_DOWN) | (1 << KEY_UP) | (1 << FLAGS_CHANGED);
        let tap = loop {
            // session tap, head insert, listen only
            let tap = CGEventTapCreate(1, 0, 1, mask, on_event, info);
            if !tap.is_null() {
                break tap;
            }
            thread::sleep(Duration::from_secs(2));
        };
        TAP.store(tap, Ordering::SeqCst);
        let source = CFMachPortCreateRunLoopSource(ptr::null(), tap, 0);
        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
        LISTENING.store(true, Ordering::Relaxed);
        CFRunLoopRun();
        LISTENING.store(false, Ordering::Relaxed);
    }
}

extern "C" fn on_event(
    _proxy: *const c_void,
    kind: u32,
    event: CGEventRef,
    info: *mut c_void,
) -> CGEventRef {
    unsafe {
        if kind == TAP_DISABLED_BY_TIMEOUT || kind == TAP_DISABLED_BY_USER {
            CGEventTapEnable(TAP.load(Ordering::SeqCst), true);
            return event;
        }
        let handler = &*(info as *const Handler);
        let code = CGEventGetIntegerValueField(event, FIELD_KEYCODE) as u16;
        let flags = CGEventGetFlags(event);
        let down = match kind {
            KEY_DOWN => Some(true),
            KEY_UP => Some(false),
            FLAGS_CHANGED => keys::modifier_is_down(code, flags),
            _ => None,
        };
        if let Some(down) = down {
            handler(KeyEvent {
                code,
                down,
                repeat: kind == KEY_DOWN
                    && CGEventGetIntegerValueField(event, FIELD_AUTOREPEAT) != 0,
                flags,
            });
        }
    }
    event
}
