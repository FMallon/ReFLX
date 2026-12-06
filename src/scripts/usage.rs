pub fn usage() -> (){
    println!(
        r#"
FLX - App Launcher & Local Bin

Usage:
  flx <arg>
  flx <arg> <app_name>
  flx <arg> <app_name> <extra_args...>

General Options:
  -h, --help                        Show usage
  --gui                             Launch the graphical app launcher
  --controls                        Output the GUI Controls to the terminal

Config Options:
  --generate-default-config         Generate or reset the default config
  -vc, --validate-config            Validate the Lua config
  -e, --edit                        Edit the config file
  -ed, --edit-defaults              Edit using default editor options
  -oc, --output-config-path         Outputs the Config Path for piping into an editor of choice, or for viewing the path

Display Options:
  -da, --display-all-apps           Display all configured apps
  -d, --display-app <app_name>      Display information about an app

Execution:
  -- <app_name> [extra_args...]     Run an app with optional arguments

Debug Options:
  --debug <app_name> [extra_args...]
                                    Display arguments for debugging
"#
    );

}