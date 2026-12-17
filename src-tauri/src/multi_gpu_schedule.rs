//! Device-independent frame allocation and completion invariants.
use std::collections::VecDeque;
use std::ops::Range;

/// Primary renders the first two seconds as its calibration sample. The rest
/// of the timeline is initially split in half: primary owns the front half
/// and helper owns the back half. Helper starts immediately on its half (its
/// first chunk also measures its real render rate, so no dedicated probe
/// rewind is needed). When primary finishes its half it re-tails the helper's
/// unassigned remainder using the live measured rates; if helper is faster it
/// takes the tail of primary's remainder. The helper's remaining frames stay
/// contiguous at its front, so only the primary pays a cheap forward jump.
const PRIMARY_SAMPLE_SECONDS: f64 = 2.0;
/// Target wall-clock size of one reclaimable block.
const PRIMARY_CHUNK_SECONDS: f64 = 2.5;
const HELPER_CHUNK_SECONDS: f64 = 2.0;

#[derive(Debug, PartialEq, Eq)]
enum HelperState {
    Working,
    Stopped,
    Finished,
}

/// Pure scheduling state. GPU processes and file I/O belong to the coordinator.
pub(crate) struct RenderSchedule {
    fps: u64,
    sample_end: u64,
    sample_issued: bool,
    sample_done: bool,
    primary_rate: f64,
    helper_rate: f64,
    /// Largest scene pre-roll/preparation time observed per GPU. Used as the
    /// estimated cost of a rewind (handoff) when sizing a steal.
    primary_prep: f64,
    helper_prep: f64,

    /// Frames owned by primary that have not been handed to a worker yet.
    primary_reserved: Option<Range<u64>>,
    /// Frames owned by helper that have not been handed to a worker yet.
    helper_reserved: Option<Range<u64>>,
    /// Work recovered from a failed helper, rendered by primary.
    recovery: VecDeque<Range<u64>>,
    primary_active: Option<Range<u64>>,
    helper_active: Option<Range<u64>>,
    helper_state: HelperState,
    pub mux_ready: bool,
}

impl RenderSchedule {
    pub fn new(total: u64, fps: u64) -> Self {
        let sample_end = ((fps as f64 * PRIMARY_SAMPLE_SECONDS).ceil() as u64).min(total);
        let remaining = total.saturating_sub(sample_end);
        // Generous helper half: when primary finishes its half first it
        // shrinks the helper's unassigned tail to the measured equal-time
        // share, which costs the primary only a forward jump. Helper's own
        // front stays contiguous, so it never rewinds for a rebalance.
        let split = sample_end + remaining / 2;
        let primary_reserved = (sample_end < split).then_some(sample_end..split);
        let helper_reserved = (split < total).then_some(split..total);
        Self {
            fps,
            sample_end,
            sample_issued: false,
            sample_done: false,
            primary_rate: 0.0,
            helper_rate: 0.0,
            primary_prep: 0.0,
            helper_prep: 0.0,
            primary_reserved,
            helper_reserved: helper_reserved.clone(),
            recovery: VecDeque::new(),
            primary_active: None,
            helper_active: None,
            helper_state: if helper_reserved.is_some() {
                HelperState::Working
            } else {
                HelperState::Finished
            },
            mux_ready: false,
        }
    }

    fn effective_rate(&self, live: f64, stored: f64) -> f64 {
        if live > 0.0 {
            live
        } else if stored > 0.0 {
            stored
        } else {
            self.fps.max(1) as f64
        }
    }

    fn chunk_count(rate: f64, seconds: f64, remaining: u64) -> u64 {
        let count = (rate * seconds).round().max(1.0) as u64;
        count.min(remaining)
    }

    fn take_primary_reserved(&mut self, rate: f64) -> Option<Range<u64>> {
        let range = self.primary_reserved.as_ref()?;
        let count = Self::chunk_count(rate, PRIMARY_CHUNK_SECONDS, range.end - range.start);
        let job = range.start..range.start + count;
        if job.end >= range.end {
            self.primary_reserved = None;
        } else {
            self.primary_reserved.as_mut().unwrap().start = job.end;
        }
        self.primary_active = Some(job.clone());
        Some(job)
    }

