use core::iter::FusedIterator;

use crate::packer::{Packer, Unpacker};
use crate::{Command, DecodeError, EncodeError, Reply};

const CRC16: crc::Crc<u16> = crc::Crc::<u16>::new(&crc::CRC_16_XMODEM);
const PACKET_START_SHORT: u8 = 2;
const PACKET_START_LONG: u8 = 3;
const PACKET_STOP: u8 = 3;

// Maximum payload size in bytes (PACKET_MAX_PL_LEN in VESC firmware).
const PAYLOAD_MAX_LEN: usize = 512;

// Start byte + 2 length bytes + maximum payload + 2 CRC bytes + stop byte.
const PACKET_MAX_LEN: usize = 1 + 2 + PAYLOAD_MAX_LEN + 2 + 1;

// Start byte + 1 length byte + packet ID + 2 CRC bytes + stop byte.
const PACKET_MIN_LEN: usize = 1 + 1 + 1 + 2 + 1;

/// A VESC packet with a valid structure and checksum.
///
/// The packet borrows the wire bytes from the original buffer. It contains a
/// start byte, one or two length bytes, the payload, a CRC16 checksum and a
/// stop byte. The payload starts with the packet ID.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Packet<'a> {
    buf: &'a [u8],
}

impl<'a> Packet<'a> {
    /// Borrows the packet that `buf` contains.
    ///
    /// `buf` must hold exactly one packet; use [`Reader`] to find packets in a
    /// stream.
    ///
    /// # Errors
    ///
    /// - [`DecodeError::IncompletePacket`] if the header or packet is incomplete.
    /// - [`DecodeError::InvalidStartByte`] if the first byte is neither `2` nor `3`.
    /// - [`DecodeError::InvalidStopByte`] if the packet does not end in `3`.
    /// - [`DecodeError::InvalidPayloadLength`] if the payload length is outside
    ///   1–255 bytes for short packets or 255–512 bytes for long packets.
    /// - [`DecodeError::ChecksumMismatch`] if the checksum does not match the
    ///   payload.
    /// - [`DecodeError::TrailingBytes`] if a valid packet is followed by more
    ///   bytes.
    pub fn from_bytes(buf: &'a [u8]) -> Result<Self, DecodeError> {
        let packet = Self::from_bytes_allow_trailing(buf)?;
        if packet.as_bytes().len() != buf.len() {
            return Err(DecodeError::TrailingBytes);
        }
        Ok(packet)
    }

    /// Borrows the packet at the start of `buf` and ignores trailing bytes.
    fn from_bytes_allow_trailing(buf: &'a [u8]) -> Result<Self, DecodeError> {
        let (header_len, packet_len) = read_header(buf)?;
        let buf = buf.get(..packet_len).ok_or(DecodeError::IncompletePacket)?;

        if buf[packet_len - 1] != PACKET_STOP {
            return Err(DecodeError::InvalidStopByte);
        }

        let checksum_expected = u16::from_be_bytes([buf[packet_len - 3], buf[packet_len - 2]]);
        let checksum_actual = CRC16.checksum(&buf[header_len..packet_len - 3]);
        if checksum_actual != checksum_expected {
            return Err(DecodeError::ChecksumMismatch {
                expected: checksum_expected,
                actual: checksum_actual,
            });
        }
        Ok(Self { buf })
    }

    /// Encodes `command` as a short packet at the start of `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::BufferTooSmall`] if the packet exceeds the buffer
    /// capacity or [`EncodeError::PayloadTooLong`] if the payload exceeds 255 bytes.
    pub fn encode(command: Command, buf: &'a mut [u8]) -> Result<Self, EncodeError> {
        let mut packer = Packer::new(buf);
        packer.pack_u8(PACKET_START_SHORT)?;
        packer.pack_u8(0)?;
        command.pack_into(&mut packer)?;

        let payload_len = packer.pos - 2;
        packer.buf[1] = u8::try_from(payload_len).map_err(|_| EncodeError::PayloadTooLong)?;
        packer.pack_u16(CRC16.checksum(&packer.buf[2..2 + payload_len]))?;
        packer.pack_u8(PACKET_STOP)?;

        let buf = &packer.buf[..packer.pos];
        Ok(Self { buf })
    }

