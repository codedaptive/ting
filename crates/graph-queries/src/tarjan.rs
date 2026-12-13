//! `Tarjan`: the state of find_file_cycles's iterative strongly-connected-components walk.

use super::frame::Frame;

/// The walk's state, shared by every start node.
pub(super) struct Tarjan<'a> {
    pub(super) adjacency: &'a [Vec<usize>],
    pub(super) index: Vec<Option<usize>>,
    pub(super) low: Vec<usize>,
    pub(super) on_stack: Vec<bool>,
    pub(super) stack: Vec<usize>,
    pub(super) work: Vec<Frame>,
    pub(super) counter: usize,
    pub(super) components: Vec<Vec<usize>>,
}

impl Tarjan<'_> {
    /// Numbers `id` and puts it on both stacks.
    pub(super) fn enter(&mut self, id: usize) {
        self.index[id] = Some(self.counter);
        self.low[id] = self.counter;
        self.counter += 1;
        self.stack.push(id);
        self.on_stack[id] = true;
        self.work.push(Frame { id, at: 0 });
    }

    /// Pops the top frame; emits its component when it is a root, and passes its low link to its parent.
    pub(super) fn finish(&mut self) {
        let Some(Frame { id, .. }) = self.work.pop() else {
            return;
        };
        if Some(self.low[id]) == self.index[id] {
            let mut component = Vec::new();
            while let Some(popped) = self.stack.pop() {
                self.on_stack[popped] = false;
                component.push(popped);
                if popped == id {
                    break;
                }
            }
            self.components.push(component);
        }
        if let Some(parent) = self.work.last() {
            self.low[parent.id] = self.low[parent.id].min(self.low[id]);
        }
    }

    /// Follows the top frame's next target, or finishes the frame when it has none left.
    pub(super) fn step(&mut self) {
        let Some(frame) = self.work.last_mut() else {
            return;
        };
        let id = frame.id;
        let Some(&next) = self.adjacency[id].get(frame.at) else {
            self.finish();
            return;
        };
        frame.at += 1;
        match self.index[next] {
            None => self.enter(next),
            Some(next_index) if self.on_stack[next] => self.low[id] = self.low[id].min(next_index),
            Some(_) => {}
        }
    }
}
