use super::{process::Worker, protocol::Segment};
use crate::{
    multi_gpu_schedule::{valid_coverage, RenderSchedule},
    render::{DeviceProgress, IPCEvent},
};
use anyhow::{ensure, Result};
use macroquad::prelude::info;
use std::{collections::BTreeMap, time::Duration};

/// Only closed, validated segments enter this ledger. Active frames are shown
/// to the UI but can be discarded and reassigned without committing coverage.
pub(super) struct Progress {
    pub jobs: BTreeMap<u64, Segment>,
    total: u64,
    completed: Vec<u64>,
    busy: Vec<Duration>,
    names: Vec<String>,
    dirty: bool,
}

impl Progress {
    pub fn new(total: u64, names: Vec<String>) -> Self {
        let devices = names.len();
        Self {
            jobs: BTreeMap::new(),
            total,
            completed: vec![0; devices],
            busy: vec![Duration::ZERO; devices],
            names,
            dirty: true,
        }
    }

    pub fn completed(&self) -> u64 {
        self.completed.iter().sum()
    }

    /// Frames contributed so far, including the in-flight work of each GPU.
    pub fn visible_frames(&self, workers: &[Option<Worker>]) -> u64 {
        let frames: u64 = (0..self.completed.len())
            .map(|index| {
                let active = workers
                    .get(index)
                    .and_then(|worker| worker.as_ref())
                    .and_then(|worker| worker.active.as_ref());
                self.completed[index] + active.map_or(0, |active| active.frames)
            })
            .sum();
        frames.min(self.total)
    }

    pub fn is_complete(&self) -> bool {
        self.completed() == self.total
    }

    pub fn changed(&mut self) {
        self.dirty = true;
    }

    pub fn add_busy(&mut self, index: usize, elapsed: Duration) {
        self.busy[index] += elapsed;
    }

    pub fn commit(&mut self, index: usize, job: Segment, elapsed: Duration) -> Result<()> {
        ensure!(
            !self.jobs.contains_key(&job.start),
            "duplicate segment completion"
        );
        self.jobs.insert(job.start, job);
        self.completed[index] += job.len();
        self.add_busy(index, elapsed);
        ensure!(
            self.completed() <= self.total,
            "GPU workers exceeded total frames"
        );
        self.changed();
        Ok(())
    }

    pub fn publish(&mut self, workers: &[Option<Worker>], schedule: &RenderSchedule) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        // Frames each auxiliary device is expected to render: committed
        // frames plus its active block and the tail still reserved for it.
        // The primary owns everything the others will not take (including
        // recovered work and any still-unassigned remainder).
        let devices_count = self.names.len();
        let mut assigned = vec![0u64; devices_count];
        let mut auxiliary = 0u64;
        for index in 1..devices_count {
            let active = workers
                .get(index)
                .and_then(|worker| worker.as_ref())
                .and_then(|worker| worker.active.as_ref())
                .map_or(0, |active| active.job.len());
            let reserved = schedule.device_reserved_len(index);
            let value = self.completed[index]
                .saturating_add(active)
                .saturating_add(reserved);
            assigned[index] = value;
            auxiliary = auxiliary.saturating_add(value);
        }
        if devices_count > 0 {
            assigned[0] = self.total.saturating_sub(auxiliary);
        }

        let mut frames = 0;
        let mut fps = 0.0;
        let devices = (0..devices_count)
            .map(|index| {
                let worker = workers.get(index).and_then(|worker| worker.as_ref());
                let active = worker.and_then(|worker| worker.active.as_ref());
                let contributed = self.completed[index] + active.map_or(0, |a| a.frames);
                let rate = worker
                    .filter(|_| active.is_some())
                    .map_or(0.0, |worker| worker.fps);
                frames += contributed;
                fps += rate;
                DeviceProgress {
                    name: self.names[index].clone(),
                    fps: rate,
                    frames: contributed,
                    assigned: assigned[index],
                }
            })
            .collect();
        crate::ipc::client::send(IPCEvent::MultiProgress {
            frames: frames.min(self.total),
            fps,
            devices,
        });
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            valid_coverage(self.jobs.values().map(|job| job.start..job.end), self.total),
            "missing/overlapping video segments"
        );
        Ok(())
    }

    pub fn report(&self, wall: Duration) {
        let seconds = wall.as_secs_f64();
        let details = (0..self.completed.len())
            .map(|index| {
                let busy = self.busy[index].as_secs_f64();
                format!(
                    "GPU {} {} frames, busy {:.2}s ({:.0}%)",
                    index,
                    self.completed[index],
                    busy,
                    100.0 * busy / seconds.max(1e-9)
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        info!(
            "Multi-GPU: segment rendering finished in {:.2}s; {}",
            seconds, details
        );
    }
}
