// This plus some plist stuff and it will create a macOS application
// Don't need to understand it, just get it working, no functions etc. cuz I don't like the _ thing, and as long as it works, it works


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
} 
catch {
    log("Failed to launch Rust process: \(error)")
    exit(1)
}