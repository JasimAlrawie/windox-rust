#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum TaskTab {
    #[default]
    Processes,
    Performance,
}

#[derive(Default)]
pub struct TaskManagerState {
    pub tab: TaskTab,
    pub selected_pid: Option<u32>,
    pub sort_by_pid: bool,
}
