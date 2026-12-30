//! Encode commands and decode replies for VESC® motor controllers.
//!
//! Use [`encode`] to write a command to a buffer and [`decode`] to read a reply.
//! If replies arrive in chunks or several packets arrive at once, use
//! [`Reader`] to find each packet in the stream.
//!
//! # Examples
//!
//! ## Encoding a command
//!
//! [`encode`] writes the command to a buffer and returns the number of bytes
//! written.
//!
//! ```
//! use vesc::Command;
//!
//! let mut buf = [0u8; 16];
//! let size = vesc::encode(Command::SetRpm(5000), &mut buf).unwrap();
//! println!("{:?}", &buf[..size]);
//! # assert_eq!(size, 10);
//! ```
//!
//! ## Decoding a reply
//!
//! [`decode`] decodes one reply from a buffer containing exactly one packet.
//!
//! ```
//! use vesc::CommandReply;
//!
//! let bytes = [2, 11, 50, 0, 0, 1, 128, 0, 0, 4, 210, 1, 176, 230, 49, 3];
//! let reply = vesc::decode(&bytes).unwrap();
//! # assert!(matches!(reply, CommandReply::GetValuesSelective(_)));
//!
//! if let CommandReply::GetValuesSelective(values) = reply {
//!     println!("{} RPM, {} V", values.rpm, values.voltage_in);
//! #     assert_eq!(values.rpm, 1234.0);
//! #     assert_eq!(values.voltage_in, 43.2);
//! }
//! ```
//!
//! ## Decoding a stream
//!
//! Use [`Reader`] to decode a stream. Feed it bytes as they arrive and iterate
//! over the packets it finds.
//!
//! [`Reader::feed`] returns the number of bytes it accepted. If the whole chunk
//! doesn't fit in the reader's buffer, iterate over [`Reader::packets`] to free
//! space, then feed the remaining bytes before reading more.
//!
//! ```no_run
//! # let mut rx = std::io::empty();
//! use std::io::Read;
//! use vesc::{CommandReply, Reader};
//!
//! let mut reader = Reader::default();
//! let mut buf = [0u8; 512];
//!
//! loop {
//!     let size = rx.read(&mut buf).unwrap();
//!     let mut chunk = &buf[..size];
//!
//!     while !chunk.is_empty() {
//!         let consumed = reader.feed(chunk);
//!         chunk = &chunk[consumed..];
//!
//!         for packet in reader.packets() {
//!             match packet.decode() {
//!                 Ok(CommandReply::GetValuesSelective(values)) => {
//!                     println!("{} RPM, {} V", values.rpm, values.voltage_in);
//!                 }
//!                 _ => (),
//!             }
//!         }
//!     }
//! }
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod command;
mod packer;
mod packet;

pub use command::{
    //
    Command,
    CommandReply,
    DecodeError,
    EncodeError,
    FaultCode,
    FwInfo,
    FwVersion,
    HwType,
    NrfFlags,
    QmlAppFlags,
    QmlHw,
    SetupValues,
    Stats,
    StatsMask,
    Values,
    ValuesMask,
    ValuesSetupMask,
    decode,
    encode,
};
pub use packet::{Packet, Packets, Reader};
