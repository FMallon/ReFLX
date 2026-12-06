use super::display_app::display_app;
use super::libs::lua_query;
use std::process;


fn get_all_app_names() -> Vec<String>{

    let output: String = match lua_query("get_all_app_names", Vec::<String>::new()){
        Ok(output) => output,
        Err((code, error)) => {
            println!("{}", error);
            process::exit(code);
        }    
    };

    let apps: Vec<String> = output
        .lines()
        .map(|arg: &str| arg.trim().to_string())
        .collect();

    return apps;

}


pub fn display_all_apps() {


    let apps: Vec<String> = get_all_app_names();

    if apps.is_empty(){

        println!("\n[INFO] There are currently no apps to display.... You can add Apps using -e to modify your config!\n\n")
   
    }

    let mut handles: Vec<std::thread::JoinHandle<(String, Result<String, (i32, String)>)>> = Vec::new();
    let mut bad_apps: Vec<(String, i32, String)> = Vec::new();

    //----------------------------------------
    // Spawn Threads
    //----------------------------------------

    for app in apps {
        let handle: std::thread::JoinHandle<(String, Result<String, (i32, String)>)> = std::thread::spawn(move || {
            let result: Result<String, (i32, String)> = display_app(&app);
            return (app, result);
        });

        handles.push(handle);
    }

    //----------------------------------------
    // Collect Results
    //----------------------------------------

    for handle in handles {
        let (app, result) = handle.join().unwrap();

        match result {
            Ok(output) => {
                print!("{}", output);
            }
            Err((code, error)) => {
                bad_apps.push((app, code, error));
            }
        }
    }

    //----------------------------------------
    // Display Errors
    //----------------------------------------

    if !bad_apps.is_empty() {
        println!();
        println!("────────────────────────────────────────");
        println!("\t---- BAD APP ENTRIES ----");
        println!("────────────────────────────────────────");

        for (app, code, error) in bad_apps {
            println!();
            println!("[ {} ]", app);
            println!("{}", error);
            println!("[CODE]  {}", code);
            println!();
            println!("────────────────────────────────────────");
        }
    }
}