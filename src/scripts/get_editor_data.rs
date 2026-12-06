use super::libs::lua_query;

pub struct GetEditor{

    pub name: String,
    pub args: Vec<String>,

}


pub fn get_editor_data() -> Result<GetEditor, (i32, String)>{


    let name: String        = get_editor_name()?;
    let args: Vec<String>   = get_editor_args()?;


    return Ok(GetEditor {

        name,
        args,

    });

}


fn get_editor_name() -> Result<String, (i32, String)> {

    return lua_query("get_editor_name", vec![]);


}


fn get_editor_args() -> Result<Vec<String>, (i32, String)> {

    let output: String = lua_query("get_editor_args", vec![])?;
    
    let args: Vec<String> = output
        .lines()
        .map(|arg: &str| arg.trim().to_string())
        .collect();

    return Ok(args);

}