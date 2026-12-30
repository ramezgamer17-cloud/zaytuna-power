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
            DialogBoxIndirectParamW(instance, template.as_ptr(), null_mut(), on_message, 0)
        };
        match result {
            -1 => return Err(std::io::Error::last_os_error()),
            n if n == SWITCH as isize => lang = lang.other(),
            _ => return Ok(()),
        }
    }
}
