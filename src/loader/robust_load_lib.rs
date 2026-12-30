use super::strategy::{LoadError, LoadRequest, Loader};

pub struct RobustLoadLibrary;

impl Loader for RobustLoadLibrary {
    fn load(&self, _request: &LoadRequest) -> Result<(), LoadError> {
        Err(LoadError::Unimplemented)
    }
}
