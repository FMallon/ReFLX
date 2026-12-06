use super::print_app_info::print_app_info;

pub fn display_app(alias: &str) -> Result<String, (i32, String)> {
    
    return print_app_info(alias);

}

pub fn display_app_main(alias: &str) {

    match display_app(alias) {

        Ok(output) => print!("{output}"),
        
        Err((code, error)) => {
            eprintln!("{error}");
            std::process::exit(code);
        }
    }
}