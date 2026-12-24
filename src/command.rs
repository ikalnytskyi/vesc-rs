#[cfg(any(
    feature = "cmd-fw-version",
    feature = "cmd-get-values-selective",
    feature = "cmd-get-values-setup-selective",
    feature = "cmd-get-stats"
))]
use bitflags::bitflags;
#[cfg(any(feature = "cmd-fw-version", feature = "cmd-fw-info"))]
use core::ffi::CStr;

use super::packer::{Packer, Unpacker};

const CRC16: crc::Crc<u16> = crc::Crc::<u16>::new(&crc::CRC_16_XMODEM);
const FRAME_END: u8 = 3;
const FRAME_START_SHORT: u8 = 2;

#[cfg(feature = "cmd-fw-version")]
// The VESC firmware caps the FwVersion payload at 65 bytes.
// This decoder allows each name buffer to hold up to 39 bytes (including NUL).
// The two names still share the same 65-byte payload budget with fixed fields.
const FW_VERSION_NAME_MAX_LEN: usize = 39;
#[cfg(feature = "cmd-fw-info")]
const FW_INFO_COMMIT_HASH_MAX_LEN: usize = 47;

/// Errors that can occur during command encoding.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum EncodeError {
    #[error("the output buffer provided for encoding is too small")]
    BufferTooSmall,
}

/// Errors that can occur during command reply decoding.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum DecodeError {
    #[error("the input buffer for decoding does not contain enough data for a complete frame")]
    IncompleteData,

    #[error("checksum mismatch: expected 0x{expected:X}, but found 0x{actual:X}")]
    ChecksumMismatch { expected: u16, actual: u16 },

    #[error("unrecognized or unsupported packet: {id}")]
    UnknownPacket { id: u8 },

    #[error("the frame structure is frame")]
    InvalidFrame,
}

// Reply IDs remain available to recognize disabled replies in a stream.
#[derive(Clone, Copy)]
#[repr(u8)]
enum CommandId {
    FwVersion = 0,
    GetValues = 4,
    #[cfg(feature = "cmd-set-duty")]
    SetDuty = 5,
    #[cfg(feature = "cmd-set-current")]
    SetCurrent = 6,
    #[cfg(feature = "cmd-set-current-brake")]
    SetCurrentBrake = 7,
    #[cfg(feature = "cmd-set-rpm")]
    SetRpm = 8,
    #[cfg(feature = "cmd-set-pos")]
    SetPos = 9,
    #[cfg(feature = "cmd-set-handbrake")]
    SetHandbrake = 10,
    #[cfg(feature = "cmd-set-servo-pos")]
    SetServoPos = 12,
    #[cfg(feature = "cmd-reboot")]
    Reboot = 29,
    #[cfg(feature = "cmd-alive")]
    Alive = 30,
    #[cfg(feature = "cmd-forward-can")]
    ForwardCan = 34,
    GetValuesSelective = 50,
    GetValuesSetupSelective = 51,
    #[cfg(feature = "cmd-set-current-rel")]
    SetCurrentRel = 84,
    #[cfg(feature = "cmd-set-odometer")]
    SetOdometer = 110,
    GetStats = 128,
    ResetStats = 129,
    #[cfg(feature = "cmd-shutdown")]
    Shutdown = 156,
    FwInfo = 157,
    #[cfg(feature = "cmd-motor-estop")]
    MotorEstop = 159,
}

#[cfg(feature = "cmd-get-values-selective")]
/// A bitmask used with [`Command::GetValuesSelective`] to request specific
/// telemetry fields. This allows for efficient communication by requesting only
/// the data you need, reducing bandwidth and processing overhead. Each flag
/// corresponds to a field in the [`Values`] struct.
///
/// # Example
///
/// ```rust
/// use vesc::ValuesMask;
///
/// let mask = ValuesMask::RPM | ValuesMask::WATT_HOURS | ValuesMask::CONTROLLER_ID;
/// ```
#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ValuesMask(u32);

#[cfg(feature = "cmd-get-values-selective")]
bitflags! {
    impl ValuesMask: u32 {
        const TEMP_MOSFET           = 1 << 0;
        const TEMP_MOTOR            = 1 << 1;
        const AVG_CURRENT_MOTOR     = 1 << 2;
        const AVG_CURRENT_INPUT     = 1 << 3;
        const AVG_CURRENT_D         = 1 << 4;
        const AVG_CURRENT_Q         = 1 << 5;
        const DUTY_CYCLE            = 1 << 6;
        const RPM                   = 1 << 7;
        const VOLTAGE_IN            = 1 << 8;
        const AMP_HOURS             = 1 << 9;
        const AMP_HOURS_CHARGED     = 1 << 10;
        const WATT_HOURS            = 1 << 11;
        const WATT_HOURS_CHARGED    = 1 << 12;
        const TACHOMETER            = 1 << 13;
        const TACHOMETER_ABS        = 1 << 14;
        const FAULT_CODE            = 1 << 15;
        const PID_POS               = 1 << 16;
        const CONTROLLER_ID         = 1 << 17;
        const TEMP_MOSFET_ALL       = 1 << 18;
        const AVG_VOLTAGE_D         = 1 << 19;
        const AVG_VOLTAGE_Q         = 1 << 20;
        const STATUS                = 1 << 21;
    }
}

#[cfg(feature = "cmd-get-values-setup-selective")]
/// A bitmask used with [`Command::GetValuesSetupSelective`] to request setup
/// telemetry fields. This corresponds to `COMM_GET_VALUES_SETUP_SELECTIVE` in
/// firmware.
#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ValuesSetupMask(u32);

