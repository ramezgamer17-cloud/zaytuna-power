use crate::dialog::{self, CLOSE, EXPORT, RECORD, REFRESH, REPORT, STATUS, SWITCH};
use crate::locale::Language;
use crate::scanner;
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use zaytuna_core::Snapshot;

type Handle = *mut c_void;
type Callback = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[link(name = "user32")]
unsafe extern "system" {
    fn DialogBoxIndirectParamW(
        instance: Handle,
        template: *const u32,
        parent: Handle,
        callback: Callback,
        param: isize,
    ) -> isize;
    fn EndDialog(window: Handle, result: isize) -> i32;
    fn SetDlgItemTextW(window: Handle, id: i32, text: *const u16) -> i32;
    fn SetTimer(window: Handle, id: usize, interval: u32, callback: Option<Callback>) -> usize;
    fn KillTimer(window: Handle, id: usize) -> i32;
    fn GetDlgItem(window: Handle, id: i32) -> Handle;
    fn SetFocus(window: Handle) -> Handle;
    fn SendMessageW(window: Handle, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetDlgCtrlID(window: Handle) -> i32;
    fn GetSysColorBrush(index: i32) -> Handle;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        output: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn SetTextColor(dc: Handle, color: u32) -> u32;
    fn SetBkMode(dc: Handle, mode: i32) -> i32;
}

struct HeaderFont(Handle);
impl Drop for HeaderFont {
    fn drop(&mut self) {
        // SAFETY: This font is released after the dialog is destroyed.
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

struct State {
    lang: Language,
    snapshot: Snapshot,
    recording: bool,
    message: &'static str,
    font: Handle,
}
thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn set_text(window: Handle, id: u16, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    // SAFETY: The live dialog copies the null-terminated string during the call.
    unsafe { SetDlgItemTextW(window, id.into(), wide.as_ptr()) };
}

fn update(window: Handle) {
    let texts = STATE.with_borrow(|state| {
        let s = state.as_ref().expect("dashboard state");
        let status = if s.message.is_empty() {
            format!(
                "{}  ·  {}",
                s.lang.text("status"),
                s.lang.text(if s.recording { "active" } else { "idle" })
            )
        } else {
            s.lang.text(s.message).to_owned()
        };
        (
            scanner::report(&s.snapshot, s.lang),
            status,
            s.lang.text(if s.recording { "stop" } else { "record" }),
        )
    });
    set_text(window, REPORT, &texts.0);
    set_text(window, STATUS, &texts.1);
    set_text(window, RECORD, texts.2);
}

unsafe extern "system" fn callback(window: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    const INIT: u32 = 0x110;
    const COMMAND: u32 = 0x111;
    const TIMER: u32 = 0x113;
    const CLOSE_WINDOW: u32 = 0x10;
    const TIMER_ID: usize = 1;
    if msg == 0x138 {
        // WM_CTLCOLORSTATIC
        // SAFETY: Windows supplies the static control and its device context.
        unsafe {
            let id = GetDlgCtrlID(lp as Handle);
            if id == 10 || id == 12 || id == i32::from(STATUS) {
                SetTextColor(wp as Handle, 0x004b_6840);
                SetBkMode(wp as Handle, 1);
                return GetSysColorBrush(15) as isize;
            }
        }
    }
    if msg == INIT {
        let (font, recording) = STATE.with_borrow(|s| {
            let s = s.as_ref().unwrap();
            (s.font, s.recording)
        });
        // SAFETY: WM_SETFONT copies the font handle to this live heading control.
        if !font.is_null() {
            unsafe { SendMessageW(GetDlgItem(window, 10), 0x30, font as usize, 1) };
        }
        if recording {
            // SAFETY: Restore this dialog's timer after changing language.
            unsafe { SetTimer(window, TIMER_ID, 60_000, None) };
        }
        // SAFETY: Give focus to a button so Windows does not select the report.
        unsafe { SetFocus(GetDlgItem(window, i32::from(REFRESH))) };
        return 0;
    }
    let id = if msg == COMMAND {
        wp as u16
    } else if msg == CLOSE_WINDOW {
        CLOSE
    } else {
        0
    };
    if id == CLOSE || id == SWITCH {
        // SAFETY: These calls operate on the dialog that invoked this callback.
        unsafe {
            KillTimer(window, TIMER_ID);
            EndDialog(window, id as isize);
        }
        return 1;
    }
    if id == REFRESH {
        let snapshot = scanner::scan();
        STATE.with_borrow_mut(|s| {
            let s = s.as_mut().unwrap();
            s.message = if snapshot.first("complete").is_some() {
                ""
            } else {
                "error"
            };
            s.snapshot = snapshot;
        });
    } else if id == RECORD {
        let start = STATE.with_borrow(|s| !s.as_ref().unwrap().recording);
        if start {
            let sample = scanner::battery_sample();
            let saved = scanner::record(&sample).is_ok();
            // SAFETY: Timer belongs to the live dialog and is stopped on close.
            let timer = if saved {
                unsafe { SetTimer(window, TIMER_ID, 60_000, None) }
            } else {
                0
            };
            STATE.with_borrow_mut(|s| {
                let s = s.as_mut().unwrap();
                s.recording = timer != 0;
                s.message = if timer != 0 { "" } else { "error" };
            });
        } else {
            // SAFETY: Stop only the timer owned by this dialog.
            unsafe { KillTimer(window, TIMER_ID) };
            STATE.with_borrow_mut(|s| {
                let s = s.as_mut().unwrap();
                s.recording = false;
                s.message = "";
            });
        }
    } else if id == EXPORT {
        let result = scanner::export();
        STATE.with_borrow_mut(|s| {
            s.as_mut().unwrap().message = if result.is_ok() { "saved" } else { "error" }
        });
    } else if msg == TIMER && wp == TIMER_ID {
        let sample = scanner::battery_sample();
        let saved = scanner::record(&sample).is_ok();
        STATE.with_borrow_mut(|s| {
            let s = s.as_mut().unwrap();
            s.message = if saved { "" } else { "error" };
            for key in ["battery_pct", "online", "charge_mw", "discharge_mw"] {
                s.snapshot.fields.remove(key);
                if let Some(v) = sample.fields.get(key) {
                    s.snapshot.fields.insert(key.to_owned(), v.clone());
                }
            }
        });
    } else {
        return 0;
    }
    update(window);
    1
}

pub fn run() -> std::io::Result<()> {
    // SAFETY: Null requests this executable's module handle.
    let instance = unsafe { GetModuleHandleW(null()) };
    if instance.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    let snapshot = scanner::scan();
    let face: Vec<u16> = "Segoe UI".encode_utf16().chain(Some(0)).collect();
    // SAFETY: The face name is null terminated and copied by GDI.
    let font = HeaderFont(unsafe {
        CreateFontW(-22, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr())
    });
    let message = if snapshot.first("complete").is_some() {
        ""
    } else {
        "error"
    };
    STATE.set(Some(State {
        lang: Language::default(),
        snapshot,
        recording: false,
        message,
        font: font.0,
    }));
    loop {
        let template = STATE.with_borrow(|state| {
            let s = state.as_ref().unwrap();
            dialog::dashboard(
                s.lang,
                &scanner::report(&s.snapshot, s.lang),
                s.recording,
                if s.message.is_empty() {
                    s.lang.text("read_only")
                } else {
                    s.lang.text(s.message)
                },
            )
        });
        // SAFETY: The aligned template lives throughout this synchronous dialog call.
        let result = unsafe {
            DialogBoxIndirectParamW(instance, template.as_ptr(), null_mut(), callback, 0)
        };
        if result == -1 {
            return Err(std::io::Error::last_os_error());
        }
        if result != SWITCH as isize {
            break;
        }
        STATE.with_borrow_mut(|state| {
            let s = state.as_mut().unwrap();
            s.lang = s.lang.other();
        });
    }
    STATE.set(None);
    Ok(())
}
