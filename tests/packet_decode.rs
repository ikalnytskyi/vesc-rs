use googletest::prelude::*;
use vesc::{
    //
    CommandReply,
    DecodeError,
    FaultCode,
    HwType,
    NrfFlags,
    Packet,
    QmlAppFlags,
    QmlHw,
    SetupValues,
    Values,
};

#[test]
fn packet_decode_fw_version_full_reply() {
    let input = [
        2, 41, 0, 7, 0, 86, 69, 83, 67, 54, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1, 0, 0, 2,
        1, 2, 3, 3, 100, 101, 102, 97, 117, 108, 116, 0, 18, 52, 86, 120, 225, 223, 3,
    ];
    let expected = ok(pat!(&CommandReply::FwVersion(pat!(vesc::FwVersion {
        major: eq(7),
        minor: eq(0),
        hw_name: len(eq(39)),
        uuid: eq([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        pairing_done: eq(true),
        test_version_number: eq(0),
        hw_type: eq(HwType::Vesc),
        custom_config_num: eq(2),
        has_phase_filters: eq(true),
        qml_hw: eq(QmlHw::Fullscreen),
        qml_app: eq(QmlAppFlags::from_bits_retain(3)),
        nrf_flags: eq(NrfFlags::from_bits_retain(3)),
        fw_name: len(eq(39)),
        hw_crc: eq(0x12345678),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);

    let expected = ok(pat!(&CommandReply::FwVersion(result_of_ref!(
        |fw: vesc::FwVersion| fw.hw_name().map(str::to_owned),
        some(eq("VESC6"))
    ))));
    assert_that!(packet.decode(), expected);

    let expected = ok(pat!(&CommandReply::FwVersion(result_of_ref!(
        |fw: vesc::FwVersion| fw.fw_name().map(str::to_owned),
        some(eq("default"))
    ))));
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_version_unknown_hardware() {
    let input = [
        2, 41, 0, 7, 0, 86, 69, 83, 67, 54, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1, 0, 3, 2,
        1, 3, 3, 3, 100, 101, 102, 97, 117, 108, 116, 0, 18, 52, 86, 120, 79, 81, 3,
    ];
    let expected = ok(pat!(&CommandReply::FwVersion(pat!(vesc::FwVersion {
        hw_type: eq(HwType::Unknown),
        qml_hw: eq(QmlHw::Unknown),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_version_invalid_utf8() {
    let input = [
        2, 35, 0, 7, 0, 86, 69, 83, 67, 54, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1, 0, 0, 2,
        1, 2, 3, 3, 255, 0, 18, 52, 86, 120, 26, 128, 3,
    ];
    let expected = ok(pat!(&CommandReply::FwVersion(result_of_ref!(
        |fw: vesc::FwVersion| fw.fw_name().map(str::to_owned),
        none()
    ))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_version_truncated_payload() {
    let input = [2, 3, 0, 7, 0, 153, 151, 3];
    let expected = err(eq(&DecodeError::InvalidPayloadLayout));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_version_truncated_uuid() {
    let input = [2, 5, 0, 7, 0, 97, 0, 105, 54, 3];
    let expected = err(eq(&DecodeError::InvalidPayloadLayout));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_version_unterminated_hw_name() {
    let input = [
        2, 42, 0, 7, 0, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
        65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 16, 240, 3,
    ];
    let expected = err(eq(&DecodeError::InvalidPayloadLayout));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_zero_rpm() {
    let input = [
        2, 74, 4, 1, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        119, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 1, 116, 0, 0, 0, 0, 255, 255, 131, 64, 0, 2, 168, 254,
        0, 18, 6, 65, 224, 20, 1, 21, 252, 216, 252, 202, 0, 0, 0, 8, 0, 0, 0, 12, 0, 218, 113, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValues(pat!(Values {
        temp_mosfet: approx_eq(27.6),
        temp_motor: approx_eq(0.0),
        avg_current_motor: approx_eq(0.0),
        avg_current_input: approx_eq(0.0),
        avg_current_d: approx_eq(0.0),
        avg_current_q: approx_eq(0.0),
        duty_cycle: approx_eq(0.0),
        rpm: approx_eq(0.0),
        voltage_in: approx_eq(37.5),
        amp_hours: approx_eq(0.0009),
        amp_hours_charged: approx_eq(0.0),
        watt_hours: approx_eq(0.0372),
        watt_hours_charged: approx_eq(0.0),
        tachometer: eq(-31936),
        tachometer_abs: eq(174334),
        fault_code: eq(FaultCode::None),
        pid_pos: approx_eq(302.39996),
        controller_id: eq(20),
        temp_mosfet1: approx_eq(27.7),
        temp_mosfet2: approx_eq(-80.8),
        temp_mosfet3: approx_eq(-82.2),
        avg_voltage_d: approx_eq(0.008),
        avg_voltage_q: approx_eq(0.012),
        status: eq(0),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_forward_rpm() {
    let input = [
        2, 74, 4, 1, 20, 0, 0, 0, 0, 0, 37, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 32, 0, 110, 0, 0, 3,
        251, 1, 125, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 2, 137, 0, 0, 0, 0, 255, 255, 111, 75, 0, 2,
        159, 199, 0, 4, 106, 124, 40, 1, 1, 21, 252, 76, 252, 13, 0, 0, 0, 229, 0, 0, 8, 214, 0,
        58, 151, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValues(pat!(Values {
        temp_mosfet: approx_eq(27.6),
        temp_motor: approx_eq(0.0),
        avg_current_motor: approx_eq(0.37),
        avg_current_input: approx_eq(0.03),
        avg_current_d: approx_eq(0.0),
        avg_current_q: approx_eq(0.32),
        duty_cycle: approx_eq(0.11),
        rpm: approx_eq(1019.0),
        voltage_in: approx_eq(38.1),
        amp_hours: approx_eq(0.0017),
        amp_hours_charged: approx_eq(0.0),
        watt_hours: approx_eq(0.0649),
        watt_hours_charged: approx_eq(0.0),
        tachometer: eq(-37045),
        tachometer_abs: eq(171975),
        fault_code: eq(FaultCode::None),
        pid_pos: approx_eq(74.08746),
        controller_id: eq(1),
        temp_mosfet1: approx_eq(27.7),
        temp_mosfet2: approx_eq(-94.8),
        temp_mosfet3: approx_eq(-101.1),
        avg_voltage_d: approx_eq(0.229),
        avg_voltage_q: approx_eq(2.262),
        status: eq(0),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_reverse_rpm() {
    let input = [
        2, 74, 4, 1, 13, 0, 0, 0, 0, 0, 92, 0, 0, 0, 12, 0, 0, 0, 0, 255, 255, 255, 169, 255, 19,
        255, 255, 247, 94, 1, 117, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 1, 18, 0, 0, 0, 0, 255, 255, 145,
        186, 0, 2, 11, 64, 0, 13, 228, 230, 240, 20, 1, 13, 252, 115, 252, 76, 0, 0, 0, 230, 255,
        255, 240, 129, 0, 12, 51, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValues(pat!(Values {
        temp_mosfet: approx_eq(26.9),
        temp_motor: approx_eq(0.0),
        avg_current_motor: approx_eq(0.92),
        avg_current_input: approx_eq(0.12),
        avg_current_d: approx_eq(0.0),
        avg_current_q: approx_eq(-0.87),
        duty_cycle: approx_eq(-0.237),
        rpm: approx_eq(-2210.0),
        voltage_in: approx_eq(37.3),
        amp_hours: approx_eq(0.0007),
        amp_hours_charged: approx_eq(0.0),
        watt_hours: approx_eq(0.0274),
        watt_hours_charged: approx_eq(0.0),
        tachometer: eq(-28230),
        tachometer_abs: eq(133952),
        fault_code: eq(FaultCode::None),
        pid_pos: approx_eq(233.10513),
        controller_id: eq(20),
        temp_mosfet1: approx_eq(26.9),
        temp_mosfet2: approx_eq(-90.9),
        temp_mosfet3: approx_eq(-94.8),
        avg_voltage_d: approx_eq(0.23),
        avg_voltage_q: approx_eq(-3.967),
        status: eq(0),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_motor_fault() {
    let input = [
        2, 74, 4, 1, 13, 0, 0, 0, 0, 0, 92, 0, 0, 0, 12, 0, 0, 0, 0, 255, 255, 255, 169, 255, 19,
        255, 255, 247, 94, 1, 117, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 1, 18, 0, 0, 0, 0, 255, 255, 145,
        186, 0, 2, 11, 64, 2, 13, 228, 230, 240, 20, 1, 13, 252, 115, 252, 76, 0, 0, 0, 230, 255,
        255, 240, 129, 0, 183, 254, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValues(pat!(Values {
        temp_mosfet: approx_eq(26.9),
        temp_motor: approx_eq(0.0),
        avg_current_motor: approx_eq(0.92),
        avg_current_input: approx_eq(0.12),
        avg_current_d: approx_eq(0.0),
        avg_current_q: approx_eq(-0.87),
        duty_cycle: approx_eq(-0.237),
        rpm: approx_eq(-2210.0),
        voltage_in: approx_eq(37.3),
        amp_hours: approx_eq(0.0007),
        amp_hours_charged: approx_eq(0.0),
        watt_hours: approx_eq(0.0274),
        watt_hours_charged: approx_eq(0.0),
        tachometer: eq(-28230),
        tachometer_abs: eq(133952),
        fault_code: eq(FaultCode::UnderVoltage),
        pid_pos: approx_eq(233.10513),
        controller_id: eq(20),
        temp_mosfet1: approx_eq(26.9),
        temp_mosfet2: approx_eq(-90.9),
        temp_mosfet3: approx_eq(-94.8),
        avg_voltage_d: approx_eq(0.23),
        avg_voltage_q: approx_eq(-3.967),
        status: eq(0),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_selective_all_fields() {
    let input = [
        2, 78, 50, 0, 63, 255, 255, 0, 213, 1, 68, 0, 0, 1, 179, 255, 255, 253, 222, 0, 0, 2, 145,
        255, 255, 253, 0, 3, 111, 255, 255, 217, 108, 1, 145, 0, 0, 42, 248, 0, 0, 46, 224, 0, 0,
        50, 200, 0, 0, 54, 176, 255, 255, 197, 104, 0, 0, 62, 128, 4, 1, 11, 7, 96, 18, 0, 193, 0,
        204, 0, 215, 0, 0, 87, 28, 255, 255, 164, 152, 24, 118, 218, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        temp_mosfet: approx_eq(21.3),
        temp_motor: approx_eq(32.4),
        avg_current_motor: approx_eq(4.35),
        avg_current_input: approx_eq(-5.46),
        avg_current_d: approx_eq(6.57),
        avg_current_q: approx_eq(-7.68),
        duty_cycle: approx_eq(0.879),
        rpm: approx_eq(-9876.0),
        voltage_in: approx_eq(40.1),
        amp_hours: approx_eq(1.1),
        amp_hours_charged: approx_eq(1.2),
        watt_hours: approx_eq(1.3),
        watt_hours_charged: approx_eq(1.4),
        tachometer: eq(-15000),
        tachometer_abs: eq(16000),
        fault_code: eq(FaultCode::AbsOverCurrent),
        pid_pos: approx_eq(17.5),
        controller_id: eq(18),
        temp_mosfet1: approx_eq(19.3),
        temp_mosfet2: approx_eq(20.4),
        temp_mosfet3: approx_eq(21.5),
        avg_voltage_d: approx_eq(22.3),
        avg_voltage_q: approx_eq(-23.4),
        status: eq(24),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_selective_zero_rpm() {
    let input = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 128, 255, 255, 158, 70, 0, 1,
        63, 148, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        avg_current_input: approx_eq(0.0),
        rpm: approx_eq(0.0),
        voltage_in: approx_eq(38.4),
        tachometer: eq(-25018),
        fault_code: eq(FaultCode::None),
        controller_id: eq(1),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_selective_forward_rpm() {
    let input = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 4, 0, 0, 3, 221, 1, 119, 255, 255, 170, 43, 0,
        20, 45, 58, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        avg_current_input: approx_eq(0.04),
        rpm: approx_eq(989.0),
        voltage_in: approx_eq(37.5),
        tachometer: eq(-21973),
        fault_code: eq(FaultCode::None),
        controller_id: eq(20),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_selective_reverse_rpm() {
    let input = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 10, 255, 255, 246, 213, 1, 118, 255, 255, 181,
        218, 0, 20, 94, 130, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        avg_current_input: approx_eq(0.1),
        rpm: approx_eq(-2347.0),
        voltage_in: approx_eq(37.4),
        tachometer: eq(-18982),
        fault_code: eq(FaultCode::None),
        controller_id: eq(20),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_selective_fault_code() {
    let input = [
        2, 23, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 10, 255, 255, 246, 213, 1, 118, 255, 255, 181,
        218, 4, 20, 146, 70, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        avg_current_input: approx_eq(0.1),
        rpm: approx_eq(-2347.0),
        voltage_in: approx_eq(37.4),
        tachometer: eq(-18982),
        fault_code: eq(FaultCode::AbsOverCurrent),
        controller_id: eq(20),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);

    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        fault_code: result_of!(
            |code: FaultCode| code.as_str(),
            eq("FAULT_CODE_ABS_OVER_CURRENT")
        ),
        ..
    }))));
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_selective_unknown_fault_code() {
    let input = [2, 6, 50, 0, 0, 128, 0, 30, 108, 105, 3];
    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        fault_code: eq(FaultCode::Unknown),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);

    let expected = ok(pat!(&CommandReply::GetValuesSelective(pat!(Values {
        fault_code: result_of!(|code: FaultCode| code.as_str(), eq("UNKNOWN")),
        ..
    }))));
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_setup_selective_all_fields() {
    let input = [
        2, 74, 51, 0, 63, 255, 255, 0, 213, 1, 68, 0, 0, 1, 179, 255, 255, 253, 222, 2, 145, 255,
        255, 253, 0, 0, 0, 34, 86, 1, 145, 3, 133, 0, 0, 42, 248, 0, 0, 46, 224, 0, 0, 50, 200, 0,
        0, 54, 176, 0, 0, 58, 252, 0, 0, 63, 72, 1, 11, 7, 96, 4, 18, 19, 0, 0, 78, 132, 0, 0, 82,
        8, 0, 0, 85, 240, 82, 84, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetValuesSetupSelective(pat!(
        SetupValues {
            temp_mosfet: approx_eq(21.3),
            temp_motor: approx_eq(32.4),
            avg_current_motor: approx_eq(4.35),
            avg_current_input: approx_eq(-5.46),
            duty_cycle: approx_eq(0.657),
            rpm: approx_eq(-768.0),
            speed: approx_eq(8.79),
            voltage_in: approx_eq(40.1),
            battery_level: approx_eq(0.901),
            amp_hours: approx_eq(1.1),
            amp_hours_charged: approx_eq(1.2),
            watt_hours: approx_eq(1.3),
            watt_hours_charged: approx_eq(1.4),
            distance: approx_eq(15.1),
            distance_abs: approx_eq(16.2),
            pid_pos: approx_eq(17.5),
            fault_code: eq(FaultCode::AbsOverCurrent),
            controller_id: eq(18),
            num_vescs: eq(19),
            watt_hours_battery_left: approx_eq(20.1),
            odometer: eq(21000),
            uptime_ms: eq(22000),
        }
    ))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_values_setup_selective_odometer() {
    let input = [2, 9, 51, 0, 16, 0, 0, 0, 0, 4, 210, 201, 198, 3];
    let expected = ok(pat!(&CommandReply::GetValuesSetupSelective(pat!(
        SetupValues {
            temp_mosfet: eq(0.0),
            temp_motor: eq(0.0),
            avg_current_motor: eq(0.0),
            avg_current_input: eq(0.0),
            duty_cycle: eq(0.0),
            rpm: eq(0.0),
            speed: eq(0.0),
            voltage_in: eq(0.0),
            battery_level: eq(0.0),
            amp_hours: eq(0.0),
            amp_hours_charged: eq(0.0),
            watt_hours: eq(0.0),
            watt_hours_charged: eq(0.0),
            distance: eq(0.0),
            distance_abs: eq(0.0),
            pid_pos: eq(0.0),
            fault_code: eq(FaultCode::None),
            controller_id: eq(0),
            num_vescs: eq(0),
            watt_hours_battery_left: eq(0.0),
            odometer: eq(1234),
            uptime_ms: eq(0),
        }
    ))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_stats() {
    let input = [
        2, 49, 128, 0, 0, 7, 255, 63, 128, 0, 0, 64, 0, 0, 0, 64, 64, 0, 0, 64, 128, 0, 0, 64, 160,
        0, 0, 64, 192, 0, 0, 64, 224, 0, 0, 65, 0, 0, 0, 65, 16, 0, 0, 65, 32, 0, 0, 65, 48, 0, 0,
        213, 206, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetStats(pat!(vesc::Stats {
        speed_avg: approx_eq(1.0),
        speed_max: approx_eq(2.0),
        power_avg: approx_eq(3.0),
        power_max: approx_eq(4.0),
        current_avg: approx_eq(5.0),
        current_max: approx_eq(6.0),
        temp_mosfet_avg: approx_eq(7.0),
        temp_mosfet_max: approx_eq(8.0),
        temp_motor_avg: approx_eq(9.0),
        temp_motor_max: approx_eq(10.0),
        count_time: approx_eq(11.0),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_get_stats_speed_avg() {
    let input = [
        2, 13, 128, 0, 0, 4, 1, 65, 72, 0, 0, 69, 97, 0, 0, 114, 118, 3,
    ];
    let expected = ok(pat!(&CommandReply::GetStats(pat!(vesc::Stats {
        speed_avg: approx_eq(12.5),
        count_time: approx_eq(3600.0),
        ..
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_reset_stats() {
    let input = [2, 1, 129, 129, 169, 3];
    let expected = ok(pat!(&CommandReply::ResetStats));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_info() {
    let input = [
        2, 20, 157, 7, 1, 2, 97, 98, 99, 49, 50, 51, 0, 117, 115, 101, 114, 104, 97, 115, 104, 0,
        38, 208, 3,
    ];
    let expected = ok(pat!(&CommandReply::FwInfo(pat!(vesc::FwInfo {
        major: eq(7),
        minor: eq(1),
        test_version_number: eq(2),
        commit_hash: len(eq(47)),
        user_commit_hash: len(eq(47)),
    }))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);

    let expected = ok(pat!(&CommandReply::FwInfo(result_of_ref!(
        |fw: vesc::FwInfo| fw.commit_hash().map(str::to_owned),
        some(eq("abc123"))
    ))));
    assert_that!(packet.decode(), expected);

    let expected = ok(pat!(&CommandReply::FwInfo(result_of_ref!(
        |fw: vesc::FwInfo| fw.user_commit_hash().map(str::to_owned),
        some(eq("userhash"))
    ))));
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_fw_info_invalid_utf8() {
    let input = [
        2, 13, 157, 7, 1, 2, 97, 98, 99, 49, 50, 51, 0, 255, 0, 10, 3, 3,
    ];
    let expected = ok(pat!(&CommandReply::FwInfo(result_of_ref!(
        |fw: vesc::FwInfo| fw.user_commit_hash().map(str::to_owned),
        none()
    ))));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_reply_with_trailing_payload_byte() {
    let input = [
        2, 24, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 128, 255, 255, 158, 70, 0, 1,
        0, 83, 188, 3,
    ];
    let expected = err(eq(&DecodeError::InvalidPayloadLayout));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_reply_with_missing_payload_byte() {
    let input = [
        2, 22, 50, 0, 2, 161, 138, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 128, 255, 255, 158, 70, 0, 20,
        125, 3,
    ];
    let expected = err(eq(&DecodeError::InvalidPayloadLayout));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_unknown_packet() {
    let input = [2, 3, 222, 4, 0, 178, 81, 3];
    let expected = err(eq(&DecodeError::UnknownPacket { id: 222 }));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}

#[test]
fn packet_decode_command_without_reply() {
    let input = [2, 1, 5, 80, 165, 3];
    let expected = err(eq(&DecodeError::UnknownPacket { id: 5 }));
    let packet = Packet::from_bytes(&input).unwrap();
    assert_that!(packet.decode(), expected);
}