#[cfg(feature = "cmd-get-values-setup-selective")]
bitflags! {
    impl ValuesSetupMask: u32 {
        const TEMP_MOSFET             = 1 << 0;
        const TEMP_MOTOR              = 1 << 1;
        const AVG_CURRENT_MOTOR       = 1 << 2;
        const AVG_CURRENT_INPUT       = 1 << 3;
        const DUTY_CYCLE              = 1 << 4;
        const RPM                     = 1 << 5;
        const SPEED                   = 1 << 6;
        const VOLTAGE_IN              = 1 << 7;
        const BATTERY_LEVEL           = 1 << 8;
        const AMP_HOURS               = 1 << 9;
        const AMP_HOURS_CHARGED       = 1 << 10;
        const WATT_HOURS              = 1 << 11;
        const WATT_HOURS_CHARGED      = 1 << 12;
        const DISTANCE                = 1 << 13;
        const DISTANCE_ABS            = 1 << 14;
        const PID_POS                 = 1 << 15;
        const FAULT_CODE              = 1 << 16;
        const CONTROLLER_ID           = 1 << 17;
        const NUM_VESCS               = 1 << 18;
        const WATT_HOURS_BATTERY_LEFT = 1 << 19;
        const ODOMETER                = 1 << 20;
        const UPTIME_MS               = 1 << 21;
    }
}

#[cfg(feature = "cmd-get-stats")]
/// A bitmask used with [`Command::GetStats`] to request specific statistics
/// fields.
#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct StatsMask(u16);

#[cfg(feature = "cmd-get-stats")]
bitflags! {
    impl StatsMask: u16 {
        const SPEED_AVG = 1 << 0;
        const SPEED_MAX = 1 << 1;
        const POWER_AVG = 1 << 2;
        const POWER_MAX = 1 << 3;
        const CURRENT_AVG = 1 << 4;
        const CURRENT_MAX = 1 << 5;
        const TEMP_MOSFET_AVG = 1 << 6;
        const TEMP_MOSFET_MAX = 1 << 7;
        const TEMP_MOTOR_AVG = 1 << 8;
        const TEMP_MOTOR_MAX = 1 << 9;
        const COUNT_TIME = 1 << 10;
    }
}

/// Commands that can be sent to a VESC controller.
///
/// Each variant represents a different operation that can be performed on the
/// motor controller. Commands are encoded using the [`encode`] function and
/// sent over UART, USB, or other communication interfaces.
///
/// # Example
///
/// ```rust
/// # #[cfg(feature = "cmd-set-rpm")]
/// # {
/// use vesc::Command;
///
/// let command = Command::SetRpm(-1500);
/// # }
/// ```
#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Command<'a> {
    /// Requests firmware version information from the VESC.
    #[cfg(feature = "cmd-fw-version")]
    FwVersion,

    /// Requests the complete set of telemetry data from the VESC.
    #[cfg(feature = "cmd-get-values")]
    GetValues,

    /// Sets the motor duty cycle ratio. Valid range is typically -1.0 to 1.0.
    #[cfg(feature = "cmd-set-duty")]
    SetDuty(f32),

    /// Sets the motor current in amperes. Positive values drive forward;
    /// negative values drive reverse.
    #[cfg(feature = "cmd-set-current")]
    SetCurrent(f32),

    /// Set motor braking current in amperes, positive values should be used,
    /// even though VESC does `fasbf` on this value so it doesn't matter.
    #[cfg(feature = "cmd-set-current-brake")]
    SetCurrentBrake(f32),

    /// Sets the motor speed in revolutions per minute (RPM). Positive values
    /// drive forward; negative values drive reverse.
    #[cfg(feature = "cmd-set-rpm")]
    SetRpm(i32),

    /// Sets the motor position.
    #[cfg(feature = "cmd-set-pos")]
    SetPos(f32),

    /// Sets the handbrake current in amperes.
    #[cfg(feature = "cmd-set-handbrake")]
    SetHandbrake(f32),

    /// Sets the servo output position. Valid range is 0.0 to 1.0.
    #[cfg(feature = "cmd-set-servo-pos")]
    SetServoPos(f32),

    /// Reboots the VESC controller.
    #[cfg(feature = "cmd-reboot")]
    Reboot,

    /// Keeps the VESC connection alive and resets command timeout.
    #[cfg(feature = "cmd-alive")]
    Alive,

    /// Forwards a command to another VESC controller on the CAN bus. Takes the
    /// target controller ID and the command to forward.
    #[cfg(feature = "cmd-forward-can")]
    ForwardCan(
        u8,
        #[cfg_attr(feature = "defmt", defmt(Debug2Format))] &'a Command<'a>,
    ),

    /// Requests a subset of telemetry data specified by a [`ValuesMask`]
    /// bitmask. Using a mask reduces communication overhead and processing time
    /// compared to `GetValues`, making it more efficient when only selected
    /// data fields are needed.
    #[cfg(feature = "cmd-get-values-selective")]
    GetValuesSelective(ValuesMask),

    /// Requests setup telemetry fields specified by a [`ValuesSetupMask`]
    /// bitmask using the setup-selective packet format.
    #[cfg(feature = "cmd-get-values-setup-selective")]
    GetValuesSetupSelective(ValuesSetupMask),

    /// Sets motor current as a relative normalized value.
    #[cfg(feature = "cmd-set-current-rel")]
    SetCurrentRel(f32),

    /// Sets the odometer value.
    #[cfg(feature = "cmd-set-odometer")]
    SetOdometer(u32),

    /// Requests selective runtime statistics from the VESC.
    #[cfg(feature = "cmd-get-stats")]
    GetStats(StatsMask),

    /// Resets runtime statistics. Set `ack` to `true` to request an ack reply.
    #[cfg(feature = "cmd-reset-stats")]
    ResetStats(bool),

    /// Requests controller shutdown or restart.
    #[cfg(feature = "cmd-shutdown")]
    Shutdown(bool, bool),

    /// Requests firmware build information from the VESC.
    #[cfg(feature = "cmd-fw-info")]
    FwInfo,

    /// Triggers emergency stop and ignores input for the given time period.
    #[cfg(feature = "cmd-motor-estop")]
    MotorEstop(u16),

    // Keep the public lifetime when no command borrows another command.
    #[cfg(not(feature = "cmd-forward-can"))]
    #[doc(hidden)]
    __Lifetime(
        #[cfg_attr(feature = "defmt", defmt(Debug2Format))] core::convert::Infallible,
        core::marker::PhantomData<&'a ()>,
    ),
}

