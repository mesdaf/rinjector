use std::path::PathBuf;

use crate::loader::naive_load_lib::NaiveLoadLibrary;
use crate::loader::robust_load_lib::RobustLoadLibrary;
use crate::loader::strategy::{LoadMethod, LoadRequest, Loader, LoadError};


pub fn inject(pid: u32, path: PathBuf, method: LoadMethod) -> Result<(), LoadError>{
    
    let loader: Box<dyn Loader> = match method {
        LoadMethod::NaiveLoadLibrary => Box::new(NaiveLoadLibrary),
        LoadMethod::RobustLoadLibrary => Box::new(RobustLoadLibrary),
    };

    let request = LoadRequest{
        library_path: path,
        pid: pid
    };

    loader.load(&request)

}
