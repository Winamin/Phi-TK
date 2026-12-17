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
    completed: [u64; 2],
    busy: [Duration; 2],
    names: [String; 2],
    dirty: bool,
}

impl Progress {
    pub fn new(total: u64, names: [String; 2]) -> Self {
        Self {
            jobs: BTreeMap::new(),
            total,
            completed: [0; 2],
            busy: [Duration::ZERO; 2],
            names,
            dirty: true,
        }
    }

    pub fn completed(&self) -> u64 {
        self.completed.iter().sum()
    }

    /// Frames contributed so far, including the in-flight work of each GPU.
    pub fn visible_frames(&self, workers: &[Option<Worker>; 2]) -> u64 {
        let frames: u64 = workers
            .iter()
            .enumerate()
            .map(|(index, worker)| {
                let active = worker.as_ref().and_then(|w| w.active.as_ref());
                self.completed[index] + active.map_or(0, |a| a.frames)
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

    pub fn publish(&mut self, workers: &[Option<Worker>; 2], schedule: &RenderSchedule) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        // Frames this GPU is expected to render: committed frames plus any
        // active block and (for the helper) the tail still reserved for it.
        // The primary owns everything the helper will not take.
        let helper_active = workers[1]
            .as_ref()
            .and_then(|w| w.active.as_ref())
            .map_or(0, |a| a.job.len());
        let helper_reserved = if schedule.helper_accepting_tail() {
            schedule.helper_tail_len()
        } else {
            0
        };
        let helper_assigned = self.completed[1] + helper_active + helper_reserved;
        let assigned = [self.total.saturating_sub(helper_assigned), helper_assigned];

        let mut frames = 0;
        let mut fps = 0.0;
        let devices = workers
            .iter()
            .enumerate()
            .map(|(index, worker)| {
                let active = worker.as_ref().and_then(|w| w.active.as_ref());
                let contributed = self.completed[index] + active.map_or(0, |a| a.frames);
                let rate = worker
                    .as_ref()
                    .filter(|_| active.is_some())
                    .map_or(0.0, |w| w.fps);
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
        info!("Multi-GPU: segment rendering finished in {:.2}s; GPU 0 {} frames, busy {:.2}s ({:.0}%); GPU 1 {} frames, busy {:.2}s ({:.0}%)",
            seconds, self.completed[0], self.busy[0].as_secs_f64(), 100.0*self.busy[0].as_secs_f64()/seconds.max(1e-9),
            self.completed[1], self.busy[1].as_secs_f64(), 100.0*self.busy[1].as_secs_f64()/seconds.max(1e-9));
    }
}
