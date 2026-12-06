use super::build_command::build_command;

use std::process::{Command, Stdio};


pub fn run_command(

    alias: &str,

    extra_args: &[String]

) -> Result<i32, (i32, String)> {

    let (cmd, background, valid) = build_command(alias, extra_args)?;


    if !valid {

        eprintln!("\n[ERROR]\t\tThis App has been flagged as invalid, please check Target is valid, and Wrapper if set!\n\n");

        return Err((2, String::from("Application is invalid")));

    }
    else {
        println!("\n");
        println!("┌─ ReFLX ──────────────────────────────────────────────────────┐");
        println!("│ ✓ Launch completed successfully.                             │");
        println!("│   Application output and errors are handled by the target.   │");
        println!("└──────────────────────────────────────────────────────────────┘");
        println!();
    }


    if background {

        Command::new(&cmd[0])

            .args(&cmd[1..])

            .stdout(Stdio::null())

            .stderr(Stdio::null())

            .spawn()

            .expect("FAILURE");

        return Ok(0);

    }


    let status: std::process::ExitStatus = Command::new(&cmd[0])

        .args(&cmd[1..])

        .status()

        .expect("FAILURE");

    return Ok(status.code().unwrap_or(1));

}

pub fn run_command_from_gui(alias: &str, extra_args: &[String]) -> Result<i32, (i32, String)> {


    let (cmd, _background, _valid) = build_command(alias, extra_args)?;

    Command::new(&cmd[0])

        .args(&cmd[1..])

        .stdout(Stdio::null())

        .stderr(Stdio::null())

        .spawn()

        .expect("FAILURE");

        return Ok(0);

}