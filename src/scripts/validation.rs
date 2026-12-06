#[warn(unused)]
//use rust_search::SearchBuilder;
//use super::libs::parse_path;
use std::path::Path;
use which::which;



// So there is no shutil.which() equivalent here - nvm, yes there is... but it takes 5ms to search a command
// - so good that I spent fucking ages parsing path and getting all that prepared manually...
// - back to basics: search file, or search bin path for the function;
// - verify it's executable;
// - so if I go by $Path, I will have to search all path dirs, parse by ':', then search for the target word
// - See if it's quicker to just Command -v all that here instead;



pub fn is_command(executable: &str) -> bool{

    return which(executable).is_ok();

}


pub fn is_file(file: &Path) -> bool{

    return file.is_file();

}


pub fn is_dir(directory: &Path) -> bool{

    return directory.is_dir();

}