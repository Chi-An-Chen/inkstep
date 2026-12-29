//! Windows x64 host. Mouse-only raw input wakes the core, never consumes
//! another app's messages. The hidden tray owner is separate from the visible
//! no-activate window so the latter can stay entirely click-through.
mod preferences;
use crate::{Input, Output, Pet};
use inkstep_core::{CANCEL, INHIBITED, PAUSED, PLAYFUL, PREVIEW};
use preferences::Preferences;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows_sys::core::w;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{
        LibraryLoader::GetModuleHandleW,
        Threading::{
            CreateMutexW, OpenProcess, QueryFullProcessImageNameW,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
    },
    UI::{
        HiDpi::*,
        Input::{
            KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON},
            *,
        },
        Shell::*,
        WindowsAndMessaging::*,
    },
};

const TRAY: u32 = WM_APP + 1;
const MENU: u32 = WM_APP + 2;
const REFRESH: u32 = WM_APP + 3;
const RESTORE_TRAY: u32 = WM_APP + 4;
const TIMER: usize = 1;
const KEY_SELECT: u32 = NIN_SELECT | NINF_KEY;
static SHELL_RESTART: AtomicU32 = AtomicU32::new(0);

// No pointer to App crosses the window-proc boundary. System messages may
// arrive synchronously during Win32 calls, including the tray's modal menu.
unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        TRAY => {
            // Shell v4 includes the icon ID in the high word. The fallback
            // legacy callback sends only a mouse message in lParam.
            let code = lp as u32;
            if matches!(code & 0xffff, NIN_SELECT | KEY_SELECT | WM_CONTEXTMENU)
                || matches!(code, WM_LBUTTONUP | WM_RBUTTONUP)
            {
                PostMessageW(hwnd, MENU, 0, 0);
            }
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_POWERBROADCAST => {
            PostMessageW(hwnd, REFRESH, 0, 0);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ if msg != 0 && msg == SHELL_RESTART.load(Ordering::Relaxed) => {
            PostMessageW(hwnd, RESTORE_TRAY, 0, 0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn window(class: *const u16, proc: WNDPROC, style: u32) -> Result<HWND, &'static str> {
    let module = GetModuleHandleW(null());
    let wc = WNDCLASSW {
        lpfnWndProc: proc,
        hInstance: module,
        lpszClassName: class,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err("無法註冊視窗。");
    }
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW | style,
        class,
        w!("Inkstep"),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        module,
        null(),
    );
    if hwnd.is_null() {
        Err("無法建立視窗。")
    } else {
        Ok(hwnd)
    }
}

// A single reusable, top-down, premultiplied BGRA bitmap. Select the original
// bitmap back before deleting the DIB or passing it to CreateIconIndirect.
struct Dib {
    bitmap: HBITMAP,
    bits: *mut u8,
    side: u32,
}
impl Dib {
    unsafe fn new(side: u32) -> Option<Self> {
        if !(1..=2048).contains(&side) {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side as i32,
                biHeight: -(side as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            return None;
        }
        Some(Self {
            bitmap,
            bits: bits.cast(),
            side,
        })
    }

    unsafe fn fill(&self, pixels: &[u8]) {
        assert_eq!(pixels.len(), self.side as usize * self.side as usize * 4);
        GdiFlush();
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), self.bits, pixels.len());
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.bitmap);
        }
    }
}

unsafe fn make_icon(pet: &mut Pet) -> Option<HICON> {
    // Resource 1 contains optically aligned sizes for the tray and Explorer.
    let icon = LoadImageW(
        GetModuleHandleW(null()),
        std::ptr::without_provenance(1),
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_DEFAULTCOLOR,
    );
    if !icon.is_null() {
        return Some(icon);
    }
    // The optional resource compiler may be missing on a local source build.
    let color = Dib::new(32)?;
    color.fill(pet.pixels(0, 32));
    let mask = CreateBitmap(32, 32, 1, 1, [0u8; 128].as_ptr().cast());
    if mask.is_null() {
        return None;
    }
    let icon = CreateIconIndirect(&ICONINFO {
        fIcon: 1,
        hbmMask: mask,
        hbmColor: color.bitmap,
        ..Default::default()
    });
    DeleteObject(mask);
    (!icon.is_null()).then_some(icon)
}

