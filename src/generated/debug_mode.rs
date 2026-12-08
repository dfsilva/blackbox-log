#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "_serde", derive(serde::Serialize))]
#[doc = "The configured debugging info for a log."]
#[non_exhaustive]
pub enum DebugMode {
    #[doc = "`AC_CORRECTION`"]
    AcCorrection,
    #[doc = "`AC_ERROR`"]
    AcError,
    #[doc = "`ACC`"]
    Acc,
    #[doc = "`ACCELEROMETER`"]
    Accelerometer,
    #[doc = "`ACRO_TRAINER`"]
    AcroTrainer,
    #[doc = "`ADAPTIVE_FILTER`"]
    AdaptiveFilter,
    #[doc = "`ADC_INTERNAL`"]
    AdcInternal,
    #[doc = "`AGL`"]
    Agl,
    #[doc = "`ALTITUDE`"]
    Altitude,
    #[doc = "`ALWAYS`"]
    Always,
    #[doc = "`ANGLE_MODE`"]
    AngleMode,
    #[doc = "`ANGLE_TARGET`"]
    AngleTarget,
    #[doc = "`ANGLERATE`"]
    Anglerate,
    #[doc = "`ANTI_GRAVITY`"]
    AntiGravity,
    #[doc = "`ATTITUDE`"]
    Attitude,
    #[doc = "`AUTOLEVEL`"]
    AutoLevel,
    #[doc = "`AUTOTRIM`"]
    AutoTrim,
    #[doc = "`AUTOTUNE`"]
    AutoTune,
    #[doc = "`AUTOPILOT_ALTITUDE`"]
    AutopilotAltitude,
    #[doc = "`AUTOPILOT_CLIMB`"]
    AutopilotClimb,
    #[doc = "`AUTOPILOT_GUIDANCE`"]
    AutopilotGuidance,
    #[doc = "`AUTOPILOT_HEADING`"]
    AutopilotHeading,
    #[doc = "`AUTOPILOT_LANDING`"]
    AutopilotLanding,
    #[doc = "`AUTOPILOT_PID`"]
    AutopilotPid,
    #[doc = "`AUTOPILOT_POSITION`"]
    AutopilotPosition,
    #[doc = "`AUTOPILOT_STOP`"]
    AutopilotStop,
    #[doc = "`BARO`"]
    Baro,
    #[doc = "`BATTERY`"]
    Battery,
    #[doc = "`BLACKBOX_OUTPUT`"]
    BlackboxOutput,
    #[doc = "`CHIRP`"]
    Chirp,
    #[doc = "`CRSF_LINK_STATISTICS_DOWN`"]
    CrsfLinkStatisticsDown,
    #[doc = "`CRSF_LINK_STATISTICS_PWR`"]
    CrsfLinkStatisticsPwr,
    #[doc = "`CRSF_LINK_STATISTICS_UPLINK`"]
    CrsfLinkStatisticsUplink,
    #[doc = "`CRUISE`"]
    Cruise,
    #[doc = "`CURRENT_ANGLE`"]
    CurrentAngle,
    #[doc = "`CURRENT_SENSOR`"]
    CurrentSensor,
    #[doc = "`CYCLETIME`"]
    Cycletime,
    #[doc = "`D_LPF`"]
    DLpf,
    #[doc = "`D_MAX`"]
    DMax,
    #[doc = "`D_MIN`"]
    DMin,
    #[doc = "`DSHOT_RPM_ERRORS`"]
    DshotRpmErrors,
    #[doc = "`DSHOT_RPM_TELEMETRY`"]
    DshotRpmTelemetry,
    #[doc = "`DSHOT_TELEMETRY_COUNTS`"]
    DshotTelemetryCounts,
    #[doc = "`DUAL_GYRO_DIFF`"]
    DualGyroDiff,
    #[doc = "`DUAL_GYRO_RAW`"]
    DualGyroRaw,
    #[doc = "`DUAL_GYRO_SCALED`"]
    DualGyroScaled,
    #[doc = "`DYN_IDLE`"]
    DynIdle,
    #[doc = "`DYN_LPF`"]
    DynLpf,
    #[doc = "`DYNAMIC_FILTER`"]
    DynamicFilter,
    #[doc = "`DYNAMIC_FILTER_FREQUENCY`"]
    DynamicFilterFrequency,
    #[doc = "`DYNAMIC_GYRO_LPF`"]
    DynamicGyroLpf,
    #[doc = "`ERPM`"]
    Erpm,
    #[doc = "`ESC_SENSOR`"]
    EscSensor,
    #[doc = "`ESC_SENSOR_RPM`"]
    EscSensorRpm,
    #[doc = "`ESC_SENSOR_TMP`"]
    EscSensorTmp,
    #[doc = "`EZLANDING`"]
    Ezlanding,
    #[doc = "`FAILSAFE`"]
    Failsafe,
    #[doc = "`FEEDFORWARD`"]
    Feedforward,
    #[doc = "`FEEDFORWARD_LIMIT`"]
    FeedforwardLimit,
    #[doc = "`FF_INTERPOLATED`"]
    FfInterpolated,
    #[doc = "`FF_LIMIT`"]
    FfLimit,
    #[doc = "`FFT`"]
    Fft,
    #[doc = "`FFT_FREQ`"]
    FftFreq,
    #[doc = "`FFT_TIME`"]
    FftTime,
    #[doc = "`FLASH_TEST_PRBS`"]
    FlashTestPrbs,
    #[doc = "`FLIGHT_PLAN`"]
    FlightPlan,
    #[doc = "`FLOW`"]
    Flow,
    #[doc = "`FLOW_RAW`"]
    FlowRaw,
    #[doc = "`FPORT`"]
    Fport,
    #[doc = "`GHST`"]
    Ghst,
    #[doc = "`GHST_MSP`"]
    GhstMsp,
    #[doc = "`GIMBAL`"]
    Gimbal,
    #[doc = "`GPS`"]
    Gps,
    #[doc = "`GPS_CONNECTION`"]
    GpsConnection,
    #[doc = "`GPS_DOP`"]
    GpsDop,
    #[doc = "`GPS_RESCUE_HEADING`"]
    GpsRescueHeading,
    #[doc = "`GPS_RESCUE_THROTTLE_PID`"]
    GpsRescueThrottlePid,
    #[doc = "`GPS_RESCUE_TRACKING`"]
    GpsRescueTracking,
    #[doc = "`GPS_RESCUE_VELOCITY`"]
    GpsRescueVelocity,
    #[doc = "`GYRO`"]
    Gyro,
    #[doc = "`GYRO_CALIBRATION`"]
    GyroCalibration,
    #[doc = "`GYRO_FILTERED`"]
    GyroFiltered,
    #[doc = "`GYRO_RAW`"]
    GyroRaw,
    #[doc = "`GYRO_SAMPLE`"]
    GyroSample,
    #[doc = "`GYRO_SCALED`"]
    GyroScaled,
    #[doc = "`HEADTRACKING`"]
    Headtracking,
    #[doc = "`IMU2`"]
    Imu2,
    #[doc = "`IRLOCK`"]
    Irlock,
    #[doc = "`ITERM_RELAX`"]
    ItermRelax,
    #[doc = "`KALMAN_GAIN`"]
    KalmanGain,
    #[doc = "`LANDING`"]
    Landing,
    #[doc = "`LAUNCH`"]
    Launch,
    #[doc = "`LIDAR_TF`"]
    LidarTf,
    #[doc = "`LULU`"]
    Lulu,
    #[doc = "`MAG_CALIB`"]
    MagCalib,
    #[doc = "`MAG_TASK_RATE`"]
    MagTaskRate,
    #[doc = "`MAVLINK_TELEMETRY`"]
    MavlinkTelemetry,
    #[doc = "`MAX7456_SIGNAL`"]
    Max7456Signal,
    #[doc = "`MAX7456_SPICLOCK`"]
    Max7456Spiclock,
    #[doc = "`MULTI_GYRO_DIFF`"]
    MultiGyroDiff,
    #[doc = "`MULTI_GYRO_RAW`"]
    MultiGyroRaw,
    #[doc = "`MULTI_GYRO_SCALED`"]
    MultiGyroScaled,
    #[doc = "`NAV_YAW`"]
    NavYaw,
    #[doc = "`NONE`"]
    None,
    #[doc = "`OPTICALFLOW`"]
    Opticalflow,
    #[doc = "`PB04`"]
    Pb04,
    #[doc = "`PCF8574`"]
    Pcf8574,
    #[doc = "`PID_MEASUREMENT`"]
    PidMeasurement,
    #[doc = "`PIDLOOP`"]
    Pidloop,
    #[doc = "`PITOT`"]
    Pitot,
    #[doc = "`POS_EST`"]
    PosEst,
    #[doc = "`POSITION_EST`"]
    PositionEst,
    #[doc = "`POSITION_NAV`"]
    PositionNav,
    #[doc = "`RANGEFINDER`"]
    Rangefinder,
    #[doc = "`RANGEFINDER_QUALITY`"]
    RangefinderQuality,
    #[doc = "`RATE_DYNAMICS`"]
    RateDynamics,
    #[doc = "`RC_INTERPOLATION`"]
    RcInterpolation,
    #[doc = "`RC_SMOOTHING`"]
    RcSmoothing,
    #[doc = "`RC_SMOOTHING_RATE`"]
    RcSmoothingRate,
    #[doc = "`RC_STATS`"]
    RcStats,
    #[doc = "`REM_FLIGHT_TIME`"]
    RemFlightTime,
    #[doc = "`RPM_FILTER`"]
    RpmFilter,
    #[doc = "`RPM_FREQ`"]
    RpmFreq,
    #[doc = "`RPM_LIMIT`"]
    RpmLimit,
    #[doc = "`RTH`"]
    Rth,
    #[doc = "`RUNAWAY_TAKEOFF`"]
    RunawayTakeoff,
    #[doc = "`RX_EXPRESSLRS_PHASELOCK`"]
    RxExpresslrsPhaselock,
    #[doc = "`RX_EXPRESSLRS_SPI`"]
    RxExpresslrsSpi,
    #[doc = "`RX_FRSKY_SPI`"]
    RxFrskySpi,
    #[doc = "`RX_REDPINE_SPI`"]
    RxRedpineSpi,
    #[doc = "`RX_SFHSS_SPI`"]
    RxSfhssSpi,
    #[doc = "`RX_SIGNAL_LOSS`"]
    RxSignalLoss,
    #[doc = "`RX_SPEKTRUM_SPI`"]
    RxSpektrumSpi,
    #[doc = "`RX_STATE_TIME`"]
    RxStateTime,
    #[doc = "`RX_TIMING`"]
    RxTiming,
    #[doc = "`S_TERM`"]
    STerm,
    #[doc = "`SAG_COMP_VOLTAGE`"]
    SagCompVoltage,
    #[doc = "`SAG_COMPENSATION`"]
    SagCompensation,
    #[doc = "`SBUS`"]
    Sbus,
    #[doc = "`SBUS2`"]
    Sbus2,
    #[doc = "`SCHEDULER`"]
    Scheduler,
    #[doc = "`SCHEDULER_DETERMINISM`"]
    SchedulerDeterminism,
    #[doc = "`SDIO`"]
    Sdio,
    #[doc = "`SMARTAUDIO`"]
    Smartaudio,
    #[doc = "`SMITH_PREDICTOR`"]
    SmithPredictor,
    #[doc = "`SPA`"]
    Spa,
    #[doc = "`SPM_CELLS`"]
    SpmCells,
    #[doc = "`SPM_VARIO`"]
    SpmVario,
    #[doc = "`SPM_VS600`"]
    SpmVs600,
    #[doc = "`STACK`"]
    Stack,
    #[doc = "`TASK`"]
    Task,
    #[doc = "`TIMING_ACCURACY`"]
    TimingAccuracy,
    #[doc = "`TPA`"]
    Tpa,
    #[doc = "`UART_BIDIR`"]
    UartBidir,
    #[doc = "`UPT1`"]
    Upt1,
    #[doc = "`USB`"]
    Usb,
    #[doc = "`VELOCITY_EST`"]
    VelocityEst,
    #[doc = "`VIBE`"]
    Vibe,
    #[doc = "`VTX_MSP`"]
    VtxMsp,
    #[doc = "`VTX_TRAMP`"]
    VtxTramp,
    #[doc = "`WING_SETPOINT`"]
    WingSetpoint,
}
#[allow(unused_qualifications)]
impl crate::units::Flag for DebugMode {
    fn as_name(&self) -> &'static str {
        match self {
            Self::AcCorrection => "AC_CORRECTION",
            Self::AcError => "AC_ERROR",
            Self::Acc => "ACC",
            Self::Accelerometer => "ACCELEROMETER",
            Self::AcroTrainer => "ACRO_TRAINER",
            Self::AdaptiveFilter => "ADAPTIVE_FILTER",
            Self::AdcInternal => "ADC_INTERNAL",
            Self::Agl => "AGL",
            Self::Altitude => "ALTITUDE",
            Self::Always => "ALWAYS",
            Self::AngleMode => "ANGLE_MODE",
            Self::AngleTarget => "ANGLE_TARGET",
            Self::Anglerate => "ANGLERATE",
            Self::AntiGravity => "ANTI_GRAVITY",
            Self::Attitude => "ATTITUDE",
            Self::AutoLevel => "AUTOLEVEL",
            Self::AutoTrim => "AUTOTRIM",
            Self::AutoTune => "AUTOTUNE",
            Self::AutopilotAltitude => "AUTOPILOT_ALTITUDE",
            Self::AutopilotClimb => "AUTOPILOT_CLIMB",
            Self::AutopilotGuidance => "AUTOPILOT_GUIDANCE",
            Self::AutopilotHeading => "AUTOPILOT_HEADING",
            Self::AutopilotLanding => "AUTOPILOT_LANDING",
            Self::AutopilotPid => "AUTOPILOT_PID",
            Self::AutopilotPosition => "AUTOPILOT_POSITION",
            Self::AutopilotStop => "AUTOPILOT_STOP",
            Self::Baro => "BARO",
            Self::Battery => "BATTERY",
            Self::BlackboxOutput => "BLACKBOX_OUTPUT",
            Self::Chirp => "CHIRP",
            Self::CrsfLinkStatisticsDown => "CRSF_LINK_STATISTICS_DOWN",
            Self::CrsfLinkStatisticsPwr => "CRSF_LINK_STATISTICS_PWR",
            Self::CrsfLinkStatisticsUplink => "CRSF_LINK_STATISTICS_UPLINK",
            Self::Cruise => "CRUISE",
            Self::CurrentAngle => "CURRENT_ANGLE",
            Self::CurrentSensor => "CURRENT_SENSOR",
            Self::Cycletime => "CYCLETIME",
            Self::DLpf => "D_LPF",
            Self::DMax => "D_MAX",
            Self::DMin => "D_MIN",
            Self::DshotRpmErrors => "DSHOT_RPM_ERRORS",
            Self::DshotRpmTelemetry => "DSHOT_RPM_TELEMETRY",
            Self::DshotTelemetryCounts => "DSHOT_TELEMETRY_COUNTS",
            Self::DualGyroDiff => "DUAL_GYRO_DIFF",
            Self::DualGyroRaw => "DUAL_GYRO_RAW",
            Self::DualGyroScaled => "DUAL_GYRO_SCALED",
            Self::DynIdle => "DYN_IDLE",
            Self::DynLpf => "DYN_LPF",
            Self::DynamicFilter => "DYNAMIC_FILTER",
            Self::DynamicFilterFrequency => "DYNAMIC_FILTER_FREQUENCY",
            Self::DynamicGyroLpf => "DYNAMIC_GYRO_LPF",
            Self::Erpm => "ERPM",
            Self::EscSensor => "ESC_SENSOR",
            Self::EscSensorRpm => "ESC_SENSOR_RPM",
            Self::EscSensorTmp => "ESC_SENSOR_TMP",
            Self::Ezlanding => "EZLANDING",
            Self::Failsafe => "FAILSAFE",
            Self::Feedforward => "FEEDFORWARD",
            Self::FeedforwardLimit => "FEEDFORWARD_LIMIT",
            Self::FfInterpolated => "FF_INTERPOLATED",
            Self::FfLimit => "FF_LIMIT",
            Self::Fft => "FFT",
            Self::FftFreq => "FFT_FREQ",
            Self::FftTime => "FFT_TIME",
            Self::FlashTestPrbs => "FLASH_TEST_PRBS",
            Self::FlightPlan => "FLIGHT_PLAN",
            Self::Flow => "FLOW",
            Self::FlowRaw => "FLOW_RAW",
            Self::Fport => "FPORT",
            Self::Ghst => "GHST",
            Self::GhstMsp => "GHST_MSP",
            Self::Gimbal => "GIMBAL",
            Self::Gps => "GPS",
            Self::GpsConnection => "GPS_CONNECTION",
            Self::GpsDop => "GPS_DOP",
            Self::GpsRescueHeading => "GPS_RESCUE_HEADING",
            Self::GpsRescueThrottlePid => "GPS_RESCUE_THROTTLE_PID",
            Self::GpsRescueTracking => "GPS_RESCUE_TRACKING",
            Self::GpsRescueVelocity => "GPS_RESCUE_VELOCITY",
            Self::Gyro => "GYRO",
            Self::GyroCalibration => "GYRO_CALIBRATION",
            Self::GyroFiltered => "GYRO_FILTERED",
            Self::GyroRaw => "GYRO_RAW",
            Self::GyroSample => "GYRO_SAMPLE",
            Self::GyroScaled => "GYRO_SCALED",
            Self::Headtracking => "HEADTRACKING",
            Self::Imu2 => "IMU2",
            Self::Irlock => "IRLOCK",
            Self::ItermRelax => "ITERM_RELAX",
            Self::KalmanGain => "KALMAN_GAIN",
            Self::Landing => "LANDING",
            Self::Launch => "LAUNCH",
            Self::LidarTf => "LIDAR_TF",
            Self::Lulu => "LULU",
            Self::MagCalib => "MAG_CALIB",
            Self::MagTaskRate => "MAG_TASK_RATE",
            Self::MavlinkTelemetry => "MAVLINK_TELEMETRY",
            Self::Max7456Signal => "MAX7456_SIGNAL",
            Self::Max7456Spiclock => "MAX7456_SPICLOCK",
            Self::MultiGyroDiff => "MULTI_GYRO_DIFF",
            Self::MultiGyroRaw => "MULTI_GYRO_RAW",
            Self::MultiGyroScaled => "MULTI_GYRO_SCALED",
            Self::NavYaw => "NAV_YAW",
            Self::None => "NONE",
            Self::Opticalflow => "OPTICALFLOW",
            Self::Pb04 => "PB04",
            Self::Pcf8574 => "PCF8574",
            Self::PidMeasurement => "PID_MEASUREMENT",
            Self::Pidloop => "PIDLOOP",
            Self::Pitot => "PITOT",
            Self::PosEst => "POS_EST",
            Self::PositionEst => "POSITION_EST",
            Self::PositionNav => "POSITION_NAV",
            Self::Rangefinder => "RANGEFINDER",
            Self::RangefinderQuality => "RANGEFINDER_QUALITY",
            Self::RateDynamics => "RATE_DYNAMICS",
            Self::RcInterpolation => "RC_INTERPOLATION",
            Self::RcSmoothing => "RC_SMOOTHING",
            Self::RcSmoothingRate => "RC_SMOOTHING_RATE",
            Self::RcStats => "RC_STATS",
            Self::RemFlightTime => "REM_FLIGHT_TIME",
            Self::RpmFilter => "RPM_FILTER",
            Self::RpmFreq => "RPM_FREQ",
            Self::RpmLimit => "RPM_LIMIT",
            Self::Rth => "RTH",
            Self::RunawayTakeoff => "RUNAWAY_TAKEOFF",
            Self::RxExpresslrsPhaselock => "RX_EXPRESSLRS_PHASELOCK",
            Self::RxExpresslrsSpi => "RX_EXPRESSLRS_SPI",
            Self::RxFrskySpi => "RX_FRSKY_SPI",
            Self::RxRedpineSpi => "RX_REDPINE_SPI",
            Self::RxSfhssSpi => "RX_SFHSS_SPI",
            Self::RxSignalLoss => "RX_SIGNAL_LOSS",
            Self::RxSpektrumSpi => "RX_SPEKTRUM_SPI",
            Self::RxStateTime => "RX_STATE_TIME",
            Self::RxTiming => "RX_TIMING",
            Self::STerm => "S_TERM",
            Self::SagCompVoltage => "SAG_COMP_VOLTAGE",
            Self::SagCompensation => "SAG_COMPENSATION",
            Self::Sbus => "SBUS",
            Self::Sbus2 => "SBUS2",
            Self::Scheduler => "SCHEDULER",
            Self::SchedulerDeterminism => "SCHEDULER_DETERMINISM",
            Self::Sdio => "SDIO",
            Self::Smartaudio => "SMARTAUDIO",
            Self::SmithPredictor => "SMITH_PREDICTOR",
            Self::Spa => "SPA",
            Self::SpmCells => "SPM_CELLS",
            Self::SpmVario => "SPM_VARIO",
            Self::SpmVs600 => "SPM_VS600",
            Self::Stack => "STACK",
            Self::Task => "TASK",
            Self::TimingAccuracy => "TIMING_ACCURACY",
            Self::Tpa => "TPA",
            Self::UartBidir => "UART_BIDIR",
            Self::Upt1 => "UPT1",
            Self::Usb => "USB",
            Self::VelocityEst => "VELOCITY_EST",
            Self::Vibe => "VIBE",
            Self::VtxMsp => "VTX_MSP",
            Self::VtxTramp => "VTX_TRAMP",
            Self::WingSetpoint => "WING_SETPOINT",
        }
    }
}
#[allow(unused_qualifications)]
impl ::core::fmt::Display for DebugMode {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let s = <Self as crate::units::Flag>::as_name(self);
        f.write_str(s)
    }
}
#[allow(
    unused_qualifications,
    clippy::enum_glob_use,
    clippy::match_same_arms,
    clippy::unseparated_literal_suffix
)]
impl DebugMode {
    pub(crate) fn new(raw: u32, fw: crate::headers::InternalFirmware) -> Option<Self> {
        use crate::headers::InternalFirmware::*;
        match (raw, fw) {
            (
                0u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(Self::None),
            (
                1u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Cycletime),
            (1u32, Inav5) => Some(Self::Gyro),
            (1u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Agl),
            (
                2u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Battery),
            (2u32, Inav5) => Some(Self::Agl),
            (2u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::FlowRaw),
            (
                3u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::GyroFiltered),
            (3u32, Inav5) => Some(Self::FlowRaw),
            (3u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Flow),
            (
                4u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Accelerometer),
            (4u32, Inav5) => Some(Self::Flow),
            (4u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Always),
            (
                5u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Pidloop),
            (5u32, Inav5) => Some(Self::Sbus),
            (5u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::SagCompVoltage),
            (6u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::RcInterpolation)
            }
            (6u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::GyroScaled)
            }
            (6u32, Inav5) => Some(Self::Fport),
            (6u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Vibe),
            (7u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Anglerate),
            (7u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::RcInterpolation)
            }
            (7u32, Inav5) => Some(Self::Always),
            (7u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Cruise),
            (8u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::EscSensor),
            (8u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Anglerate)
            }
            (8u32, Inav5) => Some(Self::SagCompVoltage),
            (8u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::RemFlightTime),
            (9u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Scheduler),
            (9u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::EscSensor)
            }
            (9u32, Inav5) => Some(Self::Vibe),
            (9u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Smartaudio),
            (10u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Stack),
            (10u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Scheduler)
            }
            (10u32, Inav5) => Some(Self::Cruise),
            (10u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Acc),
            (11u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::EscSensorRpm)
            }
            (11u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Stack)
            }
            (11u32, Inav5) => Some(Self::RemFlightTime),
            (11u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavYaw),
            (12u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::EscSensorTmp)
            }
            (12u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::EscSensorRpm)
            }
            (12u32, Inav5) => Some(Self::Smartaudio),
            (12u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Pcf8574),
            (13u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Altitude),
            (13u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::EscSensorTmp)
            }
            (13u32, Inav5) => Some(Self::Acc),
            (13u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::DynamicGyroLpf),
            (14u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Fft),
            (14u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Altitude)
            }
            (14u32, Inav5) => Some(Self::Erpm),
            (14u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::AutoLevel),
            (15u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::FftTime),
            (15u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Fft)
            }
            (15u32, Inav5) => Some(Self::RpmFilter),
            (15u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Altitude),
            (16u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::FftFreq),
            (16u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::FftTime)
            }
            (16u32, Inav5) => Some(Self::RpmFreq),
            (16u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::AutoTrim),
            (17u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::RxFrskySpi)
            }
            (17u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::FftFreq)
            }
            (17u32, Inav5) => Some(Self::NavYaw),
            (17u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::AutoTune),
            (18u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::RxSfhssSpi)
            }
            (18u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::RxFrskySpi)
            }
            (18u32, Inav5) => Some(Self::DynamicFilter),
            (18u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::RateDynamics),
            (19u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::GyroRaw),
            (19u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::RxSfhssSpi)
            }
            (19u32, Inav5) => Some(Self::DynamicFilterFrequency),
            (19u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Landing),
            (20u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::MultiGyroRaw)
            }
            (20u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::GyroRaw)
            }
            (20u32, Inav5) => Some(Self::Irlock),
            (20u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::PosEst),
            (21u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::MultiGyroDiff)
            }
            (21u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::DualGyroRaw)
            }
            (21u32, Inav5) => Some(Self::KalmanGain),
            (21u32, Inav8 | Inav9) => Some(Self::AdaptiveFilter),
            (22u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::Max7456Signal)
            }
            (22u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::DualGyroDiff)
            }
            (22u32, Inav5) => Some(Self::PidMeasurement),
            (22u32, Inav8 | Inav9) => Some(Self::Headtracking),
            (23u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::Max7456Spiclock)
            }
            (23u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Max7456Signal)
            }
            (23u32, Inav5) => Some(Self::SpmCells),
            (23u32, Inav8 | Inav9) => Some(Self::Gps),
            (24u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Sbus),
            (24u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Max7456Spiclock)
            }
            (24u32, Inav5) => Some(Self::SpmVs600),
            (24u32, Inav8 | Inav9) => Some(Self::Lulu),
            (25u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Fport),
            (25u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Sbus)
            }
            (25u32, Inav5) => Some(Self::SpmVario),
            (25u32, Inav8 | Inav9) => Some(Self::Sbus2),
            (26u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::Rangefinder)
            }
            (26u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Fport)
            }
            (26u32, Inav5) => Some(Self::Pcf8574),
            (27u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::RangefinderQuality)
            }
            (27u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Rangefinder)
            }
            (27u32, Inav5) => Some(Self::DynamicGyroLpf),
            (28u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::Opticalflow)
            }
            (28u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::RangefinderQuality)
            }
            (28u32, Inav5) => Some(Self::AutoLevel),
            (
                29u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::LidarTf),
            (29u32, Inav5) => Some(Self::Imu2),
            (
                30u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::AdcInternal),
            (30u32, Inav5) => Some(Self::Altitude),
            (
                31u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RunawayTakeoff),
            (31u32, Inav5) => Some(Self::SmithPredictor),
            (
                32u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Sdio),
            (32u32, Inav5) => Some(Self::AutoTrim),
            (
                33u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::CurrentSensor),
            (33u32, Inav5) => Some(Self::AutoTune),
            (
                34u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Usb),
            (34u32, Inav5) => Some(Self::RateDynamics),
            (
                35u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Smartaudio),
            (35u32, Inav5) => Some(Self::Landing),
            (
                36u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Rth),
            (
                37u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::ItermRelax),
            (
                38u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::AcroTrainer),
            (
                39u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RcSmoothing),
            (
                40u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RxSignalLoss),
            (
                41u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RcSmoothingRate),
            (
                42u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::AntiGravity),
            (
                43u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::DynLpf),
            (
                44u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RxSpektrumSpi),
            (
                45u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::DshotRpmTelemetry),
            (
                46u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RpmFilter),
            (47u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::DMax),
            (47u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::DMin)
            }
            (
                48u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::AcCorrection),
            (
                49u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::AcError),
            (50u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::MultiGyroScaled)
            }
            (50u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::DualGyroScaled)
            }
            (
                51u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::DshotRpmErrors),
            (
                52u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::CrsfLinkStatisticsUplink),
            (
                53u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::CrsfLinkStatisticsPwr),
            (
                54u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::CrsfLinkStatisticsDown),
            (
                55u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Baro),
            (56u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::AutopilotAltitude)
            }
            (56u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::GpsRescueThrottlePid)
            }
            (
                57u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::DynIdle),
            (
                58u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_3
                | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::FeedforwardLimit),
            (58u32, Betaflight4_2) => Some(Self::FfLimit),
            (
                59u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_3
                | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Feedforward),
            (59u32, Betaflight4_2) => Some(Self::FfInterpolated),
            (
                60u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::BlackboxOutput),
            (
                61u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::GyroSample),
            (
                62u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::RxTiming),
            (
                63u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_3
                | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::DLpf),
            (
                64u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_3
                | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::VtxTramp),
            (
                65u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_3
                | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Ghst),
            (
                66u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::GhstMsp),
            (66u32, Betaflight4_3) => Some(Self::SchedulerDeterminism),
            (
                67u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::SchedulerDeterminism),
            (67u32, Betaflight4_3) => Some(Self::TimingAccuracy),
            (
                68u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::TimingAccuracy),
            (68u32, Betaflight4_3) => Some(Self::RxExpresslrsSpi),
            (
                69u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::RxExpresslrsSpi),
            (69u32, Betaflight4_3) => Some(Self::RxExpresslrsPhaselock),
            (
                70u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::RxExpresslrsPhaselock),
            (70u32, Betaflight4_3) => Some(Self::RxStateTime),
            (
                71u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::RxStateTime),
            (
                72u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::GpsRescueVelocity),
            (
                73u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::GpsRescueHeading),
            (
                74u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_4
                | Betaflight4_5,
            ) => Some(Self::GpsRescueTracking),
            (75u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::GpsConnection)
            }
            (75u32, Betaflight4_4) => Some(Self::Attitude),
            (76u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::Attitude)
            }
            (76u32, Betaflight4_4) => Some(Self::VtxMsp),
            (77u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::VtxMsp)
            }
            (77u32, Betaflight4_4) => Some(Self::GpsDop),
            (78u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::GpsDop)
            }
            (78u32, Betaflight4_4) => Some(Self::Failsafe),
            (79u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::Failsafe)
            }
            (80u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::GyroCalibration)
            }
            (81u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::AngleMode)
            }
            (82u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::AngleTarget)
            }
            (83u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::CurrentAngle)
            }
            (84u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::DshotTelemetryCounts)
            }
            (85u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::RpmLimit)
            }
            (86u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::RcStats)
            }
            (87u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::MagCalib)
            }
            (88u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::MagTaskRate)
            }
            (89u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_5) => {
                Some(Self::Ezlanding)
            }
            (90u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Tpa),
            (91u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::STerm),
            (92u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Spa),
            (93u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Task),
            (94u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Gimbal),
            (95u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::WingSetpoint)
            }
            (96u32, Betaflight2025) => Some(Self::AutopilotPosition),
            (96u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Chirp),
            (97u32, Betaflight2025) => Some(Self::Chirp),
            (97u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::FlashTestPrbs),
            (98u32, Betaflight2025) => Some(Self::FlashTestPrbs),
            (98u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::MavlinkTelemetry),
            (99u32, Betaflight2025) => Some(Self::MavlinkTelemetry),
            (99u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::AutopilotPid),
            (100u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::PositionNav),
            (101u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::AutopilotStop),
            (102u32, Betaflight2026_12) => Some(Self::Pitot),
            (103u32, Betaflight2026_12) => Some(Self::PositionEst),
            (104u32, Betaflight2026_12) => Some(Self::AutopilotHeading),
            (105u32, Betaflight2026_12) => Some(Self::RxRedpineSpi),
            (106u32, Betaflight2026_12) => Some(Self::Launch),
            (107u32, Betaflight2026_12) => Some(Self::VelocityEst),
            (108u32, Betaflight2026_12) => Some(Self::SagCompensation),
            (109u32, Betaflight2026_12) => Some(Self::Upt1),
            (110u32, Betaflight2026_12) => Some(Self::FlightPlan),
            (111u32, Betaflight2026_12) => Some(Self::AutopilotClimb),
            (112u32, Betaflight2026_12) => Some(Self::AutopilotGuidance),
            (113u32, Betaflight2026_12) => Some(Self::AutopilotLanding),
            (114u32, Betaflight2026_12) => Some(Self::UartBidir),
            (115u32, Betaflight2026_12) => Some(Self::Pb04),
            _ => {
                #[allow(clippy::redundant_closure_call)]
                (|raw| tracing::error!("invalid debug mode: {raw}"))(raw);
                None
            }
        }
    }
}
