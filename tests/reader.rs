use core::iter::FusedIterator;
use googletest::prelude::*;
use vesc::{CommandReply, DecodeError, FaultCode, Packet, Reader, Values};

#[test]
fn reader_new_in_const_context() {
    const READER: Reader = Reader::new();

    let input = [2, 1, 129, 129, 169, 3];
    let mut reader = READER;
    reader.feed(&input);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_min_buffer_fits_shortest_packet() {
    let input = [2, 1, 129, 129, 169, 3];

    let mut reader = Reader::<6>::new();
    assert_that!(reader.feed(&input), eq(input.len()));

    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_default_fits_largest_packet() {
    let mut input = [0; 518];
    input[..4].copy_from_slice(&[3, 2, 0, 222]);
    input[515..].copy_from_slice(&[213, 110, 3]);

    let mut reader = Reader::default();
    assert_that!(reader.feed(&input), eq(input.len()));

    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_keeps_packets_until_drained() {
    let input = [2, 1, 129, 129, 169, 3];

    let mut reader = Reader::<12>::new();
    assert_that!(reader.feed(&input), eq(6));
    assert_that!(reader.feed(&input), eq(6));
    assert_that!(reader.feed(&input), eq(0));

    let expected = [&input[..], &input[..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));

    assert_that!(reader.feed(&input), eq(6));
}

#[test]
fn reader_accepts_remaining_bytes_after_draining_packets() {
    let input = [2, 1, 129, 129, 169, 3, 2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::<8>::new();
    let consumed = reader.feed(&input);
    assert_that!(consumed, eq(8));

    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input[..6]));
    assert_that!(reader.packets().next(), none());

    let remaining = &input[consumed..];
    assert_that!(reader.feed(remaining), eq(remaining.len()));

    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input[6..]));
}

#[test]
fn reader_accepts_remaining_bytes_after_multiple_drains() {
    let input = [
        2, 1, 129, 129, 169, 3, 2, 1, 0, 0, 0, 3, 2, 1, 5, 80, 165, 3,
    ];
    let mut reader = Reader::<8>::new();
    let mut remaining = &input[..];

    for (size, expected) in [8, 6, 4].into_iter().zip(input.chunks(6)) {
        let consumed = reader.feed(remaining);
        assert_that!(consumed, eq(size));
        remaining = &remaining[consumed..];

        let packet = reader.packets().next().unwrap();
        assert_that!(packet.as_bytes(), eq(expected));
        assert_that!(reader.packets().next(), none());
    }
}

#[test]
fn reader_keeps_unread_packets_when_feeding_more_data() {
    let first = [2, 1, 129, 129, 169, 3];
    let second = [2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::<14>::new();
    reader.feed(&first);
    reader.feed(&second);
    assert_that!(reader.packets().next(), some(anything()));

    assert_that!(reader.feed(&first), eq(first.len()));

    let expected = [&second[..], &first[..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_reset_discards_buffered_data() {
    let mut reader = Reader::default();
    reader.feed(&[2, 23, 0]);
    reader.reset();

    let input = [2, 1, 129, 129, 169, 3];
    reader.feed(&input);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_reset_discards_unread_packets() {
    let input = [2, 1, 129, 129, 169, 3, 2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();
    reader.feed(&input);
    assert_that!(reader.packets().next(), some(anything()));
    reader.reset();

    assert_that!(reader.packets().next(), none());
}

#[test]
fn reader_packets_empty() {
    let mut reader = Reader::default();
    assert_that!(reader.packets().next(), none());
}

#[test]
fn reader_decodes_single_packet() {
    let input = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 4, 0, 0, 3, 221, 1, 119, 255, 255, 170, 43, 0,
        20, 45, 58, 3,
    ];

    let mut reader = Reader::default();
    reader.feed(&input);
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        avg_current_input: approx_eq(0.04),
        rpm: approx_eq(989.0),
        voltage_in: approx_eq(37.5),
        tachometer: eq(-21973),
        fault_code: eq(FaultCode::None),
        controller_id: eq(20),
        ..
    }))));
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn reader_yields_packet_fed_in_chunks() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();

    for chunk in input.chunks(3) {
        reader.feed(chunk);
    }

    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_yields_long_packet_fed_in_chunks() {
    let mut input = [0; 306];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3]);

    let mut reader = Reader::default();

    for chunk in input.chunks(7) {
        reader.feed(chunk);
    }

    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_waits_for_complete_long_header() {
    let mut input = [0; 306];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3]);

    let mut reader = Reader::default();
    reader.feed(&input[..1]);
    assert_that!(reader.packets().next(), none());

    reader.feed(&input[1..2]);
    assert_that!(reader.packets().next(), none());

    reader.feed(&input[2..]);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_waits_for_complete_packet() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();

    for byte in &input[..7] {
        reader.feed(&[*byte]);
        assert_that!(reader.packets().next(), none());
    }

    reader.feed(&input[7..]);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));
}

