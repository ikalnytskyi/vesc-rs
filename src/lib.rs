//! The VESC® firmware is an open source motor controller firmware, and this
//! library implements the necessary structures and functions to [`encode`]
//! commands and [`decode`] replies.
//!
//! # Examples
//!
//! ## Encoding a Command
//!
//! ```no_run
//! # #[cfg(feature = "cmd-get-values-selective")]
//! # {
//! use vesc::{Command, ValuesMask};
//!
//! let mut buf = [0u8; 64];
//! let command = Command::GetValuesSelective(ValuesMask::RPM | ValuesMask::VOLTAGE_IN);
//! let frame_len = vesc::encode(command, &mut buf).unwrap();
//! let frame = &buf[..frame_len];
//! # }
//! ```
//!
//! ## Decoding a Reply
//!
//! ```no_run
//! # #[cfg(feature = "cmd-get-values-selective")]
//! # {
//! use vesc::CommandReply;
//!
//! match vesc::decode(&[2, 7, 50, 0, 0, 1, 128, 0, 0, 4, 210, 1, 176, 254, 22, 3]) {
//!     Ok((_, CommandReply::GetValuesSelective(values))) => {
//!         let rpm = values.rpm;
//!         let voltage_in = values.voltage_in;
//!     },
//!     _ => (),
//! }
//! # }
//! ```
//!
//! ## Decoding a Stream
//!
//! ```no_run
//! # #[cfg(feature = "cmd-get-values-selective")]
//! # {
//! use vesc::{Decoder, CommandReply};
//!
//! let mut decoder = Decoder::default();
//! decoder.feed(&[2, 7, 50, 0, 0, 1, 128, 0, 0, 4, 210, 1, 176, 254, 22, 3]);
//!
//! for reply in decoder.by_ref() {
//!     match reply {
//!         CommandReply::GetValuesSelective(values) => {
//!             let rpm = values.rpm;
//!             let voltage_in = values.voltage_in;
//!         },
//!         _ => (),
//!     }
//! }
//! # }
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod command;
mod decoder;
mod packer;

#[cfg(any(
    feature = "cmd-get-values",
    feature = "cmd-get-values-selective",
    feature = "cmd-get-values-setup-selective"
))]
pub use command::FaultCode;
#[cfg(feature = "cmd-fw-info")]
pub use command::FwInfo;
#[cfg(any(feature = "cmd-get-values", feature = "cmd-get-values-selective"))]
pub use command::Values;
#[cfg(feature = "cmd-get-values-selective")]
pub use command::ValuesMask;
pub use command::{Command, CommandReply, DecodeError, EncodeError, decode, encode};
#[cfg(feature = "cmd-fw-version")]
pub use command::{FwVersion, HwType, NrfFlags, QmlAppFlags, QmlHw};
#[cfg(feature = "cmd-get-values-setup-selective")]
pub use command::{SetupValues, ValuesSetupMask};
#[cfg(feature = "cmd-get-stats")]
pub use command::{Stats, StatsMask};
pub use decoder::Decoder;
