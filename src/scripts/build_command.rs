use super::set_app_data::set_app_data;
use super::set_app_data::{Args, WrapperArgs, Wrapper, Target};

//extra args needs to be passed here too
pub fn build_command(alias: &str, extra_args: &[String]) -> Result<(Vec<String>, bool, bool), (i32, String)> {

    let app: super::set_app_data::SetApp = set_app_data(alias)?;

    let mut cmd: Vec<String> = Vec::new();



    //----------------------------------------
    // Wrapper + Wrapper Args
    //----------------------------------------

    match app.wrapper {

        Wrapper::Valid(wrapper) | Wrapper::Invalid(wrapper) => {

            cmd.push(wrapper);

            match app.wrapper_args {

                WrapperArgs::None => {}

                WrapperArgs::Some(wrapper_args) => {
                    cmd.extend(wrapper_args);
                }

            }

        }

        Wrapper::None => {}

    }


    //----------------------------------------
    // Target
    //----------------------------------------

    match app.target {

        Target::Valid(target) | Target::Invalid(target) => {

            cmd.push(target)
        }

        Target::None => {}
    }

    //----------------------------------------
    // Args
    //----------------------------------------
    match app.args{
        Args::None => {}

        Args::Some(args) => {

            cmd.extend(args);

        }

    }


    //----------------------------------------
    // Extra Args
    //----------------------------------------
    if ! extra_args.is_empty(){
        cmd.extend(extra_args.iter().cloned());
    }


    //println!("{:?}", cmd);

    return Ok((cmd, app.background, app.valid));


}