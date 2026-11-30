//! Owned motor configuration replies.

use crate::{DecodeError, packer::Unpacker};

/// Complete motor settings in firmware serialization order.
///
/// Absent settings are `None`. Enum and bitfield values retain raw wire codes.
/// Values are configured settings, not live measurements.
#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct MotorConfig {
    /// PWM Mode. Raw enum code from the matching VESC Tool schema.
    pub pwm_mode: u8,
    /// Commutation Mode. Raw enum code from the matching VESC Tool schema.
    pub comm_mode: u8,
    /// Motor Type. Raw enum code from the matching VESC Tool schema.
    pub motor_type: u8,
    /// Sensor Mode. Raw enum code from the matching VESC Tool schema.
    pub sensor_mode: u8,
    /// Motor Current Max. Unit: `A`.
    pub l_current_max: f32,
    /// Motor Current Max Brake. Unit: `A`.
    pub l_current_min: f32,
    /// Battery Current Max. Unit: `A`.
    pub l_in_current_max: f32,
    /// Battery Current Max Regen. Unit: `A`.
    pub l_in_current_min: f32,
    /// Input Current Limit Map Start. Fraction of one.
    pub l_in_current_map_start: f32,
    /// Input Current Map Filter.
    pub l_in_current_map_filter: f32,
    /// Absolute Maximum Current. Unit: `A`.
    pub l_abs_current_max: f32,
    /// Max ERPM Reverse.
    pub l_min_erpm: f32,
    /// Max ERPM.
    pub l_max_erpm: f32,
    /// ERPM ABS Overspeed.
    pub l_erpm_abs_overspeed: Option<f32>,
    /// ERPM Limit Start. Fraction of one.
    pub l_erpm_start: f32,
    /// Max ERPM Full Brake.
    pub l_max_erpm_fbrake: f32,
    /// Max ERPM Full Brake Current Control.
    pub l_max_erpm_fbrake_cc: f32,
    /// Minimum Input Voltage. Unit: `V`.
    pub l_min_vin: f32,
    /// Maximum Input Voltage. Unit: `V`.
    pub l_max_vin: f32,
    /// Battery Voltage Cutoff Start. Unit: `V`.
    pub l_battery_cut_start: f32,
    /// Battery Voltage Cutoff End. Unit: `V`.
    pub l_battery_cut_end: f32,
    /// Battery Voltage Regen Cutoff Start. Unit: `V`.
    pub l_battery_regen_cut_start: f32,
    /// Battery Voltage Regen Cutoff End. Unit: `V`.
    pub l_battery_regen_cut_end: f32,
    /// Slow ABS Current Limit.
    pub l_slow_abs_current: bool,
    /// MOSFET Temp Cutoff Start. Unit: `°C`.
    pub l_temp_fet_start: i8,
    /// MOSFET Temp Cutoff End. Unit: `°C`.
    pub l_temp_fet_end: i8,
    /// Motor Temp Cutoff Start. Unit: `°C`.
    pub l_temp_motor_start: i8,
    /// Motor Temp Cutoff End. Unit: `°C`.
    pub l_temp_motor_end: i8,
    /// Acceleration Temperature Decrease. Fraction of one.
    pub l_temp_accel_dec: f32,
    /// Minimum Duty Cycle. Fraction of one.
    pub l_min_duty: f32,
    /// Maximum Duty Cycle. Fraction of one.
    pub l_max_duty: f32,
    /// Maximum Wattage. Unit: `W`.
    pub l_watt_max: f32,
    /// Maximum Braking Wattage. Unit: `W`.
    pub l_watt_min: f32,
    /// Motor Current Max Scale. Fraction of one.
    pub l_current_max_scale: f32,
    /// Motor Current Min Scale. Fraction of one.
    pub l_current_min_scale: f32,
    /// Battery Current Max Scale. Fraction of one.
    pub l_in_current_max_scale: Option<f32>,
    /// Battery Current Min Scale. Fraction of one.
    pub l_in_current_min_scale: Option<f32>,
    /// Duty Cycle Current Limit Start. Fraction of one.
    pub l_duty_start: f32,
    /// Additional Faults.
    pub l_additional_faults: Option<u8>,
    /// Minimum ERPM.
    pub sl_min_erpm: f32,
    /// Minimum ERPM Integrator.
    pub sl_min_erpm_cycle_int_limit: f32,
    /// Max Brake Current at Direction Change. Unit: `A`.
    pub sl_max_fullbreak_current_dir_change: f32,
    /// Cycle Integrator Limit.
    pub sl_cycle_int_limit: f32,
    /// Phase Advance at BR ERPM.
    pub sl_phase_advance_at_br: f32,
    /// BR ERPM.
    pub sl_cycle_int_rpm_br: f32,
    /// BEMF Coupling.
    pub sl_bemf_coupling_k: f32,
    /// Hall Table.
    pub hall_table: [u8; 8],
    /// Sensorless ERPM Hybrid.
    pub hall_sl_erpm: f32,
    /// Current KP.
    pub foc_current_kp: f32,
    /// Current KI.
    pub foc_current_ki: f32,
    /// Zero Vector Frequency. VESC Tool displays the value × 0.001 in `kHz`.
    pub foc_f_zv: f32,
    /// Dead Time Compensation. Unit: `µS`.
    pub foc_dt_us: f32,
    /// Encoder Inverted.
    pub foc_encoder_inverted: bool,
    /// Encoder Offset.
    pub foc_encoder_offset: f32,
    /// Encoder Ratio.
    pub foc_encoder_ratio: f32,
    /// Sensor Mode. Raw enum code from the matching VESC Tool schema.
    pub foc_sensor_mode: u8,
    /// Speed Tracker Kp.
    pub foc_pll_kp: f32,
    /// Speed Tracker Ki.
    pub foc_pll_ki: f32,
    /// Motor Inductance (L). VESC Tool displays the value × 1000000.0 in `µH`.
    pub foc_motor_l: f32,
    /// Motor Inductance Difference (Lq - Ld). VESC Tool displays the value × 1000000.0 in `µH`.
    pub foc_motor_ld_lq_diff: f32,
    /// Motor Resistance (R). VESC Tool displays the value × 1000.0 in `mΩ`.
    pub foc_motor_r: f32,
    /// Motor Flux Linkage (λ). VESC Tool displays the value × 1000.0 in `mWb`.
    pub foc_motor_flux_linkage: f32,
    /// Observer Gain (x1M).
    pub foc_observer_gain: f32,
    /// Observer Gain At Minimum Duty. Fraction of one.
    pub foc_observer_gain_slow: f32,
    /// Observer Offset.
    pub foc_observer_offset: f32,
    /// Duty Downramp Kp.
    pub foc_duty_dowmramp_kp: f32,
    /// Duty Downramp Ki.
    pub foc_duty_dowmramp_ki: f32,
    /// Start Current Decrease. Fraction of one.
    pub foc_start_curr_dec: f32,
    /// Start Current Decrease ERPM.
    pub foc_start_curr_dec_rpm: f32,
    /// Openloop ERPM.
    pub foc_openloop_rpm: f32,
    /// Openloop ERPM at Min Current. Fraction of one.
    pub foc_openloop_rpm_low: f32,
    /// D Axis Gain Scaling Start. Fraction of one.
    pub foc_d_gain_scale_start: Option<f32>,
    /// D Axis Gain Scaling at Max Mod. Fraction of one.
    pub foc_d_gain_scale_max_mod: Option<f32>,
    /// Openloop Hysteresis. Unit: `S`.
    pub foc_sl_openloop_hyst: f32,
    /// Openloop Lock Time. Unit: `S`.
    pub foc_sl_openloop_time_lock: f32,
    /// Openloop Ramp Time. Unit: `S`.
    pub foc_sl_openloop_time_ramp: f32,
    /// Openloop Time. Unit: `S`.
    pub foc_sl_openloop_time: f32,
    /// Openloop Current Boost. Unit: `A`.
    pub foc_sl_openloop_boost_q: f32,
    /// Openloop Current Max. Unit: `A`.
    pub foc_sl_openloop_max_q: f32,
    /// Hall Table.
    pub foc_hall_table: [i8; 8],
    /// Hall Interpolation ERPM.
    pub foc_hall_interp_erpm: f32,
    /// Sensored ERPM Start.
    pub foc_sl_erpm_start: f32,
    /// Sensorless ERPM.
    pub foc_sl_erpm: f32,
    /// Control Sample Mode. Raw enum code from the matching VESC Tool schema.
    pub foc_control_sample_mode: u8,
    /// Current Sample Mode. Raw enum code from the matching VESC Tool schema.
    pub foc_current_sample_mode: u8,
    /// Saturation Compensation Mode. Raw enum code from the matching VESC Tool schema.
    pub foc_sat_comp_mode: u8,
    /// Saturation Compensation Factor. Fraction of one.
    pub foc_sat_comp: f32,
    /// Temp Comp.
    pub foc_temp_comp: bool,
    /// Temp Comp Base Temp. Unit: `°C`.
    pub foc_temp_comp_base_temp: f32,
    /// Current Filter Constant.
    pub foc_current_filter_const: f32,
    /// Current Controller Decoupling. Raw enum code from the matching VESC Tool schema.
    pub foc_cc_decoupling: u8,
    /// Observer Type. Raw enum code from the matching VESC Tool schema.
    pub foc_observer_type: u8,
    /// HFI Ambiguity Resolve Mode. Raw enum code from the matching VESC Tool schema.
    pub foc_hfi_amb_mode: Option<u8>,
    /// HFI Ambiguity Resolve Current. Unit: `A`.
    pub foc_hfi_amb_current: Option<f32>,
    /// HFI Ambiguity Resolve Threshold. Unit: `%`.
    pub foc_hfi_amb_tres: Option<i8>,
    /// HFI Start Voltage. Unit: `V`.
    pub foc_hfi_voltage_start: f32,
    /// HFI Run Voltage. Unit: `V`.
    pub foc_hfi_voltage_run: f32,
    /// HFI Max Voltage. Unit: `V`.
    pub foc_hfi_voltage_max: f32,
    /// HFI Gain.
    pub foc_hfi_gain: f32,
    /// HFI Max Error.
    pub foc_hfi_max_err: f32,
    /// HFI Current Hysteresis. Unit: `A`.
    pub foc_hfi_hyst: f32,
    /// Sensorless ERPM HFI.
    pub foc_sl_erpm_hfi: f32,
    /// HFI Reset ERPM.
    pub foc_hfi_reset_erpm: Option<f32>,
    /// HFI Start Samples.
    pub foc_hfi_start_samples: u16,
    /// HFI Observer Override Time. VESC Tool displays the value × 1000.0 in `ms`.
    pub foc_hfi_obs_ovr_sec: f32,
    /// HFI Samples. Raw enum code from the matching VESC Tool schema.
    pub foc_hfi_samples: u8,
    /// Run calibration at boot.
    pub foc_offsets_cal_on_boot: Option<bool>,
    /// Offset Calibration Mode.
    pub foc_offsets_cal_mode: Option<u8>,
    /// Current Offset.
    pub foc_offsets_current: [f32; 3],
    /// Voltage Offset. Unit: `V`.
    pub foc_offsets_voltage: [f32; 3],
    /// Voltage Offset Undriven. Unit: `V`.
    pub foc_offsets_voltage_undriven: [f32; 3],
    /// Enable Phase Filters.
    pub foc_phase_filter_enable: bool,
    /// Disable Phase Filter Fault Code.
    pub foc_phase_filter_disable_fault: bool,
    /// Maximum ERPM for phase filters. Unit: `ERPM`.
    pub foc_phase_filter_max_erpm: f32,
    /// MTPA Algorithm Mode. Raw enum code from the matching VESC Tool schema.
    pub foc_mtpa_mode: u8,
    /// Field Weakening Current Max. Unit: `A`.
    pub foc_fw_current_max: f32,
    /// Field Weakening Duty Start. Fraction of one.
    pub foc_fw_duty_start: f32,
    /// Field Weakening Ramp Time. VESC Tool displays the value × 1000.0 in `ms`.
    pub foc_fw_ramp_time: f32,
    /// Q Axis Current Factor. Fraction of one.
    pub foc_fw_q_current_factor: f32,
    /// Backoff Gain.
    pub foc_fw_backoff: Option<f32>,
    /// Speed Tracker Position Source. Raw enum code from the matching VESC Tool schema.
    /// The firmware schema omits the letter `c` in `source` for this field.
    pub foc_speed_source: u8,
    /// Short Low-Side FETs on Zero Duty.
    pub foc_short_ls_on_zero_duty: bool,
    /// Overmodulation Factor.
    pub foc_overmod_factor: Option<f32>,
    /// Maximum VD Magnitude.
    pub foc_mag_vd_max: Option<f32>,
    /// PID Loop Rate. Raw enum code from the matching VESC Tool schema.
    pub sp_pid_loop_rate: u8,
    /// Speed PID Kp.
    pub s_pid_kp: f32,
    /// Speed PID Ki.
    pub s_pid_ki: f32,
    /// Speed PID Kd.
    pub s_pid_kd: f32,
    /// Speed PID Kd Filter.
    pub s_pid_kd_filter: f32,
    /// Minimum ERPM.
    pub s_pid_min_erpm: f32,
    /// Allow Braking.
    pub s_pid_allow_braking: bool,
    /// Ramp eRPMs per second.
    pub s_pid_ramp_erpms_s: f32,
    /// Speed Source. Raw enum code from the matching VESC Tool schema.
    pub s_pid_speed_source: u8,
    /// Position PID Kp.
    pub p_pid_kp: f32,
    /// Position PID Ki.
    pub p_pid_ki: f32,
    /// Position PID Kd.
    pub p_pid_kd: f32,
    /// Position PID Kd Process.
    pub p_pid_kd_proc: f32,
    /// Position PID Kd Filter.
    pub p_pid_kd_filter: f32,
    /// Position Angle Division.
    pub p_pid_ang_div: f32,
    /// Gain Decrease Angle. Unit: `°`.
    pub p_pid_gain_dec_angle: f32,
    /// Position PID Offset Angle. Unit: `°`.
    pub p_pid_offset: f32,
    /// Startup boost.
    pub cc_startup_boost_duty: f32,
    /// Minimum Current. Unit: `A`.
    pub cc_min_current: f32,
    /// Current Controller Gain.
    pub cc_gain: f32,
    /// Current Control Ramp Step Max.
    pub cc_ramp_step_max: f32,
    /// Fault Stop Time. Unit: `ms`.
    pub m_fault_stop_time_ms: i32,
    /// Duty Ramp Step Max.
    pub m_duty_ramp_step: f32,
    /// Current Backoff Gain.
    pub m_current_backoff_gain: f32,
    /// Encoder counts.
    pub m_encoder_counts: u32,
    /// Sine Amplitude. Unit: `V`.
    pub m_encoder_sin_amp: f32,
    /// Cosine Amplitude. Unit: `V`.
    pub m_encoder_cos_amp: f32,
    /// Sine Offset. Unit: `V`.
    pub m_encoder_sin_offset: f32,
    /// Cosine Offset. Unit: `V`.
    pub m_encoder_cos_offset: f32,
    /// Sin/Cos Filter Constant.
    pub m_encoder_sincos_filter_constant: f32,
    /// Sin/Cos Phase Correction. Unit: `°`.
    pub m_encoder_sincos_phase_correction: f32,
    /// Sensor Port Mode. Raw enum code from the matching VESC Tool schema.
    pub m_sensor_port_mode: u8,
    /// Invert Motor Direction.
    pub m_invert_direction: bool,
    /// DRV8301 OC Mode. Raw enum code from the matching VESC Tool schema.
    pub m_drv8301_oc_mode: u8,
    /// DRV8301 OC Adjustment.
    pub m_drv8301_oc_adj: i8,
    /// Minimum Switching Frequency. VESC Tool displays the value × 0.001 in `kHz`.
    pub m_bldc_f_sw_min: f32,
    /// Maximum Switching Frequency. VESC Tool displays the value × 0.001 in `kHz`.
    pub m_bldc_f_sw_max: f32,
    /// Switching Frequency. VESC Tool displays the value × 0.001 in `kHz`.
    pub m_dc_f_sw: f32,
    /// Beta Value for Motor Thermistor. Unit: `K`.
    pub m_ntc_motor_beta: f32,
    /// Auxiliary Output Mode. Raw enum code from the matching VESC Tool schema.
    pub m_out_aux_mode: u8,
    /// Motor Temperature Sensor Type. Raw enum code from the matching VESC Tool schema.
    pub m_motor_temp_sens_type: u8,
    /// Coefficient for PTC Motor Thermistor. Unit: `%/K`.
    pub m_ptc_motor_coeff: f32,
    /// Custom NTC/PTC Resistance. VESC Tool displays the value × 0.001 in `kΩ`.
    pub m_ntcx_ptcx_res: f32,
    /// Custom NTC/PTC Base Temperature. Unit: `°C`.
    pub m_ntcx_ptcx_temp_base: f32,
    /// Hall Sensor Extra Samples.
    pub m_hall_extra_samples: i8,
    /// Battery Filter Constant.
    pub m_batt_filter_const: i8,
    /// Motor Poles.
    pub si_motor_poles: i8,
    /// Gear Ratio.
    pub si_gear_ratio: f32,
    /// Wheel Diameter. VESC Tool displays the value × 1000.0 in `mm`.
    pub si_wheel_diameter: f32,
    /// Battery Type. Raw enum code from the matching VESC Tool schema.
    pub si_battery_type: u8,
    /// Battery Cells Series.
    pub si_battery_cells: i8,
    /// Battery Capacity. Unit: `Ah`.
    pub si_battery_ah: f32,
    /// Motor No Load Current. Unit: `A`.
    pub si_motor_nl_current: f32,
    /// BMS Type. Raw enum code from the matching VESC Tool schema.
    pub bms_type: u8,
    /// BMS Limit Mode.
    pub bms_limit_mode: u8,
    /// Temperature Limit Start. Unit: `°C`.
    pub bms_t_limit_start: i8,
    /// Temperature Limit End. Unit: `°C`.
    pub bms_t_limit_end: i8,
    /// SOC Limit Start. Fraction of one.
    pub bms_soc_limit_start: f32,
    /// SOC Limit End. Fraction of one.
    pub bms_soc_limit_end: f32,
    /// VCell Min Limit Start. Unit: `V`.
    pub bms_vmin_limit_start: f32,
    /// VCell Min Limit End. Unit: `V`.
    pub bms_vmin_limit_end: f32,
    /// VCell Max Limit Start. Unit: `V`.
    pub bms_vmax_limit_start: f32,
    /// VCell Max Limit End. Unit: `V`.
    pub bms_vmax_limit_end: f32,
    /// Forward CAN to Local. Raw enum code from the matching VESC Tool schema.
    pub bms_fwd_can_mode: u8,
}

