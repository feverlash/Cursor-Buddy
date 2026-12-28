//! Windows platform layer (layered transparent click-through overlay, mouse-only raw input,
//! busy cursor detection, monitor work area, fullscreen detection, CoreAudio volume watcher,
//! optional Run-key startup entry). Zero keyboard hooks, zero network, zero OS cursor override.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::{Mutex, OnceLock};

use tiny_skia::Pixmap;
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetDeviceCaps,
    GetMonitorInfoW, MonitorFromPoint, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HGDIOBJ, LOGPIXELSX,
    MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
};
use windows_sys::Win32::System::RemoteDesktop::{WTSFreeMemory, WTSQuerySessionInformationW};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RID_INPUT,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::Shell::SHQueryUserNotificationState;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorInfo, GetCursorPos,
    GetSystemMetrics, LoadCursorW, PeekMessageW, RegisterClassW, SetWindowPos, ShowWindow,
    TranslateMessage, UpdateLayeredWindow, CURSORINFO, HWND_TOPMOST, IDC_APPSTARTING, IDC_WAIT,
    MSG, PM_REMOVE, SM_SWAPBUTTON, SWP_NOACTIVATE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE,
    ULW_ALPHA, WM_INPUT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::window::{MouseRaw, ScreenRect};

static RAW_EVENTS: OnceLock<Mutex<Vec<MouseRaw>>> = OnceLock::new();
static WAIT_CURSOR: OnceLock<usize> = OnceLock::new();
static STARTING_CURSOR: OnceLock<usize> = OnceLock::new();

fn raw_queue() -> &'static Mutex<Vec<MouseRaw>> {
    RAW_EVENTS.get_or_init(|| Mutex::new(Vec::new()))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        let header_size = size_of::<RAWINPUTHEADER>() as u32;
        let mut size = 0u32;
        GetRawInputData(lparam as HRAWINPUT, RID_INPUT, null_mut(), &mut size, header_size);
        if size >= header_size + 8 && size < 256 {
            let mut buf = vec![0u8; size as usize];
            if GetRawInputData(
                lparam as HRAWINPUT,
                RID_INPUT,
                buf.as_mut_ptr() as *mut c_void,
                &mut size,
                header_size,
            ) == size
            {
                let h = header_size as usize;
                // Only accept RIM_TYPEMOUSE (dwType == 0)
                let dw_type = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]);
                if dw_type == 0 {
                    let flags = u16::from_ne_bytes([buf[h + 4], buf[h + 5]]);
                    let wheel = i16::from_ne_bytes([buf[h + 6], buf[h + 7]]);
                    let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
                    if let Ok(mut q) = raw_queue().lock() {
                        q.push(MouseRaw { flags, wheel, swapped });
                    }
                }
            }
        }
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub struct OverlayWindow {
    hwnd: HWND,
    mem_dc: *mut c_void,
    dib: *mut c_void,
    dib_bits: *mut u8,
    dib_w: u32,
    dib_h: u32,
    visible: bool,
}

impl OverlayWindow {
    pub fn new() -> Result<Self, String> {
        Self::create_window(true)
    }

    pub fn new_charm() -> Result<Self, String> {
        Self::create_window(false)
    }

