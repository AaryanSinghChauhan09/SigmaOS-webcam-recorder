# SigmaOS-webcam-recorder

Webcam photo / video recorder

- **Category:** Creative
- **Engine:** webcam
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

```sh
usage: sigmaos-webcam-recorder <command> [args]
commands:
  attach <device-node> <name>       attach a camera (e.g. /dev/video0 'USB Cam')
  format <min-fps>                  select best format at >= fps
  start                              begin recording
  pause                              pause recording
  resume                             resume recording
  stop                               stop recording
  segment <secs>                     set segment rotation seconds
  status                             recorder state + elapsed
```

Run `sigmaos-webcam-recorder --help` (or with no arguments) for usage.