struct Overlay {
    hwnd: HWND,
    dc: HDC,
    dib: Option<Dib>,
    last: Option<(u32, u8, i32, i32)>,
}
impl Overlay {
    unsafe fn new() -> Result<Self, &'static str> {
        let hwnd = window(
            w!("Inkstep.Paint"),
            Some(overlay_proc),
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
        )?;
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err("無法建立透明畫布。");
        }
        Ok(Self {
            hwnd,
            dc,
            dib: None,
            last: None,
        })
    }

    unsafe fn hide(&mut self) {
        if self.last.take().is_some() {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    unsafe fn paint(&mut self, pet: &mut Pet, output: &Output) {
        let Output {
            side,
            sprite,
            alpha,
            ..
        } = *output;
        if alpha == 0 || side == 0 {
            self.hide();
            return;
        }
        let x = output.x.round() as i32;
        let y = output.y.round() as i32;
        let resized = self.dib.as_ref().is_none_or(|dib| dib.side != side);
        if resized {
            self.dib = Dib::new(side);
        }
        let Some(dib) = &self.dib else {
            self.hide();
            return;
        };
        let prev = self.last;
        let updated = resized || prev.is_none_or(|p| p.0 != sprite);
        if updated {
            dib.fill(pet.pixels(sprite, side as usize));
        }
        let ok = if updated || prev.is_none_or(|p| p.1 != alpha) {
            let n = side as i32;
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: alpha,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let old = SelectObject(self.dc, dib.bitmap);
            let ok = UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &POINT { x, y },
                &SIZE { cx: n, cy: n },
                self.dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            );
            SelectObject(self.dc, old);
            ok
        } else if prev.is_some_and(|p| (p.2, p.3) != (x, y)) {
            SetWindowPos(
                self.hwnd,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
            )
        } else {
            return;
        };
        if ok == 0 {
            self.hide();
            return;
        }
        if prev.is_none() {
            ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
        self.last = Some((sprite, alpha, x, y));
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            DeleteDC(self.dc);
        }
    }
}

unsafe fn tray(host: HWND, icon: HICON, operation: u32, paused: bool) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: host,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: TRAY,
        hIcon: icon,
        ..Default::default()
    };
    let tip = if paused {
        "Inkstep · 暫停中"
    } else {
        "Inkstep · 黑貓游標"
    };
    for (dst, src) in data.szTip.iter_mut().zip(tip.encode_utf16()) {
        *dst = src;
    }
    let ok = Shell_NotifyIconW(operation, &data) != 0;
    if ok && operation == NIM_ADD {
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        Shell_NotifyIconW(NIM_SETVERSION, &data);
    }
    ok
}

// Register *only* HID generic desktop mouse. No keyboard, global hook,
// suppression of legacy input, or change to the user's system cursor.
unsafe fn listen(host: HWND, enable: bool) -> bool {
    let mouse = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: if enable {
            RIDEV_INPUTSINK
        } else {
            RIDEV_REMOVE
        },
        hwndTarget: if enable { host } else { null_mut() },
    };
    RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0
}

unsafe fn mouse_event(handle: LPARAM) -> (u32, f64) {
    let mut raw = RAWINPUT::default();
    let mut bytes = size_of::<RAWINPUT>() as u32;
    let copied = GetRawInputData(
        handle as HRAWINPUT,
        RID_INPUT,
        (&mut raw as *mut RAWINPUT).cast(),
        &mut bytes,
        size_of::<RAWINPUTHEADER>() as u32,
    );
    if copied == u32::MAX
        || copied < (size_of::<RAWINPUTHEADER>() + size_of::<RAWMOUSE>()) as u32
        || raw.header.dwType != RIM_TYPEMOUSE
    {
        return (0, 0.);
    }
    let info = raw.data.mouse.Anonymous.Anonymous;
    let flags = info.usButtonFlags as u32;
    let scroll = if flags & (RI_MOUSE_WHEEL | RI_MOUSE_HWHEEL) != 0 {
        f64::from(info.usButtonData as i16) / f64::from(WHEEL_DELTA)
    } else {
        0.
    };
    (flags, scroll)
}

