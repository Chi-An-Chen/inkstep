//! Modeless, per-monitor Win32 settings. Win32 handles keyboard traversal,
//! focus, and control accessibility. Only this window's own messages reach
//! the rehearsal area. Settings never install a hook or start another thread.
mod preview;
use super::*;
use crate::repertoire::{self, ACTIONS};
use inkstep_core::{FADE_LONG, FADE_SHORT, NO_TAP, RESPONSE_SNAPPY, RESPONSE_SOFT};
use preview::Preview;
use windows_sys::Win32::UI::{
    Controls::{InitCommonControlsEx, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX},
    Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus},
};

const CLASS: *const u16 = w!("Inkstep.Settings");
const STYLE: u32 = WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN;
const EX: u32 = WS_EX_CONTROLPARENT;
const WIDTH: i32 = 632;
const HEIGHT: i32 = 506;

const STAGE: i32 = 10;
const GALLERY: i32 = 11;
const REPLAY: i32 = 12;
const HINT: i32 = 13;
const MODE: i32 = 14;
const SIZE: i32 = 15;
const RESPONSE: i32 = 16;
const FADE: i32 = 17;
const EXCLUDED: i32 = 18;
const REMOVE: i32 = 19;
const RESET: i32 = 20;
const STATUS: i32 = 21;
const GESTURES: i32 = 22;
const MATCH_DISPLAY: i32 = 23;
const RATE_NOTE: i32 = 24;
const GALLERY_HEADING: i32 = 25;
const GESTURE: i32 = 30;
const FOCUS: i32 = 50;
const RELAYOUT: i32 = 51;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// CB_GETCURSEL can return CB_ERR while a list is being reset. Treat it as
// no selection, particularly when removing an item from the exclusion list.
fn choice(id: i32, raw: LRESULT) -> Option<usize> {
    let limit = match id {
        GALLERY => ACTIONS.len(),
        MODE => 2,
        SIZE | RESPONSE | FADE => 3,
        EXCLUDED => usize::MAX,
        _ => return None,
    };
    usize::try_from(raw).ok().filter(|&index| index < limit)
}

