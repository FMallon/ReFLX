use super::build_command::build_command;

pub fn debug(alias: &str, extra_args: &[String]) -> Result<(), (i32, String)> {

    let (cmd, background, valid) = build_command(alias, extra_args)?;

    println!("\n[NAME]\t\t{}", alias);
    
    if valid{
        println!("\n[VALID]\t\tTrue\n");
    }
    else{
        println!("\n[VALID]\t\tFalse\n");
    }

    
    if background{
        println!("[BACKGROUND]\t\tTRUE\n");
    }
    else{
        println!("[BACKGROUND]\tFALSE\n");
    }

    println!("[COMMAND]\t{:?}\n", cmd);

    for (i, arg) in cmd.clone().into_iter().enumerate(){
        println!("ARG[{}]\t\t{}", i, arg)
    }

    println!();

    return Ok(());
}