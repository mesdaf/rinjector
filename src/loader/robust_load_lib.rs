use super::strategy::{LoadError, LoadRequest, Loader};

pub struct RobustLoadLibrary;

impl Loader for RobustLoadLibrary {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError> {
        Ok(())
    }
}
