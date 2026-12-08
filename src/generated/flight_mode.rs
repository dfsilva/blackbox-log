#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc = "All currently enabled flight modes."]
#[doc = ""]
#[doc = "See [`FlagSet`][crate::units::FlagSet] and [`FlightMode`]."]
#[allow(unused_qualifications)]
pub struct FlightModeSet {
    firmware: crate::headers::InternalFirmware,
    raw: ::bitvec::array::BitArray<u32, ::bitvec::order::Lsb0>,
}
#[allow(unused_qualifications, clippy::cast_possible_truncation)]
impl FlightModeSet {
    pub(crate) fn new(raw: u32, firmware: crate::headers::InternalFirmware) -> Self {
        Self {
            firmware,
            raw: ::bitvec::array::BitArray::new(raw),
        }
    }
    fn iter(&self) -> impl Iterator<Item = <Self as crate::units::FlagSet>::Flag> + '_ {
        self.raw
            .iter_ones()
            .filter_map(|bit| <FlightMode>::from_bit(bit as u32, self.firmware))
    }
}
#[allow(unused_qualifications, clippy::cast_possible_truncation)]
impl crate::units::FlagSet for FlightModeSet {
    type Flag = FlightMode;
    fn is_set(&self, flag: Self::Flag) -> bool {
        flag.to_bit(self.firmware)
            .and_then(|bit| self.raw.get(bit as usize))
            .is_some_and(|b| *b)
    }
    fn as_names(&self) -> ::alloc::vec::Vec<&'static str> {
        self.iter()
            .map(|flag| <FlightMode as crate::units::Flag>::as_name(&flag))
            .collect()
    }
}
#[allow(unused_qualifications)]
impl ::core::fmt::Display for FlightModeSet {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let names = <Self as crate::units::FlagSet>::as_names(self);
        f.write_str(&names.join("|"))
    }
}
#[cfg(feature = "_serde")]
#[allow(clippy::cast_possible_truncation)]
impl ::serde::Serialize for FlightModeSet {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq as _;
        let mut seq = serializer.serialize_seq(None)?;
        for flag in self.iter() {
            seq.serialize_element(&flag)?;
        }
        seq.end()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "_serde", derive(serde::Serialize))]
