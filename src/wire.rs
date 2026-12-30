use crate::{
    //
    Command,
    DecodeError,
    EncodeError,
    FwInfo,
    FwVersion,
    NrfFlags,
    QmlAppFlags,
    Reply,
    SetupValues,
    Stats,
    StatsMask,
    Values,
    ValuesMask,
    ValuesSetupMask,
};

#[repr(u8)]
enum PacketId {
    FwVersion = 0,
    GetValues = 4,
    SetDuty = 5,
    SetCurrent = 6,
    SetCurrentBrake = 7,
    SetRpm = 8,
    SetPos = 9,
    SetHandbrake = 10,
    SetServoPos = 12,
    Reboot = 29,
    Alive = 30,
    ForwardCan = 34,
    GetValuesSelective = 50,
    GetValuesSetupSelective = 51,
    SetCurrentRel = 84,
    SetOdometer = 110,
    GetStats = 128,
    ResetStats = 129,
    Shutdown = 156,
    FwInfo = 157,
    MotorEstop = 159,
}

impl TryFrom<u8> for PacketId {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            id if id == PacketId::FwVersion as u8 => Ok(PacketId::FwVersion),
            id if id == PacketId::GetValues as u8 => Ok(PacketId::GetValues),
            id if id == PacketId::SetDuty as u8 => Ok(PacketId::SetDuty),
            id if id == PacketId::SetCurrent as u8 => Ok(PacketId::SetCurrent),
            id if id == PacketId::SetCurrentBrake as u8 => Ok(PacketId::SetCurrentBrake),
            id if id == PacketId::SetRpm as u8 => Ok(PacketId::SetRpm),
            id if id == PacketId::SetPos as u8 => Ok(PacketId::SetPos),
            id if id == PacketId::SetHandbrake as u8 => Ok(PacketId::SetHandbrake),
            id if id == PacketId::SetServoPos as u8 => Ok(PacketId::SetServoPos),
            id if id == PacketId::Reboot as u8 => Ok(PacketId::Reboot),
            id if id == PacketId::Alive as u8 => Ok(PacketId::Alive),
            id if id == PacketId::ForwardCan as u8 => Ok(PacketId::ForwardCan),
            id if id == PacketId::GetValuesSelective as u8 => Ok(PacketId::GetValuesSelective),
            id if id == PacketId::GetValuesSetupSelective as u8 => {
                Ok(PacketId::GetValuesSetupSelective)
            }
            id if id == PacketId::SetCurrentRel as u8 => Ok(PacketId::SetCurrentRel),
            id if id == PacketId::SetOdometer as u8 => Ok(PacketId::SetOdometer),
            id if id == PacketId::GetStats as u8 => Ok(PacketId::GetStats),
            id if id == PacketId::ResetStats as u8 => Ok(PacketId::ResetStats),
            id if id == PacketId::Shutdown as u8 => Ok(PacketId::Shutdown),
            id if id == PacketId::FwInfo as u8 => Ok(PacketId::FwInfo),
            id if id == PacketId::MotorEstop as u8 => Ok(PacketId::MotorEstop),
            id => Err(DecodeError::UnknownPacket { id }),
        }
    }
}

/// A utility for structured serialization into a pre-allocated buffer. It's
/// designed for the VESC communication protocol, which requires big-endian byte
/// order and represents floating-point values as scaled integers. This struct
/// wraps the buffer and write offset to provide a safer abstraction over raw
/// slice manipulation.
pub struct Encoder<'a> {
    pub buf: &'a mut [u8],
    pub pos: usize,
}

impl<'a> Encoder<'a> {
    #[inline]
    pub fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    pub fn append_u32(&mut self, value: u32) -> Result<(), EncodeError> {
        self.append(&value.to_be_bytes())
    }

    #[inline]
    pub fn append_i32(&mut self, value: i32) -> Result<(), EncodeError> {
        self.append(&value.to_be_bytes())
    }

    #[inline]
    pub fn append_u16(&mut self, value: u16) -> Result<(), EncodeError> {
        self.append(&value.to_be_bytes())
    }

