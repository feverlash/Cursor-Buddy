#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod settings_ui;

use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use buddy_pet_rs::art::ALL_NAMES;
use buddy_pet_rs::icon::render_app_icon_rgba;
use buddy_pet_rs::platform::{self, OverlayWindow, VolumeWatcher};
use buddy_pet_rs::pointer::render_pointer;
use buddy_pet_rs::settings::{RotateMode, Settings};
use buddy_pet_rs::sounds;
use buddy_pet_rs::window::{BuddyState, PendingSound, TickInput};
use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, Sink};
use settings_ui::{step_interval, SettingsWindow, UiAction};
use tiny_skia::Pixmap;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState};
use winit::application::ApplicationHandler;
use winit::event::{MouseButton as WinitMouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

struct AudioPlayer {
    tx: Sender<PendingSound>,
}

impl AudioPlayer {
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<PendingSound>();
        thread::spawn(move || {
            let Ok((_stream, handle)) = OutputStream::try_default() else {
                return;
            };
            while let Ok(req) = rx.recv() {
                let pcm = match req {
                    PendingSound::Voice(name) => sounds::voice_samples(&name),
                    PendingSound::Purr => sounds::purr_samples(),
                };
                if let Ok(sink) = Sink::try_new(&handle) {
                    sink.append(SamplesBuffer::new(1, sounds::RATE, pcm));
                    sink.detach();
                }
            }
        });
        Self { tx }
    }

    fn play(&self, req: PendingSound) {
        let _ = self.tx.send(req);
    }
}

/// Generates a crisp 64x64 RGBA tray icon directly from pure-Rust vector math (zero asset files).
fn make_tray_icon() -> Icon {
    Icon::from_rgba(render_app_icon_rgba(64), 64, 64).expect("tray icon")
}

struct MenuIds {
    settings: MenuId,
    pause: CheckMenuItem,
    tricks: MenuId,
    sound: CheckMenuItem,
    fullscreen: CheckMenuItem,
    startup: CheckMenuItem,
    chars: Vec<(String, CheckMenuItem)>,
    sizes: Vec<(f64, CheckMenuItem)>,
    pointers: Vec<(bool, CheckMenuItem)>,
    quit: MenuId,
}

fn build_tray() -> (TrayIcon, MenuIds) {
    let menu = Menu::new();
    let settings_item = MenuItem::new("Settings", true, None);
    let pause_item = CheckMenuItem::new("Pause (hide the cat)", true, false, None);
    let tricks_item = MenuItem::new("Show all tricks", true, None);
    let sound_item = CheckMenuItem::new("Sounds", true, true, None);
    let fs_item = CheckMenuItem::new("Hide in full-screen apps", true, true, None);
    let startup_label = if cfg!(windows) { "Start with Windows" } else { "Start at login" };
    let startup_item = CheckMenuItem::new(startup_label, true, platform::starts_at_login(), None);
    let quit_item = MenuItem::new("Quit", true, None);

    let char_sub = Submenu::new("Colour", true);
    let mut chars = Vec::with_capacity(ALL_NAMES.len());
    for &name in ALL_NAMES {
        let item = CheckMenuItem::new(name, true, false, None);
        let _ = char_sub.append(&item);
        chars.push((name.to_string(), item));
    }

    let size_sub = Submenu::new("Size", true);
    let mut sizes = Vec::new();
    for (lbl, val) in [("Small", 0.7), ("Medium", 1.0), ("Large", 1.4)] {
        let item = CheckMenuItem::new(lbl, true, false, None);
        let _ = size_sub.append(&item);
        sizes.push((val, item));
    }

    let pointer_sub = Submenu::new("Pointer", true);
    let mut pointers = Vec::new();
    for (lbl, themed) in [("Themed", true), ("Normal", false)] {
        let item = CheckMenuItem::new(lbl, true, false, None);
        let _ = pointer_sub.append(&item);
        pointers.push((themed, item));
    }

    let _ = menu.append(&settings_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&pause_item);
    let _ = menu.append(&tricks_item);
    let _ = menu.append(&sound_item);
    let _ = menu.append(&fs_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&char_sub);
    let _ = menu.append(&size_sub);
    let _ = menu.append(&pointer_sub);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&startup_item);
    let _ = menu.append(&quit_item);

    let ids = MenuIds {
        settings: settings_item.id().clone(),
        pause: pause_item,
        tricks: tricks_item.id().clone(),
        sound: sound_item,
        fullscreen: fs_item,
        startup: startup_item,
        chars,
        sizes,
        pointers,
        quit: quit_item.id().clone(),
    };

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Cursor Buddy (Pure Rust)")
        .with_icon(make_tray_icon())
        .with_menu_on_left_click(false)
        .build()
        .expect("tray build");
    (tray, ids)
}

