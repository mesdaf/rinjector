use std::path::PathBuf;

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
    Windows(windows::core::Error),
}

impl From<windows::core::Error> for LoadError {
    fn from(error: windows::core::Error) -> Self {
        Self::Windows(error)
    }
}

pub trait Loader {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError>;
}

pub enum LoadMethod {
    NaiveLoadLibrary,
    RobustLoadLibrary,
}
