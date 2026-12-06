# --------------------------------------------------
# FLX macOS Installer
# --------------------------------------------------

# This is the Installer to setup FLX as a macOS Application
# This will be independent of the Cargo install for the usual Terminal aspect of the Program
# So the user will git clone, cargo build --release themselves, and the chmod +x the installer and run it
# - should they wish to have the full application experience.


SOURCE="${0}"

while [ -L "$SOURCE" ]; do

    DIR="$(cd -P "$(dirname "$SOURCE")" && pwd)" || exit 1
    SOURCE="$(readlink "$SOURCE")" || exit 1

    case "$SOURCE" in

        /*)  
        ;;
        
        *)
            SOURCE="${DIR}/${SOURCE}"
        ;;

    esac

done



SOURCE_DIR="$(cd -P "$(dirname "$SOURCE")" && pwd)" || {
    \printf '[ERROR] Failed to resolve installer directory.\n' >&2
    exit 1
}

PROJECT_DIR="$(cd -P "${SOURCE_DIR}/.." && pwd)" || {
    \printf '[ERROR] Failed to resolve project directory.\n' >&2
    exit 1
}

ASSETS_DIR="${PROJECT_DIR}/assets"
APP_DIR="${HOME}/Applications/FLX.app"

BINARY_NAME="flx"
BINARY_FILE="${PROJECT_DIR}/target/release/${BINARY_NAME}"

PNG_FILE="${ASSETS_DIR}/flx.png"
SWIFT_FILE=""
ICONSET_TMP_DIR=""

# --------------------------------------------------
# Prerequisites
# --------------------------------------------------
prerequisites() {


    if [ ! -f "${BINARY_FILE}" ] || [ ! -x "${BINARY_FILE}" ]; then
        \printf '[ERROR] Missing or non-executable Rust binary: %s\n' \
            "${BINARY_FILE}" >&2

        \printf '\nRun command "cargo build --release" from %s\n' \
            "${PROJECT_DIR}" >&2
        return 2
    fi

    if [ ! -f "${PNG_FILE}" ]; then
        \printf '[ERROR] Missing application icon: %s\n' \
            "${PNG_FILE}" >&2
        return 2
    fi

    for dependency in swiftc iconutil sips codesign plutil; do
        
        if ! command -v "${dependency}" >/dev/null 2>&1; then
            \printf '[ERROR] Required dependency not found: %s\n' \
                "${dependency}" >&2
            return 3
        fi

    done

    return 0
}

# --------------------------------------------------
# Create application bundle
# --------------------------------------------------
create_app_bundle() {



    \printf '[INFO] Creating FLX application bundle...\n'

    if [ -d "${APP_DIR}" ]; then
        rm -rf "${APP_DIR}" || {
            \printf '[ERROR] Failed to remove existing application bundle.\n' >&2
            return 4
        }
    fi

    mkdir -p "${APP_DIR}/Contents/MacOS" \
        "${APP_DIR}/Contents/Resources" \
        "${HOME}/Applications" || {
        \printf '[ERROR] Failed to create application directories.\n' >&2
        return 4
    }

    cp "${BINARY_FILE}" "${APP_DIR}/Contents/MacOS/FLXCore" || {
        \printf '[ERROR] Failed to copy Rust executable into application bundle.\n' >&2
        return 4
    }

    chmod +x "${APP_DIR}/Contents/MacOS/FLXCore" || {
        \printf '[ERROR] Failed to set executable permissions on Rust binary.\n' >&2
        return 4
    }

    return 0

}

# --------------------------------------------------
# Generate macOS application icons
# --------------------------------------------------
generate_macos_icons() {


    \printf '[INFO] Generating macOS application icons...\n'

    ICONSET_TMP_DIR="$(mktemp -d)" || {
        \printf '[ERROR] Failed to create temporary icon directory.\n' >&2
        return 5
    }

    ICONSET_DIR="${ICONSET_TMP_DIR}/FLX.iconset"

    mkdir -p "${ICONSET_DIR}" || {
        \printf '[ERROR] Failed to create iconset directory.\n' >&2
        return 5
    }

    for size in 16 32 64 128 256 512 1024; do
        
        sips -z "${size}" "${size}" "${PNG_FILE}" \
            --out "${ICONSET_TMP_DIR}/source_${size}.png" >/dev/null || {
            \printf '[ERROR] Failed to generate %sx%s icon.\n' "${size}" "${size}" >&2
            return 5
        }

    done


    cp "${ICONSET_TMP_DIR}/source_16.png" \
        "${ICONSET_DIR}/icon_16x16.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_32.png" \
        "${ICONSET_DIR}/icon_16x16@2x.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_32.png" \
        "${ICONSET_DIR}/icon_32x32.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_64.png" \
        "${ICONSET_DIR}/icon_32x32@2x.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_128.png" \
        "${ICONSET_DIR}/icon_128x128.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_256.png" \
        "${ICONSET_DIR}/icon_128x128@2x.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_256.png" \
        "${ICONSET_DIR}/icon_256x256.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_512.png" \
        "${ICONSET_DIR}/icon_256x256@2x.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_512.png" \
        "${ICONSET_DIR}/icon_512x512.png" || return 5

    cp "${ICONSET_TMP_DIR}/source_1024.png" \
        "${ICONSET_DIR}/icon_512x512@2x.png" || return 5


    iconutil -c icns "${ICONSET_DIR}" \
        -o "${APP_DIR}/Contents/Resources/flx.icns" || {
        \printf '[ERROR] Failed to create flx.icns.\n' >&2
        return 5
    }


    \printf '[INFO] Application icons generated successfully.\n'

    return 0

}


# --------------------------------------------------
# Generate and compile Swift launcher
# --------------------------------------------------
generate_swift_file() {
    
    \printf '[INFO] Generating Swift launcher...\n'

    SWIFT_FILE="$(mktemp "${TMPDIR:-/tmp}/FLXLauncher.XXXXXX")" || {
        \printf '[ERROR] Failed to create temporary Swift file.\n' >&2
        return 6
    }

    mv "${SWIFT_FILE}" "${SWIFT_FILE}.swift" || {
        \printf '[ERROR] Failed to rename temporary Swift file.\n' >&2
        rm -f "${SWIFT_FILE}"
        return 6
    }

    SWIFT_FILE="${SWIFT_FILE}.swift"

    cat > "${SWIFT_FILE}" <<'SWIFT'
import Foundation
import Darwin

let launcherURL = URL(fileURLWithPath: CommandLine.arguments[0])
let logURL = FileManager.default.homeDirectoryForCurrentUser
    .appendingPathComponent("flx-launch.log")

func log(_ message: String) {
    let line = "\(Date()): \(message)\n"
    if let data = line.data(using: .utf8),
       let handle = try? FileHandle(forWritingTo: logURL) {
        handle.seekToEndOfFile()
        handle.write(data)
        handle.closeFile()
    } else {
        FileManager.default.createFile(atPath: logURL.path, contents: line.data(using: .utf8))
    }
}

let binaryURL = launcherURL
    .deletingLastPathComponent()
    .appendingPathComponent("FLXCore")

log("Launcher started")
log("Executable: \(binaryURL.path)")
log("Arguments: \(CommandLine.arguments)")
log("Working directory: \(FileManager.default.currentDirectoryPath)")
log("PATH: \(ProcessInfo.processInfo.environment["PATH"] ?? "<missing>")")

let process = Process()
process.executableURL = binaryURL
process.arguments = ["--gui"] + Array(CommandLine.arguments.dropFirst())
var environment = ProcessInfo.processInfo.environment

environment["PATH"] = [
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin"
].joined(separator: ":")

process.environment = environment
do {
    try process.run()
    log("Rust process started; PID: \(process.processIdentifier)")
    process.waitUntilExit()
    log("Rust process exited with status: \(process.terminationStatus)")
    exit(process.terminationStatus)
} catch {
    log("Failed to launch Rust process: \(error)")
    exit(1)
}

SWIFT

    if [ "$?" -ne 0 ]; then
        \printf '[ERROR] Failed to write Swift launcher source.\n' >&2
        return 6
    fi

    swiftc "${SWIFT_FILE}" \
        -o "${APP_DIR}/Contents/MacOS/FLX" || {
        \printf '[ERROR] Failed to compile Swift launcher.\n' >&2
        return 6
    }

    chmod +x "${APP_DIR}/Contents/MacOS/FLX" || {
        \printf '[ERROR] Failed to set launcher permissions.\n' >&2
        return 6
    }

    \printf '[INFO] Swift launcher compiled successfully.\n'

    return 0
}


# --------------------------------------------------
# Create application bundle metadata
# --------------------------------------------------
create_app_bundle_metadata() {
    \printf '[INFO] Creating application metadata...\n'

    cat > "${APP_DIR}/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>FLX</string>

    <key>CFBundleDisplayName</key>
    <string>FLX</string>

    <key>CFBundleIdentifier</key>
    <string>com.flx.launcher</string>

    <key>CFBundleExecutable</key>
    <string>FLX</string>

    <key>CFBundlePackageType</key>
    <string>APPL</string>

    <key>CFBundleShortVersionString</key>
    <string>1.0</string>

    <key>CFBundleVersion</key>
    <string>1</string>

    <key>CFBundleIconFile</key>
    <string>flx.icns</string>

    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
</dict>
</plist>
EOF

    if [ "$?" -ne 0 ]; then
        \printf '[ERROR] Failed to write Info.plist.\n' >&2
        return 7
    fi

    if ! plutil -lint "${APP_DIR}/Contents/Info.plist" >/dev/null; then
        \printf '[ERROR] Generated Info.plist is invalid.\n' >&2
        return 7
    fi

    \printf '[INFO] Application metadata created successfully.\n'

    return 0
}


# --------------------------------------------------
# Sign application bundle
# --------------------------------------------------
sign_app_bundle() {

    \printf '[INFO] Signing application bundle...\n'

    codesign --force --deep --sign - "${APP_DIR}" || {
        \printf '[ERROR] Failed to sign application bundle.\n' >&2
        return 8
    }

    \printf '[INFO] Application bundle signed successfully.\n'

    return 0
}


# --------------------------------------------------
# Cleanup
# --------------------------------------------------
cleanup() {
    
    if [ -n "${SWIFT_FILE}" ]; then
    
        rm -f "${SWIFT_FILE}"
        SWIFT_FILE=""
    
    fi


    if [ -n "${ICONSET_TMP_DIR}" ]; then
        
        rm -rf "${ICONSET_TMP_DIR}"
        ICONSET_TMP_DIR=""
    
    fi

}


# --------------------------------------------------
# Install
# --------------------------------------------------
install() {

    prerequisites || return $?

    create_app_bundle || return $?

    generate_macos_icons || return $?

    generate_swift_file || return $?

    create_app_bundle_metadata || return $?

    sign_app_bundle || return $?

    \printf '\n'
    \printf '[INFO] Application location: %s\n' "${APP_DIR}"
    \printf '[SUCCESS] FLX has been installed.\n'

    return 0
}


# --------------------------------------------------
# Uninstall
# --------------------------------------------------
uninstall() {

    \printf '[INFO] Uninstalling FLX...\n'

    if [ ! -e "${APP_DIR}" ] && [ ! -L "${APP_DIR}" ]; then
        \printf '[INFO] FLX is not installed. Nothing to remove.\n'
        return 0
    fi

    if [ ! -d "${APP_DIR}" ]; then
        \printf '[ERROR] Application path exists but is not a directory: %s\n' \
            "${APP_DIR}" >&2
        return 9
    fi

    rm -rf "${APP_DIR}" || {
        \printf '[ERROR] Failed to remove application bundle: %s\n' \
            "${APP_DIR}" >&2
        return 9
    }

    \printf '[INFO] Removed: %s\n' "${APP_DIR}"
    \printf '[SUCCESS] FLX has been uninstalled.\n'

    return 0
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
            
            trap cleanup 0
            trap 'exit 1' HUP INT TERM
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