struct App {
    start: Instant,
    next_tick: f64,
    next_rotation: f64,
    dpi: f64,
    buddy: BuddyState,
    overlay: OverlayWindow,
    charm: OverlayWindow,
    charm_colour: String,
    charm_size: u32,
    charm_pm: Pixmap,
    charm_pos: (i32, i32),
    charm_dirty: bool,
    vol: VolumeWatcher,
    audio: AudioPlayer,
    pixmap: Pixmap,
    _tray: TrayIcon,
    menu_ids: MenuIds,
    settings_win: Option<SettingsWindow>,
    open_settings_req: bool,
    last_cached_fullscreen: bool,
}

impl App {
    fn sync_menu(&self) {
        let cfg = &self.buddy.cfg;
        self.menu_ids.pause.set_checked(self.buddy.paused);
        self.menu_ids.sound.set_checked(cfg.sound);
        self.menu_ids.fullscreen.set_checked(cfg.hide_fullscreen);
        self.menu_ids.startup.set_checked(platform::starts_at_login());
        for (name, item) in &self.menu_ids.chars {
            item.set_checked(name == &cfg.colour);
        }
        for (val, item) in &self.menu_ids.sizes {
            item.set_checked((cfg.size - *val).abs() < 0.05);
        }
        for (themed, item) in &self.menu_ids.pointers {
            item.set_checked(cfg.pointer_charm == *themed);
        }
    }

    fn update_charm(&mut self, mx: i32, my: i32) {
        let show = self.buddy.cfg.pointer_charm
            && !self.buddy.paused
            && !(self.buddy.cfg.hide_fullscreen && self.last_cached_fullscreen);
        if !show {
            self.charm.set_visible(false);
            return;
        }
        let sz = (32.0 * self.dpi).round().max(16.0) as u32;
        let off = (12.0 * self.dpi).round() as i32;
        let cx = mx + off;
        let cy = my + off;
        if self.charm_dirty || self.charm_colour != self.buddy.cfg.colour || self.charm_size != sz {
            self.charm_colour = self.buddy.cfg.colour.clone();
            self.charm_size = sz;
            self.charm_pm = render_pointer(&self.charm_colour, sz);
            self.charm_dirty = false;
            self.charm_pos = (cx, cy);
            self.charm.present(&self.charm_pm, cx, cy);
            self.charm.set_visible(true);
            self.charm.move_to(cx, cy);
        } else {
            self.charm.set_visible(true);
            if self.charm_pos != (cx, cy) {
                self.charm_pos = (cx, cy);
                self.charm.move_to(cx, cy);
            }
        }
    }