#[doc = "A flight mode."]
#[doc = ""]
#[doc = "See [`Flag`][crate::units::Flag]."]
#[non_exhaustive]
pub enum FlightMode {
    #[doc = "`ACRO TRAINER`"]
    AcroTrainer,
    #[doc = "`AIRMODE`"]
    Airmode,
    #[doc = "`ALTHOLD`"]
    AltitudeHold,
    #[doc = "`ANGLE`"]
    Angle,
    #[doc = "`ANGLEHOLD`"]
    AngleHold,
    #[doc = "`ANTI GRAVITY`"]
    AntiGravity,
    #[doc = "`ARM`"]
    Arm,
    #[doc = "`AUTOLEVEL`"]
    AutoLevel,
    #[doc = "`AUTOTRIM`"]
    AutoTrim,
    #[doc = "`AUTOTUNE`"]
    AutoTune,
    #[doc = "`AUTOPILOT`"]
    Autopilot,
    #[doc = "`BEEP GPS COUNT`"]
    BeepGpsCount,
    #[doc = "`BEEPER MUTE`"]
    BeeperMute,
    #[doc = "`BEEPERON`"]
    BeeperOn,
    #[doc = "`BEEPERMUTE`"]
    Beepermute,
    #[doc = "`BLACKBOX`"]
    Blackbox,
    #[doc = "`BLACKBOX ERASE`"]
    BlackboxErase,
    #[doc = "`BRAKING`"]
    Braking,
    #[doc = "`CALIB`"]
    Calibration,
    #[doc = "`CAMSTAB`"]
    CamStab,
    #[doc = "`CAMERA1`"]
    Camera1,
    #[doc = "`CAMERA2`"]
    Camera2,
    #[doc = "`CAMERA3`"]
    Camera3,
    #[doc = "`CHIRP`"]
    Chirp,
    #[doc = "`FAILSAFE`"]
    Failsafe,
    #[doc = "`FLAPERON`"]
    Flaperon,
    #[doc = "`FPV ANGLE MIX`"]
    FpvAngleMix,
    #[doc = "`GCSNAV`"]
    GcsNav,
    #[doc = "`GIMBALCENTER`"]
    Gimbalcenter,
    #[doc = "`GIMBALHTRK`"]
    Gimbalhtrk,
    #[doc = "`GIMBALRLOCK`"]
    Gimbalrlock,
    #[doc = "`GIMBALTLOCK`"]
    Gimbaltlock,
    #[doc = "`GPS RESCUE`"]
    GpsRescue,
    #[doc = "`HEADADJ`"]
    HeadAdjust,
    #[doc = "`HEADFREE`"]
    HeadFree,
    #[doc = "`HEADINGHOLD`"]
    HeadingHold,
    #[doc = "`HOMERESET`"]
    HomeReset,
    #[doc = "`HORIZON`"]
    Horizon,
    #[doc = "`KILLSWITCH`"]
    Killswitch,
    #[doc = "`LAP TIMER RESET`"]
    LapTimerReset,
    #[doc = "`LAUNCH`"]
    Launch,
    #[doc = "`LAUNCH CONTROL`"]
    LaunchControl,
    #[doc = "`LEDLOW`"]
    LedLow,
    #[doc = "`LIGHTS`"]
    Lights,
    #[doc = "`LOITERDIRCHN`"]
    LoiterChange,
    #[doc = "`MAG`"]
    Mag,
    #[doc = "`MANUAL`"]
    Manual,
    #[doc = "`CHANGEMISSION`"]
    MissionChange,
    #[doc = "`MIXERPROFILE`"]
    Mixerprofile,
    #[doc = "`MIXERTRANSITION`"]
    Mixertransition,
    #[doc = "`MSPOVERRIDE`"]
    MspOverride,
    #[doc = "`MSPRCOVERRIDE`"]
    MspRcOverride,
    #[doc = "`MULTIFUNCTION`"]
    Multifunction,
    #[doc = "`NAV ALTHOLD`"]
    NavAltitudeHold,
    #[doc = "`NAVCOURSEHOLD`"]
    NavCourseHold,
    #[doc = "`NAV CRUISE`"]
    NavCruise,
    #[doc = "`NAV LAUNCH`"]
    NavLaunch,
    #[doc = "`NAV POSHOLD`"]
    NavPositionHold,
    #[doc = "`NAV RTH`"]
    NavRth,
    #[doc = "`NAV WP`"]
    NavWaypoint,
    #[doc = "`OSD`"]
    Osd,
    #[doc = "`OSDALT1`"]
    OsdAlt1,
    #[doc = "`OSDALT2`"]
    OsdAlt2,
    #[doc = "`OSDALT3`"]
    OsdAlt3,
    #[doc = "`PARALYZE`"]
    Paralyze,
    #[doc = "`PASSTHRU`"]
    Passthru,
    #[doc = "`PID AUDIO`"]
    PidAudio,
    #[doc = "`PLANWPMISSION`"]
    PlanWpMission,
    #[doc = "`POSHOLD`"]
    PositionHold,
    #[doc = "`PREARM`"]
    Prearm,
    #[doc = "`READY`"]
    Ready,
    #[doc = "`SERVO1`"]
    Servo1,
    #[doc = "`SERVO2`"]
    Servo2,
    #[doc = "`SERVO3`"]
    Servo3,
    #[doc = "`SOARING`"]
    Soaring,
    #[doc = "`STICK COMMAND DISABLE`"]
    StickCommandDisable,
    #[doc = "`SURFACE`"]
    Surface,
    #[doc = "`TELEMETRY`"]
    Telemetry,
    #[doc = "`3D`"]
    ThreeD,
    #[doc = "`TURNASSIST`"]
    TurnAssist,
    #[doc = "`TURTLE`"]
    Turtle,
    #[doc = "`USER1`"]
    User1,
    #[doc = "`USER2`"]
    User2,
    #[doc = "`USER3`"]
    User3,
    #[doc = "`USER4`"]
    User4,
    #[doc = "`VTX CONTROL DISABLE`"]
    VtxControlDisable,
    #[doc = "`VTX PIT MODE`"]
    VtxPitMode,
    #[doc = "`WP CAPTURE`"]
    WpCapture,
}
#[allow(unused_qualifications)]
impl crate::units::Flag for FlightMode {
    fn as_name(&self) -> &'static str {
        match self {
            Self::AcroTrainer => "ACRO TRAINER",
            Self::Airmode => "AIRMODE",
            Self::AltitudeHold => "ALTHOLD",
            Self::Angle => "ANGLE",
            Self::AngleHold => "ANGLEHOLD",
            Self::AntiGravity => "ANTI GRAVITY",
            Self::Arm => "ARM",
            Self::AutoLevel => "AUTOLEVEL",
            Self::AutoTrim => "AUTOTRIM",
            Self::AutoTune => "AUTOTUNE",
            Self::Autopilot => "AUTOPILOT",
            Self::BeepGpsCount => "BEEP GPS COUNT",
            Self::BeeperMute => "BEEPER MUTE",
            Self::BeeperOn => "BEEPERON",
            Self::Beepermute => "BEEPERMUTE",
            Self::Blackbox => "BLACKBOX",
            Self::BlackboxErase => "BLACKBOX ERASE",
            Self::Braking => "BRAKING",
            Self::Calibration => "CALIB",
            Self::CamStab => "CAMSTAB",
            Self::Camera1 => "CAMERA1",
            Self::Camera2 => "CAMERA2",
            Self::Camera3 => "CAMERA3",
            Self::Chirp => "CHIRP",
            Self::Failsafe => "FAILSAFE",
            Self::Flaperon => "FLAPERON",
            Self::FpvAngleMix => "FPV ANGLE MIX",
            Self::GcsNav => "GCSNAV",
            Self::Gimbalcenter => "GIMBALCENTER",
            Self::Gimbalhtrk => "GIMBALHTRK",
            Self::Gimbalrlock => "GIMBALRLOCK",
            Self::Gimbaltlock => "GIMBALTLOCK",
            Self::GpsRescue => "GPS RESCUE",
            Self::HeadAdjust => "HEADADJ",
            Self::HeadFree => "HEADFREE",
            Self::HeadingHold => "HEADINGHOLD",
            Self::HomeReset => "HOMERESET",
            Self::Horizon => "HORIZON",
            Self::Killswitch => "KILLSWITCH",
            Self::LapTimerReset => "LAP TIMER RESET",
            Self::Launch => "LAUNCH",
            Self::LaunchControl => "LAUNCH CONTROL",
            Self::LedLow => "LEDLOW",
            Self::Lights => "LIGHTS",
            Self::LoiterChange => "LOITERDIRCHN",
            Self::Mag => "MAG",
            Self::Manual => "MANUAL",
            Self::MissionChange => "CHANGEMISSION",
            Self::Mixerprofile => "MIXERPROFILE",
            Self::Mixertransition => "MIXERTRANSITION",
            Self::MspOverride => "MSPOVERRIDE",
            Self::MspRcOverride => "MSPRCOVERRIDE",
            Self::Multifunction => "MULTIFUNCTION",
            Self::NavAltitudeHold => "NAV ALTHOLD",
            Self::NavCourseHold => "NAVCOURSEHOLD",
            Self::NavCruise => "NAV CRUISE",
            Self::NavLaunch => "NAV LAUNCH",
            Self::NavPositionHold => "NAV POSHOLD",
            Self::NavRth => "NAV RTH",
            Self::NavWaypoint => "NAV WP",
            Self::Osd => "OSD",
            Self::OsdAlt1 => "OSDALT1",
            Self::OsdAlt2 => "OSDALT2",
            Self::OsdAlt3 => "OSDALT3",
            Self::Paralyze => "PARALYZE",
            Self::Passthru => "PASSTHRU",
            Self::PidAudio => "PID AUDIO",
            Self::PlanWpMission => "PLANWPMISSION",
            Self::PositionHold => "POSHOLD",
            Self::Prearm => "PREARM",
            Self::Ready => "READY",
            Self::Servo1 => "SERVO1",
            Self::Servo2 => "SERVO2",
            Self::Servo3 => "SERVO3",
            Self::Soaring => "SOARING",
            Self::StickCommandDisable => "STICK COMMAND DISABLE",
            Self::Surface => "SURFACE",
            Self::Telemetry => "TELEMETRY",
            Self::ThreeD => "3D",
            Self::TurnAssist => "TURNASSIST",
            Self::Turtle => "TURTLE",
            Self::User1 => "USER1",
            Self::User2 => "USER2",
            Self::User3 => "USER3",
            Self::User4 => "USER4",
            Self::VtxControlDisable => "VTX CONTROL DISABLE",
            Self::VtxPitMode => "VTX PIT MODE",
            Self::WpCapture => "WP CAPTURE",
        }
    }
}
#[allow(unused_qualifications)]
impl ::core::fmt::Display for FlightMode {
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
impl FlightMode {
    const fn from_bit(bit: u32, fw: crate::headers::InternalFirmware) -> Option<Self> {
        use crate::headers::InternalFirmware::*;
        match (bit, fw) {
            (
                0u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(Self::Arm),
            (
                1u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(Self::Angle),
            (
                2u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(Self::Horizon),
            (
                3u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(Self::Mag),
            (3u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavAltitudeHold),
            (4u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::AltitudeHold)
            }
            (4u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::HeadFree)
            }
            (4u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::HeadingHold),
            (
                5u32,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Inav5 | Inav6 | Inav7
                | Inav8 | Inav9,
            ) => Some(Self::HeadFree),
            (5u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Passthru)
            }
            (6u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Chirp),
            (6u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Failsafe)
            }
            (6u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::HeadAdjust),
            (7u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Passthru),
            (7u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::GpsRescue)
            }
            (7u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::CamStab),
            (8u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::Failsafe),
            (8u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::AntiGravity)
            }
            (8u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavRth),
            (9u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(Self::PositionHold)
            }
            (9u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::HeadAdjust)
            }
            (9u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavPositionHold),
            (10u32, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(Self::GpsRescue),
            (10u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::CamStab)
            }
            (10u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Manual),
            (11u32, Betaflight2025) => Some(Self::AntiGravity),
            (11u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Autopilot),
            (
                11u32,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6
                | Inav7 | Inav8 | Inav9,
            ) => Some(Self::BeeperOn),
            (12u32, Betaflight2025) => Some(Self::HeadAdjust),
            (12u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::AntiGravity),
            (
                12u32,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6
                | Inav7 | Inav8 | Inav9,
            ) => Some(Self::LedLow),
            (13u32, Betaflight2025) => Some(Self::CamStab),
            (13u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::HeadAdjust),
            (13u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Calibration)
            }
            (13u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Lights),
            (14u32, Betaflight2025) => Some(Self::BeeperOn),
            (14u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::CamStab),
            (14u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Osd)
            }
            (14u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavLaunch),
            (15u32, Betaflight2025) => Some(Self::LedLow),
            (15u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::BeeperOn),
            (15u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Telemetry)
            }
            (15u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Osd),
            (16u32, Betaflight2025) => Some(Self::Calibration),
            (16u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::LedLow),
            (16u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Servo1)
            }
            (16u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Telemetry),
            (17u32, Betaflight2025) => Some(Self::Osd),
            (17u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Calibration),
            (17u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Servo2)
            }
            (17u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Blackbox),
            (18u32, Betaflight2025) => Some(Self::Telemetry),
            (18u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Osd),
            (18u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Servo3)
            }
            (18u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Failsafe),
            (19u32, Betaflight2025) => Some(Self::Servo1),
            (19u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Telemetry),
            (19u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Blackbox)
            }
            (19u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavWaypoint),
            (20u32, Betaflight2025) => Some(Self::Servo2),
            (20u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Servo1),
            (
                20u32,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6
                | Inav7 | Inav8 | Inav9,
            ) => Some(Self::Airmode),
            (21u32, Betaflight2025) => Some(Self::Servo3),
            (21u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Servo2),
            (21u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::ThreeD)
            }
            (21u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::HomeReset),
            (22u32, Betaflight2025) => Some(Self::Blackbox),
            (22u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Servo3),
            (22u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::FpvAngleMix)
            }
            (22u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::GcsNav),
            (23u32, Betaflight2025) => Some(Self::Airmode),
            (23u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Blackbox),
            (23u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::BlackboxErase)
            }
            (23u32, Inav5 | Inav6 | Inav7) => Some(Self::Killswitch),
            (24u32, Betaflight2025) => Some(Self::ThreeD),
            (24u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Airmode),
            (24u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Camera1)
            }
            (24u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Surface),
            (25u32, Betaflight2025) => Some(Self::FpvAngleMix),
            (25u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::ThreeD),
            (25u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Camera2)
            }
            (25u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Flaperon),
            (26u32, Betaflight2025) => Some(Self::BlackboxErase),
            (26u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::FpvAngleMix),
            (26u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Camera3)
            }
            (26u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::TurnAssist),
            (27u32, Betaflight2025) => Some(Self::Camera1),
            (27u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::BlackboxErase),
            (27u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Turtle)
            }
            (27u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::AutoTrim),
            (28u32, Betaflight2025) => Some(Self::Camera2),
            (28u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Camera1),
            (28u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Prearm)
            }
            (28u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::AutoTune),
            (29u32, Betaflight2025) => Some(Self::Camera3),
            (29u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Camera2),
            (29u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::BeepGpsCount)
            }
            (29u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Camera1),
            (30u32, Betaflight2025) => Some(Self::Turtle),
            (30u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Camera3),
            (30u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::VtxPitMode)
            }
            (30u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Camera2),
            (31u32, Betaflight2025) => Some(Self::Prearm),
            (31u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Turtle),
            (31u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::Paralyze)
            }
            (31u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Camera3),
            (32u32, Betaflight2025) => Some(Self::BeepGpsCount),
            (32u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Prearm),
            (32u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::User1)
            }
            (32u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::OsdAlt1),
            (33u32, Betaflight2025) => Some(Self::VtxPitMode),
            (33u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::BeepGpsCount),
            (33u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::User2)
            }
            (33u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::OsdAlt2),
            (34u32, Betaflight2025) => Some(Self::Paralyze),
            (34u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::VtxPitMode),
            (34u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::User3)
            }
            (34u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::OsdAlt3),
            (35u32, Betaflight2025) => Some(Self::User1),
            (35u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Paralyze),
            (35u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::User4)
            }
            (35u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavCourseHold),
            (36u32, Betaflight2025) => Some(Self::User2),
            (36u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::User1),
            (36u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::PidAudio)
            }
            (36u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Braking),
            (37u32, Betaflight2025) => Some(Self::User3),
            (37u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::User2),
            (37u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::AcroTrainer)
            }
            (37u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::User1),
            (38u32, Betaflight2025) => Some(Self::User4),
            (38u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::User3),
            (38u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::VtxControlDisable)
            }
            (38u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::User2),
            (39u32, Betaflight2025) => Some(Self::PidAudio),
            (39u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::User4),
            (39u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::LaunchControl)
            }
            (39u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::FpvAngleMix),
            (40u32, Betaflight2025) => Some(Self::AcroTrainer),
            (40u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::PidAudio),
            (40u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::MspOverride)
            }
            (40u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::LoiterChange),
            (41u32, Betaflight2025) => Some(Self::VtxControlDisable),
            (41u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::AcroTrainer),
            (41u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::StickCommandDisable)
            }
            (41u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::MspRcOverride),
            (42u32, Betaflight2025) => Some(Self::LaunchControl),
            (42u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::VtxControlDisable),
            (42u32, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(Self::BeeperMute)
            }
            (42u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Prearm),
            (43u32, Betaflight2025) => Some(Self::MspOverride),
            (43u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::LaunchControl),
            (43u32, Betaflight4_5) => Some(Self::Ready),
            (43u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Turtle),
            (44u32, Betaflight2025) => Some(Self::StickCommandDisable),
            (44u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::MspOverride),
            (44u32, Betaflight4_5) => Some(Self::LapTimerReset),
            (44u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::NavCruise),
            (45u32, Betaflight2025) => Some(Self::BeeperMute),
            (45u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::StickCommandDisable),
            (45u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::AutoLevel),
            (46u32, Betaflight2025) => Some(Self::Ready),
            (46u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::BeeperMute),
            (46u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::PlanWpMission),
            (47u32, Betaflight2025) => Some(Self::LapTimerReset),
            (47u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::Ready),
            (47u32, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::Soaring),
            (48u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::LapTimerReset),
            (48u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::User3),
            (49u32, Betaflight2026_12 | Betaflight2026_6) => Some(Self::WpCapture),
            (49u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::User4),
            (50u32, Betaflight2026_12) => Some(Self::Launch),
            (50u32, Inav6 | Inav7 | Inav8 | Inav9) => Some(Self::MissionChange),
            (51u32, Inav7 | Inav8 | Inav9) => Some(Self::Beepermute),
            (52u32, Inav7 | Inav8 | Inav9) => Some(Self::Multifunction),
            (53u32, Inav7 | Inav8 | Inav9) => Some(Self::Mixerprofile),
            (54u32, Inav7 | Inav8 | Inav9) => Some(Self::Mixertransition),
            (55u32, Inav7 | Inav8 | Inav9) => Some(Self::AngleHold),
            (56u32, Inav8 | Inav9) => Some(Self::Gimbaltlock),
            (57u32, Inav8 | Inav9) => Some(Self::Gimbalrlock),
            (58u32, Inav8 | Inav9) => Some(Self::Gimbalcenter),
            (59u32, Inav8 | Inav9) => Some(Self::Gimbalhtrk),
            _ => None,
        }
    }
    const fn to_bit(self, fw: crate::headers::InternalFirmware) -> Option<u32> {
        use crate::headers::InternalFirmware::*;
        match (self, fw) {
            (
                Self::Arm,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(0u32),
            (
                Self::Angle,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(1u32),
            (
                Self::Horizon,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6 | Inav7 | Inav8
                | Inav9,
            ) => Some(2u32),
            (
                Self::Mag,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Betaflight4_2
                | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(3u32),
            (Self::NavAltitudeHold, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(3u32),
            (Self::AltitudeHold, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(4u32)
            }
            (Self::HeadFree, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(4u32)
            }
            (Self::HeadingHold, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(4u32),
            (
                Self::HeadFree,
                Betaflight2025 | Betaflight2026_12 | Betaflight2026_6 | Inav5 | Inav6 | Inav7
                | Inav8 | Inav9,
            ) => Some(5u32),
            (Self::Passthru, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(5u32)
            }
            (Self::Chirp, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(6u32),
            (Self::Failsafe, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(6u32)
            }
            (Self::HeadAdjust, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(6u32),
            (Self::Passthru, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(7u32),
            (Self::GpsRescue, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(7u32)
            }
            (Self::CamStab, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(7u32),
            (Self::Failsafe, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(8u32),
            (Self::AntiGravity, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(8u32)
            }
            (Self::NavRth, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(8u32),
            (Self::PositionHold, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => {
                Some(9u32)
            }
            (Self::HeadAdjust, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(9u32)
            }
            (Self::NavPositionHold, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(9u32),
            (Self::GpsRescue, Betaflight2025 | Betaflight2026_12 | Betaflight2026_6) => Some(10u32),
            (Self::CamStab, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(10u32)
            }
            (Self::Manual, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(10u32),
            (Self::AntiGravity, Betaflight2025) => Some(11u32),
            (Self::Autopilot, Betaflight2026_12 | Betaflight2026_6) => Some(11u32),
            (
                Self::BeeperOn,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6
                | Inav7 | Inav8 | Inav9,
            ) => Some(11u32),
            (Self::HeadAdjust, Betaflight2025) => Some(12u32),
            (Self::AntiGravity, Betaflight2026_12 | Betaflight2026_6) => Some(12u32),
            (
                Self::LedLow,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6
                | Inav7 | Inav8 | Inav9,
            ) => Some(12u32),
            (Self::CamStab, Betaflight2025) => Some(13u32),
            (Self::HeadAdjust, Betaflight2026_12 | Betaflight2026_6) => Some(13u32),
            (Self::Calibration, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(13u32)
            }
            (Self::Lights, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(13u32),
            (Self::BeeperOn, Betaflight2025) => Some(14u32),
            (Self::CamStab, Betaflight2026_12 | Betaflight2026_6) => Some(14u32),
            (Self::Osd, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(14u32)
            }
            (Self::NavLaunch, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(14u32),
            (Self::LedLow, Betaflight2025) => Some(15u32),
            (Self::BeeperOn, Betaflight2026_12 | Betaflight2026_6) => Some(15u32),
            (Self::Telemetry, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(15u32)
            }
            (Self::Osd, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(15u32),
            (Self::Calibration, Betaflight2025) => Some(16u32),
            (Self::LedLow, Betaflight2026_12 | Betaflight2026_6) => Some(16u32),
            (Self::Servo1, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(16u32)
            }
            (Self::Telemetry, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(16u32),
            (Self::Osd, Betaflight2025) => Some(17u32),
            (Self::Calibration, Betaflight2026_12 | Betaflight2026_6) => Some(17u32),
            (Self::Servo2, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(17u32)
            }
            (Self::Blackbox, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(17u32),
            (Self::Telemetry, Betaflight2025) => Some(18u32),
            (Self::Osd, Betaflight2026_12 | Betaflight2026_6) => Some(18u32),
            (Self::Servo3, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(18u32)
            }
            (Self::Failsafe, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(18u32),
            (Self::Servo1, Betaflight2025) => Some(19u32),
            (Self::Telemetry, Betaflight2026_12 | Betaflight2026_6) => Some(19u32),
            (Self::Blackbox, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(19u32)
            }
            (Self::NavWaypoint, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(19u32),
            (Self::Servo2, Betaflight2025) => Some(20u32),
            (Self::Servo1, Betaflight2026_12 | Betaflight2026_6) => Some(20u32),
            (
                Self::Airmode,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5 | Inav5 | Inav6
                | Inav7 | Inav8 | Inav9,
            ) => Some(20u32),
            (Self::Servo3, Betaflight2025) => Some(21u32),
            (Self::Servo2, Betaflight2026_12 | Betaflight2026_6) => Some(21u32),
            (Self::ThreeD, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(21u32)
            }
            (Self::HomeReset, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(21u32),
            (Self::Blackbox, Betaflight2025) => Some(22u32),
            (Self::Servo3, Betaflight2026_12 | Betaflight2026_6) => Some(22u32),
            (Self::FpvAngleMix, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(22u32)
            }
            (Self::GcsNav, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(22u32),
            (Self::Airmode, Betaflight2025) => Some(23u32),
            (Self::Blackbox, Betaflight2026_12 | Betaflight2026_6) => Some(23u32),
            (
                Self::BlackboxErase,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(23u32),
            (Self::Killswitch, Inav5 | Inav6 | Inav7) => Some(23u32),
            (Self::ThreeD, Betaflight2025) => Some(24u32),
            (Self::Airmode, Betaflight2026_12 | Betaflight2026_6) => Some(24u32),
            (Self::Camera1, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(24u32)
            }
            (Self::Surface, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(24u32),
            (Self::FpvAngleMix, Betaflight2025) => Some(25u32),
            (Self::ThreeD, Betaflight2026_12 | Betaflight2026_6) => Some(25u32),
            (Self::Camera2, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(25u32)
            }
            (Self::Flaperon, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(25u32),
            (Self::BlackboxErase, Betaflight2025) => Some(26u32),
            (Self::FpvAngleMix, Betaflight2026_12 | Betaflight2026_6) => Some(26u32),
            (Self::Camera3, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(26u32)
            }
            (Self::TurnAssist, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(26u32),
            (Self::Camera1, Betaflight2025) => Some(27u32),
            (Self::BlackboxErase, Betaflight2026_12 | Betaflight2026_6) => Some(27u32),
            (Self::Turtle, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(27u32)
            }
            (Self::AutoTrim, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(27u32),
            (Self::Camera2, Betaflight2025) => Some(28u32),
            (Self::Camera1, Betaflight2026_12 | Betaflight2026_6) => Some(28u32),
            (Self::Prearm, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(28u32)
            }
            (Self::AutoTune, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(28u32),
            (Self::Camera3, Betaflight2025) => Some(29u32),
            (Self::Camera2, Betaflight2026_12 | Betaflight2026_6) => Some(29u32),
            (Self::BeepGpsCount, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(29u32)
            }
            (Self::Camera1, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(29u32),
            (Self::Turtle, Betaflight2025) => Some(30u32),
            (Self::Camera3, Betaflight2026_12 | Betaflight2026_6) => Some(30u32),
            (Self::VtxPitMode, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(30u32)
            }
            (Self::Camera2, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(30u32),
            (Self::Prearm, Betaflight2025) => Some(31u32),
            (Self::Turtle, Betaflight2026_12 | Betaflight2026_6) => Some(31u32),
            (Self::Paralyze, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(31u32)
            }
            (Self::Camera3, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(31u32),
            (Self::BeepGpsCount, Betaflight2025) => Some(32u32),
            (Self::Prearm, Betaflight2026_12 | Betaflight2026_6) => Some(32u32),
            (Self::User1, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(32u32)
            }
            (Self::OsdAlt1, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(32u32),
            (Self::VtxPitMode, Betaflight2025) => Some(33u32),
            (Self::BeepGpsCount, Betaflight2026_12 | Betaflight2026_6) => Some(33u32),
            (Self::User2, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(33u32)
            }
            (Self::OsdAlt2, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(33u32),
            (Self::Paralyze, Betaflight2025) => Some(34u32),
            (Self::VtxPitMode, Betaflight2026_12 | Betaflight2026_6) => Some(34u32),
            (Self::User3, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(34u32)
            }
            (Self::OsdAlt3, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(34u32),
            (Self::User1, Betaflight2025) => Some(35u32),
            (Self::Paralyze, Betaflight2026_12 | Betaflight2026_6) => Some(35u32),
            (Self::User4, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(35u32)
            }
            (Self::NavCourseHold, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(35u32),
            (Self::User2, Betaflight2025) => Some(36u32),
            (Self::User1, Betaflight2026_12 | Betaflight2026_6) => Some(36u32),
            (Self::PidAudio, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(36u32)
            }
            (Self::Braking, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(36u32),
            (Self::User3, Betaflight2025) => Some(37u32),
            (Self::User2, Betaflight2026_12 | Betaflight2026_6) => Some(37u32),
            (Self::AcroTrainer, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(37u32)
            }
            (Self::User1, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(37u32),
            (Self::User4, Betaflight2025) => Some(38u32),
            (Self::User3, Betaflight2026_12 | Betaflight2026_6) => Some(38u32),
            (
                Self::VtxControlDisable,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(38u32),
            (Self::User2, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(38u32),
            (Self::PidAudio, Betaflight2025) => Some(39u32),
            (Self::User4, Betaflight2026_12 | Betaflight2026_6) => Some(39u32),
            (
                Self::LaunchControl,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(39u32),
            (Self::FpvAngleMix, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(39u32),
            (Self::AcroTrainer, Betaflight2025) => Some(40u32),
            (Self::PidAudio, Betaflight2026_12 | Betaflight2026_6) => Some(40u32),
            (Self::MspOverride, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(40u32)
            }
            (Self::LoiterChange, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(40u32),
            (Self::VtxControlDisable, Betaflight2025) => Some(41u32),
            (Self::AcroTrainer, Betaflight2026_12 | Betaflight2026_6) => Some(41u32),
            (
                Self::StickCommandDisable,
                Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5,
            ) => Some(41u32),
            (Self::MspRcOverride, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(41u32),
            (Self::LaunchControl, Betaflight2025) => Some(42u32),
            (Self::VtxControlDisable, Betaflight2026_12 | Betaflight2026_6) => Some(42u32),
            (Self::BeeperMute, Betaflight4_2 | Betaflight4_3 | Betaflight4_4 | Betaflight4_5) => {
                Some(42u32)
            }
            (Self::Prearm, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(42u32),
            (Self::MspOverride, Betaflight2025) => Some(43u32),
            (Self::LaunchControl, Betaflight2026_12 | Betaflight2026_6) => Some(43u32),
            (Self::Ready, Betaflight4_5) => Some(43u32),
            (Self::Turtle, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(43u32),
            (Self::StickCommandDisable, Betaflight2025) => Some(44u32),
            (Self::MspOverride, Betaflight2026_12 | Betaflight2026_6) => Some(44u32),
            (Self::LapTimerReset, Betaflight4_5) => Some(44u32),
            (Self::NavCruise, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(44u32),
            (Self::BeeperMute, Betaflight2025) => Some(45u32),
            (Self::StickCommandDisable, Betaflight2026_12 | Betaflight2026_6) => Some(45u32),
            (Self::AutoLevel, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(45u32),
            (Self::Ready, Betaflight2025) => Some(46u32),
            (Self::BeeperMute, Betaflight2026_12 | Betaflight2026_6) => Some(46u32),
            (Self::PlanWpMission, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(46u32),
            (Self::LapTimerReset, Betaflight2025) => Some(47u32),
            (Self::Ready, Betaflight2026_12 | Betaflight2026_6) => Some(47u32),
            (Self::Soaring, Inav5 | Inav6 | Inav7 | Inav8 | Inav9) => Some(47u32),
            (Self::LapTimerReset, Betaflight2026_12 | Betaflight2026_6) => Some(48u32),
            (Self::User3, Inav6 | Inav7 | Inav8 | Inav9) => Some(48u32),
            (Self::WpCapture, Betaflight2026_12 | Betaflight2026_6) => Some(49u32),
            (Self::User4, Inav6 | Inav7 | Inav8 | Inav9) => Some(49u32),
            (Self::Launch, Betaflight2026_12) => Some(50u32),
            (Self::MissionChange, Inav6 | Inav7 | Inav8 | Inav9) => Some(50u32),
            (Self::Beepermute, Inav7 | Inav8 | Inav9) => Some(51u32),
            (Self::Multifunction, Inav7 | Inav8 | Inav9) => Some(52u32),
            (Self::Mixerprofile, Inav7 | Inav8 | Inav9) => Some(53u32),
            (Self::Mixertransition, Inav7 | Inav8 | Inav9) => Some(54u32),
            (Self::AngleHold, Inav7 | Inav8 | Inav9) => Some(55u32),
            (Self::Gimbaltlock, Inav8 | Inav9) => Some(56u32),
            (Self::Gimbalrlock, Inav8 | Inav9) => Some(57u32),
            (Self::Gimbalcenter, Inav8 | Inav9) => Some(58u32),
            (Self::Gimbalhtrk, Inav8 | Inav9) => Some(59u32),
            _ => None,
        }
    }
}