unsafe fn buttons(edges: u32) -> u32 {
    let mut result = 0;
    // A quick click may already be up by the time the down message is read.
    // Prefer each packet's edge and resample all other physical buttons.
    for (bit, btn, down, up) in [
        (
            1,
            VK_LBUTTON,
            RI_MOUSE_LEFT_BUTTON_DOWN,
            RI_MOUSE_LEFT_BUTTON_UP,
        ),
        (
            2,
            VK_RBUTTON,
            RI_MOUSE_RIGHT_BUTTON_DOWN,
            RI_MOUSE_RIGHT_BUTTON_UP,
        ),
        (
            4,
            VK_MBUTTON,
            RI_MOUSE_MIDDLE_BUTTON_DOWN,
            RI_MOUSE_MIDDLE_BUTTON_UP,
        ),
    ] {
        if edges & up == 0 && (edges & down != 0 || GetAsyncKeyState(i32::from(btn)) < 0) {
            result |= bit;
        }
    }
    result
}

// The tray and its overflow panel can take focus before the menu opens. Keep
// only the last application window, never a history or a window title.
#[derive(Default)]
struct Foreground {
    observed: HWND,
    window: HWND,
    pid: u32,
    name: Option<String>,
}

impl Foreground {
    unsafe fn observe(&mut self, fg: HWND, host: HWND, need_name: bool) {
        if fg.is_null() || fg == host || fg == self.observed {
            return;
        }
        self.observed = fg;
        let mut class = [0u16; 64];
        let n = GetClassNameW(fg, class.as_mut_ptr(), class.len() as i32).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        match class.as_str() {
            "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland" => return,
            "WorkerW" | "Progman" => {
                self.window = null_mut();
                self.pid = 0;
                self.name = None;
                return;
            }
            _ => {}
        }
        let mut pid = 0;
        GetWindowThreadProcessId(fg, &mut pid);
        self.window = fg;
        self.pid = pid;
        // No process lookup during ordinary pointer tracking until the user
        // has opted in by excluding an app.
        self.name = if need_name {
            executable_name(pid)
        } else {
            None
        };
    }

    unsafe fn menu_target(&mut self, host: HWND) -> Option<String> {
        self.observe(GetForegroundWindow(), host, false);
        let mut pid = 0;
        if self.window.is_null()
            || IsWindowVisible(self.window) == 0
            || IsIconic(self.window) != 0
            || GetWindowThreadProcessId(self.window, &mut pid) == 0
            || pid != self.pid
        {
            *self = Self::default();
            return None;
        }
        self.name = executable_name(pid);
        self.name.clone()
    }
}

unsafe fn executable_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return None;
    }
    // QueryFullProcessImageNameW requires space for the whole path. Only
    // decode the final component. No process handle or path is retained.
    let mut path = vec![0u16; 32 * 1024];
    let mut length = path.len() as u32;
    let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut length);
    CloseHandle(process);
    if ok == 0 {
        return None;
    }
    preferences::process_name(&path[..length as usize])
}

unsafe fn inhibit(fg: HWND, monitor: RECT) -> bool {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    if GetGUIThreadInfo(0, &mut info) != 0
        && info.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE) != 0
    {
        return true;
    }
    if fg.is_null() || fg == GetShellWindow() {
        return false;
    }
    let mut bounds = RECT::default();
    if GetWindowRect(fg, &mut bounds) == 0
        || bounds.left > monitor.left
        || bounds.top > monitor.top
        || bounds.right < monitor.right
        || bounds.bottom < monitor.bottom
        || GetWindowLongW(fg, GWL_STYLE) as u32 & WS_CAPTION != 0
    {
        return false;
    }
    // The desktop's WorkerW window can cover all monitors.
    let mut class = [0u16; 32];
    let n = GetClassNameW(fg, class.as_mut_ptr(), class.len() as i32).max(0) as usize;
    !class[..n].iter().copied().eq("WorkerW".encode_utf16())
        && !class[..n].iter().copied().eq("Progman".encode_utf16())
}

