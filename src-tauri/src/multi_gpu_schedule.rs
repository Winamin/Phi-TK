//! Device-independent frame allocation and completion invariants.
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::ops::Range;

/// Primary renders the first two seconds as its calibration sample. The rest
/// of the timeline is initially split evenly across all devices: device 0
/// owns the first region and devices 1..N own the following regions. Every
/// auxiliary device starts immediately on its region (its first chunk also
/// measures its real render rate, so no dedicated probe rewind is needed).
/// When a device runs out of its own region it takes the most expensive
/// unassigned tail from the largest remaining region, sized so all measured
/// rates converge to the same finish time. The tail is taken forward, so only
/// a device jumping ahead pays a cheap forward pre-roll; its donor keeps a
/// contiguous front region and never rewinds.
const PRIMARY_SAMPLE_SECONDS: f64 = 2.0;
/// Target wall-clock size of one reclaimable block.
const PRIMARY_CHUNK_SECONDS: f64 = 2.5;
const AUX_CHUNK_SECONDS: f64 = 2.0;

/// Wall-clock/video-timeline tuning shared by the scheduler and the settings
/// file. Defaults read the existing constants so no-file behavior is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ScheduleSettings {
    /// Video-timeline seconds rendered by the primary alone as its calibration
    /// sample.
    pub sample_seconds: f64,
    /// Target wall-clock seconds of one primary-owned block.
    pub primary_chunk_seconds: f64,
    /// Target wall-clock seconds of one auxiliary-owned block.
    pub aux_chunk_seconds: f64,
}

impl Default for ScheduleSettings {
    fn default() -> Self {
        Self {
            sample_seconds: PRIMARY_SAMPLE_SECONDS,
            primary_chunk_seconds: PRIMARY_CHUNK_SECONDS,
            aux_chunk_seconds: AUX_CHUNK_SECONDS,
        }
    }
}

impl ScheduleSettings {
    /// Non-finite -> default; finite values clamped to safe ranges. Idempotent;
    /// `Default` is a fixed point.
    pub(crate) fn sanitized(self) -> Self {
        fn clamp(value: f64, fallback: f64, lo: f64, hi: f64) -> f64 {
            if value.is_finite() {
                value.clamp(lo, hi)
            } else {
                fallback
            }
        }
        let defaults = Self::default();
        Self {
            sample_seconds: clamp(self.sample_seconds, defaults.sample_seconds, 0.25, 10.0),
            primary_chunk_seconds: clamp(
                self.primary_chunk_seconds,
                defaults.primary_chunk_seconds,
                0.5,
                10.0,
            ),
            aux_chunk_seconds: clamp(
                self.aux_chunk_seconds,
                defaults.aux_chunk_seconds,
                0.5,
                10.0,
            ),
        }
    }
}

#[derive(Debug, Default)]
struct DeviceSchedule {
    /// Latest measured render rate (frames per second).
    rate: f64,
    /// Largest observed scene pre-roll/preparation time, used as the
    /// estimated cost of a forward jump when sizing a steal.
    prep: f64,
    /// Frames owned by this device that have not been handed out yet.
    reserved: Option<Range<u64>>,
    /// Frames currently being rendered by this device's worker.
    active: Option<Range<u64>>,
    /// Device failed and will not receive more work.
    stopped: bool,
    /// Auxiliary device has no remaining work and may be shut down.
    finished: bool,
}

/// Pure scheduling state. GPU processes and file I/O belong to the coordinator.
pub(crate) struct RenderSchedule {
    fps: u64,
    sample_end: u64,
    settings: ScheduleSettings,
    sample_issued: bool,
    sample_done: bool,
    devices: Vec<DeviceSchedule>,
    /// Work recovered from failed devices, rendered by any healthy device.
    recovery: VecDeque<Range<u64>>,
    pub mux_ready: bool,
}

impl RenderSchedule {
    /// Keeps the existing API and all existing tests unchanged (`coordinator` builds
    /// with explicit settings via `new_with_settings`).
    #[allow(dead_code)]
    pub fn new(total: u64, fps: u64, device_count: usize) -> Self {
        Self::new_with_settings(total, fps, device_count, ScheduleSettings::default())
    }

