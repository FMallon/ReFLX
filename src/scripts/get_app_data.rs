use super::libs::lua_query;
use std::thread;


pub struct GetApp {

    pub name:           String,
    pub pretty_name:    String,
    pub target:         String,
    pub args:           Vec<String>,
    pub background:     String,
    pub wrapper:        String,
    pub wrapper_args:   Vec<String>,
    pub gui:            String,
    pub image:          String,

}


fn spawn_getter<F, T>(alias: &str, getter: F) -> thread::JoinHandle<T>

    where
        F: FnOnce(&str) -> T + Send + 'static,
        T: Send + 'static,

    {

        let alias: String = alias.to_string();

        return thread::spawn(move || {

            getter(&alias)

        });

    }


pub fn get_app_data(alias: &str) -> Result<GetApp, (i32, String)> {

    let name_thread: thread::JoinHandle<Result<String, (i32, String)>>                 = spawn_getter(alias, get_app_name);
    let pretty_name_thread: thread::JoinHandle<Result<String, (i32, String)>>          = spawn_getter(alias, get_app_pretty_name);  
    let target_thread: thread::JoinHandle<Result<String, (i32, String)>>               = spawn_getter(alias, get_app_target);
    let args_thread: thread::JoinHandle<Result<Vec<String>, (i32, String)>>            = spawn_getter(alias, get_app_args);
    let background_thread: thread::JoinHandle<Result<String, (i32, String)>>           = spawn_getter(alias, get_app_background);
    let wrapper_thread: thread::JoinHandle<Result<String, (i32, String)>>              = spawn_getter(alias, get_app_wrapper);
    let wrapper_args_thread: thread::JoinHandle<Result<Vec<String>, (i32, String)>>    = spawn_getter(alias, get_app_wrapper_args);
    let gui_thread: thread::JoinHandle<Result<String, (i32, String)>>                  = spawn_getter(alias, get_app_gui);
    let image_thread: thread::JoinHandle<Result<String, (i32, String)>>                = spawn_getter(alias, get_app_image);


    let name:           String          = name_thread.join().unwrap()?;
    let pretty_name:    String          = pretty_name_thread.join().unwrap()?;
    let target:         String          = target_thread.join().unwrap()?;
    let args:           Vec<String>     = args_thread.join().unwrap()?;
    let background:     String          = background_thread.join().unwrap()?;
    let wrapper:        String          = wrapper_thread.join().unwrap()?;
    let wrapper_args:   Vec<String>     = wrapper_args_thread.join().unwrap()?;
    let gui:            String          = gui_thread.join().unwrap()?;
    let image:          String          = image_thread.join().unwrap()?;


    return Ok(GetApp {
        name,
        pretty_name,
        target,
        args,
        background,
        wrapper,
        wrapper_args,
        gui,
        image,
    });

}


fn get_app_name(alias: &str) -> Result<String, (i32, String)> {
    return lua_query("get_app_name", vec![alias.to_string()]);
}


fn get_app_pretty_name(alias: &str) -> Result<String, (i32, String)> {
    return lua_query("get_app_pretty_name", vec![alias.to_string()]);
}

fn get_app_target(alias: &str) -> Result<String, (i32, String)> {
    return lua_query("get_app_target", vec![alias.to_string()]);
}


fn get_app_args(alias: &str) -> Result<Vec<String>, (i32, String)> {
    
    let output: String = lua_query("get_app_args", vec![alias.to_string()])?;

    let args: Vec<String> = output
        .lines()
        .map(|arg: &str| arg.trim().to_string())
        .collect();

    return Ok(args);
}


fn get_app_background(alias: &str) -> Result<String, (i32, String)> {
    let output: String = lua_query("get_app_background", vec![alias.to_string()])?;

    return Ok(output.to_lowercase());
}


fn get_app_wrapper(alias: &str) -> Result<String, (i32, String)> {
    return lua_query("get_app_wrapper", vec![alias.to_string()]);
}


fn get_app_wrapper_args(alias: &str) -> Result<Vec<String>, (i32, String)> {
    let output: String = lua_query("get_app_wrapper_args", vec![alias.to_string()])?;

    let wrapper_args: Vec<String> = output
        .lines()
        .map(|wrapper_arg: &str| wrapper_arg.trim().to_string())
        .collect();

    return Ok(wrapper_args);
}


fn get_app_gui(alias: &str) -> Result<String, (i32, String)> {
    let output: String = lua_query("get_app_gui", vec![alias.to_string()])?;

    return Ok(output.to_lowercase());
}


fn get_app_image(alias: &str) -> Result<String, (i32, String)> {
    return lua_query("get_app_image", vec![alias.to_string()]);
}