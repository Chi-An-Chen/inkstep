//! Private, mouse-only rehearsal surface. It reads only messages addressed to
//! this window. No raw input, cursor movement, capture, or desktop Pet state.
use super::*;
use windows_sys::Win32::UI::{
    Controls::WM_MOUSELEAVE,
    Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT},
};

pub(super) const CLASS: *const u16 = w!("Inkstep.Preview");

// The only window data is a live GDI handle. No Rust references are shared
// with the synchronous window procedure or retained after the window closes.
pub(super) unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg != WM_PAINT {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let mut paint = PAINTSTRUCT::default();
    let dc = BeginPaint(hwnd, &mut paint);
    let canvas = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as HDC;
    let r = paint.rcPaint;
    if !canvas.is_null() {
        BitBlt(
            dc,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            canvas,
            r.left,
            r.top,
            SRCCOPY,
        );
    }
    EndPaint(hwnd, &paint);
    0
}

struct Canvas {
    dc: HDC,
    source: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    width: i32,
    height: i32,
    scale: f64,
}

impl Canvas {
    unsafe fn new(hwnd: HWND, scale: f64) -> Option<Self> {
        let mut bounds = RECT::default();
        GetClientRect(hwnd, &mut bounds);
        let (width, height) = (bounds.right, bounds.bottom);
        let surface = GetDC(hwnd);
        if surface.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(surface);
        let source = CreateCompatibleDC(surface);
        let bitmap = CreateCompatibleBitmap(surface, width, height);
        ReleaseDC(hwnd, surface);
        let old = SelectObject(dc, bitmap);
        let canvas = Self {
            dc,
            source,
            bitmap,
            old,
            width,
            height,
            scale,
        };
        if old.is_null() || source.is_null() {
            return None;
        }
        canvas.background();
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, dc as isize);
        Some(canvas)
    }

    unsafe fn background(&self) {
        let corners = [
            TRIVERTEX {
                x: 0,
                y: 0,
                Red: 0xff00,
                Green: 0xf800,
                Blue: 0xe900,
                Alpha: 0,
            },
            TRIVERTEX {
                x: self.width,
                y: self.height,
                Red: 0xf800,
                Green: 0xdf00,
                Blue: 0xbd00,
                Alpha: 0,
            },
        ];
        let gradient = GRADIENT_RECT {
            UpperLeft: 0,
            LowerRight: 1,
        };
        GdiGradientFill(
            self.dc,
            corners.as_ptr(),
            2,
            (&raw const gradient).cast(),
            1,
            GRADIENT_FILL_RECT_V,
        );
    }

    fn gallery(&self, action: usize, elapsed: f64, prefs: &Preferences) -> Output {
        let side = ([56., 76., 100.][prefs.size as usize] * self.scale).round() as u32;
        Output {
            x: if ACTIONS[action].disable == inkstep_core::NO_EDGE {
                0.
            } else {
                ((self.width - side as i32) / 2) as f64
            },
            y: ((self.height - side as i32) / 2) as f64,
            side,
            sprite: repertoire::sample(action, elapsed),
            alpha: 255,
            next_ms: if elapsed < ACTIONS[action].duration {
                32
            } else {
                0
            },
            ..Default::default()
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
            DeleteDC(self.source);
        }
    }
}

pub(super) struct Preview {
    hwnd: HWND,
    canvas: Canvas,
    pet: Pet,
    bitmap: Option<Dib>,
    sprite: Option<u32>,
    pointer: Option<Input>,
    action: usize,
    start: Instant,
    last: Instant,
    due: Option<Instant>,
}

impl Preview {
    pub(super) unsafe fn new(hwnd: HWND, scale: f64, action: usize) -> Option<Self> {
        let now = Instant::now();
        Some(Self {
            hwnd,
            canvas: Canvas::new(hwnd, scale)?,
            pet: Pet::new(),
            bitmap: None,
            sprite: None,
            pointer: None,
            action,
            start: now,
            last: now,
            due: None,
        })
    }

