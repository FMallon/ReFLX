#[warn(unused)]
use std::process::{Command, Stdio};
use std::io::Write;
use super::paths::{paths, Paths};


use super::flx_query::FLX_QUERY;


pub fn lua_query(query: &str, args: Vec<String>) -> Result<String, (i32, String)> {

    // ok so this will now allow for me to not use exits and pass returns instead.
    // will need to pass a ...? at the end of functions which essentially says pass the err up if one shows itself.
    // so now I can handle errors in a way.

    //this compiles but needs a lot of work because i need to handle all the error cases where I want them to exit/display usable info
    
    let Paths {
        file_flx_config,
        ..
    } = paths();

    let mut child: std::process::Child = Command::new("lua")
        .arg("-")
        .arg(query)
        .arg(&file_flx_config)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("FAILURE");

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(FLX_QUERY.as_bytes())
        .expect("FAILURE");

    let output: std::process::Output = child
        .wait_with_output()
        .expect("FAILURE");


    if !output.status.success() {
        
    
    if !output.status.success() {
    
        let code: i32 = output.status.code().unwrap_or(1);
        let error: String = String::from_utf8_lossy(&output.stderr).to_string();

       return Err((code, error));
}
    }

    return Ok(

        String::from_utf8_lossy(&output.stdout)
            .trim()
            .to_string()

    );
}



pub fn lua_query_config_validation(
    query: &str,
    args: Vec<String>,
) -> Result<String, (i32, String)> {
    use std::io::Write;
    use std::time::Duration;
    use wait_timeout::ChildExt;

    let Paths {
        file_flx_config, ..
    } = paths();

    let mut child: std::process::Child = Command::new("lua")
        .arg("-")
        .arg(query)
        .arg(&file_flx_config)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e: std::io::Error| (1, format!("Failed to start Lua: {e}")))?;

    child
        .stdin
        .take()
        .unwrap()
        .write_all(FLX_QUERY.as_bytes())
        .map_err(|e: std::io::Error| (1, format!("Failure writing to Lua stdin: {e}")))?;

    match child.wait_timeout(Duration::from_secs(7)) {
        Ok(Some(status)) => {
            // The process finished within the timeout.
            let output: std::process::Output = child
                .wait_with_output()
                .map_err(|e: std::io::Error| (1, format!("Failure collecting Lua output: {e}")))?;

            if !status.success() {
                let code: i32 = status.code().unwrap_or(1);
                let error: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
                return Err((code, error));
            }

            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        }

        Ok(None) => {
            // The process exceeded the timeout.
            let _ = child.kill();
            let _ = child.wait();

            Err((1, "[INFO] Lua config validation timed out after 7 seconds".to_string()))
        }

        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();

            Err((1, format!("Failed while waiting for Lua: {e}")))
        }
    }
}



pub fn run_command_foreground(cmd: &str, args: Vec<&str>) -> Result<(String, i32), (String, Option<i32>)> {




    let output: std::process::Output = match Command::new(cmd).args(args).output() {
        Ok(output) => output,
        Err(error) => return Err((error.to_string(), None)),
    };

    let status_code: Option<i32> = output.status.code();

    if output.status.success() {

        let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
        Ok((stdout, status_code.unwrap_or(0)))

    } else {

        let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
        Err((stderr, status_code))

    }
}