unsafe fn sample(edges: u32, fg: HWND, preview: bool) -> Option<Input> {
    let mut cursor = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    if GetCursorInfo(&mut cursor) == 0 {
        return None;
    }
    let point = cursor.ptScreenPos;
    let screen = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(screen, &mut monitor) == 0 {
        return None;
    }
    let (mut dx, mut dy) = (96, 96);
    if GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) < 0 || dx == 0 {
        dx = 96;
    }
    let work = monitor.rcWork;
    // Keep the taskbar clear. The explicit audition may start with the
    // pointer over the tray, just as on the Mac menu bar.
    let in_work = point.x >= work.left
        && point.x < work.right
        && point.y >= work.top
        && point.y < work.bottom;
    let hidden = cursor.flags & CURSOR_SHOWING == 0
        || (!preview && !in_work)
        || inhibit(fg, monitor.rcMonitor);
    Some(Input {
        x: point.x as f64,
        y: point.y as f64,
        left: work.left as f64,
        top: work.top as f64,
        right: work.right as f64,
        bottom: work.bottom as f64,
        scale: dx as f64 / 96.,
        buttons: buttons(edges),
        flags: if hidden { INHIBITED } else { 0 },
        ..Default::default()
    })
}

unsafe fn show_menu(app: &App, target: Option<&str>) -> i32 {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return 0;
    }
    let checked = |on| if on { MF_CHECKED } else { MF_UNCHECKED };
    let host = app.host;
    let paused = app.paused;
    let play = app.prefs.playful;
    let size = app.prefs.size;
    let excluded = target.is_some_and(|name| app.prefs.excluded.contains(name));
    let demo = if app.preview {
        w!("停止試演")
    } else {
        w!("試演所有動作")
    };
    AppendMenuW(
        menu,
        MF_STRING,
        1,
        if paused {
            w!("繼續跟隨")
        } else {
            w!("暫停跟隨")
        },
    );
    AppendMenuW(
        menu,
        if paused || excluded {
            MF_GRAYED
        } else {
            MF_STRING
        },
        2,
        demo,
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, checked(!play), 3, w!("輕巧"));
    AppendMenuW(menu, checked(play), 4, w!("活潑"));
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, checked(size == 0), 5, w!("小"));
    AppendMenuW(menu, checked(size == 1), 6, w!("標準"));
    AppendMenuW(menu, checked(size == 2), 7, w!("大"));
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    if let Some(name) = target {
        let label: Vec<u16> = format!("在 {} 隱藏\0", name.replace('&', "&&"))
            .encode_utf16()
            .collect();
        AppendMenuW(menu, checked(excluded), 9, label.as_ptr());
    }
    if app.save_failed {
        AppendMenuW(menu, MF_GRAYED, 0, w!("部分設定無法儲存，僅本次有效"));
    }
    AppendMenuW(menu, MF_STRING, 8, w!("結束 Inkstep"));
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    // Only a deliberate tray click may activate the hidden menu owner.
    SetForegroundWindow(host);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
        p.x,
        p.y,
        0,
        host,
        null(),
    );
    PostMessageW(host, WM_NULL, 0, 0);
    DestroyMenu(menu);
    cmd
}

struct App {
    host: HWND,
    icon: HICON,
    pet: Pet,
    overlay: Overlay,
    start: Instant,
    last: Instant,
    due: Option<Instant>,
    prefs: Preferences,
    foreground: Foreground,
    save_failed: bool,
    paused: bool,
    preview: bool,
    raw: bool,
}

fn next_delay(raw: bool, paused: bool, buttons: u32, out: Output) -> u32 {
    if paused {
        return 0;
    }
    let limit = if !raw {
        // Without raw events we must poll. Back off only when entirely hidden
        // and motionless. Keep short timers during a drag and for animation.
        if out.alpha == 0 && out.next_ms == 0 && buttons == 0 {
            66
        } else {
            33
        }
    } else if out.alpha != 0 {
        500
    } else {
        0
    };
    match (out.next_ms, limit) {
        (0, n) | (n, 0) => n,
        (a, b) => a.min(b),
    }
}