#[test]
fn invalid_combo_results_cannot_index_an_action_or_remove_the_first_app() {
    assert_eq!(choice(GALLERY, ACTIONS.len() as isize), None);
    assert_eq!(choice(SIZE, 2), Some(2));
    assert_eq!(choice(RESPONSE, 3), None);
    assert_eq!(choice(FADE, isize::MAX), None);
    assert_eq!(choice(EXCLUDED, -1), None);
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Apply changes from the outer message pump after native controls finish
    // handling a click. No reentrant borrow of the application from Win32.
    let post = |id: i32| {
        PostMessageW(
            GetWindow(hwnd, GW_OWNER),
            SETTINGS_EVENT,
            id as usize,
            hwnd as isize,
        );
    };
    match msg {
        WM_COMMAND => {
            let id = (wp & 0xffff) as i32;
            let code = (wp >> 16) as u32;
            if match id {
                GALLERY | MODE | SIZE | RESPONSE | FADE => code == CBN_SELCHANGE,
                EXCLUDED => false,
                _ => code == BN_CLICKED,
            } {
                post(id);
            }
            0
        }
        WM_CLOSE => {
            post(IDCANCEL);
            0
        }
        WM_DPICHANGED if lp != 0 => {
            let r = &*(lp as *const RECT);
            SetWindowPos(
                hwnd,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            post(RELAYOUT);
            0
        }
        _ => {
            if msg == WM_ACTIVATE {
                post(FOCUS);
            } else if msg == WM_EXITSIZEMOVE {
                // A native drag loop may dispatch the earlier DPI message
                // before the outer pump can resize the child controls.
                post(RELAYOUT);
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

unsafe fn register(module: HMODULE, name: *const u16, proc: WNDPROC) -> bool {
    let wc = WNDCLASSW {
        lpfnWndProc: proc,
        hInstance: module,
        lpszClassName: name,
        hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        ..Default::default()
    };
    RegisterClassW(&wc) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS
}

pub(super) struct Settings {
    hwnd: HWND,
    font: HFONT,
    children: Vec<(HWND, [i32; 4])>,
    preview: Option<Preview>,
    pub(super) active: bool,
}

fn layout_scale(dpi: u32, available_width: i32, available_height: i32) -> f64 {
    (dpi as f64 / 96.)
        .min(available_width as f64 / WIDTH as f64)
        .min(available_height as f64 / HEIGHT as f64)
        .clamp(0.7, 5.)
}

#[test]
fn controls_fit_scaled_laptop_and_desktop_work_areas() {
    for (dpi, w, h) in [
        (96, 1008, 636),
        (144, 1342, 652),
        (192, 1248, 554),
        (288, 3792, 1920),
    ] {
        let scale = layout_scale(dpi, w, h);
        assert!((WIDTH as f64 * scale).round() as i32 <= w);
        assert!((HEIGHT as f64 * scale).round() as i32 <= h);
        assert!(scale <= dpi as f64 / 96.);
        assert!(scale >= 1.);
    }
}

impl Settings {
    pub(super) unsafe fn open(host: HWND, icon: HICON, prefs: &Preferences) -> Option<Self> {
        let module = GetModuleHandleW(null());
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES,
        });
        if !register(module, CLASS, Some(proc))
            || !register(module, preview::CLASS, Some(preview::proc))
        {
            return None;
        }
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        let hwnd = CreateWindowExW(
            EX,
            CLASS,
            w!("Inkstep  ·  設定與動作圖鑑"),
            STYLE,
            p.x,
            p.y,
            1,
            1,
            host,
            null_mut(),
            module,
            null(),
        );
        if hwnd.is_null() {
            return None;
        }
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, icon as isize);
        let mut panel = Self {
            hwnd,
            font: null_mut(),
            children: Vec::new(),
            preview: None,
            active: false,
        };
        panel.controls()?;
        if !prefs.playful {
            if let Some(index) = ACTIONS.iter().position(|a| !a.playful_only()) {
                panel.select(GALLERY, index);
            }
        }
        panel.layout(true)?;
        panel.sync(prefs, false);
        Some(panel)
    }

    unsafe fn add(
        &mut self,
        id: i32,
        class: *const u16,
        text: &str,
        style: u32,
        rect: [i32; 4],
    ) -> Option<()> {
        let child = CreateWindowExW(
            0,
            class,
            wide(text).as_ptr(),
            WS_VISIBLE | WS_CHILD | style,
            0,
            0,
            1,
            1,
            self.hwnd,
            id as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        if child.is_null() {
            return None;
        }
        self.children.push((child, rect));
        Some(())
    }

    unsafe fn label(&mut self, id: i32, text: &str, rect: [i32; 4]) -> Option<()> {
        self.add(id, w!("STATIC"), text, 0, rect)
    }

    unsafe fn button(&mut self, id: i32, text: &str, style: i32, rect: [i32; 4]) -> Option<()> {
        self.add(id, w!("BUTTON"), text, WS_TABSTOP | style as u32, rect)
    }

    unsafe fn combo(&mut self, id: i32, options: &[&str], rect: [i32; 4]) -> Option<()> {
        self.add(
            id,
            w!("COMBOBOX"),
            "",
            WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
            rect,
        )?;
        for option in options {
            SendDlgItemMessageW(
                self.hwnd,
                id,
                CB_ADDSTRING,
                0,
                wide(option).as_ptr() as isize,
            );
        }
        self.select(id, 0);
        Some(())
    }

    unsafe fn controls(&mut self) -> Option<()> {
        self.add(
            STAGE,
            preview::CLASS,
            "在這裡移動滑鼠，試試小貓的反應",
            0,
            [20, 18, 356, 148],
        )?;
        self.label(GALLERY_HEADING, "動作圖鑑", [396, 18, 212, 22])?;
        self.combo(GALLERY, &ACTIONS.map(|a| a.title), [396, 48, 132, 318])?;
        self.button(REPLAY, "重播", BS_PUSHBUTTON, [536, 46, 76, 30])?;
        self.label(HINT, ACTIONS[0].hint, [396, 86, 216, 46])?;
        self.label(-1, "在左側移動滑鼠，試試手感", [396, 140, 216, 24])?;

        for (id, title, options, y) in [
            (MODE, "互動模式", &["輕巧", "活潑"][..], 188),
            (SIZE, "小貓大小", &["小", "標準", "大"][..], 226),
            (RESPONSE, "跟隨手感", &["輕柔", "自然", "俐落"][..], 264),
            (FADE, "靜止淡出", &["1.5 秒", "3 秒", "6 秒"][..], 302),
        ] {
            self.label(-1, title, [20, y + 3, 80, 24])?;
            self.combo(id, options, [108, y, 170, 132])?;
        }
        self.label(GESTURES, "", [322, 190, 290, 24])?;
        for (index, a) in ACTIONS.iter().enumerate().filter(|(_, a)| a.disable != 0) {
            let n = index as i32;
            self.button(
                GESTURE + n,
                a.title,
                BS_AUTOCHECKBOX,
                [322 + (n % 2) * 152, 221 + n / 2 * 39, 134, 28],
            )?;
        }
        self.button(
            MATCH_DISPLAY,
            "配合螢幕更新率",
            BS_AUTOCHECKBOX,
            [20, 342, 258, 28],
        )?;
        self.label(RATE_NOTE, "", [322, 346, 290, 24])?;
        self.label(-1, "隱藏清單", [20, 395, 80, 22])?;
        self.combo(EXCLUDED, &[], [108, 392, 378, 164])?;
        self.button(REMOVE, "移出清單", BS_PUSHBUTTON, [496, 389, 116, 31])?;
        self.label(
            -1,
            "切換到想隱藏小貓的程式，再從系統匣選擇「在 … 隱藏」。",
            [20, 426, 592, 24],
        )?;
        self.label(STATUS, "", [20, 469, 336, 24])?;
        self.button(RESET, "還原預設", BS_PUSHBUTTON, [378, 460, 116, 32])?;
        self.button(IDOK, "完成", BS_DEFPUSHBUTTON, [504, 460, 108, 32])
    }

    unsafe fn layout(&mut self, center: bool) -> Option<()> {
        let screen = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(screen, &mut info) == 0 {
            return None;
        }
        let dpi = GetDpiForWindow(self.hwnd).max(96);
        let work = info.rcWork;
        let mut edge = RECT::default();
        AdjustWindowRectExForDpi(&mut edge, STYLE, 0, EX, dpi);
        let (dw, dh) = (edge.right - edge.left, edge.bottom - edge.top);
        let (width, height) = (work.right - work.left, work.bottom - work.top);
        // Fit small laptop work areas even when Windows scaling is high.
        let scale = layout_scale(dpi, width - dw, height - dh);
        let px = |v: i32| (v as f64 * scale).round() as i32;
        let (w, h) = (px(WIDTH) + dw, px(HEIGHT) + dh);
        let mut old = RECT::default();
        GetWindowRect(self.hwnd, &mut old);
        let (x, y) = if center {
            (work.left + (width - w) / 2, work.top + (height - h) / 2)
        } else {
            (
                old.left.min(work.right - w).max(work.left),
                old.top.min(work.bottom - h).max(work.top),
            )
        };
        SetWindowPos(
            self.hwnd,
            null_mut(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let font = CreateFontW(
            -px(15),
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            0,
            0,
            w!("Microsoft JhengHei UI"),
        );
        if font.is_null() {
            return None;
        }
        for &(child, [x, y, w, h]) in &self.children {
            SendMessageW(child, WM_SETFONT, font as usize, 0);
            SetWindowPos(
                child,
                null_mut(),
                px(x),
                px(y),
                px(w),
                px(h),
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
        }
        if !self.font.is_null() {
            DeleteObject(self.font);
        }
        self.font = font;
        if let Some(preview) = &mut self.preview {
            preview.stop();
        }
        self.preview = Some(Preview::new(
            GetDlgItem(self.hwnd, STAGE),
            scale,
            self.selected(GALLERY).unwrap_or(0),
        )?);
        Some(())
    }

    pub(super) unsafe fn show(&mut self) {
        ShowWindow(self.hwnd, SW_SHOWNORMAL);
        SetForegroundWindow(self.hwnd);
        SetFocus(GetDlgItem(self.hwnd, GALLERY));
        self.active = GetForegroundWindow() == self.hwnd;
    }

    // When another app has focus, keep the desktop cat out of any exposed
    // part of the panel. A covered settings window must not create a dead
    // zone in a maximized document.
    pub(super) unsafe fn obscures(&self, frame: &Input, out: &Output) -> bool {
        if self.active {
            return true;
        }
        let mut panel = RECT::default();
        GetWindowRect(self.hwnd, &mut panel);
        let hit = |p| GetAncestor(WindowFromPoint(p), GA_ROOT) == self.hwnd;
        let cursor = POINT {
            x: frame.x as i32,
            y: frame.y as i32,
        };
        if PtInRect(&panel, cursor) != 0 && hit(cursor) {
            return true;
        }
        let cat = RECT {
            left: out.x as i32,
            top: out.y as i32,
            right: out.x as i32 + out.side as i32,
            bottom: out.y as i32 + out.side as i32,
        };
        let mut overlap = RECT::default();
        IntersectRect(&mut overlap, &cat, &panel) != 0
            && hit(POINT {
                x: overlap.left.midpoint(overlap.right),
                y: overlap.top.midpoint(overlap.bottom),
            })
    }

    unsafe fn selected(&self, id: i32) -> Option<usize> {
        choice(id, SendDlgItemMessageW(self.hwnd, id, CB_GETCURSEL, 0, 0))
    }

    unsafe fn select(&self, id: i32, index: usize) {
        SendDlgItemMessageW(self.hwnd, id, CB_SETCURSEL, index, 0);
    }

    unsafe fn caption(&self, id: i32, text: &str) {
        SetDlgItemTextW(self.hwnd, id, wide(text).as_ptr());
    }

    unsafe fn replay(&mut self, prefs: &Preferences) {
        let index = self.selected(GALLERY).unwrap_or(0);
        let action = ACTIONS[index];
        let heading = if !prefs.playful && action.playful_only() {
            "動作圖鑑   ·   活潑限定"
        } else if action.disable & prefs.tuning != 0 {
            "動作圖鑑   ·   已關閉"
        } else {
            "動作圖鑑"
        };
        self.caption(GALLERY_HEADING, heading);
        self.caption(HINT, action.hint);
        if self.active {
            if let Some(preview) = &mut self.preview {
                preview.replay(index, prefs);
            }
        }
    }

    pub(super) unsafe fn sync(&mut self, prefs: &Preferences, save_failed: bool) {
        self.active = GetForegroundWindow() == self.hwnd;
        if !self.active {
            if let Some(preview) = &mut self.preview {
                preview.stop();
            }
        }
        self.select(MODE, usize::from(prefs.playful));
        self.select(SIZE, prefs.size as usize);
        self.select(
            RESPONSE,
            match prefs.tuning & preferences::RESPONSE {
                RESPONSE_SOFT => 0,
                RESPONSE_SNAPPY => 2,
                _ => 1,
            },
        );
        self.select(
            FADE,
            match prefs.tuning & preferences::FADE {
                FADE_SHORT => 0,
                FADE_LONG => 2,
                _ => 1,
            },
        );
        EnableWindow(GetDlgItem(self.hwnd, FADE), i32::from(!prefs.playful));
        SendDlgItemMessageW(
            self.hwnd,
            MATCH_DISPLAY,
            BM_SETCHECK,
            usize::from(!prefs.limit60),
            0,
        );
        self.caption(
            RATE_NOTE,
            if prefs.limit60 {
                "移動時以 60 Hz 為目標，休息時降速"
            } else {
                "依螢幕調整，最高目標 120 Hz"
            },
        );
        self.caption(
            GESTURES,
            if prefs.playful {
                "互動動作"
            } else {
                "互動動作   ·   活潑模式可開啟更多"
            },
        );
        for (index, a) in ACTIONS.iter().enumerate().filter(|(_, a)| a.disable != 0) {
            let control = GetDlgItem(self.hwnd, GESTURE + index as i32);
            SendMessageW(
                control,
                BM_SETCHECK,
                usize::from(prefs.tuning & a.disable == 0),
                0,
            );
            EnableWindow(control, i32::from(prefs.playful || a.disable == NO_TAP));
        }
        let list = GetDlgItem(self.hwnd, EXCLUDED);
        let index = self.selected(EXCLUDED).unwrap_or(0);
        SendMessageW(list, CB_RESETCONTENT, 0, 0);
        for name in &prefs.excluded {
            SendMessageW(list, CB_ADDSTRING, 0, wide(name).as_ptr() as isize);
        }
        if prefs.excluded.is_empty() {
            SendMessageW(list, CB_ADDSTRING, 0, w!("尚無應用程式") as isize);
        }
        self.select(EXCLUDED, index.min(prefs.excluded.len().saturating_sub(1)));
        let remove = GetDlgItem(self.hwnd, REMOVE);
        if prefs.excluded.is_empty() && [remove, list].contains(&GetFocus()) {
            SetFocus(GetDlgItem(self.hwnd, IDOK));
        }
        EnableWindow(list, i32::from(!prefs.excluded.is_empty()));
        EnableWindow(remove, i32::from(!prefs.excluded.is_empty()));
        self.caption(
            STATUS,
            if save_failed {
                "部分設定無法儲存，僅本次有效"
            } else {
                "變更會自動儲存在這台電腦"
            },
        );
        self.replay(prefs);
    }

    // Return true only for a confirmed request to close this panel.
    pub(super) unsafe fn event(
        &mut self,
        msg: &MSG,
        prefs: &mut Preferences,
        save_failed: &mut bool,
    ) -> bool {
        if msg.lParam != self.hwnd as LPARAM {
            return false;
        }
        let id = msg.wParam as i32;
        let saved = match id {
            IDOK | IDCANCEL => return true,
            FOCUS => {
                self.active = GetForegroundWindow() == self.hwnd;
                if self.active {
                    self.replay(prefs);
                } else if let Some(preview) = &mut self.preview {
                    preview.stop();
                }
                return false;
            }
            RELAYOUT => {
                if self.layout(false).is_none() {
                    return true;
                }
                self.replay(prefs);
                return false;
            }
            GALLERY | REPLAY => {
                self.replay(prefs);
                return false;
            }
            MODE => prefs.set_playful(self.selected(MODE) == Some(1)),
            MATCH_DISPLAY => {
                prefs.set_limit60(SendDlgItemMessageW(self.hwnd, id, BM_GETCHECK, 0, 0) == 0)
            }
            SIZE => prefs.set_size(self.selected(SIZE).unwrap_or(1) as u32),
            RESPONSE => prefs.set_tuning(
                (prefs.tuning & !preferences::RESPONSE)
                    | [RESPONSE_SOFT, 0, RESPONSE_SNAPPY][self.selected(RESPONSE).unwrap_or(1)],
            ),
            FADE => prefs.set_tuning(
                (prefs.tuning & !preferences::FADE)
                    | [FADE_SHORT, 0, FADE_LONG][self.selected(FADE).unwrap_or(1)],
            ),
            REMOVE => {
                let Some(name) = self
                    .selected(EXCLUDED)
                    .and_then(|n| prefs.excluded.iter().nth(n))
                    .cloned()
                else {
                    return false;
                };
                prefs.toggle_exclusion(name)
            }
            RESET => {
                if MessageBoxW(
                    self.hwnd,
                    w!("還原跟隨、大小、動作與更新率設定嗎？隱藏清單會保留。"),
                    w!("還原預設"),
                    MB_OKCANCEL | MB_DEFBUTTON2 | MB_ICONQUESTION,
                ) != IDOK
                {
                    return false;
                }
                prefs.reset_behavior()
            }
            _ => {
                let Some(a) = ACTIONS
                    .get(id.wrapping_sub(GESTURE) as usize)
                    .filter(|a| a.disable != 0)
                else {
                    return false;
                };
                let checked = SendDlgItemMessageW(self.hwnd, id, BM_GETCHECK, 0, 0) != 0;
                self.select(GALLERY, (id - GESTURE) as usize);
                prefs.set_tuning(if checked {
                    prefs.tuning & !a.disable
                } else {
                    prefs.tuning | a.disable
                })
            }
        };
        *save_failed |= !saved;
        self.sync(prefs, *save_failed);
        false
    }

    pub(super) unsafe fn consume(&mut self, msg: &MSG, prefs: &Preferences) -> bool {
        if self.active && self.preview.as_mut().is_some_and(|p| p.consume(msg, prefs)) {
            return true;
        }
        (WM_KEYFIRST..=WM_KEYLAST).contains(&msg.message)
            && (msg.hwnd == self.hwnd || IsChild(self.hwnd, msg.hwnd) != 0)
            && IsDialogMessageW(self.hwnd, msg) != 0
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            if !self.font.is_null() {
                DeleteObject(self.font);
            }
        }
    }
}
