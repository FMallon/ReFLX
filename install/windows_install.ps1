# winget lua, Cargo
# wget Msys2 + install
# start-process msys2 then run the pacman commands to install the linker shite and dlls
# vbs script, with asset png as icon, and set wgpu environment variable
# Remember that VBS will be slowly deprecated by Windows, so will have to see - eventually I will need to figure stuff out to see if there is a better way
#- I could try C#... maybe create an exe that opens FLX and sets the WGPU background, but then it will be an extra thing for a User to compile;
#-- and you need .NET SDK to compile C# from what I remember a few weeks ago doing some C# shite 

# Thanks to Karima for her huge help with this too


#[String] ${REPO_LINK}           = "https://github.com/FMallon/REFLX-DEV/archive/refs/heads/main.zip" #https://github.com/FMallon/REFLX-DEV.git # this is dev repo
[String] ${BINARY_NAME}         = "flx.exe";

[String] ${SOURCE}              = "${PSScriptRoot}";

[String] ${USER_PROFILE_DIR}    = "${env:USERPROFILE}";

[String] ${PROJECT_DIR}         = "$(Split-Path ${SOURCE} -Parent)";
[String] ${ASSETS_DIR}          = "${PROJECT_DIR}\assets";
[String] ${BINARY_DIR}          = "${PROJECT_DIR}\target\release";
[String] ${INSTALL_DIR}         = "${PROJECT_DIR}\install";
[String] ${USER_DIR}            = [System.Environment]::GetFolderPath([Environment+SpecialFolder]::UserProfile);
[String] ${DOWNLOADS_DIR}       = (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path; # This should be good now on French/other systems; Make sure Program Files is ok too...
[String] ${FLX_DIR}             = "C:\Program Files\FLX"; #This naturally defaults to Programmes on French Win10 install, so weirdly enough, Windows can read this Folder across different languages, but not Downloads etc.? Downloads doesn't resolve to Telechargements like this resolves to Programmes

[String] ${BINARY_FILE}         = "${BINARY_DIR}\${BINARY_NAME}";
[String] ${LOG_FILE}            = "$DOWNLOADS_DIR\flx_install_log.txt";


[string] ${VBS_SCRIPT}          = @'
Set objShell = CreateObject("WScript.Shell")
objShell.Environment("Process")("WGPU_BACKEND") = "dx12"
objShell.Run """C:\Program Files\FLX\FLX.exe"" --gui", 0
Set objShell = Nothing
'@;


function winget_packages(){

    [OutputType([void])]
    param()

    Write-Host "`n[INFO] Downloading and installing dependencies...`n";


    [array] ${packages} = ("DEVCOM.Lua", "Rustlang.Rustup");


    foreach (${package} in ${packages}){
            
        winget.exe list ${package} --accept-source-agreements 2>$null | Out-Null;

        if (${LASTEXITCODE} -ne 0){
            Write-Host "`n[INFO] ${package} is not installed...attempting install now`n";
                
            winget.exe search ${package} 2>$null | Out-Null;

            if (${LASTEXITCODE} -eq 0){
                winget.exe install -e --id ${package} --silent --accept-source-agreements --accept-package-agreements;
            }
            else{
                Write-Host "`n[INFO] ${package} not found in Winget registry`n";
            }
        }
        else{
            Write-Host "`n[INFO] ${package} is already installed... skipping`n";
        }

    }

    # This is necessary to refresh the env, else the packages won't be found
    ${env:Path} = [System.Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path", "User");


}


function install_msys(){



    [OutputType([void])]
    param()

    if (Test-Path "C:\msys64\msys2.exe") {
        Write-Host "[INFO] MSYS2 already exists, skipping.";
        return;
    }

    [String] ${arch} = [System.Runtime.InteropServices.RuntimeInformation, mscorlib]::ProcessArchitecture;
    
    Write-Host "`n[INFO] Attempting to download MSys64...`n";

    switch (${arch}){

        "X64" {
            Write-Host "`n[INFO] Aarch: X64...`n";
            Invoke-WebRequest "https://github.com/msys2/msys2-installer/releases/download/2026-09-27/msys2-x86_64-20260927.exe" -OutFile "${DOWNLOADS_DIR}\msys2-installer.exe";
            Start-Process -FilePath "${DOWNLOADS_DIR}\msys2-installer.exe" -ArgumentList " in --confirm-command --accept-messages --root C:/msys64" -Wait;

        }

        "X86" {
            Write-Host "`n[INFO] Aarch: X86...`n";
            Write-Host "[INFO] Unsupported architecture... exiting now";
            exit 3;
        }

        "Arm" {
            Write-Host "`n[INFO] Aarch: Arm32...`n";
            Write-Host "[INFO] Unsupported by MSYS2... exiting now";
            exit 3;
        }

        "Arm64" {
            Write-Host "`n[INFO] Aarch: Arm64...`n";
            Invoke-WebRequest "https://github.com/msys2/msys2-installer/releases/download/2026-09-27/msys2-arm64-20260927.exe" -OutFile "${DOWNLOADS_DIR}\msys2-installer.exe";
            Start-Process -FilePath "${DOWNLOADS_DIR}\msys2-installer.exe" -ArgumentList " in --confirm-command --accept-messages --root C:/msys64" -Wait;

        }

        default {
            Write-Host "`n[ERROR] Unknown architecture: ${arch}... exiting now";
            exit 3;
        }

    }

}


function setup_msys(){

    [OutputType([void])]
    param()

    Write-Host "`n[INFO] Setting-up MSys2....`n";

    ${process} = Start-Process -FilePath "C:\msys64\msys2.exe" -ArgumentList "pacman -Syyu --noconfirm" -PassThru -Wait;

    if (${process}.ExitCode -ne 0){

        Write-Host "`n[ERROR] Failed to run C:\msys64\msys2.exe -ArgumentList pacman -Syyu --noconfirm`n";
        exit 4;

    }

    
    ${process} = Start-Process -FilePath "C:\msys64\msys2.exe" -ArgumentList "pacman -S --noconfirm base-devel mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-nasm" -PassThru -Wait

    if (${process}.ExitCode -ne 0){

        Write-Host "`n[ERROR] Failed to run C:\msys64\msys2.exe -ArgumentList pacman -Syyu --noconfirm`n";
        exit 4;

    }

}


function git_clone(){

    [OutputType([void])]
    param()

    #Invoke-WebRequest "${REPO_LINK}" -OutFile "${DOWNLOADS_DIR}\FLX.zip"
    #Invoke-WebRequest "https://github.com/FMallon/REFLX-DEV.git" -OutFile "C:\Users\Finzell\Downloads\FLX"
    #Invoke-WebRequest https://github.com/msys2/msys2-installer/releases/download/2026-09-27/msys2-arm64-20260927.exe -OutFile "C:\Users\Finzell\Downloads\FLX"

    #Expand-Archive -Path "${DOWNLOADS_DIR}\FLX.zip" -DestinationPath "${DOWNLOADS_DIR}\FLX" -Force

    #Set-Location "${DOWNLOADS_DIR}\FLX"

    #[TODO] actually, Windows can do this themselves, they may dl by the .zip etc., and not use git clone
    # I could actually install MSys2 first as I think it includes git, but not sure, then do a git clone 
    #- but I will need to test on clean machines, and I cannot be bothered spending hours installing Windows VMs right now - so future thing to consider

    git clone "https://github.com/FMallon/REFLX-DEV" "${DOWNLOADS_DIR}\FLX"
    Set-Location "${DOWNLOADS_DIR}\FLX"


}


function set_env_vars(){


    [OutputType([void])]
    param()

    Write-Host "`n[INFO] Setting-up the Environment Variables....`n";


    if (-not (Test-Path ${PROFILE}) -or (Get-Item ${PROFILE}).Length -eq 0) {
        try {
                New-Item -ItemType File -Path ${PROFILE} -Force -ErrorAction Stop | Out-Null
            }
        catch {
            Write-Host "`n[ERROR] Could not find or create '${PROFILE}'.`n"
            exit 3
        }
    }


    [Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\msys64\ucrt64\bin", "User");

    $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User");

    ${line} = '$env:WGPU_BACKEND = "dx12"';

    if (-not (Select-String -Path "${PROFILE}" -SimpleMatch -Pattern ${line} -Quiet -ErrorAction SilentlyContinue)) {
        Add-Content -Path "${PROFILE}" -Value ${line} -Encoding UTF8;
    }
    else {
        Write-Host "[INFO] WGPU_BACKEND already configured, skipping...";
    }

    . "${PROFILE}";

}


function cargo_build(){

    Write-Host "`n[INFO] Compiling the Binary....`n";

    cd ${PROJECT_DIR};

    rustup default stable-x86_64-pc-windows-gnu; # This can error if already set, so no return on fail

    cargo build --release;

}



function prerequisites(){

    [OutputType([bool])]
    param()

    Write-Host "`n[INFO] Checking Pre-Requisites`n";

    [array] ${required_packages} = ("lua", "cargo");

    foreach (${cmd} in ${required_packages}) {
        
        if (Get-Command -Name ${cmd} -ErrorAction SilentlyContinue) {
            Write-Host "`t${cmd}: OK";
        }
        else {
            Write-Host "`t${cmd}: not found";
            return ${false};
        }
    }   

    return ${true};

}


function flx_setup(){

    [OutputType([void])]
    param()


    Write-Host "`n[INFO] Setting up FLX in Program Files and creating Desktop Shortcut`n";

    if (!(Test-Path ${FLX_DIR})){
        New-Item -ItemType Directory -Path ${FLX_DIR} -Force | Out-Null;
    }

    Copy-Item -Path ${BINARY_FILE} -Destination ${FLX_DIR} -Force;

    if (-not (Test-Path ${BINARY_FILE}) -or (Get-Item ${BINARY_FILE}).Length -eq 0) {
        Write-Host "`n[ERROR] Target wasn't built correctly, cannot find ${BINARY_FILE}`n";
        exit 5;
    }
        
    Copy-Item -Path ${BINARY_FILE} -Destination "${USER_DIR}\.cargo\bin\" -Force;


    Copy-Item -Path ${ASSETS_DIR} -Destination "${FLX_DIR}\assets" -Recurse -Force;
    Set-Content -Path "${FLX_DIR}\FLX.vbs" -Value ${VBS_SCRIPT} -Encoding UTF8;

    [System.__ComObject] ${WScript} = New-Object -ComObject WScript.Shell;

    [String] ${Desktop}             = [Environment]::GetFolderPath("Desktop");
    [String] ${StartMenu}           = [Environment]::GetFolderPath("Programs");

    [array] ${Shortcuts}            = @(
                                        "${Desktop}\FLX.lnk",
                                        "${StartMenu}\FLX.lnk"
                                    );


    foreach (${ShortcutPath} in ${Shortcuts}){

        ${Shortcut}                     = ${WScript}.CreateShortcut(${ShortcutPath});

        ${Shortcut}.TargetPath          = "${env:SystemRoot}\System32\wscript.exe";
        ${Shortcut}.Arguments           = "`"${FLX_DIR}\FLX.vbs`"";
        ${Shortcut}.WorkingDirectory    = ${FLX_DIR};
        ${Shortcut}.IconLocation        = "${FLX_DIR}\assets\flx.ico,0";

        ${Shortcut}.Save();

    }

}


function run_tests(){


    [OutputType([void])]
    param()

    Write-Host "[INFO] Generating default config and running tests...`n";

    # Generate default config if missing or empty
    ${flx_config_path} = flx -oc;

    if (-not (Test-Path ${flx_config_path}) -or (Get-Item ${flx_config_path}).Length -eq 0) {
        flx --generate-default-config;
        if ($LASTEXITCODE -ne 0) {
            Write-Host "[ERROR] Failed to generate default config.";
            exit 1;
        }
    }

    # Test default app listing
    flx -da;
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Default app listing test failed.";
        exit 1;
    }


    Write-Host "`n[SUCCESS] All tests passed.";

}


function main(){


    [OutputType([void])]
    param()


    install_msys;
    setup_msys;
    set_env_vars;

    winget_packages;

    if (-not (prerequisites)) {
        Write-Host "[ERROR] Exiting Early - A dependency is missing";
        exit 2;
    }

    cargo_build;
    flx_setup;

    run_tests;

}

main *>&1 | Tee-Object -FilePath ${LOG_FILE}
