//! macOS platform layer using native AppKit (`NSWindow`), CoreGraphics, and LaunchAgents plist.
//! Transparent per-pixel alpha, click-through (`ignoresMouseEvents`), always-on-top floating buddy.
//! Zero network, zero keyboard monitoring, zero global OS cursor override.

use std::ffi::{c_char, c_void, CString};
use std::fs;
use std::mem::transmute;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use tiny_skia::Pixmap;

use crate::window::{MouseRaw, ScreenRect};

type Id = *mut c_void;
type Sel = *mut c_void;
type Bool = i8; // Objective-C BOOL (signed char on x86_64, bool/i8 on arm64 - 0 or 1 fits both)

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGSize {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}

#[link(name = "QuartzCore", kind = "framework")]
extern "C" {}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreate(source: *const c_void) -> *mut c_void;
    fn CGEventGetLocation(event: *const c_void) -> CGPoint;
    fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGDisplayPixelsWide(display: u32) -> usize;
    fn CGGetDisplaysWithPoint(
        point: CGPoint,
        max_displays: u32,
        displays: *mut u32,
        matching_count: *mut u32,
    ) -> i32;
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
    fn CGDataProviderCreateWithData(
        info: *mut c_void,
        data: *const c_void,
        size: usize,
        release_data: Option<unsafe extern "C" fn(*mut c_void, *const c_void, usize)>,
    ) -> *mut c_void;
    fn CGDataProviderRelease(provider: *mut c_void);
    fn CGImageCreate(
        width: usize,
        height: usize,
        bits_per_component: usize,
        bits_per_pixel: usize,
        bytes_per_row: usize,
        space: *mut c_void,
        bitmap_info: u32,
        provider: *mut c_void,
        decode: *const f64,
        should_interpolate: bool,
        intent: i32,
    ) -> *mut c_void;
    fn CGImageRelease(image: *mut c_void);
    fn CFRelease(cf: *const c_void);
}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

unsafe extern "C" fn release_rgba_vec(info: *mut c_void, _data: *const c_void, size: usize) {
    if !info.is_null() {
        let _ = Vec::from_raw_parts(info as *mut u8, size, size);
    }
}

unsafe fn cls(name: &str) -> Id {
    let c = CString::new(name).unwrap();
    objc_getClass(c.as_ptr())
}

unsafe fn sel(name: &str) -> Sel {
    let c = CString::new(name).unwrap();
    sel_registerName(c.as_ptr())
}

unsafe fn msg0_id(obj: Id, s: Sel) -> Id {
    let f: unsafe extern "C" fn(Id, Sel) -> Id = transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg0_void(obj: Id, s: Sel) {
    let f: unsafe extern "C" fn(Id, Sel) = transmute(objc_msgSend as *const ());
    f(obj, s);
}

unsafe fn msg1_void_bool(obj: Id, s: Sel, v: Bool) {
    let f: unsafe extern "C" fn(Id, Sel, Bool) = transmute(objc_msgSend as *const ());
    f(obj, s, v);
}

unsafe fn msg1_void_id(obj: Id, s: Sel, v: Id) {
    let f: unsafe extern "C" fn(Id, Sel, Id) = transmute(objc_msgSend as *const ());
    f(obj, s, v);
}

unsafe fn msg1_void_isize(obj: Id, s: Sel, v: isize) {
    let f: unsafe extern "C" fn(Id, Sel, isize) = transmute(objc_msgSend as *const ());
    f(obj, s, v);
}

unsafe fn msg1_void_usize(obj: Id, s: Sel, v: usize) {
    let f: unsafe extern "C" fn(Id, Sel, usize) = transmute(objc_msgSend as *const ());
    f(obj, s, v);
}

unsafe fn msg1_void_f64(obj: Id, s: Sel, v: f64) {
    let f: unsafe extern "C" fn(Id, Sel, f64) = transmute(objc_msgSend as *const ());
    f(obj, s, v);
}

unsafe fn msg2_void_rect_bool(obj: Id, s: Sel, r: CGRect, display: Bool) {
    let f: unsafe extern "C" fn(Id, Sel, CGRect, Bool) = transmute(objc_msgSend as *const ());
    f(obj, s, r, display);
}

unsafe fn init_window(
    alloc_obj: Id,
    rect: CGRect,
    style_mask: usize,
    backing: usize,
    defer: Bool,
) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, CGRect, usize, usize, Bool) -> Id =
        transmute(objc_msgSend as *const ());
    f(
        alloc_obj,
        sel("initWithContentRect:styleMask:backing:defer:"),
        rect,
        style_mask,
        backing,
        defer,
    )
}

const PLIST_LABEL: &str = "com.cursorbuddy.rs";

fn plist_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home)
        .join("Library/LaunchAgents")
        .join(format!("{PLIST_LABEL}.plist"))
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
        let ev = CGEventCreate(null());
        if ev.is_null() {
            return (0, 0);
        }
        let pt = CGEventGetLocation(ev);
        CFRelease(ev);
        let scale = default_dpi();
        ((pt.x * scale).round() as i32, (pt.y * scale).round() as i32)
    }
}

