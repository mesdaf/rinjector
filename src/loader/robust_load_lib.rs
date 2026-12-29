use super::strategy::{LoadError, LoadRequest, Loader, RobustLoadLibrary};

impl Loader for RobustLoadLibrary {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError> {
        todo!()
    }
}