#[test]
fn reader_yields_two_packets_from_single_feed() {
    let input = [2, 1, 129, 129, 169, 3, 2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();
    reader.feed(&input);
    let expected = [&input[..6], &input[6..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_yields_two_packets_from_separate_feeds() {
    let first = [2, 1, 129, 129, 169, 3];
    let second = [2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();
    reader.feed(&first);
    reader.feed(&second);
    let expected = [&first[..], &second[..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_packets_resume_after_partial_iteration() {
    let input = [2, 1, 129, 129, 169, 3, 2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();
    reader.feed(&input);

    let expected = &input[..6];
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));

    let expected = &input[6..];
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_packets_stay_none_once_exhausted() {
    let input = [2, 1, 129, 129, 169, 3, 2, 1, 129];

    let mut reader = Reader::default();
    reader.feed(&input);

    let packets: &mut dyn FusedIterator<Item = Packet<'_>> = &mut reader.packets();
    assert_that!(packets.next(), some(anything()));
    assert_that!(packets.next(), none());
    assert_that!(packets.next(), none());
}

#[test]
fn reader_yields_packet_with_unknown_id() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];

    let mut reader = Reader::default();
    reader.feed(&input);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(&input));

    let expected = err(eq(&DecodeError::UnknownPacket { id: 222 }));
    assert_that!(packet.decode(), expected);
}

#[test]
fn reader_skips_junk_bytes_between_packets() {
    let input = [
        2, 1, 129, 129, 169, 3, 4, 178, 255, 2, 3, 222, 4, 0, 178, 81, 3,
    ];

    let mut reader = Reader::default();
    reader.feed(&input);
    let expected = [&input[..6], &input[9..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_ignores_packet_with_bad_checksum() {
    let input = [2, 1, 129, 129, 170, 3];

    let mut reader = Reader::default();
    reader.feed(&input);
    assert_that!(reader.packets().next(), none());
}

#[test]
fn reader_skips_packet_with_bad_checksum_between_valid_packets() {
    let input = [
        2, 1, 129, 129, 169, 3, 2, 1, 129, 129, 170, 3, 2, 3, 222, 4, 0, 178, 81, 3,
    ];

    let mut reader = Reader::default();
    reader.feed(&input);
    let expected = [&input[..6], &input[12..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_skips_packet_larger_than_buffer() {
    let mut input = [0; 211];
    input[..3].copy_from_slice(&[2, 200, 222]);
    input[202..].copy_from_slice(&[138, 59, 3, 2, 1, 129, 129, 169, 3]);

    let mut reader = Reader::<64>::new();

    for chunk in input[..205].chunks(64) {
        assert_that!(reader.feed(chunk), eq(chunk.len()));
        assert_that!(reader.packets().next(), none());
    }

    let expected = &input[205..];
    reader.feed(expected);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_skips_packet_one_byte_larger_than_buffer() {
    let input = [2, 4, 222, 0, 0, 0, 10, 89, 3, 2, 1, 129, 129, 169, 3];

    let mut reader = Reader::<8>::new();

    for chunk in input[..9].chunks(8) {
        assert_that!(reader.feed(chunk), eq(chunk.len()));
        assert_that!(reader.packets().next(), none());
    }

    let expected = &input[9..];
    reader.feed(expected);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_skips_long_packet_larger_than_buffer() {
    let mut input = [0; 312];
    input[..4].copy_from_slice(&[3, 1, 44, 222]);
    input[303..].copy_from_slice(&[211, 220, 3, 2, 1, 129, 129, 169, 3]);

    let mut reader = Reader::<64>::new();

    for chunk in input[..306].chunks(64) {
        assert_that!(reader.feed(chunk), eq(chunk.len()));
        assert_that!(reader.packets().next(), none());
    }

    let expected = &input[306..];
    reader.feed(expected);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_skips_long_packet_exceeding_firmware_limit() {
    let mut input = [0; 525];
    input[..4].copy_from_slice(&[3, 2, 1, 222]);
    input[516..].copy_from_slice(&[245, 216, 3, 2, 1, 129, 129, 169, 3]);

    let mut reader = Reader::<1024>::new();
    reader.feed(&input);
    let expected = [&input[519..]];
    let packets = reader.packets().map(|p| p.as_bytes()).collect::<Vec<_>>();
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_recovers_from_false_start_byte() {
    let input = [2, 5, 50, 0, 0, 0, 1, 2, 1, 129, 129, 169, 3];

    let mut reader = Reader::default();
    reader.feed(&input);
    let expected = &input[7..];
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_skips_false_long_packet_start() {
    let input = [3, 0, 0, 4, 2, 1, 129, 129, 169, 3];

    let mut reader = Reader::default();
    reader.feed(&input);
    let expected = &input[4..];
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_waits_for_packet_declared_by_corrupted_header() {
    let mut reader = Reader::default();
    reader.feed(&[2, 23, 0, 2, 1, 129, 129, 169, 3]);
    assert_that!(reader.packets().next(), none());

    let expected = &[2, 1, 129, 129, 169, 3];
    reader.feed(&[0; 19]);
    let packet = reader.packets().next().unwrap();
    assert_that!(packet.as_bytes(), eq(expected));
}

#[test]
fn reader_recovers_from_dropped_byte() {
    let input = [
        2, 1, 129, 129, 169, 3, 2, 3, 222, 0, 178, 81, 3, 2, 1, 129, 129, 169, 3,
    ];

    let expected = [&input[..6], &input[13..]];
    let mut reader = Reader::default();
    let mut packets = Vec::new();

    for byte in input {
        reader.feed(&[byte]);
        packets.extend(reader.packets().map(|p| p.as_bytes().to_vec()));
    }
    assert_that!(packets, eq(&expected));
}

#[test]
fn reader_recovers_from_dropped_bytes_in_repeating_stream() {
    let telemetry = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 4, 0, 0, 3, 221, 1, 119, 255, 255, 170, 43, 0,
        20, 45, 58, 3,
    ];
    let reset = [2, 1, 129, 129, 169, 3];

    let mut long = [0; 306];
    long[..4].copy_from_slice(&[3, 1, 44, 222]);
    long[303..].copy_from_slice(&[211, 220, 3]);

    let period = [&telemetry[..], &reset[..], &long[..]];
    let stream = period.concat().repeat(4);
    let expected = period.repeat(2);

    for count in 1..=3 {
        for start in 0..stream.len() / 4 {
            let mut input = stream.clone();
            input.drain(start..start + count);

            let mut reader = Reader::default();
            let mut packets = Vec::new();

            for chunk in input.chunks(64) {
                reader.feed(chunk);
                packets.extend(reader.packets().map(|p| p.as_bytes().to_vec()));
            }

            let tail = &packets[packets.len().saturating_sub(expected.len())..];
            assert_that!(tail, eq(&expected), "dropped {count} bytes at {start}");
        }
    }
}
