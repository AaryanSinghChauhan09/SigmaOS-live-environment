# SigmaOS-live-environment

Live environment — archiso/live-boot environment detection

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-live-environment`
- **Depends on:** none declared
- **Test evidence:** `Compiles and passes AAA unit tests`
- **Next milestone:** Hardware and runtime integration

## Overview

Live-boot environment detection and backend dispatch for SigmaOS live
images. Classifies the running live session and provides a multicall CLI
front-end for ISO-authoring backend tools.

- **Category:** Utilities
- **Kind:** installer
- **Language:** Rust
- **License:** GPL-3.0-or-later

## What it does

- **Live-env detection** — reads `/proc/cmdline`, `/run/archiso/`, and
  `/etc/os-release` to classify the booted environment into a `LiveEnv`
  struct: `live_booted`, `copy_to_ram`, `persistence`, `no_persistence`,
  `boot_device`, `cow_device`/`cow_space_size`, `components`,
  `toram_userspace`
- **Testable core** — `detect_from(cmdline, archiso_dir, os_release)`
  separates classification from procfs access for unit testing
- **Backend dispatch** — `find_backend`/`run_backend` locate and execute
  ISO-authoring tools (`mkarchiso`, `archiso`, `xorriso`, `mkisofs`) on
  PATH or sbin dirs
- **Multicall CLI** — argv[0] or first argument `iso` dispatches to the
  backend chain; `live-environment <command> [args]` falls through to
  the default backend list

## Usage

```sh
cargo build --release

# As a library:
use live_environment::{detect, summary};
let env = detect();
for line in summary(&env) { println!("{line}"); }

# As a CLI (dispatches to mkarchiso/xorriso/etc.):
live-environment iso <args passed to backend>
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — live images this component detects/dispatches for
- [SigmaOS-live-iso](https://github.com/AaryanSinghChauhan09/SigmaOS-live-iso) — ISO generation (archived scaffold; real pipeline in SigmaOS-ISO) — Bootable ISO image builder and QEMU smoke test runner
- [SigmaOS-live-usb-builder](https://github.com/AaryanSinghChauhan09/SigmaOS-live-usb-builder) — live USB flashing

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-live-environment)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
