use super::strategy::{Loader, NaiveLoadLibrary, LoadError, LoadRequest};

impl Loader for NaiveLoadLibrary{
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError>{
        todo!()
    }
}
