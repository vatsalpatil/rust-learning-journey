//! One task. This file doesn't know anything about lists or the keyboard.

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub text: String,
    done: bool, // private: outside this file, use the methods below
}

impl Task {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_string(), done: false }
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn toggle(&mut self) {
        self.done = !self.done; // flips true <-> false
    }
}
