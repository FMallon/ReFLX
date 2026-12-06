use std::process;

// so look for the dir, create if doesn't exist, then overwrite to the config file
use super::paths::{paths, Paths};

fn verify_paths() -> (){
    use super::validation::is_dir;


    let Paths {
        config_dir,
        ..
    } = paths();
    
    if is_dir(&config_dir){

        println!("\n[INFO] {} exists....\n", config_dir.to_string_lossy());
        return 

    }
    
    println!("\n[INFO] {} doesn't exist, creating now....\n", config_dir.to_string_lossy());
    
    //let create_dir = std::fs::create_dir(&config_dir);
    match std::fs::create_dir_all(&config_dir) {

        Ok(()) => {
            println!("[SUCCESS] Creating directory {}", config_dir.to_string_lossy()); 
        }

        Err(e) => {
            eprintln!("[ERROR] failure to create directory {}\n[INFO] {}", config_dir.to_string_lossy(), e);
            process::exit(15);
        }

    }




}

fn default_config_template() -> String {
    String::from(
        r#"
apps = {

    hello = {

        target = "echo",

        args = {

            "Hello",

        },

        background = false,

        wrapper = nil,

        wrapper_args = {},

        gui = false,

        image = nil,

    }

}
"#,
    )
}



pub fn generate_default_config() -> (){

    let Paths {
        file_flx_config,
        ..
    } = paths();

    verify_paths();


    let template: String = default_config_template();

    // this could be absolutely wrong, rust analyzer filled in some of the blanks as I was guessing the name of something that will write to a file,
    // it takes path, contents... but research after - just try for now because why not, build the arm block to handle the ok, err
    // and if there is a better way, it will probably take the same arm block and work without much modification
    match std::fs::write(&file_flx_config, template){

        Ok(()) => {
            
            println!("\n[SUCCESS] Generating the default config to {}\n", &file_flx_config.to_string_lossy());
        
        }
        
        Err(e) => {

            eprintln!("\n[ERROR] Generating the default config to {}\n[INFO] {}\n", &file_flx_config.to_string_lossy(), e);
            process::exit(16);

        }
    }

}