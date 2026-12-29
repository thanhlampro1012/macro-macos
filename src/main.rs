#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

mod gestures;
#[cfg(target_os = "macos")]
mod macos;
mod mapping;
mod rules;

#[cfg(target_os = "macos")]
fn main() {
    // All Cocoa objects and event registrations stay on the main thread.
    unsafe { macos::launch() }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Macro macOS chỉ chạy trên macOS 13 trở lên.");
}