    fn create_window(register_raw: bool) -> Result<Self, String> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(null());
            let cls_name = wide("CursorBuddyRsOverlay");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(overlay_wndproc),
                hInstance: hinst,
                lpszClassName: cls_name.as_ptr(),
                ..zeroed()
            };
            RegisterClassW(&wc);
            let title = wide(if register_raw { "Cursor Buddy" } else { "Cursor Buddy Charm" });
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                cls_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                if register_raw { 168 } else { 32 },
                if register_raw { 168 } else { 32 },
                null_mut(),
                null_mut(),
                hinst,
                null(),
            );
            if hwnd.is_null() {
                return Err("CreateWindowExW failed".into());
            }
            if register_raw {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }

            let mem_dc = CreateCompatibleDC(null_mut());
            WAIT_CURSOR.get_or_init(|| LoadCursorW(null_mut(), IDC_WAIT) as usize);
            STARTING_CURSOR.get_or_init(|| LoadCursorW(null_mut(), IDC_APPSTARTING) as usize);

            let s = Self {
                hwnd,
                mem_dc,
                dib: null_mut(),
                dib_bits: null_mut(),
                dib_w: 0,
                dib_h: 0,
                visible: register_raw,
            };
            if register_raw {
                s.register_raw_mouse();
            }
            Ok(s)
        }
    }

    pub fn move_to(&self, x: i32, y: i32) {
        unsafe {
            SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    /// Registers raw mouse input ONLY (UsagePage=1 Generic Desktop, Usage=2 Mouse).
    /// Must be called after `winit::EventLoop::new()`, because winit clears mouse raw input with RIDEV_REMOVE.
    pub fn register_raw_mouse(&self) -> bool {
        unsafe {
            let rid = RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: 2,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: self.hwnd,
            };
            RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0
        }
    }

    pub fn set_visible(&mut self, show: bool) {
        if self.visible != show {
            self.visible = show;
            unsafe {
                ShowWindow(self.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        }
    }

    fn ensure_dib(&mut self, w: u32, h: u32) {
        if self.dib_w == w && self.dib_h == h && !self.dib.is_null() {
            return;
        }
        unsafe {
            if !self.dib.is_null() {
                DeleteObject(self.dib as HGDIOBJ);
                self.dib = null_mut();
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32), // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..zeroed()
                },
                bmiColors: [zeroed(); 1],
            };
            let mut bits: *mut c_void = null_mut();
            let dib = CreateDIBSection(self.mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !dib.is_null() && !bits.is_null() {
                SelectObject(self.mem_dc, dib as HGDIOBJ);
                self.dib = dib as *mut c_void;
                self.dib_bits = bits as *mut u8;
                self.dib_w = w;
                self.dib_h = h;
            }
        }
    }

    pub fn present(&mut self, pixmap: &Pixmap, x: i32, y: i32) {
        let w = pixmap.width();
        let h = pixmap.height();
        if w == 0 || h == 0 {
            return;
        }
        self.ensure_dib(w, h);
        if self.dib_bits.is_null() {
            return;
        }
        // tiny-skia Pixmap stores premultiplied RGBA; Win32 ULW expects premultiplied BGRA.
        let src = pixmap.data();
        unsafe {
            let dst = std::slice::from_raw_parts_mut(self.dib_bits, (w * h * 4) as usize);
            for i in (0..dst.len().min(src.len())).step_by(4) {
                dst[i] = src[i + 2];
                dst[i + 1] = src[i + 1];
                dst[i + 2] = src[i];
                dst[i + 3] = src[i + 3];
            }
            let pt_dst = POINT { x, y };
            let sz = SIZE { cx: w as i32, cy: h as i32 };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &pt_dst,
                &sz,
                self.mem_dc,
                &pt_src,
                COLORREF::default(),
                &blend,
                ULW_ALPHA,
            );
        }
    }

    pub fn pump_raw_mouse(&mut self) -> Vec<MouseRaw> {
        unsafe {
            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, self.hwnd, 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let mut out = Vec::new();
        if let Ok(mut q) = raw_queue().lock() {
            std::mem::swap(&mut out, &mut *q);
        }
        out
    }
}

impl Drop for OverlayWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.dib.is_null() {
                DeleteObject(self.dib as HGDIOBJ);
            }
            if !self.mem_dc.is_null() {
                DeleteDC(self.mem_dc);
            }
            if !self.hwnd.is_null() {
                DestroyWindow(self.hwnd);
            }
        }
    }
}

pub fn default_dpi() -> f64 {
    unsafe {
        let hdc = GetDC(null_mut());
        if hdc.is_null() {
            return 1.0;
        }
        let dpi = GetDeviceCaps(hdc, LOGPIXELSX as i32);
        ReleaseDC(null_mut(), hdc);
        (dpi.max(96) as f64) / 96.0
    }
}