    #[inline]
    pub fn append_i16(&mut self, value: i16) -> Result<(), EncodeError> {
        self.append(&value.to_be_bytes())
    }

    #[inline]
    pub fn append_u8(&mut self, value: u8) -> Result<(), EncodeError> {
        self.append(&value.to_be_bytes())
    }

    #[inline]
    pub fn append_f32(&mut self, value: f32, scale: f32) -> Result<(), EncodeError> {
        self.append_i32((value * scale) as i32)
    }

    #[inline]
    pub fn append_f16(&mut self, value: f32, scale: f32) -> Result<(), EncodeError> {
        self.append_i16((value * scale) as i16)
    }

    #[inline]
    fn append(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        let need = bytes.len();
        if self.pos + need > self.buf.len() {
            return Err(EncodeError::BufferTooSmall);
        }
        self.buf[self.pos..self.pos + need].copy_from_slice(bytes);
        self.pos += need;
        Ok(())
    }

    pub fn append_command(&mut self, command: &Command) -> Result<(), EncodeError> {
        match command {
            Command::FwVersion => {
                self.append_u8(PacketId::FwVersion as u8)?;
            }
            Command::GetValues => {
                self.append_u8(PacketId::GetValues as u8)?;
            }
            Command::SetDuty(duty) => {
                self.append_u8(PacketId::SetDuty as u8)?;
                self.append_f32(*duty, 100000.0)?;
            }
            Command::SetCurrent(current) => {
                self.append_u8(PacketId::SetCurrent as u8)?;
                self.append_f32(*current, 1000.0)?;
            }
            Command::SetCurrentBrake(current) => {
                self.append_u8(PacketId::SetCurrentBrake as u8)?;
                self.append_f32(*current, 1000.0)?;
            }
            Command::SetRpm(rpm) => {
                self.append_u8(PacketId::SetRpm as u8)?;
                self.append_i32(*rpm)?;
            }
            Command::SetPos(pos) => {
                self.append_u8(PacketId::SetPos as u8)?;
                self.append_f32(*pos, 1000000.0)?;
            }
            Command::SetHandbrake(current) => {
                self.append_u8(PacketId::SetHandbrake as u8)?;
                self.append_f32(*current, 1000.0)?;
            }
            Command::SetServoPos(pos) => {
                self.append_u8(PacketId::SetServoPos as u8)?;
                self.append_f16(*pos, 1000.0)?;
            }
            Command::Reboot => {
                self.append_u8(PacketId::Reboot as u8)?;
            }
            Command::Alive => {
                self.append_u8(PacketId::Alive as u8)?;
            }
            Command::ForwardCan(controller_id, command) => {
                self.append_u8(PacketId::ForwardCan as u8)?;
                self.append_u8(*controller_id)?;
                self.append_command(command)?;
            }
            Command::GetValuesSelective(mask) => {
                self.append_u8(PacketId::GetValuesSelective as u8)?;
                self.append_u32(mask.bits())?;
            }
            Command::GetValuesSetupSelective(mask) => {
                self.append_u8(PacketId::GetValuesSetupSelective as u8)?;
                self.append_u32(mask.bits())?;
            }
            Command::SetCurrentRel(current_rel) => {
                self.append_u8(PacketId::SetCurrentRel as u8)?;
                self.append_f32(*current_rel, 100000.0)?;
            }
            Command::SetOdometer(odometer) => {
                self.append_u8(PacketId::SetOdometer as u8)?;
                self.append_u32(*odometer)?;
            }
            Command::GetStats(mask) => {
                self.append_u8(PacketId::GetStats as u8)?;
                self.append_u16(mask.bits())?;
            }
            Command::ResetStats(ack) => {
                self.append_u8(PacketId::ResetStats as u8)?;
                self.append_u8(*ack as u8)?;
            }
            Command::Shutdown(force, restart) => {
                self.append_u8(PacketId::Shutdown as u8)?;
                self.append_u8(*force as u8)?;
                self.append_u8(*restart as u8)?;
            }
            Command::FwInfo => {
                self.append_u8(PacketId::FwInfo as u8)?;
            }
            Command::MotorEstop(ignore_time_ms) => {
                self.append_u8(PacketId::MotorEstop as u8)?;
                self.append_u16(*ignore_time_ms)?;
            }
        }
        Ok(())
    }
}