    /// Returns the packet ID, the first byte of the payload.
    pub fn id(&self) -> u8 {
        self.payload()[0]
    }

    /// Returns the payload, including the packet ID and any command or reply data.
    pub fn payload(&self) -> &'a [u8] {
        let header_len = if self.buf[0] == PACKET_START_LONG {
            3
        } else {
            2
        };
        &self.buf[header_len..self.buf.len() - 3]
    }

    /// Returns the CRC16 checksum stored in the packet.
    pub fn checksum(&self) -> u16 {
        let len = self.buf.len();
        u16::from_be_bytes([self.buf[len - 3], self.buf[len - 2]])
    }

    /// Returns the complete packet as sent on the wire.
    pub fn as_bytes(&self) -> &'a [u8] {
        self.buf
    }

    /// Decodes the reply in this packet.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError::InvalidPayloadLayout`] if the payload does not match the
    /// reply format or [`DecodeError::UnknownPacket`] for unsupported packet IDs.
    pub fn decode(&self) -> Result<Reply, DecodeError> {
        let payload = self.payload();
        let mut unpacker = Unpacker::new(payload);
        let reply = Reply::unpack_from(&mut unpacker)?;

        // Extra payload bytes may indicate a reply format we don't support.
        // Reject them to avoid silently accepting a partial reply.
        if unpacker.pos != payload.len() {
            return Err(DecodeError::InvalidPayloadLayout);
        }
        Ok(reply)
    }
}

/// Reads the header and returns its length and the total packet length.
fn read_header(buf: &[u8]) -> Result<(usize, usize), DecodeError> {
    match *buf.first().ok_or(DecodeError::IncompletePacket)? {
        PACKET_START_SHORT => {
            let payload_len = *buf.get(1).ok_or(DecodeError::IncompletePacket)? as usize;

            // A payload must contain at least the packet ID.
            if payload_len == 0 {
                return Err(DecodeError::InvalidPayloadLength);
            }
            Ok((2, 2 + payload_len + 3))
        }
        PACKET_START_LONG => {
            let len = buf.get(1..3).ok_or(DecodeError::IncompletePacket)?;
            let payload_len = u16::from_be_bytes([len[0], len[1]]) as usize;

            // VESC sends 255-byte payloads in short packets but accepts both
            // formats at that length. Only shorter payloads require a short header.
            if !(255..=PAYLOAD_MAX_LEN).contains(&payload_len) {
                return Err(DecodeError::InvalidPayloadLength);
            }
            Ok((3, 3 + payload_len + 3))
        }
        _ => Err(DecodeError::InvalidStartByte),
    }
}

/// Reads VESC packets from a byte stream, skipping junk data and corrupt packets.
///
/// Feed bytes with [`Self::feed`] and iterate over [`Self::packets`]. Use
/// [`Packet::decode`] to decode supported replies.
///
/// Use the default buffer (518 bytes) to receive packets of any size VESC
/// firmware sends. With a smaller buffer, the reader skips the start byte
/// of any packet too large to fit and scans the remaining bytes for another
/// packet. The CRC check makes it unlikely that the reader will mistake
/// random bytes in the oversized payload for a valid packet.
///
/// A larger buffer can hold more packets between calls to [`Self::packets`].
/// The minimum buffer size is 6 bytes (the length of the smallest packet).
/// Smaller sizes fail to compile.
///
/// # Example
///
/// Keep the same reader across reads. If a chunk only partly fits, drain
/// the packets and retry the remaining bytes before reading another chunk.
///
/// ```no_run
/// # let mut rx = std::io::empty();
/// use std::io::Read;
/// use vesc::{Reply, Reader};
///
/// let mut reader = Reader::default();
/// let mut buf = [0u8; 512];
///
/// loop {
///     let size = rx.read(&mut buf).unwrap();
///     let mut chunk = &buf[..size];
///
///     while !chunk.is_empty() {
///         let consumed = reader.feed(chunk);
///         chunk = &chunk[consumed..];
///
///         for packet in reader.packets() {
///             match packet.decode() {
///                 Ok(Reply::GetValuesSelective(values)) => {
///                     println!("{} RPM, {} V", values.rpm, values.voltage_in);
///                 }
///                 _ => (),
///             }
///         }
///     }
/// }
/// ```
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Reader<const BUFLEN: usize = PACKET_MAX_LEN> {
    buf: [u8; BUFLEN],
    wpos: usize,
    rpos: usize,
}