pub fn cursor_pos() -> (i32, i32) {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut p) != 0 {
            (p.x, p.y)
        } else {
            (0, 0)
        }
    }
}

pub fn left_button_down() -> bool {
    unsafe {
        let vk = if GetSystemMetrics(SM_SWAPBUTTON) == 0 { 1 } else { 2 };
        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
    }
}

pub fn is_busy_cursor() -> bool {
    unsafe {
        let mut ci: CURSORINFO = zeroed();
        ci.cbSize = size_of::<CURSORINFO>() as u32;
        if GetCursorInfo(&mut ci) != 0 && !ci.hCursor.is_null() {
            let h = ci.hCursor as usize;
            let w = *WAIT_CURSOR.get().unwrap_or(&0);
            let s = *STARTING_CURSOR.get().unwrap_or(&0);
            return h == w || h == s;
        }
        false
    }
}

pub fn screen_at(x: i32, y: i32) -> Option<ScreenRect> {
    unsafe {
        let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if mon.is_null() {
            return None;
        }
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return None;
        }
        let r: RECT = mi.rcWork;
        Some(ScreenRect {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        })
    }
}

pub fn is_fullscreen_active() -> bool {
    unsafe {
        let mut state: i32 = 0;
        SHQueryUserNotificationState(&mut state) == 0 && matches!(state, 2 | 3 | 4)
    }
}

pub fn logon_time() -> i64 {
    unsafe {
        let mut data: *mut c_void = null_mut();
        let mut size: u32 = 0;
        // WTS_CURRENT_SESSION = -1, WTSSessionInfoEx = 24
        if WTSQuerySessionInformationW(null_mut(), u32::MAX, 24, &mut data as *mut _ as *mut *mut _, &mut size) == 0
            || data.is_null()
        {
            return 0;
        }
        let res = if size >= 208 {
            *(data.cast::<u8>().add(200) as *const i64)
        } else {
            0
        };
        WTSFreeMemory(data);
        res
    }
}

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VAL: &str = "CursorBuddyRs";

fn exe_cmd() -> String {
    let p = std::env::current_exe().unwrap_or_default();
    format!("\"{}\"", p.display())
}

pub fn starts_at_login() -> bool {
    unsafe {
        let key_w = wide(RUN_KEY);
        let val_w = wide(RUN_VAL);
        let mut hkey: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let mut buf = [0u16; 1024];
        let mut len = (buf.len() * 2) as u32;
        let mut ty = 0u32;
        let ok = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            null(),
            &mut ty,
            buf.as_mut_ptr() as *mut u8,
            &mut len,
        ) == 0
            && ty == REG_SZ;
        RegCloseKey(hkey);
        if !ok {
            return false;
        }
        let chars = (len as usize / 2).saturating_sub(1);
        String::from_utf16_lossy(&buf[..chars]) == exe_cmd()
    }
}

pub fn set_start_at_login(on: bool) {
    unsafe {
        let key_w = wide(RUN_KEY);
        let val_w = wide(RUN_VAL);
        let mut hkey: HKEY = null_mut();
        if RegCreateKeyW(HKEY_CURRENT_USER, key_w.as_ptr(), &mut hkey) != 0 {
            return;
        }
        if on {
            let cmd = wide(&exe_cmd());
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_SZ,
                cmd.as_ptr() as *const u8,
                (cmd.len() * 2) as u32,
            );
        } else {
            RegDeleteValueW(hkey, val_w.as_ptr());
        }
        RegCloseKey(hkey);
    }
}

// --- CoreAudio master volume watcher via minimal COM vtables (exact port of VolumeWatcher.cs) ---

const CLSID_MMDEVICE_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const IID_IMMDEVICE_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const IID_IAUDIO_ENDPOINT_VOLUME: GUID = GUID::from_u128(0x5CDF2C82_841E_4546_9722_0CF74078229A);

#[repr(C)]
struct IUnknownVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
struct IMMDeviceEnumeratorVtbl {
    unk: IUnknownVtbl,
    enum_audio_endpoints: unsafe extern "system" fn(*mut c_void, i32, u32, *mut *mut c_void) -> i32,
    get_default_audio_endpoint: unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32,
}