impl<'a> Command<'a> {
    #[allow(unused_variables, unreachable_code)]
    fn pack_into(&self, packer: &mut Packer) -> Result<(), EncodeError> {
        match self {
            #[cfg(feature = "cmd-fw-version")]
            Self::FwVersion => {
                packer.pack_u8(CommandId::FwVersion as u8)?;
            }
            #[cfg(feature = "cmd-get-values")]
            Self::GetValues => {
                packer.pack_u8(CommandId::GetValues as u8)?;
            }
            #[cfg(feature = "cmd-set-duty")]
            Self::SetDuty(duty) => {
                packer.pack_u8(CommandId::SetDuty as u8)?;
                packer.pack_f32(*duty, 100000.0)?;
            }
            #[cfg(feature = "cmd-set-current")]
            Self::SetCurrent(current) => {
                packer.pack_u8(CommandId::SetCurrent as u8)?;
                packer.pack_f32(*current, 1000.0)?;
            }
            #[cfg(feature = "cmd-set-current-brake")]
            Self::SetCurrentBrake(current) => {
                packer.pack_u8(CommandId::SetCurrentBrake as u8)?;
                packer.pack_f32(*current, 1000.0)?;
            }
            #[cfg(feature = "cmd-set-rpm")]
            Self::SetRpm(rpm) => {
                packer.pack_u8(CommandId::SetRpm as u8)?;
                packer.pack_i32(*rpm)?;
            }
            #[cfg(feature = "cmd-set-pos")]
            Self::SetPos(pos) => {
                packer.pack_u8(CommandId::SetPos as u8)?;
                packer.pack_f32(*pos, 1000000.0)?;
            }
            #[cfg(feature = "cmd-set-handbrake")]
            Self::SetHandbrake(current) => {
                packer.pack_u8(CommandId::SetHandbrake as u8)?;
                packer.pack_f32(*current, 1000.0)?;
            }
            #[cfg(feature = "cmd-set-servo-pos")]
            Self::SetServoPos(pos) => {
                packer.pack_u8(CommandId::SetServoPos as u8)?;
                packer.pack_f16(*pos, 1000.0)?;
            }
            #[cfg(feature = "cmd-reboot")]
            Self::Reboot => {
                packer.pack_u8(CommandId::Reboot as u8)?;
            }
            #[cfg(feature = "cmd-alive")]
            Self::Alive => {
                packer.pack_u8(CommandId::Alive as u8)?;
            }
            #[cfg(feature = "cmd-forward-can")]
            Self::ForwardCan(controller_id, command) => {
                packer.pack_u8(CommandId::ForwardCan as u8)?;
                packer.pack_u8(*controller_id)?;
                command.pack_into(packer)?;
            }
            #[cfg(feature = "cmd-get-values-selective")]
            Self::GetValuesSelective(mask) => {
                packer.pack_u8(CommandId::GetValuesSelective as u8)?;
                packer.pack_u32(mask.bits())?;
            }
            #[cfg(feature = "cmd-get-values-setup-selective")]
            Self::GetValuesSetupSelective(mask) => {
                packer.pack_u8(CommandId::GetValuesSetupSelective as u8)?;
                packer.pack_u32(mask.bits())?;
            }
            #[cfg(feature = "cmd-set-current-rel")]
            Self::SetCurrentRel(current_rel) => {
                packer.pack_u8(CommandId::SetCurrentRel as u8)?;
                packer.pack_f32(*current_rel, 100000.0)?;
            }
            #[cfg(feature = "cmd-set-odometer")]
            Self::SetOdometer(odometer) => {
                packer.pack_u8(CommandId::SetOdometer as u8)?;
                packer.pack_u32(*odometer)?;
            }
            #[cfg(feature = "cmd-get-stats")]
            Self::GetStats(mask) => {
                packer.pack_u8(CommandId::GetStats as u8)?;
                packer.pack_u16(mask.bits())?;
            }
            #[cfg(feature = "cmd-reset-stats")]
            Self::ResetStats(ack) => {
                packer.pack_u8(CommandId::ResetStats as u8)?;
                packer.pack_u8(*ack as u8)?;
            }
            #[cfg(feature = "cmd-shutdown")]
            Self::Shutdown(force, restart) => {
                packer.pack_u8(CommandId::Shutdown as u8)?;
                packer.pack_u8(*force as u8)?;
                packer.pack_u8(*restart as u8)?;
            }
            #[cfg(feature = "cmd-fw-info")]
            Self::FwInfo => {
                packer.pack_u8(CommandId::FwInfo as u8)?;
            }
            #[cfg(feature = "cmd-motor-estop")]
            Self::MotorEstop(ignore_time_ms) => {
                packer.pack_u8(CommandId::MotorEstop as u8)?;
                packer.pack_u16(*ignore_time_ms)?;
            }
            #[cfg(not(feature = "cmd-forward-can"))]
            Self::__Lifetime(never, _) => match *never {},
        }
        Ok(())
    }
}

#[cfg(any(
    feature = "cmd-get-values",
    feature = "cmd-get-values-selective",
    feature = "cmd-get-values-setup-selective"
))]
/// Indicates specific error conditions or hardware failures.
///
/// Fault codes are typically retrieved as part of the [`Values`] struct when
/// calling `Command::GetValues` or `Command::GetValuesSelective`.
/// Setup telemetry also reports a fault code.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum FaultCode {
    #[default]
    None = 0,
    OverVoltage,
    UnderVoltage,
    Drv,
    AbsOverCurrent,
    OverTempFet,
    OverTempMotor,
    GateDriverOverVoltage,
    GateDriverUnderVoltage,
    McuUnderVoltage,
    BootingFromWatchdogReset,
    EncoderSpi,
    EncoderSinCosBelowMinAmplitude,
    EncoderSinCosAboveMaxAmplitude,
    FlashCorruption,
    HighOffsetCurrentSensor1,
    HighOffsetCurrentSensor2,
    HighOffsetCurrentSensor3,
    UnbalancedCurrents,
    Brk,
    ResolverLot,
    ResolverDos,
    ResolverLos,
    FlashCorruptionAppCfg,
    FlashCorruptionMcCfg,
    EncoderNoMagnet,
    EncoderMagnetTooStrong,
    PhaseFilter,
    EncoderFault,
    LvOutputFault,
    Unknown = 255,
}

