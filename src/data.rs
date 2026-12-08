//! Types for the data section of blackbox logs.

use crate::event::Event;
use crate::filter::AppliedFilter;
use crate::frame::gps::{GpsFrame, RawGpsFrame};
use crate::frame::main::{MainFrame, RawMainFrame};
use crate::frame::slow::{RawSlowFrame, SlowFrame};
use crate::frame::{self, DataFrameKind, FilteredFrameDef, FrameKind, GpsHomeFrame};
use crate::parser::InternalError;
use crate::{FilterSet, Headers, Reader};

/// An pseudo-event-based parser for the data section of blackbox logs.
#[derive(Debug)]
pub struct DataParser<'data, 'headers> {
    headers: &'headers Headers<'data>,
    main_filter: AppliedFilter,
    slow_filter: AppliedFilter,
    gps_filter: AppliedFilter,
    data: Reader<'data>,
    data_len: usize,
    stats: Stats,
    main_frames: MainFrameHistory,
    main_history_valid: bool,
    gps_home_frame: Option<GpsHomeFrame>,
    done: bool,
}

impl<'data, 'headers> DataParser<'data, 'headers> {
    pub(crate) fn new(
        data: Reader<'data>,
        headers: &'headers Headers<'data>,
        filters: &FilterSet,
    ) -> Self {
        let data_len = data.remaining();

        Self {
            headers,
            main_filter: filters.main.apply(headers.main_frame_def()),
            slow_filter: filters.slow.apply(headers.slow_frame_def()),
            gps_filter: headers
                .gps_frame_def()
                .map(|def| filters.gps.apply(def))
                .unwrap_or_default(),
            data,
            data_len,
            stats: Stats::default(),
            main_frames: MainFrameHistory::default(),
            main_history_valid: false,
            gps_home_frame: None,
            done: false,
        }
    }

    pub fn main_frame_def<'a>(&'a self) -> FilteredFrameDef<'a, frame::MainFrameDef<'data>> {
        FilteredFrameDef::new(self.headers.main_frame_def(), &self.main_filter)
    }

    pub fn slow_frame_def<'a>(&'a self) -> FilteredFrameDef<'a, frame::SlowFrameDef<'data>> {
        FilteredFrameDef::new(self.headers.slow_frame_def(), &self.slow_filter)
    }

    pub fn gps_frame_def<'a>(&'a self) -> Option<FilteredFrameDef<'a, frame::GpsFrameDef<'data>>> {
        self.headers
            .gps_frame_def()
            .map(|def| FilteredFrameDef::new(def, &self.gps_filter))
    }

    /// Returns the current stats.
    #[inline]
    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    /// Returns `true` if the parser has reached the end of the log.
    #[inline]
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Continues parsing until the next [`ParserEvent`] can be returned.
    /// Returns `None` if the parser finds the end of the log.
    pub fn next<'parser>(&'parser mut self) -> Option<ParserEvent<'data, 'headers, 'parser>> {
        if self.done {
            return None;
        }

        loop {
            let byte = self.data.read_u8()?;
            let restore = self.data.get_restore_point();

            let Some(kind) = FrameKind::from_byte(byte) else {
                self.main_history_valid = false;
                if !skip_to_frame(&mut self.data) {
                    return None;
                }
                continue;
            };

            tracing::trace!("trying to parse {kind:?} frame");

            let result = match kind {
                FrameKind::Event => Event::parse(&mut self.data).map(InternalFrame::Event),
                FrameKind::Data(DataFrameKind::Inter) if !self.main_history_valid => {
                    // Interframes require an unbroken history starting at an intraframe.
                    // Skip until the next syncable frame rather than decoding against
                    // missing or pre-corruption history.
                    Err(InternalError::Retry)
                }
                FrameKind::Data(DataFrameKind::Intra | DataFrameKind::Inter) => {
                    RawMainFrame::parse(&mut self.data, self.headers, kind, &self.main_frames)
                        .map(InternalFrame::Main)
                }
                FrameKind::Data(DataFrameKind::Slow) => self
                    .headers
                    .slow_frame_def()
                    .parse(&mut self.data, self.headers)
                    .map(InternalFrame::Slow),
                FrameKind::Data(DataFrameKind::Gps) => {
                    self.headers.gps_frame_def().as_ref().map_or_else(
                        || {
                            tracing::debug!("found GPS frame without GPS frame definition");
                            Err(InternalError::Retry)
                        },
                        |gps| {
                            gps.parse(
                                &mut self.data,
                                self.headers,
                                self.main_frames.last().map(|frame| frame.time),
                                self.gps_home_frame.as_ref(),
                            )
                            .map(InternalFrame::Gps)
                        },
                    )
                }
                FrameKind::Data(DataFrameKind::GpsHome) => {
                    self.headers.gps_home_frame_def().as_ref().map_or_else(
                        || {
                            tracing::debug!(
                                "found GPS home frame without GPS home frame definition"
                            );
                            Err(InternalError::Retry)
                        },
                        |gps_home| {
                            gps_home
                                .parse(&mut self.data, self.headers)
                                .map(InternalFrame::GpsHome)
                        },
                    )
                }
            };

            self.stats.progress = 1. - ((self.data.remaining() as f32) / (self.data_len as f32));

            match result {
                // `Event::End` terminates the log immediately; do not require a valid
                // next-frame byte because flash logs commonly end in 0xFF/0x00 padding.
                Ok(InternalFrame::Event(event @ Event::End { .. })) => {
                    self.done = true;
                    self.stats.progress = 1.;
                    self.stats.counts.event += 1;
                    return Some(ParserEvent::Event(event));
                }
                // Check for a good frame kind byte, or EOF
                Ok(frame)
                    if self
                        .data
                        .peek()
                        .is_none_or(|byte| FrameKind::from_byte(byte).is_some()) =>
                {
                    match frame {
                        InternalFrame::Event(event) => {
                            if matches!(event, Event::Resume { .. }) {
                                self.main_history_valid = false;
                            }

                            self.stats.counts.event += 1;
                            return Some(ParserEvent::Event(event));
                        }
                        InternalFrame::Main(main) => {
                            self.stats.counts.main += 1;
                            if kind == FrameKind::Data(DataFrameKind::Intra) {
                                self.main_history_valid = true;
                            }
                            let main = self.main_frames.push(main);

                            return Some(ParserEvent::Main(MainFrame::new(
                                self.headers,
                                main,
                                &self.main_filter,
                            )));
                        }
                        InternalFrame::Slow(slow) => {
                            self.stats.counts.slow += 1;
                            return Some(ParserEvent::Slow(SlowFrame::new(
                                self.headers,
                                slow,
                                &self.slow_filter,
                            )));
                        }
                        InternalFrame::Gps(gps) => {
                            self.stats.counts.gps += 1;
                            return Some(ParserEvent::Gps(GpsFrame::new(
                                self.headers,
                                gps,
                                &self.gps_filter,
                            )));
                        }
                        InternalFrame::GpsHome(gps_home) => {
                            self.stats.counts.gps_home += 1;
                            self.gps_home_frame = Some(gps_home);
                            continue;
                        }
                    }
                }
                Ok(_) | Err(InternalError::Retry) => {
                    tracing::debug!("found corrupted {kind:?} frame");
                    self.main_history_valid = false;
                    self.data.restore(restore);
                    if !skip_to_frame(&mut self.data) {
                        return None;
                    }
                }
                Err(InternalError::Eof) => {
                    tracing::debug!("found unexpected end of file in data section");
                    return None;
                }
            }
        }
    }
}