#[repr(C)]
struct IMMDeviceVtbl {
    unk: IUnknownVtbl,
    activate: unsafe extern "system" fn(*mut c_void, *const GUID, u32, *mut c_void, *mut *mut c_void) -> i32,
}

#[repr(C)]
struct IAudioEndpointVolumeVtbl {
    unk: IUnknownVtbl,
    register_cb: *const c_void,
    unregister_cb: *const c_void,
    get_channel_count: *const c_void,
    set_master_vol_db: *const c_void,
    set_master_vol_scalar: *const c_void,
    get_master_vol_db: *const c_void,
    get_master_vol_scalar: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32,
    set_channel_db: *const c_void,
    set_channel_scalar: *const c_void,
    get_channel_db: *const c_void,
    get_channel_scalar: *const c_void,
    set_mute: *const c_void,
    get_mute: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32,
}

pub struct VolumeWatcher {
    ep: *mut c_void,
    next_check: f64,
    next_open: f64,
    last: f32,
    last_mute: bool,
}

impl VolumeWatcher {
    pub fn new() -> Self {
        unsafe {
            CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        }
        Self {
            ep: null_mut(),
            next_check: 0.0,
            next_open: 0.0,
            last: -1.0,
            last_mute: false,
        }
    }

    fn release_ep(&mut self) {
        if !self.ep.is_null() {
            unsafe {
                let vt = *(self.ep as *const *const IUnknownVtbl);
                ((*vt).release)(self.ep);
            }
            self.ep = null_mut();
        }
    }

    fn reopen(&mut self) {
        self.release_ep();
        unsafe {
            let mut en: *mut c_void = null_mut();
            if CoCreateInstance(&CLSID_MMDEVICE_ENUMERATOR, null_mut(), CLSCTX_ALL, &IID_IMMDEVICE_ENUMERATOR, &mut en) != 0
                || en.is_null()
            {
                return;
            }
            let mut dev: *mut c_void = null_mut();
            let en_vt = *(en as *const *const IMMDeviceEnumeratorVtbl);
            // eRender = 0, eMultimedia = 1
            if ((*en_vt).get_default_audio_endpoint)(en, 0, 1, &mut dev) == 0 && !dev.is_null() {
                let mut ep: *mut c_void = null_mut();
                let dev_vt = *(dev as *const *const IMMDeviceVtbl);
                if ((*dev_vt).activate)(dev, &IID_IAUDIO_ENDPOINT_VOLUME, CLSCTX_ALL, null_mut(), &mut ep) == 0
                    && !ep.is_null()
                {
                    self.ep = ep;
                }
                ((*dev_vt).unk.release)(dev);
            }
            ((*en_vt).unk.release)(en);
        }
    }

    pub fn poll(&mut self, now: f64) -> Option<(f32, bool)> {
        if now < self.next_check {
            return None;
        }
        self.next_check = now + 0.08;
        let mut reopened = false;
        if now >= self.next_open {
            self.next_open = now + 4.0;
            self.reopen();
            reopened = true;
        }
        if self.ep.is_null() {
            return None;
        }
        unsafe {
            let vt = *(self.ep as *const *const IAudioEndpointVolumeVtbl);
            let mut vol: f32 = 0.0;
            let mut mute: i32 = 0;
            if ((*vt).get_master_vol_scalar)(self.ep, &mut vol) != 0 || ((*vt).get_mute)(self.ep, &mut mute) != 0 {
                self.release_ep();
                self.last = -1.0;
                return None;
            }
            let m = mute != 0;
            let mut changed = self.last >= 0.0 && ((vol - self.last).abs() > 0.004 || m != self.last_mute);
            if reopened && (vol - self.last).abs() > 0.12 {
                changed = false;
            }
            self.last = vol;
            self.last_mute = m;
            if changed { Some((vol, m)) } else { None }
        }
    }
}

impl Drop for VolumeWatcher {
    fn drop(&mut self) {
        self.release_ep();
    }
}