/// A forward-only cursor over a VESC payload.
///
/// Reads big-endian values and decodes scaled integers as floats.
pub struct Decoder<'a> {
    pub buf: &'a [u8],
    pub pos: usize,
}

impl<'a> Decoder<'a> {
    #[inline]
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    pub fn take_u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }

    #[inline]
    pub fn take_i32(&mut self) -> Result<i32, DecodeError> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }

    #[inline]
    pub fn take_i16(&mut self) -> Result<i16, DecodeError> {
        Ok(i16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }

    #[inline]
    pub fn take_u8(&mut self) -> Result<u8, DecodeError> {
        Ok(u8::from_be_bytes(self.take(1)?.try_into().unwrap()))
    }

    #[inline]
    pub fn take_f32(&mut self, scale: f32) -> Result<f32, DecodeError> {
        Ok(self.take_i32()? as f32 / scale)
    }

    #[inline]
    pub fn take_f16(&mut self, scale: f32) -> Result<f32, DecodeError> {
        Ok(self.take_i16()? as f32 / scale)
    }

    #[inline]
    pub fn take_f32_auto(&mut self) -> Result<f32, DecodeError> {
        Ok(f32::from_bits(self.take_u32()?))
    }

    #[inline]
    pub fn take_c_string<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let mut buf = [0u8; N];
        for slot in buf.iter_mut() {
            *slot = self.take_u8()?;
            if *slot == 0 {
                return Ok(buf);
            }
        }
        Err(DecodeError::InvalidPayloadLayout)
    }

    #[inline]
    pub fn take_uuid(&mut self) -> Result<[u8; 12], DecodeError> {
        // SAFETY: `take(12)` returns a slice with exactly 12 bytes.
        Ok(self.take(12)?.try_into().unwrap())
    }

    #[inline]
    fn take(&mut self, amount: usize) -> Result<&[u8], DecodeError> {
        if self.pos + amount > self.buf.len() {
            return Err(DecodeError::InvalidPayloadLayout);
        }
        self.pos += amount;
        Ok(&self.buf[self.pos - amount..self.pos])
    }

    pub fn take_reply(&mut self) -> Result<Reply, DecodeError> {
        Ok(match self.take_u8()?.try_into()? {
            PacketId::FwVersion => Reply::FwVersion(self.take_fw_version()?),
            PacketId::GetValues => Reply::GetValues(self.take_values()?),
            PacketId::GetValuesSelective => {
                Reply::GetValuesSelective(self.take_values_selective()?)
            }
            PacketId::GetValuesSetupSelective => {
                Reply::GetValuesSetupSelective(self.take_setup_values_selective()?)
            }
            PacketId::GetStats => Reply::GetStats(self.take_stats()?),
            PacketId::ResetStats => Reply::ResetStats,
            PacketId::FwInfo => Reply::FwInfo(self.take_fw_info()?),
            id => return Err(DecodeError::UnknownPacket { id: id as u8 }),
        })
    }

    fn take_fw_version(&mut self) -> Result<FwVersion, DecodeError> {
        Ok(FwVersion {
            major: self.take_u8()?,
            minor: self.take_u8()?,
            hw_name: self.take_c_string()?,
            uuid: self.take_uuid()?,
            pairing_done: self.take_u8()? != 0,
            test_version_number: self.take_u8()?,
            hw_type: self.take_u8()?.into(),
            custom_config_num: self.take_u8()?,
            has_phase_filters: self.take_u8()? != 0,
            qml_hw: self.take_u8()?.into(),
            qml_app: QmlAppFlags::from_bits_retain(self.take_u8()?),
            nrf_flags: NrfFlags::from_bits_retain(self.take_u8()?),
            fw_name: self.take_c_string()?,
            hw_crc: self.take_u32()?,
        })
    }

    fn take_values(&mut self) -> Result<Values, DecodeError> {
        Ok(Values {
            temp_mosfet: self.take_f16(10.0)?,
            temp_motor: self.take_f16(10.0)?,
            avg_current_motor: self.take_f32(100.0)?,
            avg_current_input: self.take_f32(100.0)?,
            avg_current_d: self.take_f32(100.0)?,
            avg_current_q: self.take_f32(100.0)?,
            duty_cycle: self.take_f16(1000.0)?,
            rpm: self.take_f32(1.0)?,
            voltage_in: self.take_f16(10.0)?,
            amp_hours: self.take_f32(10000.0)?,
            amp_hours_charged: self.take_f32(10000.0)?,
            watt_hours: self.take_f32(10000.0)?,
            watt_hours_charged: self.take_f32(10000.0)?,
            tachometer: self.take_i32()?,
            tachometer_abs: self.take_i32()?,
            fault_code: self.take_u8()?.into(),
            pid_pos: self.take_f32(1000000.0)?,
            controller_id: self.take_u8()?,
            temp_mosfet1: self.take_f16(10.0)?,
            temp_mosfet2: self.take_f16(10.0)?,
            temp_mosfet3: self.take_f16(10.0)?,
            avg_voltage_d: self.take_f32(1000.0)?,
            avg_voltage_q: self.take_f32(1000.0)?,
            status: self.take_u8()?,
        })
    }

    fn take_values_selective(&mut self) -> Result<Values, DecodeError> {
        let mut values = Values::default();
        let mask = ValuesMask::from_bits_retain(self.take_u32()?);

        if mask.contains(ValuesMask::TEMP_MOSFET) {
            values.temp_mosfet = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesMask::TEMP_MOTOR) {
            values.temp_motor = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_MOTOR) {
            values.avg_current_motor = self.take_f32(100.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_INPUT) {
            values.avg_current_input = self.take_f32(100.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_D) {
            values.avg_current_d = self.take_f32(100.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_Q) {
            values.avg_current_q = self.take_f32(100.0)?;
        }
        if mask.contains(ValuesMask::DUTY_CYCLE) {
            values.duty_cycle = self.take_f16(1000.0)?;
        }
        if mask.contains(ValuesMask::RPM) {
            values.rpm = self.take_f32(1.0)?;
        }
        if mask.contains(ValuesMask::VOLTAGE_IN) {
            values.voltage_in = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesMask::AMP_HOURS) {
            values.amp_hours = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::AMP_HOURS_CHARGED) {
            values.amp_hours_charged = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::WATT_HOURS) {
            values.watt_hours = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::WATT_HOURS_CHARGED) {
            values.watt_hours_charged = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::TACHOMETER) {
            values.tachometer = self.take_i32()?;
        }
        if mask.contains(ValuesMask::TACHOMETER_ABS) {
            values.tachometer_abs = self.take_i32()?;
        }
        if mask.contains(ValuesMask::FAULT_CODE) {
            values.fault_code = self.take_u8()?.into();
        }
        if mask.contains(ValuesMask::PID_POS) {
            values.pid_pos = self.take_f32(1000000.0)?;
        }
        if mask.contains(ValuesMask::CONTROLLER_ID) {
            values.controller_id = self.take_u8()?;
        }
        if mask.contains(ValuesMask::TEMP_MOSFET_ALL) {
            values.temp_mosfet1 = self.take_f16(10.0)?;
            values.temp_mosfet2 = self.take_f16(10.0)?;
            values.temp_mosfet3 = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesMask::AVG_VOLTAGE_D) {
            values.avg_voltage_d = self.take_f32(1000.0)?;
        }
        if mask.contains(ValuesMask::AVG_VOLTAGE_Q) {
            values.avg_voltage_q = self.take_f32(1000.0)?;
        }
        if mask.contains(ValuesMask::STATUS) {
            values.status = self.take_u8()?;
        }
        Ok(values)
    }

    fn take_setup_values_selective(&mut self) -> Result<SetupValues, DecodeError> {
        let mut values = SetupValues::default();
        let mask = ValuesSetupMask::from_bits_retain(self.take_u32()?);

        if mask.contains(ValuesSetupMask::TEMP_MOSFET) {
            values.temp_mosfet = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesSetupMask::TEMP_MOTOR) {
            values.temp_motor = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesSetupMask::AVG_CURRENT_MOTOR) {
            values.avg_current_motor = self.take_f32(100.0)?;
        }
        if mask.contains(ValuesSetupMask::AVG_CURRENT_INPUT) {
            values.avg_current_input = self.take_f32(100.0)?;
        }
        if mask.contains(ValuesSetupMask::DUTY_CYCLE) {
            values.duty_cycle = self.take_f16(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::RPM) {
            values.rpm = self.take_f32(1.0)?;
        }
        if mask.contains(ValuesSetupMask::SPEED) {
            values.speed = self.take_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::VOLTAGE_IN) {
            values.voltage_in = self.take_f16(10.0)?;
        }
        if mask.contains(ValuesSetupMask::BATTERY_LEVEL) {
            values.battery_level = self.take_f16(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::AMP_HOURS) {
            values.amp_hours = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::AMP_HOURS_CHARGED) {
            values.amp_hours_charged = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::WATT_HOURS) {
            values.watt_hours = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::WATT_HOURS_CHARGED) {
            values.watt_hours_charged = self.take_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::DISTANCE) {
            values.distance = self.take_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::DISTANCE_ABS) {
            values.distance_abs = self.take_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::PID_POS) {
            values.pid_pos = self.take_f32(1000000.0)?;
        }
        if mask.contains(ValuesSetupMask::FAULT_CODE) {
            values.fault_code = self.take_u8()?.into();
        }
        if mask.contains(ValuesSetupMask::CONTROLLER_ID) {
            values.controller_id = self.take_u8()?;
        }
        if mask.contains(ValuesSetupMask::NUM_VESCS) {
            values.num_vescs = self.take_u8()?;
        }
        if mask.contains(ValuesSetupMask::WATT_HOURS_BATTERY_LEFT) {
            values.watt_hours_battery_left = self.take_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::ODOMETER) {
            values.odometer = self.take_u32()?;
        }
        if mask.contains(ValuesSetupMask::UPTIME_MS) {
            values.uptime_ms = self.take_u32()?;
        }

        Ok(values)
    }

    fn take_stats(&mut self) -> Result<Stats, DecodeError> {
        let mut stats = Stats::default();
        let mask = self.take_u32()?;

        if mask & (StatsMask::SPEED_AVG.bits() as u32) != 0 {
            stats.speed_avg = self.take_f32_auto()?;
        }
        if mask & (StatsMask::SPEED_MAX.bits() as u32) != 0 {
            stats.speed_max = self.take_f32_auto()?;
        }
        if mask & (StatsMask::POWER_AVG.bits() as u32) != 0 {
            stats.power_avg = self.take_f32_auto()?;
        }
        if mask & (StatsMask::POWER_MAX.bits() as u32) != 0 {
            stats.power_max = self.take_f32_auto()?;
        }
        if mask & (StatsMask::CURRENT_AVG.bits() as u32) != 0 {
            stats.current_avg = self.take_f32_auto()?;
        }
        if mask & (StatsMask::CURRENT_MAX.bits() as u32) != 0 {
            stats.current_max = self.take_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOSFET_AVG.bits() as u32) != 0 {
            stats.temp_mosfet_avg = self.take_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOSFET_MAX.bits() as u32) != 0 {
            stats.temp_mosfet_max = self.take_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOTOR_AVG.bits() as u32) != 0 {
            stats.temp_motor_avg = self.take_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOTOR_MAX.bits() as u32) != 0 {
            stats.temp_motor_max = self.take_f32_auto()?;
        }
        if mask & (StatsMask::COUNT_TIME.bits() as u32) != 0 {
            stats.count_time = self.take_f32_auto()?;
        }
        Ok(stats)
    }

    fn take_fw_info(&mut self) -> Result<FwInfo, DecodeError> {
        Ok(FwInfo {
            major: self.take_u8()?,
            minor: self.take_u8()?,
            test_version_number: self.take_u8()?,
            commit_hash: self.take_c_string()?,
            user_commit_hash: self.take_c_string()?,
        })
    }
}
