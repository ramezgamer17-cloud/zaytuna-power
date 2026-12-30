use crate::dialog::{CLOSE, SWITCH, preview};
use crate::locale::Language;
use std::ffi::c_void;
use std::ptr::null_mut;

type Handle = *mut c_void;
type DialogProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[link(name = "user32")]
unsafe extern "system" {
    fn DialogBoxIndirectParamW(
        instance: Handle,
        template: *const u32,
        parent: Handle,
        callback: DialogProc,
        param: isize,
    ) -> isize;
    fn EndDialog(window: Handle, result: isize) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}

unsafe extern "system" fn on_message(window: Handle, msg: u32, wp: usize, _: isize) -> isize {
    const WM_INITDIALOG: u32 = 0x110;
    const WM_COMMAND: u32 = 0x111;
    const WM_CLOSE: u32 = 0x10;
    let id = match msg {
        WM_INITDIALOG => return 1,
        WM_CLOSE => CLOSE,
        WM_COMMAND if matches!(wp as u16, SWITCH | CLOSE) => wp as u16,
        _ => return 0,
    };
    // SAFETY: Windows provided this live modal dialog in its own callback.
    unsafe { EndDialog(window, id as isize) };
    1
}

pub fn run() -> std::io::Result<()> {
    run_dialogs(on_message)
}

fn run_dialogs(callback: DialogProc) -> std::io::Result<()> {
    let mut lang = Language::default();
    // SAFETY: A null module name requests the current executable.
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
    if instance.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    loop {
        let template = preview(lang);
        // SAFETY: The aligned, self-contained dialog template stays alive for
        // the entire synchronous call. The callback captures no user data.
        let result = unsafe {
            DialogBoxIndirectParamW(instance, template.as_ptr(), null_mut(), callback, 0)
        };
        match result {
            -1 => return Err(std::io::Error::last_os_error()),
            n if n == SWITCH as isize => lang = lang.other(),
            _ => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetDlgItem(window: Handle, id: i32) -> Handle;
        fn GetDlgItemTextW(window: Handle, id: i32, text: *mut u16, capacity: i32) -> u32;
        fn GetWindowRect(window: Handle, rect: *mut [i32; 4]) -> i32;
    }

    thread_local! {
        static STEPS: Cell<usize> = const { Cell::new(0) };
    }

    fn label(window: Handle, id: u16) -> String {
        let mut buffer = [0u16; 128];
        // SAFETY: The modal dialog is live and the buffer length is in UTF-16 units.
        let len = unsafe {
            GetDlgItemTextW(window, id.into(), buffer.as_mut_ptr(), buffer.len() as i32)
        };
        String::from_utf16_lossy(&buffer[..len as usize])
    }

    fn left(window: Handle, id: u16) -> Option<i32> {
        let mut rect = [0i32; 4];
        // SAFETY: RECT consists of four consecutive 32-bit LONG values.
        unsafe {
            let child = GetDlgItem(window, id.into());
            if child.is_null() || GetWindowRect(child, &mut rect) == 0 {
                return None;
            }
        }
        Some(rect[0])
    }

    unsafe extern "system" fn inspect(window: Handle, msg: u32, _: usize, _: isize) -> isize {
        const WM_INITDIALOG: u32 = 0x110;
        const WM_COMMAND: u32 = 0x111;
        if msg != WM_INITDIALOG {
            return 0;
        }
        // Inspect only this test's own dialog before it becomes visible.
        // Assertions stay outside the native callback to avoid unwinding through Windows.
        let step = STEPS.get();
        let lang = if step == 1 {
            Language::English
        } else {
            Language::Arabic
        };
        let mirrored = left(window, SWITCH)
            .zip(left(window, CLOSE))
            .is_some_and(|(switch, close)| switch != close && (switch > close) == lang.rtl());
        let valid = step < 3
            && mirrored
            && label(window, 10) == lang.text("heading")
            && label(window, SWITCH) == lang.text("language")
            && label(window, CLOSE) == lang.text("close");
        if valid {
            STEPS.set(step + 1);
        }
        let command = if valid && step < 2 { SWITCH } else { CLOSE };
        // SAFETY: Exercise the production command handler on this live dialog.
        unsafe { on_message(window, WM_COMMAND, command.into(), 0) }
    }

    #[test]
    fn native_dialog_switches_to_english_then_back_to_arabic_and_closes() {
        STEPS.set(0);
        run_dialogs(inspect).expect("create Windows dialogs");
        assert_eq!(STEPS.get(), 3);
    }
}