#[cfg(any(
    feature = "cmd-get-values",
    feature = "cmd-get-values-selective",
    feature = "cmd-get-values-setup-selective"
))]
impl FaultCode {
    pub fn as_str(&self) -> &'static str {
        use FaultCode::*;

        match self {
            None => "FAULT_CODE_NONE",
            OverVoltage => "FAULT_CODE_OVER_VOLTAGE",
            UnderVoltage => "FAULT_CODE_UNDER_VOLTAGE",
            Drv => "FAULT_CODE_DRV",
            AbsOverCurrent => "FAULT_CODE_ABS_OVER_CURRENT",
            OverTempFet => "FAULT_CODE_OVER_TEMP_FET",
            OverTempMotor => "FAULT_CODE_OVER_TEMP_MOTOR",
            GateDriverOverVoltage => "FAULT_CODE_GATE_DRIVER_OVER_VOLTAGE",
            GateDriverUnderVoltage => "FAULT_CODE_GATE_DRIVER_UNDER_VOLTAGE",
            McuUnderVoltage => "FAULT_CODE_MCU_UNDER_VOLTAGE",
            BootingFromWatchdogReset => "FAULT_CODE_BOOTING_FROM_WATCHDOG_RESET",
            EncoderSpi => "FAULT_CODE_ENCODER_SPI",
            EncoderSinCosBelowMinAmplitude => "FAULT_CODE_ENCODER_SINCOS_BELOW_MIN_AMPLITUDE",
            EncoderSinCosAboveMaxAmplitude => "FAULT_CODE_ENCODER_SINCOS_ABOVE_MAX_AMPLITUDE",
            FlashCorruption => "FAULT_CODE_FLASH_CORRUPTION",
            HighOffsetCurrentSensor1 => "FAULT_CODE_HIGH_OFFSET_CURRENT_SENSOR_1",
            HighOffsetCurrentSensor2 => "FAULT_CODE_HIGH_OFFSET_CURRENT_SENSOR_2",
            HighOffsetCurrentSensor3 => "FAULT_CODE_HIGH_OFFSET_CURRENT_SENSOR_3",
            UnbalancedCurrents => "FAULT_CODE_UNBALANCED_CURRENTS",
            Brk => "FAULT_CODE_BRK",
            ResolverLot => "FAULT_CODE_RESOLVER_LOT",
            ResolverDos => "FAULT_CODE_RESOLVER_DOS",
            ResolverLos => "FAULT_CODE_RESOLVER_LOS",
            FlashCorruptionAppCfg => "FAULT_CODE_FLASH_CORRUPTION_APP_CFG",
            FlashCorruptionMcCfg => "FAULT_CODE_FLASH_CORRUPTION_MC_CFG",
            EncoderNoMagnet => "FAULT_CODE_ENCODER_NO_MAGNET",
            EncoderMagnetTooStrong => "FAULT_CODE_ENCODER_MAGNET_TOO_STRONG",
            PhaseFilter => "FAULT_CODE_PHASE_FILTER",
            EncoderFault => "FAULT_CODE_ENCODER_FAULT",
            LvOutputFault => "FAULT_CODE_LV_OUTPUT_FAULT",
            Unknown => "UNKNOWN",
        }
    }
}

#[cfg(any(
    feature = "cmd-get-values",
    feature = "cmd-get-values-selective",
    feature = "cmd-get-values-setup-selective"
))]
impl From<u8> for FaultCode {
    fn from(value: u8) -> Self {
        use FaultCode::*;

        match value {
            v if v == None as u8 => None,
            v if v == OverVoltage as u8 => OverVoltage,
            v if v == UnderVoltage as u8 => UnderVoltage,
            v if v == Drv as u8 => Drv,
            v if v == AbsOverCurrent as u8 => AbsOverCurrent,
            v if v == OverTempFet as u8 => OverTempFet,
            v if v == OverTempMotor as u8 => OverTempMotor,
            v if v == GateDriverOverVoltage as u8 => GateDriverOverVoltage,
            v if v == GateDriverUnderVoltage as u8 => GateDriverUnderVoltage,
            v if v == McuUnderVoltage as u8 => McuUnderVoltage,
            v if v == BootingFromWatchdogReset as u8 => BootingFromWatchdogReset,
            v if v == EncoderSpi as u8 => EncoderSpi,
            v if v == EncoderSinCosBelowMinAmplitude as u8 => EncoderSinCosBelowMinAmplitude,
            v if v == EncoderSinCosAboveMaxAmplitude as u8 => EncoderSinCosAboveMaxAmplitude,
            v if v == FlashCorruption as u8 => FlashCorruption,
            v if v == HighOffsetCurrentSensor1 as u8 => HighOffsetCurrentSensor1,
            v if v == HighOffsetCurrentSensor2 as u8 => HighOffsetCurrentSensor2,
            v if v == HighOffsetCurrentSensor3 as u8 => HighOffsetCurrentSensor3,
            v if v == UnbalancedCurrents as u8 => UnbalancedCurrents,
            v if v == Brk as u8 => Brk,
            v if v == ResolverLot as u8 => ResolverLot,
            v if v == ResolverDos as u8 => ResolverDos,
            v if v == ResolverLos as u8 => ResolverLos,
            v if v == FlashCorruptionAppCfg as u8 => FlashCorruptionAppCfg,
            v if v == FlashCorruptionMcCfg as u8 => FlashCorruptionMcCfg,
            v if v == EncoderNoMagnet as u8 => EncoderNoMagnet,
            v if v == EncoderMagnetTooStrong as u8 => EncoderMagnetTooStrong,
            v if v == PhaseFilter as u8 => PhaseFilter,
            v if v == EncoderFault as u8 => EncoderFault,
            v if v == LvOutputFault as u8 => LvOutputFault,
            _ => Unknown,
        }
    }
}

