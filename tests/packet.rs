use googletest::prelude::*;
use vesc::{Command, DecodeError, EncodeError, Packet};

#[test]
fn packet_from_bytes() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn packet_from_bytes_short_max_payload() {
    let mut input = [0; 260];
    input[..3].copy_from_slice(&[2, 255, 222]);
    input[257..].copy_from_slice(&[53, 207, 3]);
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.payload(), eq(&input[2..257]));
}

#[test]
fn packet_from_bytes_long_min_payload() {
    let mut input = [0; 261];
    input[..4].copy_from_slice(&[3, 0, 255, 222]);
    input[258..].copy_from_slice(&[53, 207, 3]);
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.payload(), eq(&input[3..258]));
}

#[test]
fn packet_from_bytes_short_incomplete_packet() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];
    let expected = &DecodeError::IncompletePacket;

    for i in 0..input.len() {
        assert_that!(Packet::from_bytes(&input[..i]), err(eq(expected)));
    }
}

#[test]
fn packet_from_bytes_long_incomplete_packet() {
    let mut input = [0; 306];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3]);
    let expected = &DecodeError::IncompletePacket;

    for i in 0..input.len() {
        assert_that!(Packet::from_bytes(&input[..i]), err(eq(expected)));
    }
}

#[test]
fn packet_from_bytes_invalid_start_byte() {
    let input = [7, 1, 129, 129, 169, 3];
    let expected = &DecodeError::InvalidStartByte;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_invalid_stop_byte() {
    let input = [2, 1, 129, 129, 169, 4];
    let expected = &DecodeError::InvalidStopByte;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_invalid_packet_stop_with_checksum_mismatch() {
    let input = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 10, 255, 255, 246, 213, 1, 118, 255, 255, 181,
        218, 0, 21, 94, 130, 2,
    ];
    let expected = &DecodeError::InvalidStopByte;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_length_too_short() {
    let input = [2, 2, 222, 4, 0, 178, 81, 3];
    let expected = &DecodeError::InvalidStopByte;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_empty_payload() {
    let input = [2, 0, 0, 0, 3];
    let expected = &DecodeError::InvalidPayloadLength;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_long_payload_fits_short_packet() {
    let mut input = [0; 260];
    input[..4].copy_from_slice(&[3, 0, 254, 222]);
    input[257..].copy_from_slice(&[45, 192, 3]);
    let expected = &DecodeError::InvalidPayloadLength;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_long_payload_exceeds_firmware_limit() {
    let mut input = [0; 519];
    input[..4].copy_from_slice(&[3, 2, 1, 222]);
    input[516..].copy_from_slice(&[245, 216, 3]);
    let expected = &DecodeError::InvalidPayloadLength;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_checksum_mismatch() {
    let input = [2, 1, 129, 129, 170, 3];
    let expected = &DecodeError::ChecksumMismatch {
        expected: 0x81aa,
        actual: 0x81a9,
    };
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_rejects_trailing_bytes() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3, 7, 7];
    let expected = &DecodeError::TrailingBytes;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_from_bytes_long_rejects_trailing_bytes() {
    let mut input = [0; 308];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3, 7, 7]);
    let expected = &DecodeError::TrailingBytes;
    assert_that!(Packet::from_bytes(&input), err(eq(expected)));
}

#[test]
fn packet_encode() {
    let mut buf = [0u8; 16];
    let expected = [2, 2, 129, 1, 56, 136, 3];
    let packet = Packet::encode(Command::ResetStats(true), &mut buf).unwrap();
    assert_that!(packet.as_bytes(), eq(&expected));
}

#[test]
fn packet_encode_buffer_too_small() {
    for n in 0..7 {
        let mut buf = vec![0u8; n];
        let result = Packet::encode(Command::ResetStats(true), &mut buf);
        assert_that!(result, err(eq(&EncodeError::BufferTooSmall)));
    }
}

#[test]
fn packet_encode_max_short_payload() {
    let mut commands = [Command::Alive; 127];
    let mut command = &Command::Alive;

    for next in &mut commands {
        *next = Command::ForwardCan(1, command);
        command = next;
    }

    let mut buf = [0u8; 512];
    let packet = Packet::encode(*command, &mut buf).unwrap();
    assert_that!(packet.as_bytes()[..2], eq([2, 255]));
    assert_that!(packet.payload().len(), eq(255));
}

#[test]
fn packet_encode_payload_exceeds_short_packet() {
    let mut commands = [Command::Alive; 128];
    let mut command = &Command::Alive;

    for next in &mut commands {
        *next = Command::ForwardCan(1, command);
        command = next;
    }

    let mut buf = [0u8; 512];
    let expected = &EncodeError::PayloadTooLong;
    assert_that!(Packet::encode(*command, &mut buf), err(eq(expected)));
}

#[test]
fn packet_id_zero() {
    let input = [2, 1, 0, 0, 0, 3];
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.id(), eq(0));
}

#[test]
fn packet_id_max() {
    let mut input = [0; 518];
    input[..4].copy_from_slice(&[3, 2, 0, 255]);
    input[515..].copy_from_slice(&[9, 222, 3]);
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.id(), eq(255));
}

#[test]
fn packet_payload_short_packet() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.payload(), eq(&[222, 4, 0]));
}

#[test]
fn packet_payload_long_packet() {
    let mut input = [0; 306];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3]);
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.payload(), eq(&input[3..303]));
}

#[test]
fn packet_checksum_short_packet() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.checksum(), eq(0xB251));
}

#[test]
fn packet_checksum_long_packet() {
    let mut input = [0; 306];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3]);
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.checksum(), eq(0xD3DC));
}

#[test]
fn packet_as_bytes_shortest_packet() {
    let input = [2, 1, 0, 0, 0, 3];
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn packet_as_bytes_longest_packet() {
    let mut input = [0; 518];
    input[..4].copy_from_slice(&[3, 2, 0, 255]);
    input[515..].copy_from_slice(&[9, 222, 3]);
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}
