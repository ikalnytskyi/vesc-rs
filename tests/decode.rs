use googletest::prelude::*;
use vesc::{CommandReply, DecodeError};

#[test]
fn decode_returns_reply() {
    let input = [2, 1, 129, 129, 169, 3];
    let expected = pat!(&CommandReply::ResetStats);
    assert_that!(vesc::decode(&input), ok(expected));
}

#[test]
fn decode_incomplete_packet() {
    let input = [2, 1, 129, 129, 169];
    let expected = &DecodeError::IncompletePacket;
    assert_that!(vesc::decode(&input), err(eq(expected)));
}

#[test]
fn decode_invalid_payload() {
    let input = [2, 3, 0, 7, 0, 153, 151, 3];
    let expected = &DecodeError::InvalidPayloadLayout;
    assert_that!(vesc::decode(&input), err(eq(expected)));
}

#[test]
fn decode_rejects_trailing_bytes() {
    let input = [2, 1, 129, 129, 169, 3, 2, 1, 129, 129, 169, 3];
    let expected = &DecodeError::TrailingBytes;
    assert_that!(vesc::decode(&input), err(eq(expected)));
}
