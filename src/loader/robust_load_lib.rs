use super::strategy::{Loader, RobustLoadLibrary, LoadError, LoadRequest};

impl Loader for RobustLoadLibrary {
    fn load(&self, request:&LoadRequest) -> Result<(), LoadError>{
        todo!()
    }
}