// Pass a valid neutral view when no display was sampled. An invalid view
// would reset the engine before it can carry the drag across a focus change.
fn inhibited_input(edges: u32) -> Input {
    let down = RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_MIDDLE_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN;
    Input {
        flags: INHIBITED,
        right: 1000.,
        bottom: 1000.,
        scale: 1.,
        buttons: u32::from(edges & down != 0),
        ..Default::default()
    }
}

#[test]
fn crossing_an_excluded_app_does_not_turn_mouse_up_into_a_paw() {
    let mut engine = inkstep_core::Engine::default();
    engine.update(inhibited_input(RI_MOUSE_LEFT_BUTTON_DOWN));
    let mut active = Input {
        x: 450.,
        y: 450.,
        flags: PLAYFUL,
        buttons: 1,
        now: 0.04,
        ..inhibited_input(0)
    };
    assert_eq!(engine.update(active).alpha, 0);
    active.now = 0.09;
    active.buttons = 0;
    assert_eq!(engine.update(active).alpha, 0);
    active.x += 60.;
    active.now = 0.15;
    assert!(engine.update(active).alpha > 0);
}

#[test]
fn hidden_wakeups_never_delay_animation_or_run_while_paused() {
    let hidden = Output::default();
    let moving = Output {
        alpha: 255,
        next_ms: 16,
        ..hidden
    };
    let asleep = Output {
        alpha: 255,
        ..hidden
    };
    assert_eq!(next_delay(true, false, 0, hidden), 0);
    assert_eq!(next_delay(true, false, 0, asleep), 500);
    assert_eq!(next_delay(false, false, 0, hidden), 66);
    assert_eq!(next_delay(false, false, 1, hidden), 33);
    for raw in [true, false] {
        assert_eq!(next_delay(raw, false, 0, moving), 16);
        assert_eq!(next_delay(raw, true, 0, moving), 0);
    }
}

