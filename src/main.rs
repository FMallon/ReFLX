mod scripts;

use std::env;
use std::process;


use scripts::display_app::display_app_main;
use scripts::run_command::run_command;
use scripts::debug::debug;
use scripts::display_all_apps::display_all_apps;
use scripts::validate_config::validate_config;
use scripts::generate_default_config::generate_default_config;
use scripts::usage::usage;
use scripts::gui_run::gui_run;
use scripts::edit_config::{edit_config, edit_config_default, ConfigStatus};
use scripts::output_config_path::output_config_path;
use scripts::usage_controls::usage_controls;


fn validate_lua_availability() -> bool{

    // so, Windows, I will have to figure out a way to do this,
    // I will leave it here and run it once only, instead of where it needs to be;
    // if i do it during get_app_data etc., it will run upon multiple getters;
    use scripts::validation::is_command;

    if ! is_command("lua"){
        eprint!("\n[ERROR] This Program requires Lua to run, please make sure to install Lua before running!\n\n");
        return false;
    }


    return true;

}


fn parse_args() {



    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {

        eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
        process::exit(1);

    }



    match args[1].as_str() {


        "--" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }

            if args.len() < 3 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            let alias: &String = &args[2];
            let extra_args: &[String] = &args[3..];
            
            
            match run_command(alias, extra_args) {

                Ok(code) => {
                    process::exit(code);
                }

                Err((code, error)) => {
                    eprintln!("{}", error);
                    process::exit(code);
                }

            }
        }


        "-d" | "--display" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }

            if args.len() != 3 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            let alias: &String = &args[2];

            display_app_main(alias)

        }


        "-da" | "--display-all-apps" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }

            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            display_all_apps();

        }


        "--debug" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }

            if args.len() < 3 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            let alias: &String = &args[2];
            let extra_args: &[String] = &args[3..];


            if let Err((code, error)) = debug(alias, extra_args) {
                eprintln!("{}", error);
                process::exit(code);
            }
        }
        

        "-vc" | "--validate-config" => {

            
            if ! validate_lua_availability(){
                process::exit(3)
            }


            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            match validate_config() {

                Ok(_code) => {
                    println!("\n[SUCCESS] The Lua Config passed the validation!\n\n");
                    process::exit(0);
                }

                Err((code, error)) => {
                    eprintln!("\n[ERROR]\tThere is an error in the Lua Config File!");
                    eprintln!("{}", error);
                    process::exit(code);
                }

            }

        }


        "-e" | "--edit" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }


            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            edit_config();

            match validate_config() {

                Ok(_code) => {
                    println!("\n[SUCCESS] The Lua Config passed the validation!\n\n");
                    process::exit(0);
                }

                Err((code, error)) => {
                    eprintln!("\n[ERROR]\tThere is an error in the Lua Config File!");
                    eprintln!("{}", error);
                    process::exit(code);
                }

            }

        }

        "-ed" | "--edit-defaults" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }

            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            let _ = edit_config_default(ConfigStatus::Unchecked);

            match validate_config() {

                Ok(_code) => {
                    println!("\n[SUCCESS] The Lua Config passed the validation!\n\n");
                    process::exit(0);
                }

                Err((code, error)) => {
                    eprintln!("\n[ERROR]\tThere is an error in the Lua Config File!");
                    eprintln!("{}", error);
                    process::exit(code);
                }

            }

        }

        "--generate-default-config" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }


            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            generate_default_config();

        }

        "-h" | "--help" => {

            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            usage();

        }

        "--controls" => {

            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            usage_controls();

        }


        "--gui" => {

            if ! validate_lua_availability(){
                process::exit(3)
            }

            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            let _ = gui_run();

        }

        "--output-config-path" | "-oc" => {

            if args.len() != 2 {
                eprintln!("\n[ERROR] Invalid no. of args! Use -h to display Usage\n\n");
                process::exit(2);
            }

            output_config_path();            

        }


        _ => {

            eprintln!("\n[ERROR] Invalid Option!\n");
            process::exit(2);

        }

    }

}



fn main() {

    parse_args();

}