use std::path::PathBuf;
use sysinfo::Pid;

pub struct LoadRequest {
    pub library_path: PathBuf,
    pub pid: Pid,
}

#[derive(Debug)]
pub enum LoadError {
    InvalidPath,
    LibraryNotFound,
    UnsupportedArch,
    Windows(windows::core::Error),
}
pub trait Loader {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError>;
}

pub enum LoadMethod {
    NaiveLoadLibrary,
    RobustLoadLibrary,
}

pub struct NaiveLoadLibrary;
pub struct RobustLoadLibrary;
