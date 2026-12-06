# Linux Installer for FLX... 

# Need to make a desktop ini file in Share?
# Have the icon actually set there and called there

# So copy the assets, then in the .../share/FLX dir I can add the ini + assets then I can call the png from this dir

# this will just set it up for Tiling Managers/Desktop Envs - the cargo build etc. will be done by the User

# TODO - Works on Hyprland and KDE, so should be good, need to fix the output, and maybe make an uninstall variant like in the macOS version

ROOT=()

SOURCE="${0}"

while [ -L "${SOURCE}" ]; do

    DIR="$(cd -P "$(dirname "${SOURCE}")" && pwd)" || exit 1
    SOURCE="$(readlink "${SOURCE}")" || exit 1

    case "${SOURCE}" in

        /*)  
        ;;
        
        *)
            SOURCE="${DIR}/${SOURCE}"
        ;;

    esac

done



SOURCE_DIR="$(cd -P "$(dirname "${SOURCE}")" && pwd)" || {
    \printf "[ERROR] Failed to resolve installer directory.\n" >&2
    exit 1
}

PROJECT_DIR="$(cd -P "${SOURCE_DIR}/.." && pwd)" || {
    \printf "[ERROR] Failed to resolve project directory.\n" >&2
    exit 1
}


ASSETS_DIR="${PROJECT_DIR}/assets"
APP_DIR="/usr/local/bin"

DOT_LOCAL_SHARE_FLX_DIR="${HOME}/.local/share/FLX"
DOT_LOCAL_SHARE_FLX_ASSETS_DIR="${LOCAL_SHARE_FLX_DIR}/assets/"

USR_SHARE_APPLICATIONS_DIR="/usr/share/applications"
USR_SHARE_APPLICATIONS_DESKTOP_INI_FILE="${USR_SHARE_APPLICATIONS_DIR}/flx.desktop"


DOT_LOCAL_SHARE_DESKTOP_INI_FILE="${DOT_LOCAL_SHARE_FLX_DIR}/flx.desktop"



BINARY_NAME="flx"

BINARY_FILE="${PROJECT_DIR}/target/release/${BINARY_NAME}"

DOT_LOCAL_SHARE_PNG_FILE="${ASSETS_DIR}/flx.png"

# maybe put the asset in ~/.local/share/flx




check_root(){


    \printf "\n[INFO] Checking root\n"

    local root=()

    #check for current privilege status
    if [ "${EUID}" -eq 0 ]; then 

        ROOT=()
        \printf "\n[INFO] User is already Root\n"
        return 0

    fi

    #test for sudo or doas
    if command -v sudo >/dev/null 2>&1; then
        
        root=("sudo")
        ROOT=("${root[@]}")
        \printf "\n[INFO] Using Sudo\n"
        return 0

    elif command -v doas >/dev/null 2>&1; then

        root=("doas")
        ROOT=("${root[@]}")
        \printf "\n[INFO] Using Doas\n"
        return 0

    else

        \printf "\n\n[ERROR] You need root privilege to run this - Sudo nor Doas appear to be installed!\n\n"
        return 3

    fi 

}


# --------------------------------------------------
# INSTALL SECTION
# --------------------------------------------------

create_flx_share_dir(){

    \printf "\n\n[INFO] Creating FLX App Directory\n"

    if [ -d "${DOT_LOCAL_SHARE_FLX_DIR}" ]; then
        \printf "\n[INFO] %s already exists\n" "${DOT_LOCAL_SHARE_FLX_DIR}"
        return 0
    fi

    #-debug \printf "%s doesn't exist, GO FUCK YOURSELF\n" "${DOT_LOCAL_SHARE_FLX_DIR}"
    mkdir -p "${DOT_LOCAL_SHARE_FLX_DIR}" || {
        \printf "\n[ERROR] An error occured creating dir: %s\n" "${DOT_LOCAL_SHARE_FLX_DIR}"
        return 5
    }

    \printf "[SUCCESS]\n"
    return 0

}

create_usr_share_applications(){


    # This is where it appears launchers like Noctalia etc. find .desktop files
    if [ ! -d "${USR_SHARE_APPLICATIONS_DIR}" ]; then

        local cmd=("${ROOT[@]}" "mkdir" "-p" "${USR_SHARE_APPLICATIONS_DIR}")

        echo "DEBUG ${cmd[@]}"
        
        # run the command - it requires root...
        "${cmd[@]}" || {
            \printf "\n[ERROR] Failure to create dir: %s\n" "${USR_SHARE_APPLICATIONS_DIR}"
            return 6
        }

    fi

    \printf "[SUCCESS]\n"
    return 0


}

copy_assets_and_ini(){

    \printf "\n\n[INFO] Copying assets\n"

    local cmd=("${ROOT[@]}" "cp" "${DOT_LOCAL_SHARE_DESKTOP_INI_FILE}" "${USR_SHARE_APPLICATIONS_DIR}")

    cp -r "${ASSETS_DIR}" "${DOT_LOCAL_SHARE_FLX_DIR}" || {
        \printf "\n[ERROR] Failure to copy Assets Directory to %s\n" "${DOT_LOCAL_SHARE_FLX_DIR}"
        return 7
    }

    "${cmd[@]}" || {
        \printf "\n[ERROR] Failed to copy %s to %s\n" "${DOT_LOCAL_SHARE_DESKTOP_INI_FILE}" "${USR_SHARE_APPLICATIONS_DIR}"
        return 8
    }

    \printf "[SUCCESS]\n"
    return 0

}

create_ini(){

    cat << INI > "${DOT_LOCAL_SHARE_DESKTOP_INI_FILE}"
[Desktop Entry]
Name=FLX
Comment=Open FLX's Graphical User Interface
Exec=${APP_DIR}/flx --gui
Icon=${DOT_LOCAL_SHARE_PNG_FILE}
Terminal=false
Type=Application

INI

}

verify_target_is_executable(){

    \printf "\n\n[INFO] Verifying binary has been built\n"

    if [ ! -f "${BINARY_FILE}" ]; then

        \printf "\n[ERROR] The Binary hasn't been built or cannot be found!\nGo to %s and run 'cargo build --release'\n" "${PROJECT_DIR}"
        return 2

    fi



    if [ ! -x "${BINARY_FILE}" ]; then

        local cmd=("${ROOT[@]}" "chmod" "+x" "${BINARY_FILE}")
        "${cmd[@]}" || {
            \printf "\n[ERROR] Failed to make the binary executable\n"
            return 2
        }

    fi

    \printf "[SUCCESS]\n"

}


setup_share(){

    create_flx_share_dir || return $?
    create_usr_share_applications || return $?
    create_ini || return $?
    copy_assets_and_ini || return $?

}


install(){

    check_root || return $?
    verify_target_is_executable || return $?
    setup_share || return $?

    \printf "\n[SUCCESS] FLX has been installed\n\n"

}



# --------------------------------------------------
# UNINSTALL SECTION
# --------------------------------------------------
remove_flx_dot_local_share_dir(){

    if [ ! -d "${DOT_LOCAL_SHARE_FLX_DIR}" ]; then
        \printf "\n[INFO] %s already doesn't exist, skipping...\n" "${DOT_LOCAL_SHARE_FLX_DIR}"
        return 0
    fi

    rm -r "${DOT_LOCAL_SHARE_FLX_DIR}" || {
        \printf "\n[ERROR] Failed to remove %s\n" "${DOT_LOCAL_SHARE_FLX_DIR}"
        return 9
    }

    \printf "[SUCCESS]\n"
    return 0

}


remove_flx_usr_share_ini(){


    local cmd=("${ROOT[@]}" "rm" "${USR_SHARE_APPLICATIONS_DESKTOP_INI_FILE}")

    if [ ! -f "${USR_SHARE_APPLICATIONS_DESKTOP_INI_FILE}" ]; then

        \printf "\n[INFO] %s doesn't exist, skipping...\n" "${USR_SHARE_APPLICATIONS_DESKTOP_INI_FILE}"
        return 0

    fi

    "${cmd[@]}" || {
        \printf "\n[ERROR] Failure to remove %s\n" "${USR_SHARE_APPLICATIONS_DESKTOP_INI_FILE}"
        return 10
    }

    \printf "[SUCCESS]\n"
    return 0

}


uninstall(){

    check_root || return $?
    remove_flx_dot_local_share_dir || return $?
    remove_flx_usr_share_ini || return $?

    \printf "\n[SUCCESS] FLX has been uninstalled\n\n"

}


# --------------------------------------------------
# Main
# --------------------------------------------------
main() {

    if [ "$#" -ne 1 ]; then
        \printf '\n[ERROR] Requires Arg - Usage: %s -i|--install|-u|--uninstall\n\n' "$0" >&2
        return 1
    fi

    case "$1" in

        -i | --install)
            
            install || return $?
            
        ;;

        -u | --uninstall)
        
            uninstall || return $?
            
        ;;

        *)
            \printf '\n[ERROR] Unknown argument: %s\n' "$1" >&2
            \printf '\n[INFO] Usage: %s -i|--install|-u|--uninstall\n\n' "$0" >&2
            return 1
        ;;

    esac

}


main "${@}"