    fn apply_ui_action(&mut self, action: UiAction, event_loop: &ActiveEventLoop) {
        let now = self.start.elapsed().as_secs_f64();
        let logon = platform::logon_time();
        match action {
            UiAction::SelectChar(name) => {
                if self.buddy.cfg.rotate == RotateMode::Off {
                    self.buddy.cfg.colour = name;
                    self.buddy.cfg.restart_rotation(logon);
                    self.buddy.apply_settings();
                } else {
                    if let Some(pos) = self.buddy.cfg.cast.iter().position(|c| c == &name) {
                        if self.buddy.cfg.cast.len() > 1 {
                            self.buddy.cfg.cast.remove(pos);
                            if name == self.buddy.cfg.colour {
                                if let Some(next) = self.buddy.cfg.next_in_rotation(ALL_NAMES) {
                                    self.buddy.cfg.colour = next;
                                    self.buddy.apply_settings();
                                }
                            }
                        }
                    } else {
                        self.buddy.cfg.cast.push(name);
                    }
                }
                self.buddy.cfg.save();
            }
            UiAction::SetRotate(mode) => {
                self.buddy.cfg.rotate = mode;
                self.buddy.cfg.restart_rotation(logon);
                self.buddy.cfg.save();
            }
            UiAction::StepInterval(delta) => {
                step_interval(&mut self.buddy.cfg, delta);
                self.buddy.cfg.restart_rotation(logon);
                self.buddy.cfg.save();
            }
            UiAction::ToggleAllCast => {
                if self.buddy.cfg.cast.len() == ALL_NAMES.len() {
                    let cur = self.buddy.cfg.colour.clone();
                    self.buddy.cfg.cast = vec![cur];
                } else {
                    self.buddy.cfg.cast = ALL_NAMES.iter().map(|s| (*s).to_string()).collect();
                }
                self.buddy.cfg.save();
            }
            UiAction::SetSize(val) => {
                self.buddy.cfg.size = val;
                self.buddy.cfg.save();
            }
            UiAction::SetPointer(themed) => {
                self.buddy.cfg.pointer_charm = themed;
                self.buddy.cfg.save();
            }
            UiAction::ToggleSound => {
                self.buddy.cfg.sound = !self.buddy.cfg.sound;
                self.buddy.cfg.save();
                if self.buddy.cfg.sound {
                    self.buddy.queue_voice();
                }
            }
            UiAction::ToggleFullscreen => {
                self.buddy.cfg.hide_fullscreen = !self.buddy.cfg.hide_fullscreen;
                self.buddy.cfg.save();
            }
            UiAction::ToggleStartup => {
                let next = !platform::starts_at_login();
                platform::set_start_at_login(next);
                self.buddy.cfg.start_at_login = next;
                self.buddy.cfg.save();
            }
            UiAction::TogglePause => {
                self.buddy.paused = !self.buddy.paused;
            }
            UiAction::ShowTricks => {
                self.buddy.paused = false;
                self.buddy.show_tricks(now);
            }
            UiAction::Quit => {
                event_loop.exit();
                return;
            }
        }
        self.sync_menu();
        if let Some(ref mut win) = self.settings_win {
            win.mark_dirty();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        self.overlay.register_raw_mouse();
        self.sync_menu();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(ref mut win) = self.settings_win else { return };
        if win.id() != id {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.settings_win = None;
            }
            WindowEvent::Resized(_) => win.on_resize(),
            WindowEvent::CursorMoved { position, .. } => win.on_cursor_move(position.x, position.y),
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64 * 42.0,
                    MouseScrollDelta::PixelDelta(p) => p.y,
                };
                win.on_scroll(dy);
            }
            WindowEvent::MouseInput { state: winit::event::ElementState::Pressed, button: WinitMouseButton::Left, .. } => {
                if let Some(act) = win.on_click() {
                    self.apply_ui_action(act, event_loop);
                }
            }
            WindowEvent::RedrawRequested => {
                win.render(&self.buddy.cfg, self.buddy.paused, platform::starts_at_login());
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Drain tray icon & menu events
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                self.open_settings_req = true;
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == self.menu_ids.settings {
                self.open_settings_req = true;
            } else if ev.id == self.menu_ids.pause.id() {
                self.apply_ui_action(UiAction::TogglePause, event_loop);
            } else if ev.id == self.menu_ids.tricks {
                self.apply_ui_action(UiAction::ShowTricks, event_loop);
            } else if ev.id == self.menu_ids.sound.id() {
                self.apply_ui_action(UiAction::ToggleSound, event_loop);
            } else if ev.id == self.menu_ids.fullscreen.id() {
                self.apply_ui_action(UiAction::ToggleFullscreen, event_loop);
            } else if ev.id == self.menu_ids.startup.id() {
                self.apply_ui_action(UiAction::ToggleStartup, event_loop);
            } else if ev.id == self.menu_ids.quit {
                event_loop.exit();
                return;
            } else if let Some((name, _)) = self.menu_ids.chars.iter().find(|(_, it)| it.id() == &ev.id) {
                self.buddy.cfg.colour = name.clone();
                self.buddy.cfg.restart_rotation(platform::logon_time());
                self.buddy.cfg.save();
                self.buddy.apply_settings();
                self.sync_menu();
                if let Some(ref mut win) = self.settings_win {
                    win.mark_dirty();
                }
            } else if let Some((val, _)) = self.menu_ids.sizes.iter().find(|(_, it)| it.id() == &ev.id) {
                self.apply_ui_action(UiAction::SetSize(*val), event_loop);
            } else if let Some((themed, _)) = self.menu_ids.pointers.iter().find(|(_, it)| it.id() == &ev.id) {
                self.apply_ui_action(UiAction::SetPointer(*themed), event_loop);
            }
        }

        if self.open_settings_req {
            self.open_settings_req = false;
            if let Some(ref win) = self.settings_win {
                win.focus();
            } else if let Ok(win) = SettingsWindow::open(event_loop) {
                self.settings_win = Some(win);
                self.overlay.register_raw_mouse();
            }
        }

        let now = self.start.elapsed().as_secs_f64();

