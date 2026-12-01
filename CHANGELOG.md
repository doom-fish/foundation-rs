# Changelog

This file records the important changes to `foundation-rs`.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Require `doom-fish-utils` 0.5.

### Fixed

- The build script no longer adds the `usr/lib/swift/macosx` directory of the Xcode toolchain as an rpath. That directory does not contain the Swift runtime libraries. The build script still searches it for the static Swift compatibility libraries ([doom-fish/screencapturekit-rs#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).
- The README tells how to build an `x86_64` binary for macOS 11.0. With the default `x86_64` target, macOS 10.12, the binary loads the Swift runtime through `@rpath` and stops at launch ([doom-fish/screencapturekit-rs#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).

## [0.2.4] - 2026-11-02

### Fixed

- `WebSocketTask::receive` gives an error event when Foundation completes the receive with neither a message nor an error. Before this change, the Swift wrapper of Foundation stopped the process with a trap. The Swift bridge now calls the Objective-C completion-handler form.

## [0.2.3] - 2026-11-01

### Changed

- `[dependencies]` gives only crates.io versions. A consumer that takes this crate from its Git repository does not need a patch for the sibling crates.
- `.cargo/config.toml` replaces the sibling crates with the sibling checkouts for local and CI builds, as before.

## [0.2.2] - 2026-11-01

### Added

- `FileManager::trash_item` moves an item to the Trash and returns its new path.
- `FileManager::set_excluded_from_backup` and `FileManager::is_excluded_from_backup` control the backup exclusion flag.
- File operations preserve path bytes and native error domains, codes and descriptions.
- The `trash_item` and `backup_exclusion` examples remove the items that they create.

## [0.2.1] - 2026-10-27

### Fixed

- Accept horizontal tabs in HTTP header values.
- Support an empty WebSocket close frame through code 1005.

## [0.2.0] - 2026-10-26

### Added

- Add the optional `network` feature for native HTTP and WebSocket clients.
- Add ephemeral sessions, incremental response data, bounded streamed uploads, native progress and strict system trust.
- Add host-controlled redirects, system proxies with local bypass, timeouts, cancellation and owned callbacks on a host-owned serial queue.
- Add WebSocket subprotocols, origin headers, text and binary messages, a 64 MiB default limit, ping and close codes.
- Preserve native errors, certificate trust details, underlying socket errors and protocol metrics.
- Compile to an empty library on non-macOS targets.

## [0.1.4] - 2026-10-26

### Fixed

- Use unit callback statements that pass Clippy 1.99.

## [0.1.3] - 2026-10-26

### Fixed

- Build the Swift bridge with the default SwiftPM build engine and use its reported product directory.

## [0.1.2] - 2026-10-24

### Added

- `Bundle` reads the main bundle: its identifier, its path and the paths of its auxiliary executables. A path is a copy of the file-system bytes.

## [0.1.1] - 2026-10-23

### Added

- `autoreleasepool` runs a closure inside an Objective-C autorelease pool. The pool drains when the closure returns or panics.
- `NotificationCenter` observes and posts named notifications. An observer removes itself when it drops.
- `ProcessInfo::begin_activity` starts a process activity. The `Activity` ends the activity when it drops.
- `ActivityOptions` supplies the activity options, and `ProcessInfo` supplies the thermal and power notification names.

## [0.1.0] - 2026-10-23

### Added

- `UserDefaults` for `NSUserDefaults`: the standard defaults, suites, registered values, and bool, integer, double and string values.
- `ProcessInfo` for `NSProcessInfo`: the operating system version and its description, a version check, the process name and identifier, the processor counts, the physical memory, the system uptime, the low power mode and the thermal state.
