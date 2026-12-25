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
| `128`      | `GetStats`                        | ✅     |
| `129`      | `ResetStats`                      | ✅     |
| `157`      | `FwInfo`                          | ✅     |

## Installation

Version 0.5.0 is unreleased. To try the examples below, use a local checkout
in your `Cargo.toml`.

```toml
[dependencies]
vesc = { path = "../vesc-rs" }
```

## Usage

### Encoding a command

`vesc::encode` writes the command to a buffer and returns the number of bytes
written.

```rust
use vesc::Command;

let mut buf = [0u8; 16];
let size = vesc::encode(Command::SetRpm(5000), &mut buf).unwrap();
println!("{:?}", &buf[..size]);
```

### Decoding a reply

`vesc::decode` decodes one reply. The buffer must contain exactly one packet;
use `Reader` when decoding a stream.

```rust
use vesc::CommandReply;

let bytes = [2, 11, 50, 0, 0, 1, 128, 0, 0, 4, 210, 1, 176, 230, 49, 3];
let reply = vesc::decode(&bytes).unwrap();

if let CommandReply::GetValuesSelective(values) = reply {
    println!("{} RPM, {} V", values.rpm, values.voltage_in);
}
```

### Decoding a stream

Use `Reader` to decode a stream. Feed it bytes as they arrive and iterate over
the packets it finds.

`feed` returns the number of bytes it accepted. If the whole chunk doesn't fit
in the reader's buffer, iterate over `reader.packets()` to free space, then
feed the remaining bytes before reading more.

```rust
use std::io::Read;
use vesc::{CommandReply, Reader};

let mut reader = Reader::default();
let mut buf = [0u8; 512];

loop {
    let size = rx.read(&mut buf).unwrap();
    let mut chunk = &buf[..size];

    while !chunk.is_empty() {
        let consumed = reader.feed(chunk);
        chunk = &chunk[consumed..];

        for packet in reader.packets() {
            match packet.decode() {
                Ok(CommandReply::GetValuesSelective(values)) => {
                    println!("{} RPM, {} V", values.rpm, values.voltage_in);
                }
                _ => (),
            }
        }
    }
}
```

## License

This project is licensed under the [MIT license](LICENSE).