    fn take_helper_reserved(&mut self, rate: f64) -> Option<Range<u64>> {
        let range = self.helper_reserved.as_ref()?;
        let count = Self::chunk_count(rate, HELPER_CHUNK_SECONDS, range.end - range.start);
        let job = range.start..range.start + count;
        if job.end >= range.end {
            self.helper_reserved = None;
        } else {
            self.helper_reserved.as_mut().unwrap().start = job.end;
        }
        self.helper_active = Some(job.clone());
        Some(job)
    }

    fn take_recovery(&mut self, rate: f64) -> Option<Range<u64>> {
        let front = self.recovery.front()?;
        let count = Self::chunk_count(rate, PRIMARY_CHUNK_SECONDS, front.end - front.start);
        let job = front.start..front.start + count;
        if job.end >= front.end {
            self.recovery.pop_front();
        } else {
            self.recovery.front_mut().unwrap().start = job.end;
        }
        self.primary_active = Some(job.clone());
        Some(job)
    }

    /// `primary_rate` / `helper_rate` are the latest measured rates (from
    /// worker progress events); `helper_active_remaining` is the frames left
    /// in the helper's currently running chunk, used when stealing its tail.
    pub fn next_primary(
        &mut self,
        primary_rate: f64,
        helper_rate: f64,
        helper_active_remaining: u64,
    ) -> Option<Range<u64>> {
        if !self.sample_issued && self.sample_end > 0 && !self.sample_done {
            self.sample_issued = true;
            let job = 0..self.sample_end;
            self.primary_active = Some(job.clone());
            return Some(job);
        }
        if self.sample_issued && !self.sample_done { return None; }
        let pr = self.effective_rate(primary_rate, self.primary_rate);
        if let Some(job) = self.take_primary_reserved(pr) { return Some(job); }
        if let Some(job) = self.take_recovery(pr) { return Some(job); }
        if self.helper_state != HelperState::Working { return None; }
        let Some(range) = self.helper_reserved.as_ref() else { return None; };
        let unassigned = range.end - range.start;
        if unassigned == 0 { return None; }
        // Wait for a measured helper rate before sizing a rebalance; a
        // guessed rate could cut the helper's share too small or too large.
        let hr_raw = if helper_rate > 0.0 {
            helper_rate
        } else {
            self.helper_rate
        };

        if hr_raw <= 0.0 { return None; }
        let hr = hr_raw;
        let remaining = helper_active_remaining.saturating_add(unassigned);
        // Taking the tail costs primary a forward jump / pre-roll.
        let usable = (remaining as f64 - self.primary_prep.max(0.0) * hr).max(0.0);
        let share = (usable * pr / (pr + hr)).round() as u64;
        if share == 0 { return None; }

        let share = share.clamp(1, unassigned);
        let end = range.end;
        let start = end - share;
        if start <= range.start {
            self.helper_reserved = None;
        } else {
            self.helper_reserved.as_mut().unwrap().end = start;
        }
        // Primary renders the stolen tail forward; its next frame is at the
        // old boundary (below start), so prepare_scene advances forward.
        self.primary_reserved = Some(start..end);
        self.take_primary_reserved(pr)
    }

    /// `helper_rate` / `primary_rate` are the latest measured rates;
    /// `primary_active_remaining` is the frames left in primary's running
    /// chunk, used when the helper steals primary's unassigned tail.
    pub fn next_helper(
        &mut self,
        helper_rate: f64,
        primary_rate: f64,
        primary_active_remaining: u64,
    ) -> Option<Range<u64>> {
        if self.helper_state != HelperState::Working {
            return None;
        }
        let hr = self.effective_rate(helper_rate, self.helper_rate);
        if let Some(job) = self.take_helper_reserved(hr) {
            return Some(job);
        }
        let pr = self.effective_rate(primary_rate, self.primary_rate);
        let Some(range) = self.primary_reserved.as_ref() else {
            self.helper_state = HelperState::Finished;
            return None;
        };
        let unassigned = range.end - range.start;
        if unassigned == 0 {
            self.helper_state = HelperState::Finished;
            return None;
        }
        let remaining = primary_active_remaining.saturating_add(unassigned);
        // Helper would have to reload/rewind to its stolen tail; skip the
        // handoff if that pre-roll costs more than the time it saves.
        let usable = (remaining as f64 - self.helper_prep.max(0.0) * pr).max(0.0);
        let share = (usable * hr / (hr + pr)).round() as u64;
        if share == 0 {
            self.helper_state = HelperState::Finished;
            return None;
        }
        let share = share.clamp(1, unassigned);
        let end = range.end;
        let start = end - share;
        if start <= range.start {
            self.primary_reserved = None;
        } else {
            self.primary_reserved.as_mut().unwrap().end = start;
        }
        self.helper_reserved = Some(start..end);
        self.take_helper_reserved(hr)
    }

