# VESC communication for Rust

A `no-std`/`no-alloc` Rust implementation of the VESC®[^1] firmware
communication protocol, making it ideal for embedded systems, robotics, and any
application that needs to communicate with VESC motor controllers.

[^1]: https://vesc-project.com/

## Supported commands

> [!NOTE]
>
> If you find a missing command, feel free to contribute! Adding a new command
> should be relatively easy. Just follow the well-established pattern (see
> commits [`b0287c7`] and [`1049f10`] for reference).
>
> [`b0287c7`]: https://github.com/ikalnytskyi/vesc-rs/commit/b0287c7
> [`1049f10`]: https://github.com/ikalnytskyi/vesc-rs/commit/1049f10

| Command ID | Command Name                      | Status |
|:----------:|-----------------------------------|--------|
| `0`        | `FwVersion`                       | ✅     |
| `4`        | `GetValues`                       | ✅     |
| `5`        | `SetDuty`                         | ✅     |
| `6`        | `SetCurrent`                      | ✅     |
| `7`        | `SetCurrentBrake`                 | ✅     |
| `8`        | `SetRpm`                          | ✅     |
| `9`        | `SetPos`                          | ✅     |
| `10`       | `SetHandbrake`                    | ✅     |
| `12`       | `SetServoPos`                     | ✅     |
| `29`       | `Reboot`                          | ✅     |
| `30`       | `Alive`                           | ✅     |
| `34`       | `ForwardCan`                      | ✅     |
| `50`       | `GetValuesSelective`              | ✅     |
| `51`       | `GetValuesSetupSelective`         | ✅     |
| `84`       | `SetCurrentRel`                   | ✅     |
| `110`      | `SetOdometer`                     | ✅     |
| `128`      | `GetStats`                        | ✅     |
| `129`      | `ResetStats`                      | ✅     |
| `156`      | `Shutdown`                        | ✅     |
| `157`      | `FwInfo`                          | ✅     |
| `159`      | `MotorEstop`                      | ✅     |

## Supported command replies

> [!NOTE]
>
> Many commands have no replies, so this list need not mirror the supported
> commands.

| Command ID | Command Name                      | Status |
|------------|-----------------------------------|--------|
| `0`        | `FwVersion`                       | ✅     |
| `4`        | `GetValues`                       | ✅     |
| `50`       | `GetValuesSelective`              | ✅     |
| `51`       | `GetValuesSetupSelective`         | ✅     |
| `128`      | `GetStats`                        | ✅     |
| `129`      | `ResetStats`                      | ✅     |
| `157`      | `FwInfo`                          | ✅     |

## Installation

Add this to your Cargo.toml:

```toml
[dependencies]
vesc = "0.4"
```

### Selecting commands

All commands are enabled by default. To compile a subset, disable the default
features and list the commands in kebab case with a `cmd-` prefix. Each feature
includes the reply and its decoder where applicable. For example, to control
motor speed and request selected telemetry over CAN:

```toml
[dependencies]
vesc = { version = "0.4", default-features = false, features = [
  "cmd-forward-can", "cmd-set-rpm", "cmd-get-values-selective",
] }
```

`cmd-forward-can` enables the wrapper only. Enable each command you want to forward
separately. Cargo combines features across dependencies, so every dependency
on `vesc` must disable default features to keep the subset.

`decode` returns `DecodeError::UnknownPacket` for disabled replies. The streaming
`Decoder` skips complete, checksum-valid frames with disabled replies.

## Usage

```rust
let mut buf = [0u8; 16];
let size = vesc::encode(Command::SetRpm(5000), &mut buf).unwrap();
tx.write_all(&buf[..size]).unwrap();
```

```rust
let mut decoder = Decoder::default();
let mut buf = [0u8; 512];

loop {
    let size = rx.read(&mut buf).unwrap()
    decoder.feed(&buf[..size]).unwrap();

    for reply in self.decoder.by_ref() {
        // process `reply`
    }
}
```

## License

This project is licensed under the [MIT license](LICENSE).
