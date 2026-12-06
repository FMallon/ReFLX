<div align="center">
    
<h1>FLX</h1>

A lightweight Cross-Platform App Launcher and Local Bin, configured and managed in Lua for launching AppImages, Scripts, Commands through User-Defined Aliases defined in a single Lua Config across multiple systems.
</div>


---

## Table of Contents

- [Description](#description)
- [Installation](#install)
  - [Windows Install](#windows-install)
  - [Linux Install](#linux-install)
  - [MacOS Install](#macos-install)
- [Requirements](#requirements)
- [Quick Guide](#quick-guide)
- [Lua Config](#lua-config)
  - [Config Variables](#config-variables)
  - [Editor](#editor)
  - [Additional Lua Config Possibilities](#additional-lua-config-possibilities)
- [Windows](#windows)
- [Controls](#controls)
  - [Layout](#layout)
- [Usage](#usage)
- [Screenshots](#screenshots)
- [Lua Config Example](#lua-config-example)

---

## Description

FLX is a lightweight application launcher and local bin that uses a Lua configuration file to define user-created aliases for launching applications, scripts and commands.

FLX can also be used as a convenient testing environment for scripts and applications.  Instead of repeatedly creating symlinks in directories contained in `$PATH`, creating shell aliases, or modifying and re-sourcing shell configuration files, applications can be added to the FLX configuration and launched immediately using their assigned alias.

The project was originally created as a simple way to test and launch AppImages before committing them to a permanent location.  It has since evolved into a more general-purpose launcher and local bin.

The configuration is written in Lua, allowing users to define applications and their arguments using a simple and flexible configuration format.

ReFLX is a Cross-Platform utility allowing Users to share one config between Windows, Linux, and MacOS, optimizing their launcher via the Lua config to display Apps based-off OS, Users, Distro, or whatever parameters they wish using the Lua programming language.

---

## Install

Because this was developed across Unix-like systems and Windows, sometimes an error can occur with output:

 ```bash
 15:40:04  ./install/mac_install.sh 
./install/mac_install.sh: line 4: $'\r': command not found
./install/mac_install.sh: line 9: $'\r': command not found
./install/mac_install.sh: line 10: $'\r': command not found
./install/mac_install.sh: line 12: $'\r': command not found
./install/mac_install.sh: line 18: syntax error near unexpected token `$'in\r''
'/install/mac_install.sh: line 18: `    case "$SOURCE" in
```

In this case, it just means that the file is in Dos format, and requires the command: ```dos2unix ./install/mac_install.sh``` to fix.

I will do my best to make sure this doesn't occur.

### MacOS Install

Install xcode command line tools, as well as Rust/Cargo and Lua:

cd to the directory where you want to install the repo:

```
git clone https://github.com/FMallon/ReFLX ./FLX

cd ./FLX

cargo build --release

sudo cp ./target/release/flx /usr/local/bin/

chmod +x ./install/mac_install.sh

./install/mac_install.sh --install


```
---

### Windows Install

Though this works on Windows, there are some things to take into account (see [Windows](#windows)).  Issues incl. Cargo not building due to linker issues.

Before, make sure you have Rust and Lua by using `winget install DEVCOM.LUA` & `winget install Rustlang.Rustup`.

**Note:** You may need to reset the profile after installing these so they can work in your current session.

Therefore, if Cargo build --release fails due to this, you will need to install MSYS2 (https://www.msys2.org/), open it and enter command: 
`
pacman -Syyu --noconfirm
`

MSYS2 will close.

Re-open MSYS2 and run:
`
pacman -S --noconfirm base-devel mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-nasm
`

Then you will be able to:

`
cargo build --release
`
inside the FLX folder.

Then you need to add `$env:WGPU_BACKEND=dx12` in `${profile}` (which is the Powershell equivalent of .bashrc) and source it.

Copy `.\target\release\flx.exe` to the `./cargo/bin/ folder`



#### Quick Install - Windows

Git clone the repo/or download the zip and unzip it, and run the Windows installer "/install/windows_install.bat" which will take care of all the Cargo, Lua, MSYS2 stuff


----

### Linux Install

Make sure you have Rust/Cargo and Lua installed on your system using your Distro's package manager:

cd to the directory where you want to install the repo:

```
git clone https://github.com/FMallon/ReFLX ./FLX;

cd ./FLX

cargo build --release

sudo cp ./target/release/flx /usr/local/bin/

chmod +x ./install/linux_install.sh

./install/linux_install.sh --install

```
---

## Requirements

FLX requires:

- Rust/Cargo
- Lua

---

## Quick Guide

**Note** If on Windows this will not work, see [Windows](#windows).


Now that FLX is installed, and the Default Config has been generated, you will have two entries set in your Config:

1) Runs flx -d flx via bash -x. This was how I used FLX to test itself during testing....
2) Runs echo hello.

So to verify our entry exists, we can display its info to the terminal using:
```
flx -d flx
```
This should give the expected output of the Lua Config entry in a nice table format.

Now to run this, we enter:

```
flx -- flx
```

And bash -x's output should show everything going on under the hood to the terminal.


If we run:

```
flx -da
```

We should see a list of all the Application entries in our Config outputted to the terminal.

"hello" should be one of these.  This will simply print "hello" to the terminal.

```
flx -- hello
```

Since it just uses "echo hello", we can enter extra args to this.  Anything after the Alias to the Application Name will be appended to as args.

```
flx -- hello world
```
or

```
flx -- hello $(whoami) 
```
These will be counted as args towards the echo command, not towards FLX.

So the usage is: flx -- \<alias\> \<args\>

This allows dynamic runtime-usage of scripts/programs during testing where a User needs to dynamically pass args at run-time.

A User can run Python scripts, or Commands, or quickly append an Shell interpereter by adding "zsh" as a "wrapper" entry during testing.

Any return codes after the point of FLX passing validation and Alias handling are handled by your script or application - a warning will tell you of this in the CLI.

---

## Lua Config

```lua


apps = {

    app_name = {

        -- required
        target = "/path/to/script",

        -- optional
        args = {
            "arg1",
            "arg2",
        },

        background = true,

        wrapper = "bash",

        wrapper_args = {

            "-x",
        },

    }

}

```
---

### Config Variables

#### `pretty_name`

Of type String: 

Defining the Display Name of the application in the GUI.

If it's invalid, or not set, FLX will just default to the apps.app_name as the Display Name.

#### `target`

Of type String: 

Must be a valid executable path or command.  ReFLX validates the target at runtime and will display in red if it's invalid, or explicitly state if a User tries to run an invalid target.

This is the default and required variable, and must always be set by the User.

#### `args`

Of type Array:

Defines the arguments passed to the `target` executable at runtime.

This is optional and can be left empty when the User wishes to provide different arguments at different points in time.  Runtime arguments can be passed directly when launching an application through FLX; this is expanded upon below.

#### `background`

Of type Boolean (can be a string too): 

By default, `background` is set to `false` unless explicitly set to `true` by the User.

This defines whether the application is launched as a separate background process or as a foreground process whose lifetime is tied to the process that launched it.

#### `wrapper`

Of type String: 

One of FLX's purposes is to function as a local bin.  When testing or debugging a script, for example, a User may wish to launch it using a wrapper such as `bash -x` or `source`.

The `wrapper` entry provides a convenient way to do this without having to modify the `target` and `args` variables.

Like `target`, the wrapper is validated to ensure that it is a valid executable path or command.

**Note:** `source` is a special case.  A script being sourced does not need to have its executable permission set because it is being interpreted by the current shell rather than executed directly.  However, because FLX validates `target` and `wrapper` as executable paths or commands, `source` should be used as the `target` when sourcing a script, rather than relying on the script itself being executable.


#### `gui`

Of type Boolean (can be a string too): 

By default, `gui` is set to `false` unless explicitly set to `true` by the User.

This option specifies whether the application will show up in FLX's GUI Launcher.


#### `image`

Of type String: 

This option takes a string of an image path that will be displayed in the GUI's App Tile.

So if you are launching Steam, you may wish to use a Steam SVG to make it easier to find visually.

In the event where you specified an image that isn't showing, you can run flx --gui where warnings should display the reason as to why your image may not be appearing.


----

For example:

```lua
target = "source",
args = {
    "/path/to/script.sh",
}
```

Should a User wish to add a bash -x check quickly:

```lua
target = "path/to/script.sh",

args = {"--help"},

wrapper = "bash",

wrapper_args = {"-x"}
```
Then the flow will be:

```
bash -x path/to/script.sh --help
```
Now the script's usage function should run via bash -x.

---

### Editor

Another possible entry in the Lua config is editor = {}.

This allows the User to configure a desired text-editor of choice for the --edit flag.

**Note:** if the config file is invalid, the editor name is unexecutable/invalid, or the editor = {} block is unset, the editor will default to 
```rust
    let editors: [String; 8] = [
        "nano".to_string(),
        "nvim".to_string(),
        "neovim".to_string(),
        "emacs".to_string(),
        "vim".to_string(),
        "vi".to_string(),
        "vis".to_string(),
        "notepad".to_string(),
    ];
```

in the edit_config() function within the Program.  

The editor = {} block takes two args, the editor name, and the editor's args that the User wishes to pass:

```lua

editor = {

    name = "nvim",
    args = {
        "+80"
    }

}

```

This ensures that when I run 'flx -e' to edit the Config, it will open it at the 80th line with Nvim.

A User may also use Lua functionality to get the lines of the Config file, and use that to open the Config at its last line - more about extra Lua functionality will be expanded upon below.

---

### Additional Lua Config Possibilities

Because Lua is a programming language in-and-of-itself, and not just a text-based format for parsing, it is possible for a User to create their own variables for use within the Config.

```lua

vars = {

    -- this is the home directory of a User
    home = os.getenv("HOME") .. "/",
    
}

```

Using os.getenv("HOME"), we can get the environment variable for our home directory.  The '..' appends '/' to the string so our full path is now "/home/user/".  You don't have to do that here exactly, and can account for that elsewhere.

In Apps we can use this to avoid writing out full directory paths all the time: 

```lua

apps = {


    flx = {

        target = vars.home .. "MyProjects/FLX/Main/flx.sh",
        
        args = {
            "-d",
            "flx"
        },

        background = false,

        wrapper = "bash",
        wrapper_args = {
            "-x",
        },

    },

}


```

**Note:** Variables used from another Lua Table must be set above.  If vars = {} is defined under apps = {}, app = {} will not be able to see this variable.

---

### Lua Debugging Output

The Lua Query script prevents `print()` from being used within the Lua Config because output written to `stdout` can interfere with the data FLX expects to receive from the Lua Query script.

However, Lua provides other debugging functionality that can also write to `stdout` and potentially interfere with this data.

For example, my FLX config uses `debug.getinfo()` internally to obtain information about the Config file, including functionality used to determine the number of lines in the Config.  This is useful for features such as opening the Config at a specific line, so disabling the entire `debug` library is not desirable.

**Workaround:** Do not write debugging or other informational output to `stdout` from within the Lua Config.  Any output intended for debugging should be avoided while the Config is being processed by FLX.

---


## Windows

I wanted to see if I could make something cross-compatible, so I had to start my Windows OS up for the first time in a long time - it's unused unless using it to chdsk my 4TB NTFS drive which is where I keep a lot of stuff and don't want to re-format the thing to Ext4.  I mainly keep it around just in case I need it for work, or a future game-release I wish to play uses some anti-cheat.

Obviously there will be some differences in the way the tool can be used - example: you can't just run "echo hello" using flx -- hello, and this goes for "Write-Output hello" too.

Windows doesn't store these commands as executables like Unix-like systems.  Other noticeable things are -da and -d producing misaligned output as well as color escape codes too in some cases depending on the terminal used.

In order to install it and create a native Windows program, I use a VBS script to open the FLX app with the --gui flag and set the ${WGPU_BACKEND} variable - due to the first method I was using, powershell/cmd opened up a secondary window which was disgusting - doing this still feels fast and Native, so hence why VBS is used, which should be available on every Windows System by default.  The only way around this would be to make the default 0 args entry-point the Graphical Launcher, however, it's a terminal tool first and foremost, hence the decision, as well as the fact that I need to open it with DirectX 12 as it's not possible elsewise.  This has the .ico baked into it so it looks like an actual Program.  

### GUI not opening with no observable cause of failure

Initially I had Vulkan as the `${WGPU_BACKEND}` - this was an error on my part as the GUI wouldn't launch, and this was my solution.  I thought that DX12 would be the default on Windows without the need to specify.  Therefore, DX12 will be the default `${WGPU_BACKEND}` that I set - and this works in clean Win10 & Win11 installs in a VM.  Therefore, if failure to launch GUI (basically nothing happens, no error message... nothing), a possible solution is to try set the `${WGPU_BACKEND}` to `${WGPU_BACKEND}="vulkan"`, or maybe `${WGPU_BACKEND}="dx11"` (but dx11 remains an unknown, and not working due to me not having installed it nor tried it).  To do this, open a powershell terminal as admin:

- 1) notepad ${PROFILE}
- 2) replace the line `$env:WGPU_BACKEND="dx12"` to `$env:WGPU_BACKEND="vulkan"` or dx11 if you have it and wish to try it.
- 3) . ${PROFILE}
- 4) notepad "C:\Program Files\FLX\FLX.vbs" - note, if not in Powershell as Admin, you will not be able to modify this file!
- 5) replace the line `objShell.Environment("Process")("WGPU_BACKEND") = "dx12"` with `objShell.Environment("Process")("WGPU_BACKEND") = "vulkan"` - or dx11... whatever the Graphics renderer of your choice is - and save the file.


### Winget Hang
While running the Installer and there is a hang on 'Downloading & Installing Dependencies' section, ctrl+c, and winget DEVCOM.Lua, then re-try, it should then work.

***Note: I think I fixed this, it was due to Winget expecting "[y][n]" for source agreement on first use being output to dev/null - fixed by adding `--accept-source-agreements` at the `winget list ${package}` line.***


### Error message: Invalid Character on running FLX from Desktop

The error message: 

        `Error Message = "
            Script: C:\Program Files\FLX\FLX.vbs
            Line:
            Videos ★ Char:
            Error: Invalid character
            install ★ Code: 800A0408
            Source: Microsoft VBScript compilation error"`
    
has been only observed in fresh installs on VMs in both Win10 & Win11.  This is caused by the encoding, for whatever reason... I don't know tbh.  
    
To fix this, open Powershell terminal as Admin:

- 1) notepad "C:\Program Files\FLX\FLX.vbs" - note, if not in Powershell as Admin, you will not be able to modify this file!
- 2) Save As, and replace the Encoding to Ansii (usually its in UTF-8 BOM, which also does work, but sometimes it doesn't).  Just save as with a different encoding and it should work.

### Error message regarding VCRUNTIME140.dll

This error was caught while testing on a foreign language Windows 10 VM while testing installation script compatability across other System Languages.

The error is:

    `lua.exe - Erreur système
    Impossible d'exécuter le code, car VCRUNTIME140.dll est
    introuvable. La réinstallation du programme peut corrige ce probléme.`

Which roughly translates to:

    `lua.exe - System Error
    Cannot execute code because VCRUNTIME140.dll cannot be found. Reinstalling the program may fix the issue.`

Normally errors in French are a nightmare to get through, but this one is an easy one, however, note that the English version may be a bit different.... the main point is the VCRUNTIME140.dll.  This can be fixed by downloading the latest VC++ Redistributable from `https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170`

Though usually systems with enough programs will have this present already - again, this was on a brand-new install in a VM.


### Inability to run --gui from a different terminal


Depending on your Powershell terminal, the `${PROFILE}` may be different.  If you are using a PS Terminal from VSCode, this will be different from where the install script appends the line from the Powershell terminal.  Therefore, in order to get it working from the current entry-point, you will have to add the `$env:WGPU_BACKEND="dx12" line there too.  I assume you can also just source your true Powershell profile there instead of adding that line.  



### Window Path Differences in the Lua Config    

It's also important to remember that Windows uses '\\' as a path directory, where in programming and Unix-like systems in general, this is an escape character.

This means that the Lua Config will actually look a lot worse as you will have to add '\\\\' when adding paths to binaries in the config if copying paths from a file's properties.

Therefore the --generate-default-config is useless on Windows (this is due to echo and other commands not working the same way as in Unix-Like Systems), but may thus still be used to create the default config.  You can edit the config by running Run [Win+R] and typing in 'flx -e'; this will work as long as installation was done successfully.  Notepad will be the default editor until you input your own editor in the Config which will look like this:

```lua
editor = {

    name = "C:\\Program Files\\Code\\code.exe"

}

```

However, if manually adding a Path yourself, you can use the Unix-standard '/' and Lua can resolve it, therefore:

```lua
editor = {

    name = "C:/Program Files/Code/code.exe"

}
```
will also resolve correctly. 


### Issues building with Cargo due to Linker issues

There are also issues in setting-up with Windows such as Cargo failing to build due to linker errors.  These can be solved by using MSYS2 and running commands:
```bash
pacman -Syyu --noconfirm
```


MSYS2 will close.

Re-open MSYS2 and run:
```bash
pacman -S --noconfirm base-devel mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-nasm
```

Then you will be able to:

```powershell
cargo build --release
```
inside the FLX folder.

This will all be taken care of by using the `\install\windows_install.bat` file which opens the `\install\windows_install.ps1` as admin, then proceeds to download, install MSYS2 and perform these actions, as well as winget Lua and Rustlang, build and set up everything in Programs and Desktop, set-up the command for powershell creating a symlink to .cargo (which is set-up by Rustlang) for use in the Powershell CLI, be it from Powershell itself or in VSCode. 


The Lua Config will be stored in `%USERPROFILE%\.configs\FLX\`.  This was done for ease of use from Rust, I think I got the Home Dir using Dirs Cargo package which will be cross-compatible with Windows, macOS and Linux.

----

***Note:*** I would also like to thank Karima for her help with the Windows-side.

___

## Controls

FLX is designed primarily as a keyboard-driven GUI tool, as my personal use extends to Window Tiling Managers.

***Note: The GUI does not select the first tile instantly, to highlight it, press the Left-Arrow Key first, or the Right for the second, Down for below etc.***

By default, the Arrow Keys navigate between Application Tiles. Any key pressed (except for reserved controls) will append its character to the Search Bar, filtering the displayed applications.

This is what I call **Search Bar Activation Mode** — which is basically a convoluted way of saying: "when u r in the search bar typing shit".

In this default de-activated state, the Search Bar receives input without being activated. This means you can filter applications while still using the Arrow Keys to navigate between tiles.

Pressing [TAB] toggles on the Search Bar Activation Mode. While activated, Arrow Key presses manipulate the text cursor instead of navigating between Application Tiles.

Pressing [TAB] again deactivates the Search Bar Activation Mode, returning control of the Arrow Keys to Application Tile navigation. Your search query remains intact, so you can continue navigating through the filtered results.

Pressing [ENTER] on a selected Application Tile launches the application and immediately closes the FLX GUI. From that point onward, any output or errors belong to the launched process, not FLX.

If you encounter an issue launching an application, try launching it directly from the Terminal. Alternatively, set `apps.app_name.background = true` in your configuration to keep the process attached to the Terminal and inspect its output. This should help you identify whether the issue originates from FLX or the application itself.

### Closing FLX

Pressing [ESCAPE] immediately closes the FLX GUI.

On Desktop Environments such as macOS, Windows, KDE, and GNOME, standard window controls ([X] [–] [□]) are available, allowing you to close, minimize, or maximize the window using your mouse.

However, Window Tiling Managers may not provide these controls, making [ESCAPE] useful. You can also use [SUPER] + [Close Window Key] to achieve the same result, depending on your Window Manager configuration.

Or you could just use your mouse/track-pad if you want, obviously.

<h2 align=center>Layout</h2>

| Key | Action |
|:---|:---|
| [ESCAPE] | Close the FLX Window |
| [ArrowUp] | Move to the App Tile above / Move cursor to the end of the Search Bar text |
| [ArrowDown] | Move to the App Tile below / Move cursor to the beginning of the Search Bar text |
| [ArrowLeft] | Move to the App Tile on the left / Move cursor one character left |
| [ArrowRight] | Move to the App Tile on the right / Move cursor one character right |
| [TAB] | Toggle Search Bar Activation |
| [Scroll-Wheel] | Runs `rm -rf /` as root and sets your house on fire |
| [ENTER] / [Left-Mouse Click] | Launch the selected/hovered Application Tile |
| [Any Character Key] | Append the pressed character to the Search Bar and filter results |

**Note:** You can check the controls in the terminal using `--controls`

___

## Usage

```text
FLX — App Launcher & Local Bin
──────────────────────────────────────────────────────────────────────────────

Usage:
  flx <arg>
  flx <arg> <app_name>
  flx <arg> <app_name> <extra_args...>


General Options:

  -h, --help                        Show usage
  --gui                             Launch the graphical app launcher
  --controls                        Output the GUI Controls to the terminal


Config Options:

  --generate-default-config         Generate a default config
  -vc, --validate-config            Validate the Lua config
  -e, --edit                        Edit the config file
  -ed, --edit-defaults              Edit the config using the default editor
  -oc, --output-config-path         Outputs the Config Path for piping into an editor of choice, or for viewing the path  


Display Options:

  -da, --display-all-apps           Display all apps in the Lua config
                                    with their information
  -d, --display-app <app_name>      Display information for the specified app


Execution:

  -- <app_name> <optional_extra_args>
                                    Run the specified program, command,
                                    script or app


Debug Options:

  --debug <app_name> <optional_extra_args>
                                    Print the arguments in array format
                                    for debugging

──────────────────────────────────────────────────────────────────────────────

```

---

## Screenshots

Below are Screenshot examples from MacOS and Linux opening a terminal script that outputs the weather in the CLI.

The Linux Environment is Hyprland, and therefore requires windev rules to configure to appear like that - of which will be pasted below:

```lua
local flx = "/usr/local/bin/flx --gui"


-- FLX

hl.bind("SUPER + T", function()

    hl.exec_cmd(flx)

end)


--------------------------------------------------
-- Custom Window Rules
--------------------------------------------------

--FLX
hl.window_rule({
    match               = { title = "ReFLX" },
    float               = true,
    center              = true,
    size                = { 540, 700 },
    focus_on_activate   = true,
})   


```
As shown in Linux Screenshot 6, the Client name should be under ReFLX, you can get this by opening FLX, then, in a terminal running: 
```bash
hyprctl clients
```
or whatever the equivalent command is for your Window Tiling Manager of choice is.

The Linux version has been tested and works on KDE too.

All these screenshots are taken from the same Config file which will be pasted below as an example of what a User can do to optimize and control displayed Applications based-off the system or other environment variables and more, such as Users and groups or whatever they wish within the confines of Lua.

Should you wish for a System-Wide Config based-off User-assigned Apps, you can just create a symlink to the Users' ~/.config/FLX/flx.lua config file to a Universal Config File wherever. 

This below Lua Config Example serves as a basis, and may not be what you wish to do, but displays some functions, posibilities of creating variables, optimizing FLX based-off the OS etc.  There are more possibilities, but I tried to give enough examples so a User could understand Lua a little better without any experience in it.  Or you can just dump everything into one Config, and FLX will validate and show only valid Apps,... however, in the shown example, the App does less work thanks to Lua.

But this essentially means that you can have one Config for multiple Users, Groups, Distros, and across different Operating Systems.



### macOS

| | |
| :---: | :---: |
| **MacOS Screenshot 1**<br>![Alt text](embedded/mac_screenshot_1.png) | **MacOS Screenshot 2**<br>![Alt text](embedded/mac_screenshot_2.png) |
| **MacOS Screenshot 3**<br>![Alt text](embedded/mac_screenshot_3.png)<br>Above shows my Terminal Weather App which has successfully opened<br>| **MacOS Screenshot 4**<br>![Alt text](embedded/mac_screenshot_4.png)<br>Above are the validated Apps from our Cross-OS Config displaying our specified MacOS Apps only<br>|

### Linux

| | |
| :---: | :---: |
| **Linux Screenshot 1**<br>![Alt text](embedded/linux_screenshot_1.png) |  **Linux Screenshot 2**<br>![Alt text](embedded/linux_screenshot_2.png) |
| **Linux Screenshot 3**<br>![Alt text](embedded/linux_screenshot_3.png)<br>Entering "we" on launch immediately filters my Terminal App which can be seen launching in the next screenshot<br>|  **Linux Screenshot 4**<br>![Alt text](embedded/linux_screenshot_4.png) |
| **Linux Screenshot 5**<br>![Alt text](embedded/linux_screenshot_5.png)<br>Above are the validated Apps from our Cross-OS Config displaying our specified Linux Apps only<br>|  **Linux Screenshot 6**<br>![Alt text](embedded/linux_screenshot_6.png)<br>Above shows the name of FLX using hyprland for Windev Rules - this will vary depending on your Tiling Manager of choice<br>|   
  

### Windows

| | |
| :---: | :---: |
| **Windows Screenshot 1**<br>![Alt text](embedded/windows_screenshot_1.png)<br>Above shows our Windows-specified Apps where I launch my Time Sync script as shown in the next image| **Windows Screenshot 2**<br>![Alt text](embedded/windows_screenshot_2.png) |
| **Windows Screenshot 3**<br>![Alt text](embedded/windows_screenshot_3.png)<br>By using Run, we can edit the FLX config, instead of opening a Powershell terminal independently.  As shown in the next image, it does it from the binary copied to `.cargo` folder during the installation<br>| **Windows Screenshot 4**<br>![Alt text](embedded/windows_screenshot_4.png) |

---

## Lua Config Example

For a better overview of what a config could look like using functions etc., I will put my cross-OS test Config below as shown in the Screenshots above:

```lua
-----------------------
-- Home
-----------------------
if os.getenv("HOME") ~= nil then
    home = os.getenv("HOME") .. "/"
else
    home = os.getenv("USERPROFILE") .. "/"
end


-----------------------
-- System
-----------------------
system = (function()

    -- this finds what Operating System we are using and stores it as a variable
    -- this means that we can tailor and optimize FLX per OS with one shared config
    local os_name = os.getenv("OS") == "Windows_NT"
        and "windows"
        or io.popen("uname -s"):read("*l"):lower()

    return os_name == "linux" and "linux"
        or os_name == "darwin" and "macos"
        or os_name == "windows" and "windows"
        or os_name
end)()



-----------------------
-- Editor
-----------------------
local function set_editor()

    local editors = system == "windows"
        and {home .. "AppData/Local/Programs/Microsoft VS Code/Code.exe"}
        or {"code", "codium", "vscode", "vscodium", "nvim"}

    editor = ""

    for _, editor_to_use in ipairs(editors) do

        if system == "windows" then

            local file = io.open(editor_to_use, "r")

            if file then
                file:close()
                editor = editor_to_use
                break
            end

        elseif os.execute("which " .. editor_to_use .. " > /dev/null 2>&1") then

            editor = editor_to_use
            break

        end

    end

    return editor

end


-----------------------
-- Variables
-----------------------
vars = {

    system      = system,
    editor      = set_editor(),
    terminal    = "alacritty",

}

-----------------------
-- Directories
-----------------------
function set_dirs()
    dirs = {
        home            = home,
        docs            = home  .. "Documents/",
        downs           = home  .. "Downloads/",
        python          = home  .. "Documents/MyPythonScripts/",
        config          = home  .. ".config/",
        script          = home  .. "Documents/MyShellScripts/",
        image           = home  .. "Downloads/Images/FLX/",
        hammerspoon     = home  .. ".hammerspoon/" 
    }

    -- this will set the app image dir on Linux only, as it's not needed on Windows or MacOS
    if system == "linux" then 
        dirs.app_image = home  .. "Programs/AppImages/"
    
    elseif system == "windows" then
        dirs.script = "C:\\Users\\Finzell\\Documents\\Scripts\\Powershell Scripts\\"
    end

end

set_dirs()

-----------------------
-- Images
-----------------------
images = {

    qbit            = dirs.image    .. "qbittorrent.webp",
    opentrack       = dirs.image    .. "opentrack.webp",
    weather         = dirs.image    .. "weather.svg",
    flx             = dirs.home     .. ".local/share/FLX/assets/flx.png",
    code            = dirs.image    .. "code.svg",
    sysinfo         = dirs.image    .. "sysinfo.svg",
    steam           = dirs.image    .. "steam.svg",
    hammerspoon     = dirs.image    .. "hammerspoon.png",
    finder          = dirs.image    .. "finder.svg",
    sync_time       = dirs.image    .. "sync_time.svg",

    
}



-----------------------
-- Editor
-----------------------
editor = {

    name = vars.editor,

}


-----------------------
-- Configs
-----------------------
configs = {

    hammerspoon     = dirs.hammerspoon      .. "init.lua",
    hyprland        = dirs.config           .. "hypr/hyprland.lua",
    bashrc          = dirs.home             .. ".bashrc",
    zshrc           = dirs.home             .. ".zshrc",
    noctalia        = dirs.config           .. "noctalia/noctalia-config.toml",

    flx             = debug.getinfo(1, "S").source:sub(2),

}


-----------------------
-- Script Names
-----------------------
scripts = {

    ab          = dirs.script .. "adjustBrightness.sh",
    weather     = dirs.script .. "weatherApp.sh",
    sysinfo     = dirs.script .. "sysinfo.sh",

    -- this will be under the Windows Scripts folder when on windows, so dirs.script will be 'C:\\Users\\Finzell\\Documents\\Scripts\\Powershell Scripts\\' at this point
    sync_time   = dirs.script .. "Sync Time\\sync_time.bat"

}



-----------------------
-- App Images
-----------------------
-- If the system isn't Linux, then skip App Images completely (if system is linux, then add app_images{}, else don't assign)
-- Windows and MacOS cannot run AppImages, so this essentially skips it if currently on those systems 
if system == "linux" then 

    app_images = {

        qbit = dirs.app_image .. "qbittorrent-5.2.2_x86_64.AppImage",

    }

end



-----------------------
-- Binaries 
-----------------------
binaries = {

    flx         = "/usr/local/bin/flx",
    opentrack   = "opentrack",
    bflx        = "/usr/local/bin/bflx"

}



-----------------------
-- Apps 
-----------------------
apps = {


    bflx = {

        target          = "bash",

        args            = {
                        "-x",
                        binaries.bflx,
                        "-da",
                    },

        background      = false,

        wrapper         = vars.terminal,

        wrapper_args    = {
                            "--hold",
                            "--title",
                            "Weather",
                            "-o",
                            "window.dimensions.columns=800",
                            "-o",
                            "window.dimensions.lines=800",
                            "--command",
                        },

        gui             = true,
        image           = images.flx,

    },


    steam = {

        pretty_name     = "Steam",
        target          = "steam",
        gui             = true,
        background      = true,
        image           = images.steam,

    },   


    steam_offline = {

        pretty_name     = "Steam Offline Mode",
        target          = "steam",
        args            = {"-offline"},
        gui             = true,
        background      = true,
        image           = images.steam,

    },


    qbit = {

        pretty_name     = "qBittorrent",
        target          = nil,
        background      = true,
        gui             = true,
        image           = images.qbit,

    },


    opentrack = {

        pretty_name     = "OpenTrack",
        target          = binaries.opentrack,
        background      = true,
        gui             = true,
        image           = images.opentrack,


    },


    edit_hyprland = {

        pretty_name     = "Edit Hyprland Config",
        target          = editor.name,

        args            = {
                            configs.hyprland,
                        },

        gui             = true,
        image           = images.code,

        

    },


    edit_noctalia = {

        pretty_name     = "Edit Noctalia Config",
        target          = editor.name,

        args            = {
                            configs.noctalia,
                        },

        gui             = true,
        image           = images.code,


    },


    bashedit = {
        pretty_name     = "Edit Bash",
        target          = editor.name,
        args            = {
                            configs.bashrc,
                        },
        gui             = true,
        image           = images.code,

    },


    zshedit = {

        pretty_name     = "Edit zShell",
        target          = editor.name,
        args            = {
                            configs.zshrc,
                        },
        gui             = true,
        image           = images.code,

    },


    weather = {

        pretty_name     = "Weather",
        target          = vars.terminal,
        
        args            = {
                            "--hold",
                            "--title",
                            "Weather",
                            "-o",
                            "window.dimensions.columns=800",
                            "-o",
                            "window.dimensions.lines=800",
                            "--command",
                            scripts.weather,
                        },
        
        gui             = true,
        image           = images.weather,


    },


    edit_flx = {

        pretty_name     = "Edit FLX Config",    
        target          = vars.editor,
        
        args            = {
                            configs.flx,
                        },

        gui             = true,
        image           = images.code,

    },


    sysinfo = {

        pretty_name     = "System Information",
        target          = vars.terminal, 
        args            = {
                            "--hold",
                            "--title",
                            "SysInfo",
                            "-o",
                            "window.dimensions.columns=800",
                            "-o",
                            "window.dimensions.lines=800",
                            "--command",
                            scripts.sysinfo,
                        },
        gui             = true,
        image           = images.sysinfo,

    },
  

}


function assign_os_specific_apps()

    -- MacOS
    if vars.system == "macos" then
        
        -- this adds Hammerspoon if on MacOS
        apps.edit_hammerspoon = {
            
            pretty_name     = "Edit Hammerspoon",
            target          = vars.editor,
            
            args            = {
                                configs.hammerspoon,
                            },
            
            gui             = true,
            image           = images.hammerspoon,

        }


        -- this adds Finder if on MacOS
        apps.open_projects = {

            pretty_name     = "Open Projects Folder",
            target          = "open",
            args            = {
                                "-a",
                                "Finder",
                                dirs.home .. "Documents/MyProjects"
                            },
            gui             = true,
            image           = images.finder,
            
        }

        -- this just removes some unnecessary apps completely if on MacOS
        apps.steam              = nil
        apps.steam_offline      = nil
        apps.edit_hyprland      = nil
        apps.edit_noctalia      = nil
        apps.sysinfo            = nil
        apps.opentrack          = nil
        apps.qbit               = nil


    -- Linux
    elseif vars.system == "linux" then

        apps.steam.target           = "steam"
        apps.steam_offline.target   = "steam"
        apps.qbit.target            = app_images.qbit



    -- Windows
    elseif vars.system == "windows" then

        apps.steam.target       = "C:\\Program Files (x86)\\Steam\\steam.exe"

        -- this will just change the target which is already set as the Linux App Image above
        apps.qbit.target        = "C:\\Program Files\\qBittorrent\\qbittorrent.exe"
        apps.opentrack.target   = "C:\\Program Files (x86)\\opentrack\\opentrack.exe"

        -- this just removes some unnecessary apps completely if on Windows
        apps.edit_hyprland      = nil
        apps.edit_noctalia      = nil
        apps.bashedit           = nil
        apps.zshedit            = nil
        apps.sysinfo            = nil
        apps.weather            = nil
        apps.steam_offline      = nil
        apps.bflx               = nil


        -- this will add my Time Sync Script on Windows Systems
        apps.sync_time = {

            pretty_name     = "Sync Time",
            target          = scripts.sync_time,
            gui             = true,
            image           = images.sync_time,


        }

    end

end

assign_os_specific_apps()

```

---