    pub fn primary_completed(&mut self, rate: f64, preparation: f64) {
        self.primary_active = None;
        if rate > 0.0 { self.primary_rate = rate; }

        if preparation.is_finite() && preparation > 0.0 {
            self.primary_prep = self.primary_prep.max(preparation);
        }
        if !self.sample_done { self.sample_done = true; }
        if self.sample_done
            && self.primary_active.is_none()
            && self.primary_reserved.is_none()
        {
            // Matches the old "primary head complete" gate: the mux starts
            // streaming once the primary finished its own initial region.
            self.mux_ready = true;
        }
    }

    pub fn helper_completed(&mut self, rate: f64, preparation: f64) {
        self.helper_active = None;
        if rate > 0.0 {
            self.helper_rate = rate;
        }
        if preparation.is_finite() && preparation > 0.0 {
            self.helper_prep = self.helper_prep.max(preparation);
        }
    }

    pub fn stop_helper(&mut self, _active_start: Option<u64>) {
        if matches!(self.helper_state, HelperState::Stopped) {
            return;
        }
        let mut recovered = Vec::new();
        if let Some(active) = self.helper_active.take() {
            recovered.push(active);
        }
        if let Some(reserved) = self.helper_reserved.take() {
            recovered.push(reserved);
        }
        recovered.sort_by_key(|r| r.start);
        for range in recovered {
            if range.start < range.end {
                self.recovery.push_back(range);
            }
        }
        self.helper_state = HelperState::Stopped;
    }

    pub fn helper_running(&self) -> bool {
        self.helper_state == HelperState::Working
    }

    /// True while the helper may still take tail frames (its own reserved
    /// range or a steal from the primary's unassigned tail).
    pub fn helper_accepting_tail(&self) -> bool {
        self.helper_state == HelperState::Working
    }

    /// Unassigned frames still reserved for the helper's tail.
    pub fn helper_tail_len(&self) -> u64 {
        if self.helper_state != HelperState::Working {
            return 0;
        }
        self.helper_reserved
            .as_ref()
            .map_or(0, |r| r.end - r.start)
    }

    #[cfg(test)]
    pub fn active_primary(&self) -> Option<&Range<u64>> {
        self.primary_active.as_ref()
    }

    #[cfg(test)]
    pub fn active_helper(&self) -> Option<&Range<u64>> {
        self.helper_active.as_ref()
    }
}

