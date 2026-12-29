use googletest::prelude::*;
use vesc::{FwInfo, FwVersion, HwType, NrfFlags, QmlAppFlags, QmlHw};

const VERSION: FwVersion = FwVersion {
    major: 7,
    minor: 0,
    hw_name: [0; 39],
    uuid: [0; 12],
    pairing_done: false,
    test_version_number: 0,
    hw_type: HwType::Vesc,
    custom_config_num: 0,
    has_phase_filters: false,
    qml_hw: QmlHw::None,
    qml_app: QmlAppFlags::empty(),
    nrf_flags: NrfFlags::empty(),
    fw_name: [0; 39],
    hw_crc: 0,
};

const INFO: FwInfo = FwInfo {
    major: 7,
    minor: 0,
    test_version_number: 0,
    commit_hash: [0; 47],
    user_commit_hash: [0; 47],
};

#[test]
fn hw_type_from_byte() {
    assert_that!(HwType::from(0), eq(HwType::Vesc));
    assert_that!(HwType::from(1), eq(HwType::VescBms));
    assert_that!(HwType::from(2), eq(HwType::CustomModule));
}

#[test]
fn hw_type_from_unknown_byte() {
    assert_that!(HwType::from(3), eq(HwType::Unknown));
}

#[test]
fn qml_hw_from_byte() {
    assert_that!(QmlHw::from(0), eq(QmlHw::None));
    assert_that!(QmlHw::from(1), eq(QmlHw::Embedded));
    assert_that!(QmlHw::from(2), eq(QmlHw::Fullscreen));
}

#[test]
fn qml_hw_from_unknown_byte() {
    assert_that!(QmlHw::from(3), eq(QmlHw::Unknown));
}

#[test]
fn fw_version_hw_name() {
    let mut version = VERSION;
    version.hw_name[..5].copy_from_slice(b"VESC6");

    assert_that!(version.hw_name(), some(eq("VESC6")));
}

#[test]
fn fw_version_hw_name_without_terminator() {
    let version = FwVersion {
        hw_name: [b'A'; 39],
        ..VERSION
    };
    assert_that!(version.hw_name(), none());
}

#[test]
fn fw_version_fw_name() {
    let mut version = VERSION;
    version.fw_name[..7].copy_from_slice(b"default");

    assert_that!(version.fw_name(), some(eq("default")));
}

#[test]
fn fw_version_fw_name_invalid_utf8() {
    let mut version = VERSION;
    version.fw_name[0] = 255;

    assert_that!(version.fw_name(), none());
}

#[test]
fn fw_info_commit_hash() {
    let mut info = INFO;
    info.commit_hash[..6].copy_from_slice(b"abc123");

    assert_that!(info.commit_hash(), some(eq("abc123")));
}

#[test]
fn fw_info_commit_hash_without_terminator() {
    let info = FwInfo {
        commit_hash: [b'a'; 47],
        ..INFO
    };
    assert_that!(info.commit_hash(), none());
}

#[test]
fn fw_info_user_commit_hash() {
    let mut info = INFO;
    info.user_commit_hash[..8].copy_from_slice(b"userhash");

    assert_that!(info.user_commit_hash(), some(eq("userhash")));
}

#[test]
fn fw_info_user_commit_hash_invalid_utf8() {
    let mut info = INFO;
    info.user_commit_hash[0] = 255;

    assert_that!(info.user_commit_hash(), none());
}