impl App {
    unsafe fn start() -> Result<Self, &'static str> {
        let host = window(w!("Inkstep.Tray"), Some(host_proc), 0)?;
        let overlay = Overlay::new()?;
        let mut pet = Pet::new();
        let icon = make_icon(&mut pet).ok_or("無法載入小貓圖示。")?;
        let start = Instant::now();
        let mut app = Self {
            host,
            icon,
            pet,
            overlay,
            start,
            last: start,
            due: None,
            prefs: Preferences::load(),
            foreground: Foreground::default(),
            save_failed: false,
            paused: false,
            preview: false,
            raw: false,
        };
        if !tray(host, icon, NIM_ADD, false) {
            return Err("無法在系統匣建立選單。");
        }
        app.raw = listen(host, true);
        Ok(app)
    }

    unsafe fn schedule(&mut self, ms: u32) {
        let due = Instant::now() + Duration::from_millis(ms.into());
        // Millisecond rounding must not make a high-rate mouse repeatedly
        // cancel and reset a timer that's already due on the same frame.
        if ms != 0
            && self
                .due
                .is_some_and(|d| d <= due + Duration::from_millis(1))
        {
            return;
        }
        if self.due.take().is_some() {
            KillTimer(self.host, TIMER);
        }
        if ms > 0 && SetTimer(self.host, TIMER, ms, None) != 0 {
            self.due = Some(due);
        }
    }

    unsafe fn tick(&mut self, command: u32, edges: u32, scroll: f64) {
        let fg = GetForegroundWindow();
        self.foreground
            .observe(fg, self.host, !self.prefs.excluded.is_empty());
        let excluded = self
            .foreground
            .name
            .as_ref()
            .is_some_and(|name| self.prefs.excluded.contains(name));
        // Do not sample the pointer, buttons, display or DPI while an
        // exclusion is active. The next input checks the foreground again.
        let mut frame = if self.paused || excluded {
            None
        } else {
            sample(edges, fg, self.preview || command == PREVIEW)
        }
        .unwrap_or_else(|| inhibited_input(edges));
        self.last = Instant::now();
        frame.now = self.last.duration_since(self.start).as_secs_f64();
        frame.size = self.prefs.size;
        if self.paused {
            frame.flags |= PAUSED;
        }
        if self.prefs.playful {
            frame.flags |= PLAYFUL;
        }
        frame.scroll = scroll;
        frame.command = command;
        let out = self.pet.update(frame);
        self.preview = out.preview;
        self.overlay.paint(&mut self.pet, &out);
        // Raw input wakes a hidden cat immediately, no background animation.
        // While visible, occasionally check for a foreground full-screen switch
        // or cursor hidden by another app. Fall back to mouse-only polling if
        // raw input registration failed.
        self.schedule(next_delay(self.raw, self.paused, frame.buttons, out));
    }

    unsafe fn menu(&mut self) -> bool {
        self.overlay.hide();
        self.schedule(0);
        let mut command = 0;
        let target = self.foreground.menu_target(self.host);
        let selection = show_menu(self, target.as_deref());
        tray(self.host, self.icon, NIM_SETFOCUS, false);
        match selection {
            1 => {
                self.paused = !self.paused;
                if self.paused {
                    if self.raw {
                        listen(self.host, false);
                    }
                    self.raw = false;
                    command = CANCEL;
                } else {
                    self.raw = listen(self.host, true);
                }
                tray(self.host, self.icon, NIM_MODIFY, self.paused);
            }
            2 => command = if self.preview { CANCEL } else { PREVIEW },
            3 | 4 => self.save_failed |= !self.prefs.set_playful(selection == 4),
            n @ 5..=7 => self.save_failed |= !self.prefs.set_size((n - 5) as u32),
            8 => return false,
            9 => {
                if let Some(name) = target {
                    self.save_failed |= !self.prefs.toggle_exclusion(name);
                    command = CANCEL;
                }
            }
            _ => {}
        }
        self.tick(command, 0, 0.);
        true
    }

    unsafe fn pump(&mut self) {
        self.tick(0, 0, 0.);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.hwnd == self.host {
                match msg.message {
                    WM_INPUT if self.raw => {
                        let (edge, scroll) = mouse_event(msg.lParam);
                        // Keep button and wheel events immediate. Coalesce high
                        // polling-rate motion to at most one sample per ~16 ms.
                        let age = self.last.elapsed().as_millis().min(16) as u32;
                        if edge != 0 || age >= 16 {
                            self.tick(0, edge, scroll);
                        } else {
                            self.schedule(16 - age);
                        }
                    }
                    WM_TIMER if msg.wParam == TIMER => {
                        KillTimer(self.host, TIMER);
                        self.due = None;
                        if !self.paused {
                            self.tick(0, 0, 0.);
                        }
                        continue;
                    }
                    MENU => {
                        if !self.menu() {
                            break;
                        }
                        continue;
                    }
                    RESTORE_TRAY => {
                        if !tray(self.host, self.icon, NIM_ADD, self.paused) {
                            break;
                        }
                        continue;
                    }
                    REFRESH => {
                        if !self.paused {
                            if !self.raw {
                                self.raw = listen(self.host, true);
                            }
                            self.tick(0, 0, 0.);
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            // DefWindowProc needs foreground WM_INPUT to clean up the packet.
            DispatchMessageW(&msg);
        }
    }
}
impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            self.schedule(0);
            if self.raw {
                listen(self.host, false);
            }
            tray(self.host, self.icon, NIM_DELETE, false);
            DestroyIcon(self.icon);
            DestroyWindow(self.host);
        }
    }
}

pub fn run() {
    // All HWND, bitmap and Shell operations live on the same UI thread.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = CreateMutexW(null(), 0, w!("Local\\Inkstep.Mouse.Companion"));
        if instance.is_null() {
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let host = FindWindowW(w!("Inkstep.Tray"), w!("Inkstep"));
            if !host.is_null() {
                PostMessageW(host, MENU, 0, 0);
            }
        } else {
            SHELL_RESTART.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            match App::start() {
                Ok(mut app) => app.pump(),
                Err(reason) => {
                    let msg: Vec<u16> = reason.encode_utf16().chain([0]).collect();
                    MessageBoxW(
                        null_mut(),
                        msg.as_ptr(),
                        w!("Inkstep"),
                        MB_OK | MB_ICONERROR,
                    );
                }
            }
        }
        CloseHandle(instance);
    }
}
