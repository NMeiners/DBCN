use crate::core::models::task::{Task, TaskPriority};
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// Wrapper around a task dequeued from the queue along with its fairness token.
#[derive(Debug)]
pub struct ReadyTask {
    order: u64,
    task: Task,
}

impl ReadyTask {
    #[cfg(test)]
    pub(crate) fn test_new(task: Task, order: u64) -> Self {
        Self { order, task }
    }

    pub fn order(&self) -> u64 {
        self.order
    }

    pub fn task(&self) -> &Task {
        &self.task
    }

    pub fn into_task(self) -> Task {
        self.task
    }

    fn into_parts(self) -> (Task, u64) {
        (self.task, self.order)
    }
}

#[derive(Clone)]
struct QueuedTask {
    order: u64,
    task: Task,
}

impl QueuedTask {
    fn priority_rank(&self) -> u8 {
        match self.task.metadata.priority {
            TaskPriority::High => 3,
            TaskPriority::Normal => 2,
            TaskPriority::Low => 1,
        }
    }
}

impl Ord for QueuedTask {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.priority_rank(), self.task.retries, Reverse(self.order)).cmp(&(
            other.priority_rank(),
            other.task.retries,
            Reverse(other.order),
        ))
    }
}

impl PartialOrd for QueuedTask {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for QueuedTask {
    fn eq(&self, other: &Self) -> bool {
        self.task.metadata.task_id == other.task.metadata.task_id
    }
}

impl Eq for QueuedTask {}

/// Priority queue implementing Pending/Ready ordering rules.
pub struct TaskQueue {
    heap: BinaryHeap<QueuedTask>,
    next_order: u64,
}

impl TaskQueue {
    pub fn new() -> Self {
        Self {
            heap: BinaryHeap::new(),
            next_order: 0,
        }
    }

    pub fn enqueue(&mut self, task: Task) {
        let order = self.allocate_order();
        self.push(task, order);
    }

    pub fn dequeue_ready(&mut self, max: usize) -> Vec<ReadyTask> {
        (0..max)
            .filter_map(|_| self.heap.pop())
            .map(|queued| ReadyTask {
                order: queued.order,
                task: queued.task,
            })
            .collect()
    }

    pub fn requeue_ready(&mut self, ready: ReadyTask) {
        let (task, order) = ready.into_parts();
        self.push(task, order);
    }

    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    fn push(&mut self, task: Task, order: u64) {
        self.heap.push(QueuedTask { order, task });
    }

    fn allocate_order(&mut self) -> u64 {
        let order = self.next_order;
        self.next_order = self.next_order.saturating_add(1);
        order
    }
}

impl Default for TaskQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::task::{ResourceRequest, TaskMetadata, TaskPriority};

    fn make_task(id: &str, priority: TaskPriority) -> Task {
        Task::new(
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
                cpu_cores: 1.0,
                memory_bytes: 512,
                io_bytes_per_sec: None,
                wants_gpu: false,
            },
        )
    }

    #[test]
    fn fifo_within_priority() {
        let mut queue = TaskQueue::new();
        queue.enqueue(make_task("first", TaskPriority::Normal));
        queue.enqueue(make_task("second", TaskPriority::Normal));
        let ready = queue.dequeue_ready(2);
        assert_eq!(ready[0].task().metadata.task_id, "first");
        assert_eq!(ready[1].task().metadata.task_id, "second");
    }

    #[test]
    fn requeue_preserves_original_order() {
        let mut queue = TaskQueue::new();
        queue.enqueue(make_task("older", TaskPriority::Low));
        queue.enqueue(make_task("newer", TaskPriority::Low));
        let mut ready = queue.dequeue_ready(1);
        let task = ready.pop().unwrap();
        queue.requeue_ready(task);
        let again = queue.dequeue_ready(1);
        assert_eq!(again[0].task().metadata.task_id, "older");
    }
}