pub fn left_button_down() -> bool {
    // kCGEventSourceStateHIDSystemState = 1, kCGMouseButtonLeft = 0
    unsafe { CGEventSourceButtonState(1, 0) }
}

pub fn is_busy_cursor() -> bool {
    false
}

pub fn screen_at(x: i32, y: i32) -> Option<ScreenRect> {
    unsafe {
        let scale = default_dpi();
        let pt = CGPoint {
            x: x as f64 / scale,
            y: y as f64 / scale,
        };
        let mut display_id: u32 = 0;
        let mut count: u32 = 0;
        let id = if CGGetDisplaysWithPoint(pt, 1, &mut display_id, &mut count) == 0 && count > 0 {
            display_id
        } else {
            CGMainDisplayID()
        };
        let b = CGDisplayBounds(id);
        Some(ScreenRect {
            left: (b.origin.x * scale).round() as i32,
            top: (b.origin.y * scale).round() as i32,
            right: ((b.origin.x + b.size.width) * scale).round() as i32,
            bottom: ((b.origin.y + b.size.height) * scale).round() as i32,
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
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict>\n\
             <key>Label</key><string>{PLIST_LABEL}</string>\n\
             <key>ProgramArguments</key><array><string>{}</string></array>\n\
             <key>RunAtLoad</key><true/>\n\
             </dict></plist>\n",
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

/// Borderless, transparent, click-through, always-on-top `NSWindow` backed by a `CALayer`.
pub struct OverlayWindow {
    window: Id,
    layer: Id,
    color_space: *mut c_void,
    last_left: bool,
    last_right: bool,
    last_mid: bool,
    last_w: u32,
    last_h: u32,
    visible: bool,
}

impl OverlayWindow {
    pub fn new() -> Result<Self, String> {
        Self::create_window(3, true)
    }

    pub fn new_charm() -> Result<Self, String> {
        Self::create_window(4, false)
    }

    fn create_window(level: isize, start_visible: bool) -> Result<Self, String> {
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let ns_win_cls = cls("NSWindow");
            let ns_color_cls = cls("NSColor");
            if ns_win_cls.is_null() || ns_color_cls.is_null() {
                objc_autoreleasePoolPop(pool);
                return Err("AppKit classes unavailable".into());
            }

            let init_sz = if start_visible { 168.0 } else { 32.0 };
            let init_rect = CGRect {
                origin: CGPoint { x: 0.0, y: 0.0 },
                size: CGSize {
                    width: init_sz,
                    height: init_sz,
                },
            };
            // NSWindowStyleMaskBorderless = 0, NSBackingStoreBuffered = 2, defer = NO
            let alloc_win = msg0_id(ns_win_cls, sel("alloc"));
            let window = init_window(alloc_win, init_rect, 0, 2, 0);
            if window.is_null() {
                objc_autoreleasePoolPop(pool);
                return Err("Failed to create NSWindow".into());
            }

            let clear = msg0_id(ns_color_cls, sel("clearColor"));
            msg1_void_bool(window, sel("setOpaque:"), 0);
            msg1_void_id(window, sel("setBackgroundColor:"), clear);
            msg1_void_bool(window, sel("setHasShadow:"), 0);
            msg1_void_bool(window, sel("setIgnoresMouseEvents:"), 1);
            // NSFloatingWindowLevel = 3 (buddy), 4 (charm strictly above buddy)
            msg1_void_isize(window, sel("setLevel:"), level);
            // CanJoinAllSpaces (1<<0) | Stationary (1<<4) | IgnoresCycle (1<<6)
            msg1_void_usize(window, sel("setCollectionBehavior:"), (1 << 0) | (1 << 4) | (1 << 6));
            msg1_void_bool(window, sel("setReleasedWhenClosed:"), 0);

            let content = msg0_id(window, sel("contentView"));
            msg1_void_bool(content, sel("setWantsLayer:"), 1);
            let layer = msg0_id(content, sel("layer"));
            if !layer.is_null() {
                msg0_id(layer, sel("retain"));
                let scale = default_dpi();
                msg1_void_f64(layer, sel("setContentsScale:"), scale);
            }

            if start_visible {
                msg0_void(window, sel("orderFrontRegardless"));
            }
            let color_space = CGColorSpaceCreateDeviceRGB();
            objc_autoreleasePoolPop(pool);

            Ok(Self {
                window,
                layer,
                color_space,
                last_left: false,
                last_right: false,
                last_mid: false,
                last_w: 0,
                last_h: 0,
                visible: start_visible,
            })
        }
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        if self.last_w == 0 || self.last_h == 0 {
            return;
        }
        let scale = default_dpi();
        let lx = x as f64 / scale;
        let ly = y as f64 / scale;
        let lw = self.last_w as f64 / scale;
        let lh = self.last_h as f64 / scale;
        let main_h = unsafe { CGDisplayBounds(CGMainDisplayID()).size.height };
        let frame = CGRect {
            origin: CGPoint {
                x: lx,
                y: main_h - ly - lh,
            },
            size: CGSize {
                width: lw,
                height: lh,
            },
        };
        unsafe {
            let pool = objc_autoreleasePoolPush();
            msg2_void_rect_bool(self.window, sel("setFrame:display:"), frame, 0);
            objc_autoreleasePoolPop(pool);
        }
    }

    pub fn set_visible(&mut self, show: bool) {
        if self.visible == show {
            return;
        }
        self.visible = show;
        unsafe {
            let pool = objc_autoreleasePoolPush();
            if show {
                msg0_void(self.window, sel("orderFrontRegardless"));
            } else {
                msg1_void_id(self.window, sel("orderOut:"), null_mut());
            }
            objc_autoreleasePoolPop(pool);
        }
    }

    /// macOS does not hijack raw mouse registration like Windows `winit`.
    pub fn register_raw_mouse(&self) -> bool {
        true
    }

    pub fn present(&mut self, pixmap: &Pixmap, x: i32, y: i32) {
        let w = pixmap.width();
        let h = pixmap.height();
        if w == 0 || h == 0 || self.layer.is_null() || self.color_space.is_null() {
            return;
        }
        self.last_w = w;
        self.last_h = h;
        // Convert top-left physical pixels back to AppKit logical points (bottom-left origin).
        let scale = default_dpi();
        let lx = x as f64 / scale;
        let ly = y as f64 / scale;
        let lw = w as f64 / scale;
        let lh = h as f64 / scale;
        let main_h = unsafe { CGDisplayBounds(CGMainDisplayID()).size.height };
        let frame = CGRect {
            origin: CGPoint {
                x: lx,
                y: main_h - ly - lh,
            },
            size: CGSize {
                width: lw,
                height: lh,
            },
        };

        // Hand owned copy of premultiplied RGBA bytes to CoreGraphics; released safely via callback.
        let mut owned = pixmap.data().to_vec();
        let len = owned.len();
        let ptr = owned.as_mut_ptr();
        std::mem::forget(owned);

        unsafe {
            let pool = objc_autoreleasePoolPush();
            let provider = CGDataProviderCreateWithData(
                ptr as *mut c_void,
                ptr as *const c_void,
                len,
                Some(release_rgba_vec),
            );
            if provider.is_null() {
                release_rgba_vec(ptr as *mut c_void, ptr as *const c_void, len);
                objc_autoreleasePoolPop(pool);
                return;
            }
            // kCGImageAlphaPremultipliedLast (1) | kCGBitmapByteOrder32Big (4 << 12) = exact [R, G, B, A]
            let bitmap_info = 1u32 | (4u32 << 12);
            let image = CGImageCreate(
                w as usize,
                h as usize,
                8,
                32,
                (w * 4) as usize,
                self.color_space,
                bitmap_info,
                provider,
                null(),
                true,
                0,
            );
            CGDataProviderRelease(provider);
            if !image.is_null() {
                msg1_void_f64(self.layer, sel("setContentsScale:"), scale);
                msg1_void_id(self.layer, sel("setContents:"), image);
                CGImageRelease(image);
            }
            msg2_void_rect_bool(self.window, sel("setFrame:display:"), frame, 0);
            objc_autoreleasePoolPop(pool);
        }
    }

    pub fn pump_raw_mouse(&mut self) -> Vec<MouseRaw> {
        let mut out = Vec::new();
        let left = unsafe { CGEventSourceButtonState(1, 0) };
        let right = unsafe { CGEventSourceButtonState(1, 1) };
        let mid = unsafe { CGEventSourceButtonState(1, 2) };
        let mut flags = 0u16;
        if left && !self.last_left {
            flags |= 1;
        }
        if right && !self.last_right {
            flags |= 4;
        }
        if mid && !self.last_mid {
            flags |= 0x10;
        }
        self.last_left = left;
        self.last_right = right;
        self.last_mid = mid;
        if flags != 0 {
            out.push(MouseRaw {
                flags,
                wheel: 0,
                swapped: false,
            });
        }
        out
    }
}

impl Drop for OverlayWindow {
    fn drop(&mut self) {
        unsafe {
            let pool = objc_autoreleasePoolPush();
            if !self.window.is_null() {
                msg1_void_id(self.window, sel("orderOut:"), null_mut());
                msg0_void(self.window, sel("close"));
                msg0_void(self.window, sel("release"));
            }
            if !self.layer.is_null() {
                msg0_void(self.layer, sel("release"));
            }
            if !self.color_space.is_null() {
                CGColorSpaceRelease(self.color_space);
            }
            objc_autoreleasePoolPop(pool);
        }
    }
}

pub struct VolumeWatcher;

impl VolumeWatcher {
    pub fn new() -> Self {
        Self
    }
    pub fn poll(&mut self, _now: f64) -> Option<(f32, bool)> {
        None
    }
}
