#![windows_subsystem = "windows"]

mod dialog;
mod locale;

#[cfg(windows)]
mod windows;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    windows::run()
}

#[cfg(not(windows))]
compile_error!("The desktop preview requires Windows.");