    pub fn new_with_settings(
        total: u64,
        fps: u64,
        device_count: usize,
        settings: ScheduleSettings,
    ) -> Self {
        let settings = settings.sanitized();
        let count = device_count.max(1);
        let sample_end = ((fps as f64 * settings.sample_seconds).ceil() as u64).min(total);
        let remaining = total.saturating_sub(sample_end);
        let devices = (0..count)
            .map(|index| {
                let start = sample_end + remaining * index as u64 / count as u64;
                let end = sample_end + remaining * (index + 1) as u64 / count as u64;
                DeviceSchedule {
                    reserved: (start < end).then_some(start..end),
                    ..Default::default()
                }
            })
            .collect();
        Self {
            fps,
            sample_end,
            settings,
            sample_issued: false,
            sample_done: false,
            devices,
            recovery: VecDeque::new(),
            mux_ready: false,
        }
    }

    fn effective_rate(&self, index: usize, live: f64) -> f64 {
        if live > 0.0 {
            live
        } else if self.devices[index].rate > 0.0 {
            self.devices[index].rate
        } else {
            self.fps.max(1) as f64
        }
    }

    fn chunk_seconds(&self, index: usize) -> f64 {
        if index == 0 {
            self.settings.primary_chunk_seconds
        } else {
            self.settings.aux_chunk_seconds
        }
    }

    fn chunk_count(rate: f64, seconds: f64, remaining: u64) -> u64 {
        let count = (rate * seconds).round().max(1.0) as u64;
        count.min(remaining)
    }

    fn take_reserved(&mut self, index: usize, rate: f64) -> Option<Range<u64>> {
        let range = self.devices[index].reserved.as_ref()?;
        let count = Self::chunk_count(rate, self.chunk_seconds(index), range.end - range.start);
        let job = range.start..range.start + count;
        if job.end >= range.end {
            self.devices[index].reserved = None;
        } else {
            self.devices[index].reserved.as_mut().unwrap().start = job.end;
        }
        self.devices[index].active = Some(job.clone());
        Some(job)
    }

    fn take_recovery(&mut self, index: usize, rate: f64) -> Option<Range<u64>> {
        while let Some(front) = self.recovery.front() {
            if front.start >= front.end {
                self.recovery.pop_front();
                continue;
            }
            let count = Self::chunk_count(rate, self.chunk_seconds(index), front.end - front.start);
            let job = front.start..front.start + count;
            if job.end >= front.end {
                self.recovery.pop_front();
            } else {
                self.recovery.front_mut().unwrap().start = job.end;
            }
            self.devices[index].active = Some(job.clone());
            return Some(job);
        }
        None
    }

    /// Hand out the next block for `index`; `live_rates` and
    /// `active_remaining` mirror each worker's latest measured rate and frames
    /// left in its running block. Callers only request work from idle devices.
    pub fn next_job(
        &mut self,
        index: usize,
        live_rates: &[f64],
        active_remaining: &[u64],
    ) -> Option<Range<u64>> {
        if index >= self.devices.len()
            || self.devices[index].stopped
            || self.devices[index].finished
        {
            return None;
        }
        if index == 0 {
            if !self.sample_issued && self.sample_end > 0 && !self.sample_done {
                self.sample_issued = true;
                let job = 0..self.sample_end;
                self.devices[0].active = Some(job.clone());
                return Some(job);
            }
            if self.sample_issued && !self.sample_done {
                return None;
            }
        }
        let rate = self.effective_rate(index, live_rates.get(index).copied().unwrap_or(0.0));
        if let Some(job) = self.take_reserved(index, rate) {
            return Some(job);
        }
        if let Some(job) = self.take_recovery(index, rate) {
            return Some(job);
        }
        if let Some(job) = self.steal(index, live_rates, active_remaining, rate) {
            return Some(job);
        }
        if index != 0 {
            self.devices[index].finished = true;
        }
        None
    }

