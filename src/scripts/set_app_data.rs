// set the app data, validate etc, then I will do the same threading as before
// So think about converting some elements to boolean etc.  Maybe just use their string value?
// then I will do the same threading as with get_app_data;


// next thing to consider,
//- if target is invalid, then exit is a bad idea
//-- if wrapper is not nil or empty, it will be validated
//--- so i may need to introduce a valid: bool in the struct that says whether it's valid or not to run
//---- because if I do a -da, it will just exit immediately which is not what I want; this was fine in python where I could catch the error, but here not so much

// So is returning a tuple a good idea for target and wrapper of (String, bool)
//- I should look for alternatives, but this works, and I can pass the first element of the tuple off to the command;
//-- but I may then get an unused var error for the bool because after this, it will be useless
//--- so if target and wrapper bools are both valid, then valid is true, else it's false


// ok, now I am considering passing tuples everywhere, so (var, is_empty), then at the next stage, 
// -- if app.valid:
// --- I build (if ! app.var.1 is empty) then add it to the Command Array - which will actually be a Vector technically
// ---- Apparently "idiomatic Rust" stuff on youtube makes use of Enums/Options, or extra structs, but i don't understand them correctly,
// ----- and extra structs is a dumb idea.
// ------ so here will be where all validation takes place, instead of doing it in the Build command section etc.


// New plan - Enum Option stuff; so basically I create an enum for most elements with the options inside, much better than tuples with booleans and deconstructing them etc;
// - Backup saved on Desktop from Wed Oct 7 13:27:47 CEST 2026
// -- Maybe I can move Valid under app.name
// --- And also I will make the Lua Config never pass nil values, so if type(var) == "nil" then pass empty string.
// ---- this is better because if a binary is called nil, now it can work

use super::get_app_data::get_app_data;
use super::validation::is_command;
use std::thread;


// so I will be taking the function name of the set_app... and the get_app.data
// oh yeh and remember that this was taken from the Rust book, near the end
// - cuz I don't fkn get it, and was wondering where I got it from for weeks now
fn spawn_setter<F, T, R>(var: T, setter: F) -> thread::JoinHandle<R> 

    where
        F: FnOnce(T) -> R + Send + 'static,
        T: Send + 'static,
        R: Send + 'static,
        {
        
        return thread::spawn(move || {
            setter(var)

        });      
    }


pub struct SetApp{

    pub name:           String,
    pub pretty_name:    PrettyName,
    pub target:         Target,
    pub args:           Args,
    pub background:     bool, //bool,
    pub wrapper:        Wrapper,
    pub wrapper_args:   WrapperArgs,
    pub gui:            bool, //bool,
    pub image:          Image,
    pub valid:          bool,

}


pub enum Target{

    Valid(String),
    Invalid(String),
    None,

}


pub enum Args{

    Some(Vec<String>),
    None,

}



pub enum Wrapper{

    Valid(String),
    Invalid(String),
    None,

}

pub enum WrapperArgs{

    Some(Vec<String>),
    None,

}


pub enum Image{

    Some(String),
    None,

}

pub enum PrettyName{
    Some(String),
    None,
}


pub fn set_app_data(alias: &str) -> Result<SetApp, (i32, String)> {
    
    let app_get: super::get_app_data::GetApp = get_app_data(alias)?;

    // these will all be threaded anyways so will do this for all eventually - this is just a test
    let name_thread: thread::JoinHandle<String>                 = spawn_setter(app_get.name, set_app_name);
    let pretty_name_thread: thread::JoinHandle<PrettyName>      = spawn_setter(app_get.pretty_name, set_app_pretty_name);
    let target_thread: thread::JoinHandle<Target>               = spawn_setter(app_get.target, set_app_target);
    let args_thread: thread::JoinHandle<Args>                   = spawn_setter(app_get.args, set_app_args);
    let background_thread: thread::JoinHandle<bool>             = spawn_setter(app_get.background, set_app_background);
    let wrapper_thread: thread::JoinHandle<Wrapper>             = spawn_setter(app_get.wrapper, set_app_wrapper);
    let wrapper_args_thread: thread::JoinHandle<WrapperArgs>    = spawn_setter(app_get.wrapper_args, set_app_wrapper_args);
    let gui_thread: thread::JoinHandle<bool>                    = spawn_setter(app_get.gui, set_app_gui);
    let image_thread: thread::JoinHandle<Image>                 = spawn_setter(app_get.image, set_app_image);


    let name:           String          = name_thread.join().unwrap();
    let pretty_name:    PrettyName      = pretty_name_thread.join().unwrap();
    let target: Target                  = target_thread.join().unwrap();
    let args:           Args            = args_thread.join().unwrap();
    let background:     bool            = background_thread.join().unwrap();
    let wrapper:        Wrapper         = wrapper_thread.join().unwrap();
    let wrapper_args:   WrapperArgs     = wrapper_args_thread.join().unwrap();
    let gui:            bool            = gui_thread.join().unwrap();
    let image:          Image           = image_thread.join().unwrap();

    let valid:          bool            = set_app_valid(&wrapper, &target); // this will not be threaded as to avoid any race conditions


return Ok(SetApp {

        name:           name,
        pretty_name:    pretty_name,
        target:         target,
        args:           args,
        background:     background,
        wrapper:        wrapper,
        wrapper_args:   wrapper_args,
        gui:            gui,
        image:          image,
        valid:          valid,


    });

}



fn set_app_name(name: String) -> String{

    return name

}

fn set_app_pretty_name(pretty_name: String) -> PrettyName{

    if pretty_name.is_empty() {

        return PrettyName::None;

    }

    return PrettyName::Some(pretty_name)

}


//target, target_is_valid
fn set_app_target(target: String) -> Target{


    //test basis
    if target.is_empty() {


        return Target::None;

    }

    if ! is_command(&target){

        return Target::Invalid(target);

    }


    return Target::Valid(target);

}



fn set_app_args(args: Vec<String>) -> Args{

    if args.is_empty(){
        return Args::None;
    }

    return Args::Some(args);

}



fn set_app_background(background: String) -> bool{

    if background == "true"{
        return true
    }

    return false;

}


// return (wrapper, is_valid)
fn set_app_wrapper(wrapper: String) -> Wrapper{


    // so if the wrapper is empty or nil, then it's valid, and won't be used, so return
    // then if target is valid, 
    // think of a good solution, so then when building, if the 3rd element is true/null then we dont add it to the list of args
    if wrapper.is_empty(){

        return Wrapper::None;

    }

    if ! is_command(&wrapper){

        return Wrapper::Invalid(wrapper);

    }

    return Wrapper::Valid(wrapper);

}


// the lua will either print empty array, or the array - no nil is ever printed here
fn set_app_wrapper_args(wrapper_args: Vec<String>) -> WrapperArgs{

    if wrapper_args.is_empty(){

        return WrapperArgs::None;

    }

    return WrapperArgs::Some(wrapper_args);

}



fn set_app_gui(gui: String) -> bool{

    if gui.is_empty() || gui != "true"{
        return false;
    }

    return true;

}



fn set_app_image(image: String) -> Image{

    if image.is_empty() {

        return Image::None;

    }

    return Image::Some(image);

}



fn set_app_valid(wrapper: &Wrapper, target: &Target) -> bool {

    match (wrapper, target) {

        (Wrapper::Valid(_), Target::Valid(_)) => true,
        (Wrapper::None, Target::Valid(_)) => true,
        
        _ => return false,
    }

}
