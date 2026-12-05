use crate::core::models::task::{Task, TaskPriority, TaskState};
use crate::core::models::{DaemonState, ResourceBudget, ResourceSnapshot};
use crate::core::task::ReadyTask;

/// Result of a scheduler invocation.
pub struct SelectionOutcome {
    pub scheduled: Vec<Task>,
    pub skipped: Vec<ReadyTask>,
}

impl SelectionOutcome {
    fn empty_with(skipped: Vec<ReadyTask>) -> Self {
        Self {
            scheduled: Vec::new(),
            skipped,
        }
    }
}

/// Scores tasks based on priority, fairness, and resource demands.
#[derive(Clone, Copy)]
pub struct Scheduler;

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    pub fn new() -> Self {
        Self
    }

    pub fn select_tasks(
        &self,
        candidates: Vec<ReadyTask>,
        _snapshot: &ResourceSnapshot,
        budget: &ResourceBudget,
        daemon_state: DaemonState,
    ) -> SelectionOutcome {
        if matches!(daemon_state, DaemonState::Paused)
            || budget.max_cpu_for_daemon <= f32::EPSILON
            || budget.max_memory_for_daemon == 0
        {
            return SelectionOutcome::empty_with(candidates);
        }
        let degraded = matches!(daemon_state, DaemonState::Degraded);
        let mut remaining_cpu = if degraded {
            (budget.max_cpu_for_daemon * 0.5).max(0.0)
        } else {
            budget.max_cpu_for_daemon
        };
        let mut remaining_mem = if degraded {
            budget.max_memory_for_daemon / 2
        } else {
            budget.max_memory_for_daemon
        };
        let mut skipped = Vec::new();
        let mut scored = Vec::new();
        for ready in candidates {
            let task = ready.task();
            if task.state != TaskState::Ready || task.in_critical_section {
                skipped.push(ready);
                continue;
            }
            if task.resource_request.cpu_cores > budget.max_cpu_for_daemon
                || task.resource_request.memory_bytes > budget.max_memory_for_daemon
            {
                skipped.push(ready);
                continue;
            }
            if degraded && !Self::allow_in_degraded(task, budget) {
                skipped.push(ready);
                continue;
            }
            let score = Self::score(task, ready.order(), budget);
            scored.push((score, ready));
        }
        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
        let mut scheduled = Vec::new();
        for (_score, ready) in scored {
            let task = ready.task();
            if task.resource_request.cpu_cores <= remaining_cpu
                && task.resource_request.memory_bytes <= remaining_mem
            {
                remaining_cpu -= task.resource_request.cpu_cores;
                remaining_mem = remaining_mem.saturating_sub(task.resource_request.memory_bytes);
                scheduled.push(ready.into_task());
            } else {
                skipped.push(ready);
            }
        }
        SelectionOutcome { scheduled, skipped }
    }

    fn allow_in_degraded(task: &Task, budget: &ResourceBudget) -> bool {
        if matches!(task.metadata.priority, TaskPriority::High) {
            return true;
        }
        let cpu_limit = (budget.max_cpu_for_daemon * 0.25).max(0.25);
        let mem_limit = budget.max_memory_for_daemon / 4;
        task.resource_request.cpu_cores <= cpu_limit
            && task.resource_request.memory_bytes <= mem_limit
    }

    fn score(task: &Task, order: u64, budget: &ResourceBudget) -> i64 {
        let priority = match task.metadata.priority {
            TaskPriority::High => 3_000,
            TaskPriority::Normal => 2_000,
            TaskPriority::Low => 1_000,
        };
        let retry_bonus = (task.retries as i64) * 50;
        let remaining_work = task
            .metadata
            .estimated_work_units
            .saturating_sub(task.work_units_completed);
        let work_bonus = (remaining_work.min(10_000) as i64) / 10;
        let cpu_fit =
            ((budget.max_cpu_for_daemon - task.resource_request.cpu_cores).max(0.0) * 100.0) as i64;
        let mem_fit_bytes = budget
            .max_memory_for_daemon
            .saturating_sub(task.resource_request.memory_bytes);
        let mem_fit = (mem_fit_bytes / (1024 * 1024)).min(10_000) as i64;
        let age_penalty = -((order.min(i64::MAX as u64)) as i64);
        priority + retry_bonus + work_bonus + cpu_fit + mem_fit + age_penalty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::resource::ResourceSnapshot;
    use crate::core::models::task::{ResourceRequest, Task, TaskMetadata, TaskPriority, TaskState};

    fn ready_task(id: &str, priority: TaskPriority, cpu: f32, mem: u64, order: u64) -> ReadyTask {
        let mut task = Task::new(
            TaskMetadata {
                task_id: id.to_string(),
                kind: "unit".into(),
                priority,
                required_template: "tmp".into(),
                labels: vec![],
                estimated_work_units: 1,
                max_run_time_sec: None,
            },
            ResourceRequest {
                cpu_cores: cpu,
                memory_bytes: mem,
                io_bytes_per_sec: None,
                wants_gpu: false,
            },
        );
        task.state = TaskState::Ready;
        ReadyTask::test_new(task, order)
    }

    #[test]
    fn scheduler_respects_budget_and_priority() {
        let scheduler = Scheduler::new();
        let snapshot = ResourceSnapshot {
            cpu_usage_percent: 10.0,
            memory_used_bytes: 0,
            memory_total_bytes: 4096,
            io_activity_score: 0.0,
            temperature_celsius: None,
            battery_level_percent: None,
            user_active: false,
            timestamp_utc: 0,
        };
        let budget = ResourceBudget {
            max_cpu_for_daemon: 2.0,
            max_memory_for_daemon: 2048,
            max_io_for_daemon: 0,
            throttled: false,
        };
        let candidates = vec![
            ready_task("a", TaskPriority::High, 1.0, 1024, 1),
            ready_task("b", TaskPriority::Low, 2.0, 2048, 0),
        ];
        let outcome = scheduler.select_tasks(candidates, &snapshot, &budget, DaemonState::Running);
        assert_eq!(outcome.scheduled.len(), 1);
        assert_eq!(outcome.scheduled[0].metadata.task_id, "a");
        assert_eq!(outcome.skipped.len(), 1);
    }

    #[test]
    fn paused_state_skips_all() {
        let scheduler = Scheduler::new();
        let snapshot = ResourceSnapshot::default();
        let budget = ResourceBudget {
            max_cpu_for_daemon: 2.0,
            max_memory_for_daemon: 4096,
            max_io_for_daemon: 0,
            throttled: false,
        };
        let candidates = vec![ready_task("a", TaskPriority::High, 1.0, 512, 0)];
        let outcome = scheduler.select_tasks(candidates, &snapshot, &budget, DaemonState::Paused);
        assert!(outcome.scheduled.is_empty());
        assert_eq!(outcome.skipped.len(), 1);
    }
}
