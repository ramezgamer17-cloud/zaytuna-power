#![windows_subsystem = "windows"]

mod dialog;
mod locale;

#[cfg(windows)]
mod dashboard;
#[cfg(windows)]
mod display;
#[cfg(windows)]
mod scanner;
#[cfg(all(windows, test))]
mod windows;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    dashboard::run()
}

#[cfg(not(windows))]
compile_error!("The desktop preview requires Windows.");