    /// Rebalance the unassigned tail: `share = r_i * (W - prep * (S - r_i)) / S`
    /// where `S` is the sum of all measured rates and `W` the frames still
    /// unassigned or in flight on the other devices. Solving for equal finish
    /// times including device `index`'s jump cost. With two devices this
    /// reduces to `usable * primary / (primary + helper)`.
    fn steal(
        &mut self,
        index: usize,
        live_rates: &[f64],
        active_remaining: &[u64],
        rate: f64,
    ) -> Option<Range<u64>> {
        let count = self.devices.len();
        let mut donor: Option<(usize, u64)> = None;
        for (k, device) in self.devices.iter().enumerate() {
            if k == index || device.stopped {
                continue;
            }
            let len = device.reserved.as_ref().map_or(0, |r| r.end - r.start);
            if len > 0 && donor.map_or(true, |(_, best)| len > best) {
                donor = Some((k, len));
            }
        }
        let (donor, donor_len) = donor?;

        let mut total_rate = rate;
        let mut remaining = 0.0f64;
        for k in 0..count {
            if k == index || self.devices[k].stopped {
                continue;
            }
            let live_k = live_rates.get(k).copied().unwrap_or(0.0);
            total_rate += self.effective_rate(k, live_k);
            let active_len = self.devices[k]
                .active
                .as_ref()
                .map_or(0, |a| a.end - a.start);
            let active_left = active_remaining
                .get(k)
                .copied()
                .unwrap_or(0)
                .min(active_len);
            let reserved = self.devices[k]
                .reserved
                .as_ref()
                .map_or(0, |r| r.end - r.start);
            remaining += (active_left + reserved) as f64;
        }
        let usable = (remaining - self.devices[index].prep.max(0.0) * (total_rate - rate)).max(0.0);
        let share = (usable * rate / total_rate.max(1e-9)).round() as u64;
        let share = share.min(donor_len);
        if share == 0 {
            return None;
        }

        let range = self.devices[donor].reserved.as_ref()?;
        let end = range.end;
        let start = end - share;
        if start <= range.start {
            self.devices[donor].reserved = None;
        } else {
            self.devices[donor].reserved.as_mut().unwrap().end = start;
        }
        self.devices[index].reserved = Some(start..end);
        // The stealing device renders forward from the old boundary; its scene
        // advances forward instead of rewinding.
        self.take_reserved(index, rate)
    }

    pub fn completed(&mut self, index: usize, rate: f64, preparation: f64) {
        let Some(device) = self.devices.get_mut(index) else {
            return;
        };
        device.active = None;
        if rate.is_finite() && rate > 0.0 {
            device.rate = rate;
        }
        if preparation.is_finite() && preparation > 0.0 {
            device.prep = device.prep.max(preparation);
        }
        if index == 0 {
            self.sample_done = true;
            if self.devices[0].active.is_none() && self.devices[0].reserved.is_none() {
                self.mux_ready = true;
            }
        }
    }

    pub fn stop_device(&mut self, index: usize) {
        if index == 0 || index >= self.devices.len() || self.devices[index].stopped {
            return;
        }
        let device = &mut self.devices[index];
        device.stopped = true;
        device.finished = true;
        let mut recovered = Vec::new();
        if let Some(active) = device.active.take() {
            recovered.push(active);
        }
        if let Some(reserved) = device.reserved.take() {
            recovered.push(reserved);
        }
        recovered.sort_by_key(|range| range.start);
        for range in recovered {
            if range.start < range.end {
                self.recovery.push_back(range);
            }
        }
    }

    pub fn device_running(&self, index: usize) -> bool {
        self.devices
            .get(index)
            .is_some_and(|device| !device.stopped && !device.finished)
    }

    /// Unassigned frames still reserved for a device's own region.
    pub fn device_reserved_len(&self, index: usize) -> u64 {
        self.devices
            .get(index)
            .and_then(|device| device.reserved.as_ref())
            .map_or(0, |range| range.end - range.start)
    }

    #[cfg(test)]
    fn active(&self, index: usize) -> Option<&Range<u64>> {
        self.devices.get(index).and_then(|d| d.active.as_ref())
    }

    #[cfg(test)]
    fn reserved(&self, index: usize) -> Option<&Range<u64>> {
        self.devices.get(index).and_then(|d| d.reserved.as_ref())
    }
}

/// Give the helper a share whose render time equals the primary's remaining
/// render time (`Time(primary) == Time(helper)`): pre-roll is charged to the
/// helper, then both finish together. Reference model for the equal-time
/// unit checks; the live scheduler rebalances dynamically.
#[cfg(test)]
pub(crate) fn helper_budget(
    horizon_frames: u64,
    primary: f64,
    helper: f64,
    baseline: f64,
    preparation: f64,
) -> u64 {
    if primary <= 0.0 || helper <= 0.0 || (baseline > 0.0 && primary + helper <= baseline * 1.03) {
        return 0;
    }
    let horizon = horizon_frames as f64 / primary;
    let useful = (horizon - preparation).max(0.0);
    ((useful * primary * helper / (primary + helper)) as u64).min(horizon_frames / 2)
}