#[cfg(feature = "cmd-fw-version")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum HwType {
    Vesc = 0,
    VescBms = 1,
    CustomModule = 2,
    Unknown = 255,
}

#[cfg(feature = "cmd-fw-version")]
impl From<u8> for HwType {
    fn from(value: u8) -> Self {
        match value {
            v if v == HwType::Vesc as u8 => HwType::Vesc,
            v if v == HwType::VescBms as u8 => HwType::VescBms,
            v if v == HwType::CustomModule as u8 => HwType::CustomModule,
            _ => HwType::Unknown,
        }
    }
}

#[cfg(feature = "cmd-fw-version")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum QmlHw {
    None = 0,
    Embedded = 1,
    Fullscreen = 2,
    Unknown = 255,
}

#[cfg(feature = "cmd-fw-version")]
impl From<u8> for QmlHw {
    fn from(value: u8) -> Self {
        match value {
            v if v == QmlHw::None as u8 => QmlHw::None,
            v if v == QmlHw::Embedded as u8 => QmlHw::Embedded,
            v if v == QmlHw::Fullscreen as u8 => QmlHw::Fullscreen,
            _ => QmlHw::Unknown,
        }
    }
}

#[cfg(feature = "cmd-fw-version")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct QmlAppFlags(u8);

#[cfg(feature = "cmd-fw-version")]
bitflags! {
    impl QmlAppFlags: u8 {
        const EMBEDDED = 1 << 0;
        const FULLSCREEN = 1 << 1;
        const _ = !0;
    }
}

#[cfg(feature = "cmd-fw-version")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct NrfFlags(u8);

#[cfg(feature = "cmd-fw-version")]
bitflags! {
    impl NrfFlags: u8 {
        const _ = !0;
    }
}

#[cfg(feature = "cmd-fw-version")]
/// Firmware version data returned by the motor controller.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FwVersion {
    pub major: u8,
    pub minor: u8,
    pub hw_name: [u8; FW_VERSION_NAME_MAX_LEN],
    pub uuid: [u8; 12],
    pub pairing_done: bool,
    pub test_version_number: u8,
    pub hw_type: HwType,
    pub custom_config_num: u8,
    pub has_phase_filters: bool,
    pub qml_hw: QmlHw,
    pub qml_app: QmlAppFlags,
    pub nrf_flags: NrfFlags,
    pub fw_name: [u8; FW_VERSION_NAME_MAX_LEN],
    pub hw_crc: u32,
}

#[cfg(feature = "cmd-fw-version")]
impl FwVersion {
    pub fn hw_name(&self) -> Option<&str> {
        let cstr = CStr::from_bytes_until_nul(&self.hw_name).ok()?;
        cstr.to_str().ok()
    }

    pub fn fw_name(&self) -> Option<&str> {
        let cstr = CStr::from_bytes_until_nul(&self.fw_name).ok()?;
        cstr.to_str().ok()
    }
}

#[cfg(feature = "cmd-fw-info")]
/// Firmware build information returned by the motor controller.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FwInfo {
    pub major: u8,
    pub minor: u8,
    pub test_version_number: u8,
    pub commit_hash: [u8; FW_INFO_COMMIT_HASH_MAX_LEN],
    pub user_commit_hash: [u8; FW_INFO_COMMIT_HASH_MAX_LEN],
}

#[cfg(feature = "cmd-fw-info")]
impl FwInfo {
    pub fn commit_hash(&self) -> Option<&str> {
        let cstr = CStr::from_bytes_until_nul(&self.commit_hash).ok()?;
        cstr.to_str().ok()
    }

    pub fn user_commit_hash(&self) -> Option<&str> {
        let cstr = CStr::from_bytes_until_nul(&self.user_commit_hash).ok()?;
        cstr.to_str().ok()
    }
}

#[cfg(any(feature = "cmd-get-values", feature = "cmd-get-values-selective"))]
/// Telemetry data returned by the motor controller.
///
/// Contains temperatures, currents, voltages, rpm, and so on. Returned by
/// `Command::GetValues` or `Command::GetValuesSelective`.
///
/// With `Command::GetValuesSelective`, only the fields specified by the
/// `ValuesMask` are populated; all others remain at their default.
#[derive(Debug, Copy, Clone, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Values {
    pub temp_mosfet: f32,
    pub temp_motor: f32,
    pub avg_current_motor: f32,
    pub avg_current_input: f32,
    pub avg_current_d: f32,
    pub avg_current_q: f32,
    pub duty_cycle: f32,
    pub rpm: f32,
    pub voltage_in: f32,
    pub amp_hours: f32,
    pub amp_hours_charged: f32,
    pub watt_hours: f32,
    pub watt_hours_charged: f32,
    pub tachometer: i32,
    pub tachometer_abs: i32,
    pub fault_code: FaultCode,
    pub pid_pos: f32,
    pub controller_id: u8,
    pub temp_mosfet1: f32,
    pub temp_mosfet2: f32,
    pub temp_mosfet3: f32,
    pub avg_voltage_d: f32,
    pub avg_voltage_q: f32,
    pub status: u8,
}

#[cfg(feature = "cmd-get-values-setup-selective")]
/// Setup telemetry data returned by the motor controller in response to
/// [`Command::GetValuesSetupSelective`].
#[derive(Debug, Copy, Clone, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SetupValues {
    pub temp_mosfet: f32,
    pub temp_motor: f32,
    pub avg_current_motor: f32,
    pub avg_current_input: f32,
    pub duty_cycle: f32,
    pub rpm: f32,
    pub speed: f32,
    pub voltage_in: f32,
    pub battery_level: f32,
    pub amp_hours: f32,
    pub amp_hours_charged: f32,
    pub watt_hours: f32,
    pub watt_hours_charged: f32,
    pub distance: f32,
    pub distance_abs: f32,
    pub pid_pos: f32,
    pub fault_code: FaultCode,
    pub controller_id: u8,
    pub num_vescs: u8,
    pub watt_hours_battery_left: f32,
    pub odometer: u32,
    pub uptime_ms: u32,
}

