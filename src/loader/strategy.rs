use ::windows::core::Error;
use std::{os::windows, path::PathBuf};

pub struct LoadRequest {
    pub library_path: PathBuf,
    pub pid: u32,
}

#[derive(Debug)]
pub enum LoadError {
    InvalidPath,
    InvalidPathEncoding,
    LibraryNotFound,
    UnsupportedArch,
    GetModuleHandleA(Error),
    OpenProcess(Error),
    GetProcAddress,
    CreatingRemoteThread(Error),
    Windows(Error),
}

pub trait Loader {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError>;
}

pub enum LoadMethod {
    NaiveLoadLibrary,
    RobustLoadLibrary,
}