impl Default for Reader {
    fn default() -> Self {
        Self::new()
    }
}

impl<const BUFLEN: usize> Reader<BUFLEN> {
    /// Creates a new reader with an empty internal buffer.
    pub const fn new() -> Self {
        const { assert!(BUFLEN >= PACKET_MIN_LEN, "buffer cannot hold a packet") };

        Self {
            buf: [0; BUFLEN],
            rpos: 0,
            wpos: 0,
        }
    }

    /// Copies as many bytes from `data` as the buffer can hold and returns
    /// the number copied.
    ///
    /// If `feed` copies fewer than `data.len()` bytes, drain [`Self::packets`]
    /// to free space, then pass the remaining bytes to `feed` again.
    pub fn feed(&mut self, data: &[u8]) -> usize {
        if data.len() > self.buf.len() - self.wpos {
            self.buf.copy_within(self.rpos..self.wpos, 0);
            self.wpos -= self.rpos;
            self.rpos = 0;
        }

        let copied = data.len().min(self.buf.len() - self.wpos);
        self.buf[self.wpos..self.wpos + copied].copy_from_slice(&data[..copied]);
        self.wpos += copied;
        copied
    }

    /// Discards all buffered data.
    ///
    /// After a read timeout, call `reset` if you want to discard a partial
    /// packet before processing new data.
    pub fn reset(&mut self) {
        self.rpos = 0;
        self.wpos = 0;
    }

    /// Iterates over buffered packets, skipping invalid bytes.
    ///
    /// If you stop early, the next call resumes after the last packet yielded.
    /// Finish using the iterator and its packets before calling [`Self::feed`].
    pub fn packets(&mut self) -> Packets<'_> {
        Packets {
            buf: &self.buf[..self.wpos],
            rpos: &mut self.rpos,
            capacity: BUFLEN,
        }
    }
}

/// An iterator over buffered packets returned by [`Reader::packets`].
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Packets<'a> {
    buf: &'a [u8],
    rpos: &'a mut usize,
    capacity: usize,
}

impl<'a> Iterator for Packets<'a> {
    type Item = Packet<'a>;

    /// Returns the next valid packet or `None` if more data is needed.
    fn next(&mut self) -> Option<Self::Item> {
        while *self.rpos < self.buf.len() {
            let buf = &self.buf[*self.rpos..];

            match Packet::from_bytes_allow_trailing(buf) {
                Ok(packet) => {
                    *self.rpos += packet.as_bytes().len();
                    return Some(packet);
                }
                Err(DecodeError::IncompletePacket) => match read_header(buf) {
                    // Waiting for a packet that can't fit in the buffer would stall the reader.
                    // Skip its start byte and keep scanning. The CRC check makes it unlikely
                    // that we'll mistake random payload bytes for a packet.
                    Ok((_, packet_len)) if packet_len > self.capacity => (),
                    _ => return None,
                },
                _ => (),
            }
            *self.rpos += 1;
        }
        None
    }
}

impl FusedIterator for Packets<'_> {}