pub(crate) fn valid_coverage(jobs: impl IntoIterator<Item = Range<u64>>, total: u64) -> bool {
    let mut next = 0;
    for job in jobs {
        if job.start != next || job.end <= job.start {
            return false;
        }
        next = job.end;
    }
    next == total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drives the coordinator pattern: whenever a GPU is idle ask for its
    /// next block until the schedule has nothing left to hand out. Tests
    /// complete each block immediately, so no frames are in flight.
    fn drain(
        schedule: &mut RenderSchedule,
        rates: &[f64],
        jobs: &mut Vec<Range<u64>>,
        steps: usize,
    ) {
        let zeros = vec![0u64; rates.len()];
        for _ in 0..steps {
            let mut progressed = false;
            for index in 0..rates.len() {
                if schedule.active(index).is_some() {
                    continue;
                }
                if let Some(job) = schedule.next_job(index, rates, &zeros) {
                    jobs.push(job);
                    schedule.completed(index, rates[index], 0.0);
                    progressed = true;
                }
            }
            if !progressed {
                break;
            }
        }
    }

    #[test]
    fn initial_regions_cover_timeline_with_contiguous_halves() {
        let schedule = RenderSchedule::new(9258, 60, 2);
        assert_eq!(schedule.sample_end, 120);
        assert_eq!(schedule.reserved(0), Some(&(120..4689)));
        assert_eq!(schedule.reserved(1), Some(&(4689..9258)));
        let short = RenderSchedule::new(60, 60, 2);
        assert_eq!(short.sample_end, 60);
        assert_eq!(short.reserved(0), None);
        assert_eq!(short.reserved(1), None);
        let mut short = short;
        assert_eq!(short.next_job(1, &[100.0, 100.0], &[0, 0]), None);
        assert!(!short.device_running(1));
    }

    #[test]
    fn primary_steals_tail_of_aux_once_its_own_region_is_done() {
        let mut schedule = RenderSchedule::new(9258, 60, 2);
        let rates = [900.0, 180.0];
        let zeros = [0u64, 0];
        let sample = schedule.next_job(0, &rates, &zeros).unwrap();
        assert_eq!(sample, 0..120);
        schedule.completed(0, 900.0, 0.0);
        let helper_first = schedule.next_job(1, &rates, &zeros).unwrap();
        assert_eq!(helper_first.start, 4689);
        schedule.completed(1, 180.0, 0.0);
        let helper_reserved_before = schedule.reserved(1).unwrap().clone();

        let mut jobs = vec![sample, helper_first];
        while schedule.reserved(0).is_some() {
            let job = schedule.next_job(0, &rates, &zeros).unwrap();
            jobs.push(job);
            schedule.completed(0, 900.0, 0.0);
        }
        let stolen = schedule
            .next_job(0, &rates, &zeros)
            .expect("primary steals helper tail");
        assert!(stolen.start > helper_reserved_before.start);
        assert!(stolen.end <= helper_reserved_before.end);
        let stolen_start = stolen.start;
        jobs.push(stolen);
        schedule.completed(0, 900.0, 0.0);
        let helper_after = schedule.reserved(1).unwrap();
        assert_eq!(helper_after.start, helper_reserved_before.start);
        assert_eq!(helper_after.end, stolen_start);
        assert!(schedule.reserved(0).is_some());
        drain(&mut schedule, &rates, &mut jobs, 100_000);
        jobs.sort_by_key(|r| r.start);
        assert!(valid_coverage(jobs, 9258));
        assert!(schedule.mux_ready);
    }

    #[test]
    fn fast_aux_steals_the_tail_of_primary_when_its_own_region_is_done() {
        let mut schedule = RenderSchedule::new(9258, 60, 2);
        let rates = [100.0, 600.0];
        let zeros = [0u64, 0];
        let sample = schedule.next_job(0, &rates, &zeros).unwrap();
        schedule.completed(0, 100.0, 0.0);
        let mut jobs = vec![sample];
        while schedule.reserved(1).is_some() {
            let job = schedule.next_job(1, &rates, &zeros).unwrap();
            jobs.push(job);
            schedule.completed(1, 600.0, 0.0);
        }
        let primary_reserved_before = schedule.reserved(0).unwrap().clone();
        let stolen = schedule
            .next_job(1, &rates, &zeros)
            .expect("helper steals primary tail");
        assert!(stolen.end <= primary_reserved_before.end);
        assert!(stolen.start > primary_reserved_before.start);
        let stolen_start = stolen.start;
        jobs.push(stolen);
        schedule.completed(1, 600.0, 0.0);
        let primary_after = schedule.reserved(0).unwrap();
        assert_eq!(primary_after.start, primary_reserved_before.start);
        assert!(primary_after.end <= stolen_start);
        assert!(schedule.reserved(1).is_some());
        drain(&mut schedule, &rates, &mut jobs, 100_000);
        jobs.sort_by_key(|r| r.start);
        assert!(valid_coverage(jobs, 9258));
    }

    #[test]
    fn expensive_aux_rewind_is_skipped_when_remaining_work_is_small() {
        let mut schedule = RenderSchedule::new(9258, 60, 2);
        let rates = [1000.0, 600.0];
        let zeros = [0u64, 0];
        let sample = schedule.next_job(0, &rates, &zeros).unwrap();
        schedule.completed(0, 1000.0, 0.0);
        let mut jobs = vec![sample];
        while schedule.reserved(1).is_some() {
            let job = schedule.next_job(1, &rates, &zeros).unwrap();
            jobs.push(job);
            schedule.completed(1, 600.0, 4.0);
        }
        // Only 300 frames remain for primary (3 s at 100 fps) and helper's
        // rewind would cost 4 s: skip it.
        schedule.devices[0].reserved = Some(2000..2300);
        assert!(schedule.next_job(1, &rates, &zeros).is_none());
        assert!(!schedule.device_running(1));
        jobs.sort_by_key(|r| r.start);
        // Helper's region plus the untouched primary region still covers all.
        assert_eq!(schedule.reserved(0), Some(&(2000..2300)));
    }

    #[test]
    fn normal_schedules_cover_all_frames_for_different_rates_and_lengths() {
        for fps in [24, 30, 60, 120] {
            for total in [fps * 4, 9258, 20000] {
                for rates in [
                    vec![1000.0, 165.0],
                    vec![129.0, 27.0],
                    vec![500.0, 20.0],
                    vec![60.0, 240.0],
                ] {
                    let mut schedule = RenderSchedule::new(total, fps, rates.len());
                    let mut jobs = Vec::new();
                    drain(&mut schedule, &rates, &mut jobs, 100_000);
                    jobs.sort_by_key(|job| job.start);
                    assert!(
                        valid_coverage(jobs.clone(), total),
                        "fps={fps} total={total} rates={rates:?} jobs={jobs:?}"
                    );
                    assert!(schedule.mux_ready);
                }
            }
        }
    }

    #[test]
    fn three_and_four_devices_cover_heterogeneous_timelines() {
        for rates in [
            vec![900.0, 180.0, 300.0],
            vec![120.0, 600.0, 80.0, 400.0],
            vec![1000.0, 60.0, 60.0],
        ] {
            for fps in [30, 60] {
                for total in [fps * 4, 9258, 12000] {
                    let mut schedule = RenderSchedule::new(total, fps, rates.len());
                    let mut jobs = Vec::new();
                    drain(&mut schedule, &rates, &mut jobs, 100_000);
                    jobs.sort_by_key(|job| job.start);
                    assert!(
                        valid_coverage(jobs.clone(), total),
                        "fps={fps} total={total} rates={rates:?} jobs={jobs:?}"
                    );
                    assert!(schedule.mux_ready);
                }
            }
        }
    }

    #[test]
    fn auxiliary_stopped_at_any_time_hands_unfinished_work_to_healthy_devices() {
        for devices in [2, 3] {
            for stage in 0..4 {
                let mut schedule = RenderSchedule::new(9258, 60, devices);
                let mut rates = vec![900.0, 180.0, 300.0];
                rates.truncate(devices);
                let zeros = vec![0u64; devices];
                let mut jobs = Vec::new();
                let sample = schedule.next_job(0, &rates, &zeros).unwrap();
                if stage == 0 {
                    // helper never started
                    schedule.stop_device(1);
                    jobs.push(sample);
                    schedule.completed(0, 900.0, 0.0);
                } else {
                    let h = schedule.next_job(1, &rates, &zeros).unwrap();
                    jobs.push(h.clone());
                    if stage == 1 {
                        schedule.stop_device(1);
                        jobs.pop();
                    } else {
                        schedule.completed(1, 180.0, 0.0);
                        if stage == 2 {
                            schedule.stop_device(1);
                        }
                    }
                    jobs.push(sample);
                    schedule.completed(0, 900.0, 0.0);
                    if stage == 3 {
                        let p = schedule.next_job(0, &rates, &zeros).unwrap();
                        jobs.push(p);
                        schedule.completed(0, 900.0, 0.0);
                        schedule.stop_device(1);
                    }
                }
                drain(&mut schedule, &rates, &mut jobs, 100_000);
                jobs.sort_by_key(|job| job.start);
                assert!(
                    valid_coverage(jobs.clone(), 9258),
                    "devices={devices} stage={stage} jobs={jobs:?}"
                );
                assert!(schedule.mux_ready);
            }
        }
    }

    #[test]
    fn short_and_full_length_timelines_are_covered() {
        for total in [1, 60, 120, 121, 240] {
            for devices in [2, 3] {
                let mut schedule = RenderSchedule::new(total, 60, devices);
                let rates = vec![100.0; devices];
                let mut jobs = Vec::new();
                drain(&mut schedule, &rates, &mut jobs, 10_000);
                jobs.sort_by_key(|job| job.start);
                assert!(
                    valid_coverage(jobs.clone(), total),
                    "total={total} devices={devices} jobs={jobs:?}"
                );
            }
        }
    }

    #[test]
    fn helper_share_shrinks_and_can_be_zero() {
        let large = helper_budget(6000, 300.0, 50.0, 320.0, 1.0);
        let small = helper_budget(1000, 300.0, 50.0, 320.0, 1.0);
        assert!(large > small && small > 0);
        assert_eq!(helper_budget(100, 300.0, 50.0, 320.0, 1.0), 0);
        assert_eq!(helper_budget(6000, 200.0, 50.0, 300.0, 0.0), 0);
        assert_eq!(helper_budget(6000, 300.0, 50.0, 320.0, 20.0), 0);
        assert!(helper_budget(6000, 200.0, 50.0, 0.0, 0.0) > 0);
    }

    #[test]
    fn rejects_missing_overlapping_and_empty_segments() {
        assert!(!valid_coverage(std::iter::once(1..10), 10));
        assert!(!valid_coverage([0..5, 4..10], 10));
        assert!(!valid_coverage(std::iter::once(0..0), 10));
        assert!(!valid_coverage(std::iter::once(0..9), 10));
    }

    #[test]
    fn helper_share_is_the_whole_equal_time_tail() {
        let count = helper_budget(9138, 1000.0, 165.0, 1000.0, 0.8);
        assert!(count >= 1000, "helper budget was only {count}");
        assert!(count <= 9138 / 2);
        let primary_time = (9138.0 - count as f64) / 1000.0;
        let helper_time = 0.8 + count as f64 / 165.0;
        assert!((primary_time - helper_time).abs() < 0.1);
    }

    #[test]
    fn schedule_settings_defaults_and_sanitize() {
        let defaults = ScheduleSettings::default();
        assert_eq!(defaults.sample_seconds, 2.0);
        assert_eq!(defaults.primary_chunk_seconds, 2.5);
        assert_eq!(defaults.aux_chunk_seconds, 2.0);
        assert_eq!(defaults.sanitized(), defaults);

        let bad = ScheduleSettings {
            sample_seconds: f64::NAN,
            primary_chunk_seconds: f64::INFINITY,
            aux_chunk_seconds: f64::NEG_INFINITY,
        };
        assert_eq!(bad.sanitized(), defaults);

        let low = ScheduleSettings {
            sample_seconds: 0.0,
            primary_chunk_seconds: -3.0,
            aux_chunk_seconds: 0.1,
        }
        .sanitized();
        assert_eq!(low.sample_seconds, 0.25);
        assert_eq!(low.primary_chunk_seconds, 0.5);
        assert_eq!(low.aux_chunk_seconds, 0.5);

        let high = ScheduleSettings {
            sample_seconds: 1e9,
            primary_chunk_seconds: 1e9,
            aux_chunk_seconds: 10.5,
        }
        .sanitized();
        assert_eq!(high.sample_seconds, 10.0);
        assert_eq!(high.primary_chunk_seconds, 10.0);
        assert_eq!(high.aux_chunk_seconds, 10.0);
        assert_eq!(high.sanitized(), high);
    }

    #[test]
    fn new_with_settings_defaults_match_legacy_new() {
        // Default `ScheduleSettings` must reproduce the pre-settings scheduler
        // exactly: same sample boundary, same initial regions, same job stream.
        for (total, fps, devices) in [(9258, 60, 2), (9258, 60, 3), (480, 60, 4), (120, 60, 2)] {
            let mut legacy = RenderSchedule::new(total, fps, devices);
            let mut configured =
                RenderSchedule::new_with_settings(total, fps, devices, ScheduleSettings::default());
            assert_eq!(legacy.sample_end, configured.sample_end);
            for index in 0..devices {
                assert_eq!(
                    legacy.reserved(index),
                    configured.reserved(index),
                    "reserved({index}) total={total} devices={devices}"
                );
            }
            let rates: Vec<f64> = (0..devices).map(|i| 120.0 + 60.0 * i as f64).collect();
            let mut legacy_jobs = Vec::new();
            let mut configured_jobs = Vec::new();
            drain(&mut legacy, &rates, &mut legacy_jobs, 100_000);
            drain(&mut configured, &rates, &mut configured_jobs, 100_000);
            assert_eq!(
                legacy_jobs, configured_jobs,
                "job stream total={total} devices={devices}"
            );
            assert_eq!(legacy.mux_ready, configured.mux_ready);
        }
    }

    #[test]
    fn custom_sample_and_chunks_cover_timeline() {
        let settings = ScheduleSettings {
            sample_seconds: 1.0,
            primary_chunk_seconds: 0.5,
            aux_chunk_seconds: 0.6,
        };
        let mut schedule = RenderSchedule::new_with_settings(9258, 60, 2, settings);
        assert_eq!(schedule.sample_end, 60);
        assert_eq!(schedule.reserved(0), Some(&(60..4659)));
        assert_eq!(schedule.reserved(1), Some(&(4659..9258)));
        for rates in [vec![900.0, 180.0], vec![120.0, 600.0], vec![100.0, 100.0]] {
            let mut schedule = RenderSchedule::new_with_settings(9258, 60, rates.len(), settings);
            let mut jobs = Vec::new();
            drain(&mut schedule, &rates, &mut jobs, 100_000);
            jobs.sort_by_key(|job| job.start);
            assert!(
                valid_coverage(jobs.clone(), 9258),
                "rates={rates:?} jobs={jobs:?}"
            );
            assert!(schedule.mux_ready);
        }

        // The primary's first reserved block uses the shortened 0.5 s chunk.
        let rates = [180.0, 180.0];
        let zeros = [0u64, 0];
        let sample = schedule.next_job(0, &rates, &zeros).unwrap();
        assert_eq!(sample, 0..60);
        schedule.completed(0, 180.0, 0.0);
        let primary_block = schedule.next_job(0, &rates, &zeros).unwrap();
        assert_eq!(primary_block, 60..150);

        // The auxiliary's first reserved block uses the 0.6 s aux chunk:
        // round(180 fps * 0.6 s) = 108 frames from the start of its region.
        let mut fresh = RenderSchedule::new_with_settings(9258, 60, 2, settings);
        assert_eq!(fresh.next_job(0, &rates, &zeros), Some(0..60));
        let aux_block = fresh.next_job(1, &rates, &zeros).unwrap();
        assert_eq!(aux_block, 4659..4767);
    }

    #[test]
    fn aux_chunk_seconds_sizes_aux_reserved_and_recovery_blocks() {
        let settings = ScheduleSettings {
            sample_seconds: 2.0,
            primary_chunk_seconds: 2.5,
            aux_chunk_seconds: 0.6,
        };
        let rates = [900.0, 180.0, 300.0];
        let zeros = [0u64; 3];
        let mut schedule = RenderSchedule::new_with_settings(9258, 60, 3, settings);
        assert_eq!(schedule.reserved(1), Some(&(3166..6212)));

        // Aux reserved block: round(180 fps * 0.6 s) = 108 frames.
        let first_aux = schedule.next_job(1, &rates, &zeros).unwrap();
        assert_eq!(first_aux, 3166..3274);
        schedule.completed(1, 180.0, 0.0);

        // Device 1 dies with its remainder; device 2 finishes its own region
        // and then picks up the recovered work.
        schedule.stop_device(1);
        let mut reserved_chunks = 0;
        let mut full_aux_chunks = 0;
        while schedule.reserved(2).is_some() {
            let job = schedule.next_job(2, &rates, &zeros).unwrap();
            let len = job.end - job.start;
            assert!(
                (1..=180).contains(&len),
                "aux reserved chunk too large: {job:?}"
            );
            if len == 180 {
                full_aux_chunks += 1;
            }
            schedule.completed(2, 300.0, 0.0);
            reserved_chunks += 1;
        }
        assert!(reserved_chunks > 0);
        assert!(full_aux_chunks > 0);

        // Aux-owned recovery: round(300 fps * 0.6 s) = 180 frames, not the
        // 2.5 s primary target (750) or a 0.5 s primary chunk (150).
        let recovered = schedule.next_job(2, &rates, &zeros).unwrap();
        assert_eq!(recovered, 3274..3454);
        assert_eq!(recovered.end - recovered.start, 180);
    }

    #[test]
    fn sample_equal_to_total_and_short_timelines() {
        for total in [1, 60, 120, 240] {
            for sample_seconds in [0.25, 2.0, 5.0, 10.0] {
                for devices in [2, 3] {
                    let settings = ScheduleSettings {
                        sample_seconds,
                        ..Default::default()
                    };
                    let mut schedule =
                        RenderSchedule::new_with_settings(total, 60, devices, settings);
                    let expected_sample = ((60.0 * sample_seconds).ceil() as u64).min(total);
                    assert_eq!(schedule.sample_end, expected_sample);
                    let rates = vec![100.0; devices];
                    if expected_sample == total {
                        let zeros = vec![0u64; devices];
                        assert_eq!(schedule.next_job(1, &rates, &zeros), None);
                        assert!(!schedule.device_running(1));
                    }
                    let mut jobs = Vec::new();
                    drain(&mut schedule, &rates, &mut jobs, 10_000);
                    jobs.sort_by_key(|job| job.start);
                    assert!(
                        valid_coverage(jobs.clone(), total),
                        "total={total} sample={sample_seconds} devices={devices} jobs={jobs:?}"
                    );
                    assert!(schedule.mux_ready);
                }
            }
        }
    }

    #[test]
    fn non_default_chunks_recover_stopped_aux() {
        let settings = ScheduleSettings {
            sample_seconds: 2.0,
            primary_chunk_seconds: 0.5,
            aux_chunk_seconds: 0.6,
        };
        for devices in [2, 3] {
            for stage in 0..4 {
                let mut schedule = RenderSchedule::new_with_settings(9258, 60, devices, settings);
                let mut rates = vec![900.0, 180.0, 300.0];
                rates.truncate(devices);
                let zeros = vec![0u64; devices];
                let mut jobs = Vec::new();
                let sample = schedule.next_job(0, &rates, &zeros).unwrap();
                if stage == 0 {
                    schedule.stop_device(1);
                    jobs.push(sample);
                    schedule.completed(0, 900.0, 0.0);
                } else {
                    let h = schedule.next_job(1, &rates, &zeros).unwrap();
                    jobs.push(h.clone());
                    if stage == 1 {
                        schedule.stop_device(1);
                        jobs.pop();
                    } else {
                        schedule.completed(1, 180.0, 0.0);
                        if stage == 2 {
                            schedule.stop_device(1);
                        }
                    }
                    jobs.push(sample);
                    schedule.completed(0, 900.0, 0.0);
                    if stage == 3 {
                        let p = schedule.next_job(0, &rates, &zeros).unwrap();
                        jobs.push(p);
                        schedule.completed(0, 900.0, 0.0);
                        schedule.stop_device(1);
                    }
                }
                drain(&mut schedule, &rates, &mut jobs, 100_000);
                jobs.sort_by_key(|job| job.start);
                assert!(
                    valid_coverage(jobs.clone(), 9258),
                    "devices={devices} stage={stage} jobs={jobs:?}"
                );
                assert!(schedule.mux_ready);
            }
        }
    }

    #[test]
    fn chunk_count_never_zero() {
        for rate in [0.0, 1.0, 60.0, 1000.0] {
            for seconds in [0.0, 0.001, 0.5, 2.0, 10.0, 1e9] {
                for remaining in [1, 2, 7, 1000] {
                    let count = RenderSchedule::chunk_count(rate, seconds, remaining);
                    assert!(
                        (1..=remaining).contains(&count),
                        "rate={rate} seconds={seconds} remaining={remaining} count={count}"
                    );
                }
                assert_eq!(RenderSchedule::chunk_count(rate, seconds, 0), 0);
            }
        }
        let settings = ScheduleSettings {
            sample_seconds: 0.25,
            primary_chunk_seconds: 0.5,
            aux_chunk_seconds: 0.5,
        };
        let mut schedule = RenderSchedule::new_with_settings(240, 60, 2, settings);
        let rates = [60.0, 60.0];
        let mut jobs = Vec::new();
        drain(&mut schedule, &rates, &mut jobs, 10_000);
        assert!(jobs.iter().all(|job| job.end > job.start));
        jobs.sort_by_key(|job| job.start);
        assert!(valid_coverage(jobs, 240));
    }
}