        // Check character rotation schedule every 5 seconds
        if now >= self.next_rotation {
            self.next_rotation = now + 5.0;
            if self.buddy.cfg.check_rotation(ALL_NAMES, false, platform::logon_time()) {
                self.buddy.apply_settings();
                self.sync_menu();
                if let Some(ref mut win) = self.settings_win {
                    win.mark_dirty();
                }
            }
        }

        // Pump raw mouse events (no keyboard hooks!)
        let raw_events = self.overlay.pump_raw_mouse();
        if !raw_events.is_empty() {
            for raw in raw_events {
                self.buddy.handle_raw_mouse(raw, now);
            }
            self.next_tick = now;
        }

        let (mx, my) = platform::cursor_pos();
        self.update_charm(mx, my);

        // Strict frame-pacing gate so OS messages never trigger tight re-render loops
        if now < self.next_tick {
            if let Some(ref mut win) = self.settings_win {
                if win.is_dirty() {
                    win.render(&self.buddy.cfg, self.buddy.paused, platform::starts_at_login());
                }
            }
            let wait = (self.next_tick - now).max(0.002);
            event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_secs_f64(wait)));
            return;
        }

        if self.buddy.fullscreen_flag_due {
            self.last_cached_fullscreen = platform::is_fullscreen_active();
        }
        let area = platform::screen_at(mx, my);
        let vol_change = self.vol.poll(now);

        let out = self.buddy.tick(TickInput {
            now,
            dpi: self.dpi,
            mouse_x: mx,
            mouse_y: my,
            left_down: platform::left_button_down(),
            busy_cursor: platform::is_busy_cursor(),
            fullscreen_active: self.last_cached_fullscreen,
            area,
            volume_change: vol_change,
        });

        for snd in self.buddy.pending_sounds.drain(..) {
            self.audio.play(snd);
        }

        self.overlay.set_visible(!out.hidden);
        if out.should_draw {
            if self.pixmap.width() != out.win_size || self.pixmap.height() != out.win_size {
                self.pixmap = Pixmap::new(out.win_size, out.win_size).expect("overlay pixmap");
            }
            self.buddy.render(&mut self.pixmap, out.zoom, self.dpi);
            self.overlay.present(&self.pixmap, out.win_x, out.win_y);
        }

        if let Some(ref mut win) = self.settings_win {
            if win.is_dirty() {
                win.render(&self.buddy.cfg, self.buddy.paused, platform::starts_at_login());
            }
        }

        let pace = out.pace_secs.max(0.016);
        self.next_tick = now + pace;
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_secs_f64(pace)));
    }
}

fn main() {
    // Utility flag used by `bundle-mac.sh` to generate AppIcon.icns directly from `src/icon.rs`.
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--export-icon" {
        let pm = buddy_pet_rs::icon::render_app_icon(1024);
        pm.save_png(&args[2]).expect("save icon png");
        return;
    }

    // Create EventLoop FIRST so winit enables Per-Monitor DPI Awareness V2 before we query DPI,
    // and so OverlayWindow's RegisterRawInputDevices is NOT overwritten by winit's RIDEV_REMOVE!
    let event_loop = EventLoop::new().expect("event loop");
    let mut cfg = Settings::load(ALL_NAMES);
    cfg.check_rotation(ALL_NAMES, true, platform::logon_time());
    let (mx, my) = platform::cursor_pos();
    let overlay = OverlayWindow::new().expect("overlay window");
    let charm = OverlayWindow::new_charm().expect("charm window");
    let (tray, menu_ids) = build_tray();
    let dpi = platform::default_dpi();
    let init_sz = (210.0 * cfg.scale() * dpi).round().max(16.0) as u32;
    let charm_sz = (32.0 * dpi).round().max(16.0) as u32;
    let charm_colour = cfg.colour.clone();
    let charm_pm = render_pointer(&charm_colour, charm_sz);

    let mut app = App {
        start: Instant::now(),
        next_tick: 0.0,
        next_rotation: 5.0,
        dpi,
        buddy: BuddyState::new(cfg, mx, my, 0.0),
        overlay,
        charm,
        charm_colour,
        charm_size: charm_sz,
        charm_pm,
        charm_pos: (i32::MIN, i32::MIN),
        charm_dirty: true,
        vol: VolumeWatcher::new(),
        audio: AudioPlayer::spawn(),
        pixmap: Pixmap::new(init_sz, init_sz).expect("pixmap"),
        _tray: tray,
        menu_ids,
        settings_win: None,
        open_settings_req: false,
        last_cached_fullscreen: false,
    };

    let _ = event_loop.run_app(&mut app);
}