    pub(super) unsafe fn stop(&mut self) {
        KillTimer(self.hwnd, TIMER);
        self.due = None;
        self.pointer = None;
        self.pet = Pet::new();
    }

    pub(super) unsafe fn replay(&mut self, action: usize, prefs: &Preferences) {
        self.stop();
        self.action = action;
        self.start = Instant::now();
        self.draw(prefs);
    }

    unsafe fn draw(&mut self, prefs: &Preferences) {
        KillTimer(self.hwnd, TIMER);
        self.due = None;
        self.last = Instant::now();
        let elapsed = self.last.duration_since(self.start).as_secs_f64();
        let out = if let Some(i) = &mut self.pointer {
            i.now = elapsed;
            i.flags = prefs.tuning | if prefs.playful { PLAYFUL } else { 0 };
            i.size = prefs.size;
            let out = self.pet.update(*i);
            i.scroll = 0.;
            out
        } else {
            self.canvas.gallery(self.action, elapsed, prefs)
        };
        self.canvas.background();
        if out.alpha > 0 && out.side > 0 {
            if self.bitmap.as_ref().is_none_or(|dib| dib.side != out.side) {
                self.bitmap = Dib::new(out.side);
                self.sprite = None;
            }
            if let Some(dib) = &self.bitmap {
                if self.sprite != Some(out.sprite) {
                    dib.fill(self.pet.pixels(out.sprite, out.side as usize));
                    self.sprite = Some(out.sprite);
                }
                let source = self.canvas.source;
                let old = SelectObject(source, dib.bitmap);
                let n = out.side as i32;
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: out.alpha,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                GdiAlphaBlend(
                    self.canvas.dc,
                    out.x.round() as i32,
                    out.y.round() as i32,
                    n,
                    n,
                    source,
                    0,
                    0,
                    n,
                    n,
                    blend,
                );
                SelectObject(source, old);
            }
        }
        InvalidateRect(self.hwnd, null(), 0);
        if out.next_ms > 0 {
            self.schedule(out.next_ms);
        } else {
            self.pet.atlas.clear();
        }
    }

    unsafe fn schedule(&mut self, delay: u32) {
        let due = Instant::now() + Duration::from_millis(delay.into());
        if self.due.is_none_or(|d| d > due) && SetTimer(self.hwnd, TIMER, delay, None) != 0 {
            self.due = Some(due);
        }
    }

    pub(super) unsafe fn consume(&mut self, msg: &MSG, prefs: &Preferences) -> bool {
        // Windows can route the wheel to a focused combo box. Only the
        // visible rehearsal surface under the pointer should use that turn.
        if matches!(msg.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL)
            && WindowFromPoint(msg.pt) == self.hwnd
        {
            if let Some(i) = &mut self.pointer {
                i.scroll = f64::from((msg.wParam >> 16) as i16) / f64::from(WHEEL_DELTA);
                self.draw(prefs);
            }
            return true;
        }
        if msg.hwnd != self.hwnd {
            return false;
        }
        match msg.message {
            WM_TIMER if msg.wParam == TIMER => {}
            WM_MOUSELEAVE => self.stop(),
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP
            | WM_MBUTTONDOWN | WM_MBUTTONUP => {
                if self.pointer.is_none() {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: self.hwnd,
                        ..Default::default()
                    };
                    TrackMouseEvent(&mut track);
                }
                // MK_LBUTTON, MK_RBUTTON and MK_MBUTTON in the local message.
                let mask = msg.wParam as u32;
                self.pointer = Some(Input {
                    x: f64::from(msg.lParam as i16),
                    y: f64::from((msg.lParam >> 16) as i16),
                    right: self.canvas.width as f64,
                    bottom: self.canvas.height as f64,
                    scale: self.canvas.scale,
                    buttons: (mask & 3) | ((mask & 16) >> 2),
                    ..Default::default()
                });
                let age = self.last.elapsed().as_millis();
                if msg.message == WM_MOUSEMOVE && age < 16 {
                    self.schedule(16 - age as u32);
                    return true;
                }
            }
            _ => return false,
        }
        self.draw(prefs);
        true
    }
}
