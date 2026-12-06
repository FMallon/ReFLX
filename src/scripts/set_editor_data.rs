use super::get_editor_data::get_editor_data;
use super::validation::is_command;



pub struct SetEditor{

    pub name: Name,
    pub args: Args,

}


pub enum Name{

    Valid(String),
    Invalid(String),
    None,

}

pub enum Args{

    Some(Vec<String>),
    None,

}


pub fn set_editor_data() -> Result<SetEditor, (i32, String)>{


    let editor_get: super::get_editor_data::GetEditor = get_editor_data()?;

    let name: Name = set_editor_name(&editor_get.name);
    let args: Args = set_editor_args(editor_get.args);

    return Ok(SetEditor{

        name,
        args,

    });

}



fn set_editor_name(name: &str) -> Name{
    

    if name.is_empty(){
        return Name::None;
    }

    let result: bool = is_command(name);

    if ! result{
        return Name::Invalid(name.to_string());
    }

    return Name::Valid(name.to_string());

}



fn set_editor_args(args: Vec<String>) -> Args{


    if args.is_empty(){
        return Args::None;
    }

    return Args::Some(args)


}