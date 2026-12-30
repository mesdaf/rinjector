#![windows_subsystem = "windows"]
mod app;
mod loader;
mod memory;
mod process;
mod injector;

fn main() {
    let _ = app::run();
}