#[cfg(feature = "cmd-get-stats")]
/// Runtime statistics returned by the motor controller.
#[derive(Debug, Copy, Clone, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Stats {
    pub speed_avg: f32,
    pub speed_max: f32,
    pub power_avg: f32,
    pub power_max: f32,
    pub current_avg: f32,
    pub current_max: f32,
    pub temp_mosfet_avg: f32,
    pub temp_mosfet_max: f32,
    pub temp_motor_avg: f32,
    pub temp_motor_max: f32,
    pub count_time: f32,
}

/// Reply messages received from the VESC in response to commands.
///
/// These represent the various types of responses that can be received from the
/// controller after sending commands.
#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CommandReply {
    /// Firmware version in response to [`Command::FwVersion`].
    #[cfg(feature = "cmd-fw-version")]
    FwVersion(FwVersion),

    /// Complete telemetry data in response to [`Command::GetValues`]. Contains
    /// all available sensor readings and status information.
    #[cfg(feature = "cmd-get-values")]
    GetValues(Values),

    /// Selective telemetry data in response to [`Command::GetValuesSelective`].
    /// Contains only the data fields that were requested via the
    /// [`ValuesMask`]. Non-requested fields will have default values.
    #[cfg(feature = "cmd-get-values-selective")]
    GetValuesSelective(Values),

    /// Setup-selective telemetry data in response to
    /// [`Command::GetValuesSetupSelective`].
    #[cfg(feature = "cmd-get-values-setup-selective")]
    GetValuesSetupSelective(SetupValues),

    /// Selective statistics data in response to [`Command::GetStats`].
    #[cfg(feature = "cmd-get-stats")]
    GetStats(Stats),

    /// Acknowledgement in response to [`Command::ResetStats`] with `ack=true`.
    #[cfg(feature = "cmd-reset-stats")]
    ResetStats,

    /// Firmware build information in response to [`Command::FwInfo`].
    #[cfg(feature = "cmd-fw-info")]
    FwInfo(FwInfo),
}

impl CommandReply {
    fn unpack_from(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        match unpacker.unpack_u8()? {
            #[cfg(feature = "cmd-fw-version")]
            id if id == CommandId::FwVersion as u8 => Self::unpack_fw_version(unpacker),
            #[cfg(feature = "cmd-get-values")]
            id if id == CommandId::GetValues as u8 => Self::unpack_get_values(unpacker),
            #[cfg(feature = "cmd-get-values-selective")]
            id if id == CommandId::GetValuesSelective as u8 => {
                Self::unpack_get_values_selective(unpacker)
            }
            #[cfg(feature = "cmd-get-values-setup-selective")]
            id if id == CommandId::GetValuesSetupSelective as u8 => {
                Self::unpack_get_values_setup_selective(unpacker)
            }
            #[cfg(feature = "cmd-get-stats")]
            id if id == CommandId::GetStats as u8 => Self::unpack_get_stats(unpacker),
            #[cfg(feature = "cmd-reset-stats")]
            id if id == CommandId::ResetStats as u8 => Ok(Self::unpack_reset_stats()),
            #[cfg(feature = "cmd-fw-info")]
            id if id == CommandId::FwInfo as u8 => Self::unpack_fw_info(unpacker),
            id => Err(DecodeError::UnknownPacket { id }),
        }
    }

    #[cfg(feature = "cmd-fw-version")]
    fn unpack_fw_version(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        let fw_version = FwVersion {
            major: unpacker.unpack_u8()?,
            minor: unpacker.unpack_u8()?,
            hw_name: unpacker.unpack_c_string::<FW_VERSION_NAME_MAX_LEN>()?,
            uuid: unpacker.unpack_uuid()?,
            pairing_done: unpacker.unpack_u8()? != 0,
            test_version_number: unpacker.unpack_u8()?,
            hw_type: unpacker.unpack_u8()?.into(),
            custom_config_num: unpacker.unpack_u8()?,
            has_phase_filters: unpacker.unpack_u8()? != 0,
            qml_hw: unpacker.unpack_u8()?.into(),
            qml_app: QmlAppFlags::from_bits_retain(unpacker.unpack_u8()?),
            nrf_flags: NrfFlags::from_bits_retain(unpacker.unpack_u8()?),
            fw_name: unpacker.unpack_c_string::<FW_VERSION_NAME_MAX_LEN>()?,
            hw_crc: unpacker.unpack_u32()?,
        };
        Ok(CommandReply::FwVersion(fw_version))
    }

    #[cfg(feature = "cmd-get-values")]
    fn unpack_get_values(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        let values = Values {
            temp_mosfet: unpacker.unpack_f16(10.0)?,
            temp_motor: unpacker.unpack_f16(10.0)?,
            avg_current_motor: unpacker.unpack_f32(100.0)?,
            avg_current_input: unpacker.unpack_f32(100.0)?,
            avg_current_d: unpacker.unpack_f32(100.0)?,
            avg_current_q: unpacker.unpack_f32(100.0)?,
            duty_cycle: unpacker.unpack_f16(1000.0)?,
            rpm: unpacker.unpack_f32(1.0)?,
            voltage_in: unpacker.unpack_f16(10.0)?,
            amp_hours: unpacker.unpack_f32(10000.0)?,
            amp_hours_charged: unpacker.unpack_f32(10000.0)?,
            watt_hours: unpacker.unpack_f32(10000.0)?,
            watt_hours_charged: unpacker.unpack_f32(10000.0)?,
            tachometer: unpacker.unpack_i32()?,
            tachometer_abs: unpacker.unpack_i32()?,
            fault_code: unpacker.unpack_u8()?.into(),
            pid_pos: unpacker.unpack_f32(1000000.0)?,
            controller_id: unpacker.unpack_u8()?,
            temp_mosfet1: unpacker.unpack_f16(10.0)?,
            temp_mosfet2: unpacker.unpack_f16(10.0)?,
            temp_mosfet3: unpacker.unpack_f16(10.0)?,
            avg_voltage_d: unpacker.unpack_f32(1000.0)?,
            avg_voltage_q: unpacker.unpack_f32(1000.0)?,
            status: unpacker.unpack_u8()?,
        };
        Ok(CommandReply::GetValues(values))
    }

