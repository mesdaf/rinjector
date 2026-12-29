use super::strategy::{LoadError, LoadRequest, Loader, NaiveLoadLibrary};

impl Loader for NaiveLoadLibrary {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError> {
        todo!()
    }
}
