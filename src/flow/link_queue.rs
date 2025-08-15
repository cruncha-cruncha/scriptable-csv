use crate::links::link::LinkPort;
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub struct LinkQueue<T> {
    closed: bool,
    // new items are pushed front, old items are popped from back
    files: VecDeque<T>,
    // key = link port (assumed to be the end of a link), value = pointer into files
    pointers: HashMap<LinkPort, usize>,
}

impl<T> LinkQueue<T> {
    pub fn new(pointers: Vec<LinkPort>) -> Self {
        LinkQueue {
            closed: false,
            files: VecDeque::new(),
            pointers: pointers.into_iter().map(|p| (p, 0)).collect(),
        }
    }

    pub fn clean(&mut self) {
        let files_len = self.files.len();
        if files_len == 0 {
            return;
        }

        let largest_pointer = self.pointers.values().max().cloned().unwrap_or(files_len);
        let diff = files_len - largest_pointer;
        for _ in 0..diff {
            self.files.pop_back();
        }
    }

    pub fn insert(&mut self, val: T) {
        debug_assert!(!self.closed, "LinkQueue is closed, cannot insert new data");
        if self.pointers.is_empty() {
            log::debug!("Dropping data inserted into a LinkQueue with no pointers");
            return;
        }
        self.files.push_front(val);
        self.pointers.iter_mut().for_each(|(_, pointer)| {
            *pointer += 1;
        });
    }

    pub fn get_next(&mut self, key: &LinkPort) -> Option<&T> {
        let pointer = self.pointers.get_mut(key);
        debug_assert!(
            !pointer.is_none(),
            "LinkQueue does not contain pointer for port: {:?}",
            key
        );

        let pointer = pointer.unwrap();
        if *pointer == 0 {
            return None;
        }

        *pointer -= 1;
        debug_assert!(
            *pointer < self.files.len(),
            "Pointer for port {:?} is out of bounds: {}",
            key,
            pointer
        );

        let value = self.files.get(*pointer);
        debug_assert!(
            value.is_some(),
            "Value should not be None at pointer {} for port {:?}",
            pointer,
            key
        );

        value
    }

    pub fn unread(&mut self, key: &LinkPort) -> bool {
        let pointer = self.pointers.get_mut(key);
        debug_assert!(
            pointer.is_some(),
            "LinkQueue does not contain pointer for port: {:?}",
            key
        );

        let pointer = pointer.unwrap();
        if *pointer == self.files.len() {
            return false;
        }

        debug_assert!(
            *pointer < self.files.len(),
            "Pointer for port {:?} is out of bounds: {}",
            key,
            pointer
        );

        *pointer += 1;
        true
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn close(&mut self) {
        self.closed = true;
    }

    #[allow(dead_code)]
    pub fn get_pointers(&self) -> HashMap<LinkPort, usize> {
        self.pointers.clone()
    }
}
