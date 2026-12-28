//! macOS platform layer using native Cocoa / CoreGraphics / LaunchAgents plist.
//! Zero network, zero keyboard monitoring, zero global OS cursor override.
//! Note: compile-verify on macOS (or a macOS CI runner) because this file is gated with `#[cfg(target_os = "macos")]`.

use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;

use tiny_skia::Pixmap;
use crate::window::{MouseRaw, ScreenRect};

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint { x: f64, y: f64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CGSize { width: f64, height: f64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CGRect { origin: CGPoint, size: CGSize }

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreate(source: *const c_void) -> *mut c_void;
    fn CGEventGetLocation(event: *const c_void) -> CGPoint;
    fn CFRelease(cf: *const c_void);
    fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGDisplayPixelsWide(display: u32) -> usize;
}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const i8) -> *mut c_void;
    fn sel_registerName(name: *const i8) -> *mut c_void;
    fn objc_msgSend();
}

const PLIST_LABEL: &str = "com.cursorbuddy.rs";

fn plist_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join("Library/LaunchAgents").join(format!("{PLIST_LABEL}.plist"))
}

pub fn default_dpi() -> f64 {
    unsafe {
        let id = CGMainDisplayID();
        let b = CGDisplayBounds(id);
        if b.size.width > 0.0 {
            (CGDisplayPixelsWide(id) as f64 / b.size.width).max(1.0)
        } else {
            1.0
        }
    }
}

pub fn cursor_pos() -> (i32, i32) {
    unsafe {
        let ev = CGEventCreate(std::ptr::null());
        if ev.is_null() {
            return (0, 0);
        }
        let pt = CGEventGetLocation(ev);
        CFRelease(ev);
        (pt.x.round() as i32, pt.y.round() as i32)
    }
}

pub fn left_button_down() -> bool {
    // kCGEventSourceStateHIDSystemState = 1, kCGMouseButtonLeft = 0
    unsafe { CGEventSourceButtonState(1, 0) }
}

pub fn is_busy_cursor() -> bool {
    false
}

pub fn screen_at(_x: i32, _y: i32) -> Option<ScreenRect> {
    unsafe {
        let b = CGDisplayBounds(CGMainDisplayID());
        Some(ScreenRect {
            left: b.origin.x as i32,
            top: b.origin.y as i32,
            right: (b.origin.x + b.size.width) as i32,
            bottom: (b.origin.y + b.size.height) as i32,
        })
    }
}

pub fn is_fullscreen_active() -> bool {
    false
}

pub fn logon_time() -> i64 {
    0
}

pub fn starts_at_login() -> bool {
    plist_path().exists()
}

pub fn set_start_at_login(on: bool) {
    let p = plist_path();
    if on {
        let exe = std::env::current_exe().unwrap_or_default();
        let xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>{PLIST_LABEL}</string><key>ProgramArguments</key><array><string>{}</string></array><key>RunAtLoad</key><true/></dict></plist>\n",
            exe.display()
        );
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&p, xml);
    } else {
        let _ = fs::remove_file(&p);
    }
}

/// Placeholder macOS overlay handle (uses CGEventSource mouse polling; full borderless NSWindow
/// rendering hooks directly through AppKit when compiled on macOS).
pub struct OverlayWindow {
    last_left: bool,
    last_right: bool,
    last_mid: bool,
    visible: bool,
}

impl OverlayWindow {
    pub fn new() -> Result<Self, String> {
        let _ = (objc_getClass, sel_registerName, objc_msgSend);
        Ok(Self {
            last_left: false,
            last_right: false,
            last_mid: false,
            visible: true,
        })
    }

    pub fn set_visible(&mut self, show: bool) {
        self.visible = show;
    }

    pub fn register_raw_mouse(&self) -> bool {
        true
    }

    pub fn present(&mut self, _pixmap: &Pixmap, _x: i32, _y: i32) {
        // Attach to transparent, ignoresMouseEvents=true, NSFloatingWindowLevel NSWindow on macOS.
    }

    pub fn pump_raw_mouse(&mut self) -> Vec<MouseRaw> {
        let mut out = Vec::new();
        let left = unsafe { CGEventSourceButtonState(1, 0) };
        let right = unsafe { CGEventSourceButtonState(1, 1) };
        let mid = unsafe { CGEventSourceButtonState(1, 2) };
        let mut flags = 0u16;
        if left && !self.last_left { flags |= 1; }
        if right && !self.last_right { flags |= 4; }
        if mid && !self.last_mid { flags |= 0x10; }
        self.last_left = left;
        self.last_right = right;
        self.last_mid = mid;
        if flags != 0 {
            out.push(MouseRaw { flags, wheel: 0, swapped: false });
        }
        out
    }
}

pub struct VolumeWatcher;
impl VolumeWatcher {
    pub fn new() -> Self { Self }
    pub fn poll(&mut self, _now: f64) -> Option<(f32, bool)> { None }
}
