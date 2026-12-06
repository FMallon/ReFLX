use super::paths::{Paths, paths};

pub fn output_config_path() -> () {

    let Paths {
        file_flx_config, 
        ..
    } = paths();

    println!("{}", file_flx_config.display());

}