impl MotorConfig {
    pub(crate) fn unpack_from(
        unpacker: &mut Unpacker,
        payload_len: usize,
    ) -> Result<Self, DecodeError> {
        let signature = unpacker.unpack_u32()?;
        let (layout, config_len) = match signature {
            1_065_524_471 => (0, 477),
            788_332_866 => (1, 483),
            1_470_992_211 => (2, 488),
            471_314_414 => (3, 492),
            _ => return Err(DecodeError::UnsupportedMotorConfig { signature }),
        };
        if payload_len != config_len + 1 {
            return Err(DecodeError::InvalidFrame);
        }
        Ok(Self {
            pwm_mode: unpacker.unpack_u8()?,
            comm_mode: unpacker.unpack_u8()?,
            motor_type: unpacker.unpack_u8()?,
            sensor_mode: unpacker.unpack_u8()?,
            l_current_max: unpacker.unpack_f32_auto()?,
            l_current_min: unpacker.unpack_f32_auto()?,
            l_in_current_max: unpacker.unpack_f32_auto()?,
            l_in_current_min: unpacker.unpack_f32_auto()?,
            l_in_current_map_start: unpacker.unpack_f16(10000.0)?,
            l_in_current_map_filter: unpacker.unpack_f16(10000.0)?,
            l_abs_current_max: unpacker.unpack_f32_auto()?,
            l_min_erpm: unpacker.unpack_f32_auto()?,
            l_max_erpm: unpacker.unpack_f32_auto()?,
            l_erpm_abs_overspeed: if matches!(layout, 3) {
                Some(unpacker.unpack_f32_auto()?)
            } else {
                None
            },
            l_erpm_start: unpacker.unpack_f16(10000.0)?,
            l_max_erpm_fbrake: match layout {
                0..=2 => unpacker.unpack_f32_auto()?,
                _ => unpacker.unpack_f16(0.1)?,
            },
            l_max_erpm_fbrake_cc: match layout {
                0..=2 => unpacker.unpack_f32_auto()?,
                _ => unpacker.unpack_f16(0.1)?,
            },
            l_min_vin: unpacker.unpack_f16(10.0)?,
            l_max_vin: unpacker.unpack_f16(10.0)?,
            l_battery_cut_start: unpacker.unpack_f16(10.0)?,
            l_battery_cut_end: unpacker.unpack_f16(10.0)?,
            l_battery_regen_cut_start: unpacker.unpack_f16(10.0)?,
            l_battery_regen_cut_end: unpacker.unpack_f16(10.0)?,
            l_slow_abs_current: unpacker.unpack_u8()? != 0,
            l_temp_fet_start: unpacker.unpack_u8()? as i8,
            l_temp_fet_end: unpacker.unpack_u8()? as i8,
            l_temp_motor_start: unpacker.unpack_u8()? as i8,
            l_temp_motor_end: unpacker.unpack_u8()? as i8,
            l_temp_accel_dec: unpacker.unpack_f16(10000.0)?,
            l_min_duty: unpacker.unpack_f16(10000.0)?,
            l_max_duty: unpacker.unpack_f16(10000.0)?,
            l_watt_max: unpacker.unpack_f32_auto()?,
            l_watt_min: unpacker.unpack_f32_auto()?,
            l_current_max_scale: unpacker.unpack_f16(10000.0)?,
            l_current_min_scale: unpacker.unpack_f16(10000.0)?,
            l_in_current_max_scale: if matches!(layout, 3) {
                Some(unpacker.unpack_f16(10000.0)?)
            } else {
                None
            },
            l_in_current_min_scale: if matches!(layout, 3) {
                Some(unpacker.unpack_f16(10000.0)?)
            } else {
                None
            },
            l_duty_start: unpacker.unpack_f16(10000.0)?,
            l_additional_faults: if matches!(layout, 2 | 3) {
                Some(unpacker.unpack_u8()?)
            } else {
                None
            },
            sl_min_erpm: unpacker.unpack_f32_auto()?,
            sl_min_erpm_cycle_int_limit: unpacker.unpack_f32_auto()?,
            sl_max_fullbreak_current_dir_change: unpacker.unpack_f32_auto()?,
            sl_cycle_int_limit: unpacker.unpack_f16(10.0)?,
            sl_phase_advance_at_br: unpacker.unpack_f16(10000.0)?,
            sl_cycle_int_rpm_br: unpacker.unpack_f32_auto()?,
            sl_bemf_coupling_k: unpacker.unpack_f32_auto()?,
            hall_table: [
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
                unpacker.unpack_u8()?,
            ],
            hall_sl_erpm: unpacker.unpack_f32_auto()?,
            foc_current_kp: unpacker.unpack_f32_auto()?,
            foc_current_ki: unpacker.unpack_f32_auto()?,
            foc_f_zv: unpacker.unpack_f32_auto()?,
            foc_dt_us: unpacker.unpack_f32_auto()?,
            foc_encoder_inverted: unpacker.unpack_u8()? != 0,
            foc_encoder_offset: unpacker.unpack_f32_auto()?,
            foc_encoder_ratio: unpacker.unpack_f32_auto()?,
            foc_sensor_mode: unpacker.unpack_u8()?,
            foc_pll_kp: unpacker.unpack_f32_auto()?,
            foc_pll_ki: unpacker.unpack_f32_auto()?,
            foc_motor_l: unpacker.unpack_f32_auto()?,
            foc_motor_ld_lq_diff: unpacker.unpack_f32_auto()?,
            foc_motor_r: unpacker.unpack_f32_auto()?,
            foc_motor_flux_linkage: unpacker.unpack_f32_auto()?,
            foc_observer_gain: unpacker.unpack_f32_auto()?,
            foc_observer_gain_slow: unpacker.unpack_f32_auto()?,
            foc_observer_offset: unpacker.unpack_f16(1000.0)?,
            foc_duty_dowmramp_kp: unpacker.unpack_f32_auto()?,
            foc_duty_dowmramp_ki: unpacker.unpack_f32_auto()?,
            foc_start_curr_dec: unpacker.unpack_f16(10000.0)?,
            foc_start_curr_dec_rpm: unpacker.unpack_f32_auto()?,
            foc_openloop_rpm: unpacker.unpack_f32_auto()?,
            foc_openloop_rpm_low: unpacker.unpack_f16(1000.0)?,
            foc_d_gain_scale_start: if matches!(layout, 0 | 1) {
                Some(unpacker.unpack_f16(1000.0)?)
            } else {
                None
            },
            foc_d_gain_scale_max_mod: if matches!(layout, 0 | 1) {
                Some(unpacker.unpack_f16(1000.0)?)
            } else {
                None
            },
            foc_sl_openloop_hyst: unpacker.unpack_f16(100.0)?,
            foc_sl_openloop_time_lock: unpacker.unpack_f16(100.0)?,
            foc_sl_openloop_time_ramp: unpacker.unpack_f16(100.0)?,
            foc_sl_openloop_time: unpacker.unpack_f16(100.0)?,
            foc_sl_openloop_boost_q: unpacker.unpack_f16(100.0)?,
            foc_sl_openloop_max_q: unpacker.unpack_f16(100.0)?,
            foc_hall_table: [
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
                unpacker.unpack_u8()? as i8,
            ],
            foc_hall_interp_erpm: unpacker.unpack_f32_auto()?,
            foc_sl_erpm_start: unpacker.unpack_f32_auto()?,
            foc_sl_erpm: unpacker.unpack_f32_auto()?,
            foc_control_sample_mode: unpacker.unpack_u8()?,
            foc_current_sample_mode: unpacker.unpack_u8()?,
            foc_sat_comp_mode: unpacker.unpack_u8()?,
            foc_sat_comp: unpacker.unpack_f16(1000.0)?,
            foc_temp_comp: unpacker.unpack_u8()? != 0,
            foc_temp_comp_base_temp: unpacker.unpack_f16(100.0)?,
            foc_current_filter_const: unpacker.unpack_f16(10000.0)?,
            foc_cc_decoupling: unpacker.unpack_u8()?,
            foc_observer_type: unpacker.unpack_u8()?,
            foc_hfi_amb_mode: if matches!(layout, 1..=3) {
                Some(unpacker.unpack_u8()?)
            } else {
                None
            },
            foc_hfi_amb_current: if matches!(layout, 1..=3) {
                Some(unpacker.unpack_f16(10.0)?)
            } else {
                None
            },
            foc_hfi_amb_tres: if matches!(layout, 1..=3) {
                Some(unpacker.unpack_u8()? as i8)
            } else {
                None
            },
            foc_hfi_voltage_start: unpacker.unpack_f16(10.0)?,
            foc_hfi_voltage_run: unpacker.unpack_f16(10.0)?,
            foc_hfi_voltage_max: unpacker.unpack_f16(10.0)?,
            foc_hfi_gain: unpacker.unpack_f16(1000.0)?,
            foc_hfi_max_err: unpacker.unpack_f16(1000.0)?,
            foc_hfi_hyst: unpacker.unpack_f16(100.0)?,
            foc_sl_erpm_hfi: unpacker.unpack_f32_auto()?,
            foc_hfi_reset_erpm: if matches!(layout, 2 | 3) {
                Some(unpacker.unpack_f32_auto()?)
            } else {
                None
            },
            foc_hfi_start_samples: unpacker.unpack_u16()?,
            foc_hfi_obs_ovr_sec: unpacker.unpack_f32_auto()?,
            foc_hfi_samples: unpacker.unpack_u8()?,
            foc_offsets_cal_on_boot: if matches!(layout, 0) {
                Some(unpacker.unpack_u8()? != 0)
            } else {
                None
            },
            foc_offsets_cal_mode: if matches!(layout, 1..=3) {
                Some(unpacker.unpack_u8()?)
            } else {
                None
            },
            foc_offsets_current: [
                unpacker.unpack_f32_auto()?,
                unpacker.unpack_f32_auto()?,
                unpacker.unpack_f32_auto()?,
            ],
            foc_offsets_voltage: [
                unpacker.unpack_f16(10000.0)?,
                unpacker.unpack_f16(10000.0)?,
                unpacker.unpack_f16(10000.0)?,
            ],
            foc_offsets_voltage_undriven: [
                unpacker.unpack_f16(10000.0)?,
                unpacker.unpack_f16(10000.0)?,
                unpacker.unpack_f16(10000.0)?,
            ],
            foc_phase_filter_enable: unpacker.unpack_u8()? != 0,
            foc_phase_filter_disable_fault: unpacker.unpack_u8()? != 0,
            foc_phase_filter_max_erpm: unpacker.unpack_f32_auto()?,
            foc_mtpa_mode: unpacker.unpack_u8()?,
            foc_fw_current_max: unpacker.unpack_f32_auto()?,
            foc_fw_duty_start: unpacker.unpack_f16(10000.0)?,
            foc_fw_ramp_time: unpacker.unpack_f16(1000.0)?,
            foc_fw_q_current_factor: unpacker.unpack_f16(10000.0)?,
            foc_fw_backoff: if matches!(layout, 2 | 3) {
                Some(unpacker.unpack_f16(1000.0)?)
            } else {
                None
            },
            foc_speed_source: unpacker.unpack_u8()?,
            foc_short_ls_on_zero_duty: unpacker.unpack_u8()? != 0,
            foc_overmod_factor: if matches!(layout, 1..=3) {
                Some(unpacker.unpack_f16(10000.0)?)
            } else {
                None
            },
            foc_mag_vd_max: if matches!(layout, 2 | 3) {
                Some(unpacker.unpack_f16(10000.0)?)
            } else {
                None
            },
            sp_pid_loop_rate: unpacker.unpack_u8()?,
            s_pid_kp: unpacker.unpack_f32_auto()?,
            s_pid_ki: unpacker.unpack_f32_auto()?,
            s_pid_kd: unpacker.unpack_f32_auto()?,
            s_pid_kd_filter: unpacker.unpack_f16(10000.0)?,
            s_pid_min_erpm: unpacker.unpack_f32_auto()?,
            s_pid_allow_braking: unpacker.unpack_u8()? != 0,
            s_pid_ramp_erpms_s: unpacker.unpack_f32_auto()?,
            s_pid_speed_source: unpacker.unpack_u8()?,
            p_pid_kp: unpacker.unpack_f32_auto()?,
            p_pid_ki: unpacker.unpack_f32_auto()?,
            p_pid_kd: unpacker.unpack_f32_auto()?,
            p_pid_kd_proc: unpacker.unpack_f32_auto()?,
            p_pid_kd_filter: unpacker.unpack_f16(10000.0)?,
            p_pid_ang_div: unpacker.unpack_f32_auto()?,
            p_pid_gain_dec_angle: unpacker.unpack_f16(10.0)?,
            p_pid_offset: unpacker.unpack_f32_auto()?,
            cc_startup_boost_duty: unpacker.unpack_f16(10000.0)?,
            cc_min_current: unpacker.unpack_f32_auto()?,
            cc_gain: unpacker.unpack_f32_auto()?,
            cc_ramp_step_max: unpacker.unpack_f16(10000.0)?,
            m_fault_stop_time_ms: unpacker.unpack_i32()?,
            m_duty_ramp_step: unpacker.unpack_f16(10000.0)?,
            m_current_backoff_gain: unpacker.unpack_f32_auto()?,
            m_encoder_counts: unpacker.unpack_u32()?,
            m_encoder_sin_amp: unpacker.unpack_f16(1000.0)?,
            m_encoder_cos_amp: unpacker.unpack_f16(1000.0)?,
            m_encoder_sin_offset: unpacker.unpack_f16(1000.0)?,
            m_encoder_cos_offset: unpacker.unpack_f16(1000.0)?,
            m_encoder_sincos_filter_constant: unpacker.unpack_f16(1000.0)?,
            m_encoder_sincos_phase_correction: unpacker.unpack_f16(1000.0)?,
            m_sensor_port_mode: unpacker.unpack_u8()?,
            m_invert_direction: unpacker.unpack_u8()? != 0,
            m_drv8301_oc_mode: unpacker.unpack_u8()?,
            m_drv8301_oc_adj: unpacker.unpack_u8()? as i8,
            m_bldc_f_sw_min: unpacker.unpack_f32_auto()?,
            m_bldc_f_sw_max: unpacker.unpack_f32_auto()?,
            m_dc_f_sw: unpacker.unpack_f32_auto()?,
            m_ntc_motor_beta: unpacker.unpack_f32_auto()?,
            m_out_aux_mode: unpacker.unpack_u8()?,
            m_motor_temp_sens_type: unpacker.unpack_u8()?,
            m_ptc_motor_coeff: unpacker.unpack_f32_auto()?,
            m_ntcx_ptcx_res: unpacker.unpack_f16(0.1)?,
            m_ntcx_ptcx_temp_base: unpacker.unpack_f16(10.0)?,
            m_hall_extra_samples: unpacker.unpack_u8()? as i8,
            m_batt_filter_const: unpacker.unpack_u8()? as i8,
            si_motor_poles: unpacker.unpack_u8()? as i8,
            si_gear_ratio: unpacker.unpack_f32_auto()?,
            si_wheel_diameter: unpacker.unpack_f32_auto()?,
            si_battery_type: unpacker.unpack_u8()?,
            si_battery_cells: unpacker.unpack_u8()? as i8,
            si_battery_ah: unpacker.unpack_f32_auto()?,
            si_motor_nl_current: unpacker.unpack_f32_auto()?,
            bms_type: unpacker.unpack_u8()?,
            bms_limit_mode: unpacker.unpack_u8()?,
            bms_t_limit_start: unpacker.unpack_u8()? as i8,
            bms_t_limit_end: unpacker.unpack_u8()? as i8,
            bms_soc_limit_start: unpacker.unpack_f16(1000.0)?,
            bms_soc_limit_end: unpacker.unpack_f16(1000.0)?,
            bms_vmin_limit_start: unpacker.unpack_f16(1000.0)?,
            bms_vmin_limit_end: unpacker.unpack_f16(1000.0)?,
            bms_vmax_limit_start: unpacker.unpack_f16(1000.0)?,
            bms_vmax_limit_end: unpacker.unpack_f16(1000.0)?,
            bms_fwd_can_mode: unpacker.unpack_u8()?,
        })
    }
}
