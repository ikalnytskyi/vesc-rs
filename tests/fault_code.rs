use googletest::prelude::*;
use vesc::FaultCode;

#[test]
fn fault_code_from_byte() {
    assert_that!(FaultCode::from(0), eq(FaultCode::None));
    assert_that!(FaultCode::from(4), eq(FaultCode::AbsOverCurrent));
    assert_that!(FaultCode::from(29), eq(FaultCode::LvOutputFault));
}

#[test]
fn fault_code_from_unknown_byte() {
    assert_that!(FaultCode::from(30), eq(FaultCode::Unknown));
}

#[test]
fn fault_code_as_str() {
    let expected = "FAULT_CODE_ABS_OVER_CURRENT";
    assert_that!(FaultCode::AbsOverCurrent.as_str(), eq(expected));
}

#[test]
fn fault_code_unknown_as_str() {
    assert_that!(FaultCode::Unknown.as_str(), eq("UNKNOWN"));
}
