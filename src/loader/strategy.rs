use ::windows::core::Error;
use std::path::PathBuf;

pub struct LoadRequest {
    pub library_path: PathBuf,
    pub pid: u32,
}

#[derive(Debug)]
pub enum LoadError {
    Unimplemented,
    _InvalidPath,
    InvalidPathEncoding,
    _LibraryNotFound,
    _UnsupportedArch,
    GetModuleHandleA(Error),
    OpenProcess(Error),
    GetProcAddress,
    CreatingRemoteThread(Error),
    Windows(Error),
    VirtualAlloc
}

pub trait Loader {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadMethod {
    #[default]
    NaiveLoadLibrary,
    RobustLoadLibrary,
}

impl std::fmt::Display for LoadMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::NaiveLoadLibrary => "NaiveLoadLibrary",
            Self::RobustLoadLibrary => "RobustLoadLibrary",
        };

        write!(f, "{name}")
    }
}