/// Statistics about a decoded log.
#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "_serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Stats {
    /// The number of valid frames found of each type.
    pub counts: FrameCounts,

    /// The approximate percentage of the log data parsed so far as a number in
    /// the range `0..=1`.
    ///
    /// If there is extra data between logs this could massively underestimate,
    /// but it will not overestimate.
    pub progress: f32,
}

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "_serde", derive(serde::Serialize))]
pub struct FrameCounts {
    pub event: usize,
    pub main: usize,
    pub slow: usize,
    pub gps: usize,
    pub gps_home: usize,
}

/// An item parsed from the data section of a blackbox log.
///
/// See [`DataParser::next`].
#[derive(Debug)]
pub enum ParserEvent<'data, 'headers, 'parser> {
    Event(Event),
    Main(MainFrame<'data, 'headers, 'parser>),
    Slow(SlowFrame<'data, 'headers, 'parser>),
    Gps(GpsFrame<'data, 'headers, 'parser>),
}

#[cold]
fn skip_to_frame(data: &mut Reader) -> bool {
    data.skip_until_any(
        &[
            FrameKind::Event,
            FrameKind::Data(DataFrameKind::Intra),
            FrameKind::Data(DataFrameKind::Slow),
            FrameKind::Data(DataFrameKind::Gps),
            FrameKind::Data(DataFrameKind::GpsHome),
        ]
        .map(u8::from),
    )
}

#[derive(Debug, Default)]
pub(crate) struct MainFrameHistory {
    history: [Option<RawMainFrame>; 2],
    index_new: usize,
}

impl MainFrameHistory {
    fn index_old(&self) -> usize {
        (self.index_new + 1) % self.history.len()
    }

    fn push(&mut self, frame: RawMainFrame) -> &RawMainFrame {
        self.index_new = self.index_old();
        self.history[self.index_new] = Some(frame);
        self.last().unwrap()
    }

    pub(crate) fn last(&self) -> Option<&RawMainFrame> {
        self.history[self.index_new].as_ref()
    }

    pub(crate) fn last_last(&self) -> Option<&RawMainFrame> {
        self.history[self.index_old()].as_ref()
    }
}

#[derive(Debug)]
enum InternalFrame {
    Event(Event),
    Main(RawMainFrame),
    Slow(RawSlowFrame),
    Gps(RawGpsFrame),
    GpsHome(GpsHomeFrame),
}

#[cfg(test)]
mod p0_regression_tests {
    use alloc::format;
    use alloc::vec::Vec;

    use crate::frame::{Frame as _, MainValue};
    use crate::headers::{DebugMode, FieldGroup, FirmwareVersion, InternalFirmware};
    use crate::units::{FlagSet as _, FlightMode, FlightModeSet};
    use crate::{Event, FieldFilter, File, Filter, FilterSet, ParserEvent};

    fn encode_unsigned_vb(mut v: u32, out: &mut Vec<u8>) {
        while v >= 0x80 {
            out.push((v as u8 & 0x7F) | 0x80);
            v >>= 7;
        }
        out.push(v as u8);
    }

    fn encode_signed_vb(v: i32, out: &mut Vec<u8>) {
        let zigzag = ((v << 1) ^ (v >> 31)) as u32;
        encode_unsigned_vb(zigzag, out);
    }

    fn base_headers(fw_rev: &str, extra: &str) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(crate::MARKER);
        buf.extend_from_slice(b"H Data version:2\n");
        buf.extend_from_slice(format!("H Firmware revision:{fw_rev}\n").as_bytes());
        buf.extend_from_slice(b"H motor_pwm_protocol:6\n");
        buf.extend_from_slice(b"H Field I name:loopIteration,time,gyroADC[0]\n");
        buf.extend_from_slice(b"H Field I signed:0,0,1\n");
        buf.extend_from_slice(b"H Field I predictor:0,0,0\n");
        buf.extend_from_slice(b"H Field I encoding:1,1,0\n");
        buf.extend_from_slice(b"H Field P predictor:6,2,3\n");
        buf.extend_from_slice(b"H Field P encoding:9,0,0\n");
        buf.extend_from_slice(b"H Field S name:flightModeFlags\n");
        buf.extend_from_slice(b"H Field S signed:0\n");
        buf.extend_from_slice(b"H Field S predictor:0\n");
        buf.extend_from_slice(b"H Field S encoding:1\n");
        buf.extend_from_slice(b"H gyro_scale:0x3f800000\n");
        buf.extend_from_slice(extra.as_bytes());
        buf
    }

    /// Regression test for A1: Betaflight `writeIntraframe` sets both history[1]
    /// and history[2] to the I-frame (`blackbox.c:827-829`). On the first P-frame
    /// after an I-frame, `PREDICTOR_AVERAGE_2` must predict `I` (not `(I + prev_P) / 2`).
    #[test]
    fn average2_after_intraframe_matches_betaflight_history_duplication() {
        let mut log = base_headers("Betaflight 4.5.5", "");

        // Frame 0 (I): iter=0, time=1000, gyro=100
        log.push(b'I');
        encode_unsigned_vb(0, &mut log);
        encode_unsigned_vb(1000, &mut log);
        encode_signed_vb(100, &mut log);

        // Frame 1 (P): iter=1, time=2000 (straight_line=1000 -> delta +1000),
        // gyro=200 (avg(100,100)=100 -> delta +100)
        log.push(b'P');
        encode_signed_vb(1000, &mut log);
        encode_signed_vb(100, &mut log);

        // Frame 2 (I): iter=2, time=3000, gyro=500
        // Betaflight sets history[1] = 500 AND history[2] = 500!
        log.push(b'I');
        encode_unsigned_vb(2, &mut log);
        encode_unsigned_vb(3000, &mut log);
        encode_signed_vb(500, &mut log);

        // Frame 3 (P): iter=3, time=4000 (straight_line from I=3000 -> delta +1000),
        // gyro=520: Betaflight predicts (500 + 500) / 2 = 500 -> writes delta +20.
        // Buggy decoder predicted (500 + 200) / 2 = 350 -> decoded 370 (error -150!).
        log.push(b'P');
        encode_signed_vb(1000, &mut log);
        encode_signed_vb(20, &mut log);

        // Frame 4 (P): iter=4, time=5000 (straight_line 2*4000-3000=5000 -> delta 0),
        // gyro=540: Betaflight predicts (520 + 500) / 2 = 510 -> writes delta +30.
        log.push(b'P');
        encode_signed_vb(0, &mut log);
        encode_signed_vb(30, &mut log);

        // Disarm event followed by End of log + 0xFF flash padding (Regression test for A5).
        log.push(b'E');
        log.push(15); // EventKind::Disarm
        encode_unsigned_vb(2, &mut log);
        log.push(b'E');
        log.push(0xFF);
        log.extend_from_slice(b"End of log\0");
        log.extend_from_slice(&[0xFF, 0xFF, 0x00, 0xFF]);

        let file = File::new(&log);
        let headers = file.parse(0).unwrap().expect("headers parse");
        let mut parser = headers.data_parser();

        let mut gyros = Vec::new();
        let mut disarm = None;
        let mut saw_end = false;
        while let Some(ev) = parser.next() {
            match ev {
                ParserEvent::Main(m) => {
                    if let Some(raw) = m.get_raw(1) {
                        gyros.push(raw.cast_signed());
                    }
                }
                ParserEvent::Event(Event::Disarm(r)) => disarm = Some(r),
                ParserEvent::Event(Event::End { .. }) => saw_end = true,
                _ => {}
            }
        }

        assert_eq!(gyros, [100, 200, 500, 520, 540]);
        assert_eq!(disarm, Some(2));
        assert!(saw_end);
        assert!(parser.is_done());
    }

    /// Regression test for A2, A3, A10: CalVer 2027.x, 4.6.x, -RC prereleases,
    /// shifted `fields_disabled_mask` on 2025.12+, `debug_mode_name`, `rc_command_scale`.
    #[test]
    fn calver_2027_prerelease_and_disabled_fields_shift() {
        for rev in [
            "Betaflight 4.5.0-RC4",
            "Betaflight 4.6.0",
            "Betaflight 2025.12.5",
            "Betaflight 2026.6.0-rc2",
            "Betaflight 2026.12.1",
            "Betaflight 2027.6.0",
        ] {
            let extra = "H fields_disabled_mask:82176\nH debug_mode:108\nH debug_mode_name:SAG_COMPENSATION\nH rc_command_scale:1000\n";
            // 82176 = (1<<8) ATTITUDE + (1<<14) GYROUNFILT + (1<<16) PITOT
            let log = base_headers(rev, extra);
            let file = File::new(&log);
            let headers = file.parse(0).unwrap().unwrap_or_else(|e| panic!("{rev}: {e}"));
            assert_eq!(headers.debug_mode_name(), Some("SAG_COMPENSATION"));
            assert_eq!(headers.rc_command_scale(), Some(1000));

            let ver = headers.firmware().version();
            if ver >= FirmwareVersion::new(2025, 12, 0) || (ver.major == 4 && ver.minor >= 6) {
                let df = headers.disabled_fields();
                assert!(df.is_set(FieldGroup::Attitude), "{rev} missing Attitude");
                assert!(df.is_set(FieldGroup::GyroUnfiltered), "{rev} missing GyroUnfiltered");
                assert!(!df.is_set(FieldGroup::Acc), "{rev} falsely set Acc");
            }
            if ver >= FirmwareVersion::new(2026, 12, 0) {
                assert!(headers.disabled_fields().is_set(FieldGroup::Pitot), "{rev} missing Pitot");
                assert_eq!(headers.debug_mode(), DebugMode::SagCompensation);
            }
        }
    }

    /// Regression test for A4: `FlightModeSet::is_set` must never panic on bits >= 32.
    #[test]
    fn flight_mode_set_high_bits_do_not_panic() {
        let set = FlightModeSet::new(1, InternalFirmware::Betaflight2026_12);
        assert!(!set.is_set(FlightMode::Launch));
        assert!(!set.is_set(FlightMode::Prearm));
        assert!(set.is_set(FlightMode::Arm));
    }

    /// Regression test for A6 & A8: GPS frame without `time` + `Filter::OnlyFields` on indexed field.
    #[test]
    fn gps_without_time_and_indexed_field_filter() {
        let extra = "\
H Field G name:GPS_numSat,GPS_coord[0],GPS_coord[1]\n\
H Field G signed:0,1,1\n\
H Field G predictor:0,0,0\n\
H Field G encoding:1,0,0\n";
        let mut log = base_headers("Betaflight 4.5.5", extra);
        // One I frame
        log.push(b'I');
        encode_unsigned_vb(0, &mut log);
        encode_unsigned_vb(1000, &mut log);
        encode_signed_vb(42, &mut log);

        let file = File::new(&log);
        let headers = file.parse(0).unwrap().expect("GPS without time should parse");
        let filters = FilterSet {
            main: Filter::OnlyFields(FieldFilter::from(["gyroADC"])),
            ..Default::default()
        };
        let mut parser = headers.data_parser_with_filters(&filters);
        let Some(ParserEvent::Main(m)) = parser.next() else {
            panic!("expected main frame");
        };
        assert_eq!(m.len(), 1);
        assert!(matches!(m.get(0), Some(MainValue::Rotation(_))));
    }
}
