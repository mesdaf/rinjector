mod app;
mod loader;
mod memory;
mod process;

use std::path::PathBuf;

use crate::loader::naive_load_lib::NaiveLoadLibrary;
use crate::loader::robust_load_lib::RobustLoadLibrary;
use crate::loader::strategy::{LoadMethod, LoadRequest, Loader};
fn main() {
    let method = LoadMethod::NaiveLoadLibrary;
    let loader: Box<dyn Loader> = match method {
        LoadMethod::NaiveLoadLibrary => Box::new(NaiveLoadLibrary),
        LoadMethod::RobustLoadLibrary => Box::new(RobustLoadLibrary),
    };

    // tests
    let path =
        PathBuf::from(r"C:\Users\bhop\Documents\DEV\MESDAF\dll_test\target\release\coucou.dll");

    let request = LoadRequest {
        library_path: path,
        pid: 36844,
    };

    // match loader.load(&request) {
    //     Ok(()) => println!("ouais réussi gg"),
    //     Err(error) => println!("Error: {:?}", error),
    // }

    let _ = app::run();
}