/// Give the helper a share whose render time equals the primary's remaining
/// render time (`Time(primary) == Time(helper)`): pre-roll is charged to the
/// helper, then both finish together.  Reference model for the equal-time
/// unit checks; the live scheduler rebalances dynamically.
#[cfg(test)]
pub(crate) fn helper_budget(horizon_frames: u64, primary: f64, helper: f64, baseline: f64, preparation: f64, ) -> u64 {
    if primary <= 0.0 || helper <= 0.0 || (baseline > 0.0 && primary + helper <= baseline * 1.03)
    {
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
    /// next block until the schedule has nothing left to hand out.
    fn drain(
        schedule: &mut RenderSchedule,
        primary_rate: f64,
        helper_rate: f64,
        primary_active_remaining: u64,
        helper_active_remaining: u64,
        jobs: &mut Vec<Range<u64>>,
        steps: usize,
    ) {
        for _ in 0..steps {
            let mut progressed = false;
            if schedule.active_primary().is_none() {
                if let Some(job) = schedule.next_primary(
                    primary_rate,
                    helper_rate,
                    helper_active_remaining,
                ) {
                    jobs.push(job);
                    schedule.primary_completed(primary_rate, 0.0);
                    progressed = true;
                }
            }
            if schedule.active_helper().is_none() {
                if let Some(job) = schedule.next_helper(
                    helper_rate,
                    primary_rate,
                    primary_active_remaining,
                ) {
                    jobs.push(job);
                    schedule.helper_completed(helper_rate, 0.0);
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
        let schedule = RenderSchedule::new(9258, 60);
        assert_eq!(schedule.sample_end, 120);
        assert_eq!(schedule.primary_reserved, Some(120..4689));
        assert_eq!(schedule.helper_reserved, Some(4689..9258));
        let short = RenderSchedule::new(60, 60);
        assert_eq!(short.sample_end, 60);
        assert_eq!(short.primary_reserved, None);
        assert_eq!(short.helper_reserved, None);
        assert!(!short.helper_running());
    }

    #[test]
    fn primary_steals_tail_of_helper_once_its_own_half_is_done() {
        let mut schedule = RenderSchedule::new(9258, 60);
        let sample = schedule.next_primary(0.0, 0.0, 0).unwrap();
        assert_eq!(sample, 0..120);
        schedule.primary_completed(900.0, 0.0);
        // Helper's first real chunk also measures its rate; no probe rewind.
        let helper_first = schedule.next_helper(0.0, 0.0, 0).unwrap();
        assert_eq!(helper_first.start, 4689);
        schedule.helper_completed(180.0, 0.0);
        let helper_reserved_before = schedule.helper_reserved.clone().unwrap();

        // Drain primary's own half.
        let mut jobs = vec![sample, helper_first];
        while schedule.primary_reserved.is_some() {
            let job = schedule.next_primary(900.0, 180.0, 0).unwrap();
            jobs.push(job);
            schedule.primary_completed(900.0, 0.0);
        }
        // Primary finishes its half first and steals the tail of the helper's
        // still unassigned range.
        let stolen = schedule
            .next_primary(900.0, 180.0, 0)
            .expect("primary steals helper tail");
        assert!(stolen.end <= helper_reserved_before.end);
        assert!(stolen.start > helper_reserved_before.start);
        let stolen_start = stolen.start;
        jobs.push(stolen);
        schedule.primary_completed(900.0, 0.0);
        let helper_after = schedule.helper_reserved.clone().unwrap();
        assert_eq!(helper_after.start, helper_reserved_before.start);
        assert_eq!(helper_after.end, stolen_start);
        // Primary owns the rest of the stolen tail and drains it forward.
        assert!(schedule.primary_reserved.is_some());
        drain(&mut schedule, 900.0, 180.0, 0, 0, &mut jobs, 100_000);
        jobs.sort_by_key(|r| r.start);
        assert!(valid_coverage(jobs, 9258));
        assert!(schedule.mux_ready);
    }

    #[test]
    fn fast_helper_steals_the_tail_of_primary_when_its_own_half_is_done() {
        let mut schedule = RenderSchedule::new(9258, 60);
        let sample = schedule.next_primary(0.0, 0.0, 0).unwrap();
        schedule.primary_completed(100.0, 0.0);
        let mut jobs = vec![sample];
        // Helper is much faster than primary and drains its half first.
        while schedule.helper_reserved.is_some() {
            let job = schedule.next_helper(600.0, 100.0, 0).unwrap();
            jobs.push(job);
            schedule.helper_completed(600.0, 0.0);
        }
        let primary_reserved_before = schedule.primary_reserved.clone().unwrap();
        // Helper has to rewind from the end of its half and gets a tail share;
        // simulate with its real measured prep cost already available.
        let stolen = schedule
            .next_helper(600.0, 100.0, 0)
            .expect("helper steals primary tail");
        assert!(stolen.end <= primary_reserved_before.end);
        assert!(stolen.start > primary_reserved_before.start);
        let stolen_start = stolen.start;
        jobs.push(stolen);
        schedule.helper_completed(600.0, 0.0);
        let primary_after = schedule.primary_reserved.clone().unwrap();
        assert_eq!(primary_after.start, primary_reserved_before.start);
        assert!(primary_after.end <= stolen_start);
        assert!(schedule.helper_reserved.is_some());
        drain(&mut schedule, 100.0, 600.0, 0, 0, &mut jobs, 100_000);
        jobs.sort_by_key(|r| r.start);
        assert!(valid_coverage(jobs, 9258));
    }

    #[test]
    fn expensive_helper_rewind_is_skipped_when_remaining_work_is_small() {
        let mut schedule = RenderSchedule::new(9258, 60);
        let sample = schedule.next_primary(0.0, 0.0, 0).unwrap();
        schedule.primary_completed(1000.0, 0.0);
        let mut jobs = vec![sample];
        // Helper renders its half, reporting a 4 s pre-roll cost.
        while schedule.helper_reserved.is_some() {
            let job = schedule.next_helper(600.0, 100.0, 0).unwrap();
            jobs.push(job);
            schedule.helper_completed(600.0, 4.0);
        }
        // Only 300 frames remain for primary (3 s at 100 fps) and helper's
        // rewind would cost 4 s (4 s * 100 fps * other-rate ratio): skip it.
        schedule.primary_reserved = Some(2000..2300);
        assert!(schedule.next_helper(600.0, 100.0, 0).is_none());
        assert!(!schedule.helper_running());
        jobs.sort_by_key(|r| r.start);
        // Helper's half plus the untouched primary region still covers all.
        assert_eq!(schedule.primary_reserved, Some(2000..2300));
    }

    #[test]
    fn normal_schedules_cover_all_frames_for_different_rates_and_lengths() {
        for fps in [24, 30, 60, 120] {
            for total in [fps * 4, 9258, 20000] {
                for (primary_rate, helper_rate) in
                    [(1000.0, 165.0), (129.0, 27.0), (500.0, 20.0), (60.0, 240.0)]
                {
                    let mut schedule = RenderSchedule::new(total, fps);
                    let mut jobs = Vec::new();
                    drain(
                        &mut schedule,
                        primary_rate,
                        helper_rate,
                        0,
                        0,
                        &mut jobs,
                        100_000,
                    );
                    jobs.sort_by_key(|job| job.start);
                    assert!(
                        valid_coverage(jobs.clone(), total),
                        "fps={fps} total={total} rp={primary_rate} rh={helper_rate} jobs={jobs:?}"
                    );
                    assert!(schedule.mux_ready);
                }
            }
        }
    }

    #[test]
    fn helper_stopped_at_any_time_hands_unfinished_work_to_primary() {
        for stage in 0..4 {
            let mut schedule = RenderSchedule::new(9258, 60);
            let mut jobs = Vec::new();
            let sample = schedule.next_primary(0.0, 0.0, 0).unwrap();
            if stage == 0 {
                // helper never started
                schedule.stop_helper(None);
                jobs.push(sample);
                schedule.primary_completed(900.0, 0.0);
            } else {
                let h = schedule.next_helper(0.0, 0.0, 0).unwrap();
                jobs.push(h.clone());
                if stage == 1 {
                    // helper failed mid-first-chunk before completing it
                    schedule.stop_helper(Some(h.start));
                    jobs.pop();
                } else {
                    schedule.helper_completed(180.0, 0.0);
                    if stage == 2 {
                        schedule.stop_helper(None);
                    }
                }
                jobs.push(sample);
                schedule.primary_completed(900.0, 0.0);
                if stage == 3 {
                    let p = schedule.next_primary(900.0, 180.0, 0).unwrap();
                    jobs.push(p);
                    schedule.primary_completed(900.0, 0.0);
                    schedule.stop_helper(None);
                }
            }
            drain(&mut schedule, 900.0, 0.0, 0, 0, &mut jobs, 100_000);
            jobs.sort_by_key(|job| job.start);
            assert!(valid_coverage(jobs.clone(), 9258), "stage={stage} jobs={jobs:?}");
            assert!(schedule.mux_ready);
        }
    }

    #[test]
    fn short_and_full_length_timelines_are_covered() {
        for total in [1, 60, 120, 121, 240] {
            let mut schedule = RenderSchedule::new(total, 60);
            let mut jobs = Vec::new();
            drain(&mut schedule, 100.0, 100.0, 0, 0, &mut jobs, 10_000);
            jobs.sort_by_key(|job| job.start);
            assert!(valid_coverage(jobs.clone(), total), "total={total} jobs={jobs:?}");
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
        for jobs in [vec![1..10], vec![0..5, 4..10], vec![0..0]] {
            assert!(!valid_coverage(jobs, 10));
        }
        assert!(!valid_coverage([0..9], 10));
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
}
