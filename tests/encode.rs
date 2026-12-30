use googletest::prelude::*;
use vesc::{Command, EncodeError};

#[test]
fn encode_returns_bytes_written() {
    let mut buf = [0u8; 16];
    let size = vesc::encode(Command::SetRpm(1234), &mut buf).unwrap();
    assert_that!(size, eq(10));
    assert_that!(buf[..size], eq([2, 5, 8, 0, 0, 4, 210, 37, 214, 3]));
}

#[test]
fn encode_buf_perfect_fit() {
    let mut buf = [0u8; 10];
    let size = vesc::encode(Command::SetRpm(0), &mut buf).unwrap();
    assert_that!(size, eq(buf.len()));
    assert_that!(buf[..size], eq([2, 5, 8, 0, 0, 0, 0, 2, 45, 3]));
}

#[test]
fn encode_buffer_too_small() {
    for n in 0..10 {
        let mut buf = vec![0u8; n];
        let result = vesc::encode(Command::SetRpm(0), &mut buf);
        assert_that!(result, err(eq(&EncodeError::BufferTooSmall)));
    }
}
