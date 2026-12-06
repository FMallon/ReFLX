
use super::set_editor_data::{set_editor_data, Args, Name};
use super::validate_config::validate_config;
use super::validation::is_file;
use super::paths::{paths, Paths};
use std::process;



pub enum ConfigStatus {
    Unchecked,
    Missing,
    Valid,
    Invalid,
}

fn validate() -> ConfigStatus {


    let Paths {
        file_flx_config, ..
    } = paths();

    if !is_file(&file_flx_config) {
        return ConfigStatus::Missing;
    }

    match validate_config() {

        Ok(_code) => ConfigStatus::Valid,

        Err((_code, error)) => {
            println!("\n[INFO]\tThere is an error in the Lua Config File!");
            println!("{error}");
            ConfigStatus::Invalid
        }
    }
}

// Validate the file;
// If Edit Default is run from Main, then ConfigStatus::Unchecked
// Else, try the User's defined editor, then try the Default Editor;

fn build_user_defined_edit_command() -> Vec<String> {

    
    let Paths {
        file_flx_config, ..
    } = paths();



    match validate() {
        ConfigStatus::Invalid => {

            println!("[INFO] Config is Invalid, resorting to default editor!");
            let _ = edit_config_default(ConfigStatus::Invalid);
            return Vec::new();

        }

        ConfigStatus::Missing => {

            println!("[INFO] Config is Missing, resorting to default editor!");
            let _ = edit_config_default(ConfigStatus::Missing);
            return Vec::new();

        }

        ConfigStatus::Valid => {

            let editor: super::set_editor_data::SetEditor = match set_editor_data() {
                Ok(editor) => editor,
                Err((_code, message)) => {
                    eprintln!("[ERROR] {message}");
                    return Vec::new();
                }
            };

            let mut cmd: Vec<String> = Vec::new();

            match &editor.name {

                Name::Valid(name) => {
                    cmd.push(name.clone());

                    match &editor.args {
                        Args::Some(args) => {
                            cmd.extend(args.clone());
                        }
                        Args::None => {}
                    }

                    cmd.push(file_flx_config.to_string_lossy().into_owned());

                }

                Name::Invalid(name) => {
                    println!("[INFO] Invalid editor: {name}, resorting to defaults!");
                    let _ = edit_config_default(ConfigStatus::Valid);
                }

                Name::None => {
                    println!("[INFO] No editor configured, resorting to defaults!");
                    let _ = edit_config_default(ConfigStatus::Valid);
                }
            }


            cmd
        }

        ConfigStatus::Unchecked => Vec::new(),
    }
}


pub fn edit_config() {


    use super::libs::run_command_foreground as run_command;

    let mut cmd: Vec<String> = build_user_defined_edit_command();

    // gets rid of that fkn panic
    if cmd.is_empty() {
        return;
    }
    

    let editor: String = cmd.remove(0);
    let args: Vec<&str> = cmd.iter().map(String::as_str).collect();

//    println!("{} {:?}", editor, args);


    match run_command(&editor, args) {
        Ok((stdout, status_code)) => {
            println!("{stdout}");
            println!("Exit code: {status_code}");
        }
        
        Err((stderr, _status_code)) => {
            eprintln!("[ERROR] Something went wrong, using Defaults\n");
            eprintln!("{stderr}");
            //eprintln!("Exit code: {}", status_code.unwrap()); // this is to fix some windows issue
            let _ = edit_config_default(ConfigStatus::Valid);
            //process::exit(status_code.unwrap());
        }
    }  
}


pub fn edit_config_default(status: ConfigStatus) -> std::io::Result<()>{

    use super::validation::is_command;
    use std::process::Command;
    
    let Paths {
        file_flx_config, ..
    } = paths();

    match status {

        ConfigStatus::Unchecked => {
            validate();
        }
        _ => {
            println!("[INFO] Skipping validation...");
        }
    }


    let editors: [String; 8] = [
        "nano".to_string(),
        "nvim".to_string(),
        "neovim".to_string(),
        "emacs".to_string(),
        "vim".to_string(),
        "vi".to_string(),
        "vis".to_string(),
        "notepad".to_string(),
    ];

    let mut default_editor: Option<String> = None;

    for editor in editors {

        if is_command(&editor) {
            default_editor = Some(editor);
            break;
        }
    }

    let default_editor: String = match default_editor {

        Some(editor) => editor,

        None => {
            eprintln!("[ERROR] No valid default editor found on the system!");
            process::exit(14);
        }
    };


    let status: process::ExitStatus = Command::new(&default_editor)
        .arg(&file_flx_config)
        .status()?;

    if status.success() {

        Ok(())
    
    } 

    else {

        Err(std::io::Error::other("[ERROR] Editor exited unsuccessfully"))
        
    }
}
