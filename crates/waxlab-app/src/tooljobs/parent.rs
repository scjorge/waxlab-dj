//! A parent job (standardize, export): its phases are tool jobs made with
//! [`super::ToolJobs::arm_phase`]. The guard publishes the parent and closes it; dropped before
//! [`ParentJob::finish`] (a panic), the parent is marked interrupted.

use super::{ToolJobSummary, ToolJobsEvent};
use crate::context::AppContext;

pub(crate) struct ParentJob {
    pub ctx: AppContext,
    pub id: String,
    finished: bool,
}

impl ParentJob {
    pub fn new(ctx: AppContext, id: String) -> ParentJob {
        ParentJob {
            ctx,
            id,
            finished: false,
        }
    }

    /// Tell every window where the parent is
    pub fn publish(&self) {
        if let Some(job) = self.ctx.tool_jobs.with(|s| s.job(&self.id)).flatten() {
            self.ctx
                .tool_jobs
                .publish(ToolJobsEvent::ToolJobUpdated { job, current: None });
        }
    }

    /// The latest job of phase `phase` (a resumed phase is the same job)
    pub fn phase(&self, phase: u32) -> Option<ToolJobSummary> {
        let children = self.ctx.tool_jobs.with(|s| s.children(&self.id)).unwrap_or_default();
        children.into_iter().filter(|c| c.phase == Some(phase)).last()
    }

    /// Close the parent with its counts (done, skipped, failed, missing)
    pub fn finish(&mut self, stopped: bool, counts: [u64; 4]) {
        self.finished = true;
        self.ctx.tool_jobs.with(|s| {
            s.set_counts(&self.id, counts)?;
            s.finish_job(&self.id, stopped)
        });
        self.publish();
    }
}

impl Drop for ParentJob {
    fn drop(&mut self) {
        if !self.finished {
            self.ctx.tool_jobs.with(|s| s.interrupt_job(&self.id));
            self.publish();
        }
    }
}
