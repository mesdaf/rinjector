#![windows_subsystem = "windows"]
mod app;
mod injector;
mod loader;
mod memory;
mod process;

fn main() {
    let _ = app::run();
}