    #[cfg(feature = "cmd-get-values-selective")]
    fn unpack_get_values_selective(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        let mut values = Values::default();
        let mask = ValuesMask::from_bits_retain(unpacker.unpack_u32()?);

        if mask.contains(ValuesMask::TEMP_MOSFET) {
            values.temp_mosfet = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesMask::TEMP_MOTOR) {
            values.temp_motor = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_MOTOR) {
            values.avg_current_motor = unpacker.unpack_f32(100.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_INPUT) {
            values.avg_current_input = unpacker.unpack_f32(100.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_D) {
            values.avg_current_d = unpacker.unpack_f32(100.0)?;
        }
        if mask.contains(ValuesMask::AVG_CURRENT_Q) {
            values.avg_current_q = unpacker.unpack_f32(100.0)?;
        }
        if mask.contains(ValuesMask::DUTY_CYCLE) {
            values.duty_cycle = unpacker.unpack_f16(1000.0)?;
        }
        if mask.contains(ValuesMask::RPM) {
            values.rpm = unpacker.unpack_f32(1.0)?;
        }
        if mask.contains(ValuesMask::VOLTAGE_IN) {
            values.voltage_in = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesMask::AMP_HOURS) {
            values.amp_hours = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::AMP_HOURS_CHARGED) {
            values.amp_hours_charged = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::WATT_HOURS) {
            values.watt_hours = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::WATT_HOURS_CHARGED) {
            values.watt_hours_charged = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesMask::TACHOMETER) {
            values.tachometer = unpacker.unpack_i32()?;
        }
        if mask.contains(ValuesMask::TACHOMETER_ABS) {
            values.tachometer_abs = unpacker.unpack_i32()?;
        }
        if mask.contains(ValuesMask::FAULT_CODE) {
            values.fault_code = unpacker.unpack_u8()?.into();
        }
        if mask.contains(ValuesMask::PID_POS) {
            values.pid_pos = unpacker.unpack_f32(1000000.0)?;
        }
        if mask.contains(ValuesMask::CONTROLLER_ID) {
            values.controller_id = unpacker.unpack_u8()?;
        }
        if mask.contains(ValuesMask::TEMP_MOSFET_ALL) {
            values.temp_mosfet1 = unpacker.unpack_f16(10.0)?;
            values.temp_mosfet2 = unpacker.unpack_f16(10.0)?;
            values.temp_mosfet3 = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesMask::AVG_VOLTAGE_D) {
            values.avg_voltage_d = unpacker.unpack_f32(1000.0)?;
        }
        if mask.contains(ValuesMask::AVG_VOLTAGE_Q) {
            values.avg_voltage_q = unpacker.unpack_f32(1000.0)?;
        }
        if mask.contains(ValuesMask::STATUS) {
            values.status = unpacker.unpack_u8()?;
        }
        Ok(CommandReply::GetValuesSelective(values))
    }

    #[cfg(feature = "cmd-get-values-setup-selective")]
    fn unpack_get_values_setup_selective(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        let mut values = SetupValues::default();
        let mask = ValuesSetupMask::from_bits_retain(unpacker.unpack_u32()?);

        if mask.contains(ValuesSetupMask::TEMP_MOSFET) {
            values.temp_mosfet = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesSetupMask::TEMP_MOTOR) {
            values.temp_motor = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesSetupMask::AVG_CURRENT_MOTOR) {
            values.avg_current_motor = unpacker.unpack_f32(100.0)?;
        }
        if mask.contains(ValuesSetupMask::AVG_CURRENT_INPUT) {
            values.avg_current_input = unpacker.unpack_f32(100.0)?;
        }
        if mask.contains(ValuesSetupMask::DUTY_CYCLE) {
            values.duty_cycle = unpacker.unpack_f16(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::RPM) {
            values.rpm = unpacker.unpack_f32(1.0)?;
        }
        if mask.contains(ValuesSetupMask::SPEED) {
            values.speed = unpacker.unpack_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::VOLTAGE_IN) {
            values.voltage_in = unpacker.unpack_f16(10.0)?;
        }
        if mask.contains(ValuesSetupMask::BATTERY_LEVEL) {
            values.battery_level = unpacker.unpack_f16(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::AMP_HOURS) {
            values.amp_hours = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::AMP_HOURS_CHARGED) {
            values.amp_hours_charged = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::WATT_HOURS) {
            values.watt_hours = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::WATT_HOURS_CHARGED) {
            values.watt_hours_charged = unpacker.unpack_f32(10000.0)?;
        }
        if mask.contains(ValuesSetupMask::DISTANCE) {
            values.distance = unpacker.unpack_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::DISTANCE_ABS) {
            values.distance_abs = unpacker.unpack_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::PID_POS) {
            values.pid_pos = unpacker.unpack_f32(1000000.0)?;
        }
        if mask.contains(ValuesSetupMask::FAULT_CODE) {
            values.fault_code = unpacker.unpack_u8()?.into();
        }
        if mask.contains(ValuesSetupMask::CONTROLLER_ID) {
            values.controller_id = unpacker.unpack_u8()?;
        }
        if mask.contains(ValuesSetupMask::NUM_VESCS) {
            values.num_vescs = unpacker.unpack_u8()?;
        }
        if mask.contains(ValuesSetupMask::WATT_HOURS_BATTERY_LEFT) {
            values.watt_hours_battery_left = unpacker.unpack_f32(1000.0)?;
        }
        if mask.contains(ValuesSetupMask::ODOMETER) {
            values.odometer = unpacker.unpack_u32()?;
        }
        if mask.contains(ValuesSetupMask::UPTIME_MS) {
            values.uptime_ms = unpacker.unpack_u32()?;
        }

        Ok(CommandReply::GetValuesSetupSelective(values))
    }

    #[cfg(feature = "cmd-get-stats")]
    fn unpack_get_stats(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        let mut stats = Stats::default();
        let mask = unpacker.unpack_u32()?;

        if mask & (StatsMask::SPEED_AVG.bits() as u32) != 0 {
            stats.speed_avg = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::SPEED_MAX.bits() as u32) != 0 {
            stats.speed_max = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::POWER_AVG.bits() as u32) != 0 {
            stats.power_avg = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::POWER_MAX.bits() as u32) != 0 {
            stats.power_max = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::CURRENT_AVG.bits() as u32) != 0 {
            stats.current_avg = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::CURRENT_MAX.bits() as u32) != 0 {
            stats.current_max = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOSFET_AVG.bits() as u32) != 0 {
            stats.temp_mosfet_avg = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOSFET_MAX.bits() as u32) != 0 {
            stats.temp_mosfet_max = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOTOR_AVG.bits() as u32) != 0 {
            stats.temp_motor_avg = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::TEMP_MOTOR_MAX.bits() as u32) != 0 {
            stats.temp_motor_max = unpacker.unpack_f32_auto()?;
        }
        if mask & (StatsMask::COUNT_TIME.bits() as u32) != 0 {
            stats.count_time = unpacker.unpack_f32_auto()?;
        }
        Ok(CommandReply::GetStats(stats))
    }

    #[cfg(feature = "cmd-reset-stats")]
    fn unpack_reset_stats() -> Self {
        CommandReply::ResetStats
    }

    #[cfg(feature = "cmd-fw-info")]
    fn unpack_fw_info(unpacker: &mut Unpacker) -> Result<Self, DecodeError> {
        let fw_info = FwInfo {
            major: unpacker.unpack_u8()?,
            minor: unpacker.unpack_u8()?,
            test_version_number: unpacker.unpack_u8()?,
            commit_hash: unpacker.unpack_c_string::<FW_INFO_COMMIT_HASH_MAX_LEN>()?,
            user_commit_hash: unpacker.unpack_c_string::<FW_INFO_COMMIT_HASH_MAX_LEN>()?,
        };
        Ok(CommandReply::FwInfo(fw_info))
    }
}

/// Encodes a [`Command`] into a byte buffer.
///
/// Writes the encoded frame to `buf`. Returns the number of bytes written on
/// success, or an error if encoding fails.
///
/// # Example
///
///  ```no_run
/// # #[cfg(feature = "cmd-set-rpm")]
/// # {
///  use vesc::Command;
///
///  let mut buf = [0u8; 64];
///  match vesc::encode(Command::SetRpm(1500), &mut buf) {
///     Ok(len) => println!("encoded: {:?}", &buf[..len]),
///     _ => (),
///  }
/// # }
/// ```
pub fn encode(command: Command, buf: &mut [u8]) -> Result<usize, EncodeError> {
    let mut packer = Packer::new(buf);
    packer.pack_u8(FRAME_START_SHORT)?;
    packer.pack_u8(0)?;
    command.pack_into(&mut packer)?;
    let payload_len = packer.pos - 2;
    packer.buf[1] = payload_len as u8;
    packer.pack_u16(CRC16.checksum(&packer.buf[2..2 + payload_len]))?;
    packer.pack_u8(FRAME_END)?;
    Ok(packer.pos)
}

/// A disabled reply can contain bytes that look like a frame header. Only
/// skip the entire frame once its length, checksum and end marker agree.
pub(crate) fn disabled_frame_len(buf: &[u8], id: u8) -> Result<usize, DecodeError> {
    // An arbitrary unknown ID may be junk. Its length cannot be trusted.
    if ![
        CommandId::FwVersion,
        CommandId::GetValues,
        CommandId::GetValuesSelective,
        CommandId::GetValuesSetupSelective,
        CommandId::GetStats,
        CommandId::ResetStats,
        CommandId::FwInfo,
    ]
    .iter()
    .any(|reply| *reply as u8 == id)
    {
        return Err(DecodeError::UnknownPacket { id });
    }

    let mut unpacker = Unpacker::new(buf);
    unpacker.unpack_u8()?;
    let payload_len = unpacker.unpack_u8()? as usize;
    unpacker.consume(payload_len)?;
    validate_footer(&mut unpacker)?;
    Ok(unpacker.pos)
}

fn validate_footer(unpacker: &mut Unpacker) -> Result<(), DecodeError> {
    let payload = &unpacker.buf[2..unpacker.pos];
    let checksum_expected = unpacker.unpack_u16()?;
    if unpacker.unpack_u8()? != FRAME_END {
        return Err(DecodeError::InvalidFrame);
    }
    let checksum_actual = CRC16.checksum(payload);
    if checksum_actual != checksum_expected {
        return Err(DecodeError::ChecksumMismatch {
            expected: checksum_expected,
            actual: checksum_actual,
        });
    }
    Ok(())
}

/// Decodes a [`CommandReply`] from a byte buffer.
///
/// Returns the consumed number of bytes and decoded reply on success, or an
/// error if the frame is invalid.
///
/// # Example
///
/// ```no_run
/// # #[cfg(feature = "cmd-get-values-selective")]
/// # {
/// use vesc::CommandReply;
///
/// match vesc::decode(&[2, 7, 50, 0, 0, 1, 128, 0, 0, 4, 210, 1, 176, 254, 22, 3]) {
///     Ok((_, CommandReply::GetValuesSelective(values))) => {
///         let rpm = values.rpm;
///         let voltage_in = values.voltage_in;
///     }
///     _ => (),
/// }
/// # }
/// ```
pub fn decode(buf: &[u8]) -> Result<(usize, CommandReply), DecodeError> {
    let mut unpacker = Unpacker::new(buf);

    let frame_start = unpacker.unpack_u8()?;
    if frame_start != FRAME_START_SHORT {
        return Err(DecodeError::InvalidFrame);
    }
    let payload_len = unpacker.unpack_u8()? as usize;
    let reply = CommandReply::unpack_from(&mut unpacker)?;

    // Knowing the payload length upfront isn't strictly necessary here, but it
    // provides an extra validation step: we can confirm that the frame is
    // well-formed and report an error if the declared length doesn't match the
    // actual payload length.
    if payload_len != unpacker.pos - (frame_start as usize) {
        return Err(DecodeError::InvalidFrame);
    }
    validate_footer(&mut unpacker)?;
    Ok((unpacker.pos, reply))
}
