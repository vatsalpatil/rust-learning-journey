//! A list of tasks and everything you can do with it. No printing here, so
//! these methods could be used by any kind of program.

// `crate::` = "start from the top of this program".
use crate::task::Task;

pub struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) {
        self.tasks.push(Task::new(text));
    }

    // Tasks are numbered from 1 for people. `.checked_sub(1)` turns 0 into None
    // instead of crashing, and `.get_mut` gives None if the number is too big.
    // `?` hands that None straight back.
    pub fn toggle(&mut self, number: usize) -> Option<&Task> {
        let task = self.tasks.get_mut(number.checked_sub(1)?)?;
        task.toggle();
        Some(task)
    }

    pub fn remove(&mut self, number: usize) -> Option<Task> {
        let index = number.checked_sub(1)?;
        if index < self.tasks.len() { Some(self.tasks.remove(index)) } else { None }
    }

    // Removes all finished tasks and tells how many there were.
    pub fn clean(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|task| !task.is_done()); // keep only the unfinished ones
        before - self.tasks.len()
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn open_count(&self) -> usize {
        self.tasks.iter().filter(|task| !task.is_done()).count()
    }
}
