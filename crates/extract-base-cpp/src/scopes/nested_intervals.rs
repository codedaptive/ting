/// Intervals that nest properly, added in order of their opening offset, each holding a value. Interval `k` is
/// `(opens[k], closes[k])` with `values[k]`, inside interval `parents[k]` (None at the top). `NestedIntervals::add`
/// keeps the four in step.
#[derive(Debug, Clone, PartialEq)]
pub struct NestedIntervals<T> {
    /// Each interval's opening offset, ascending.
    pub(crate) opens: Vec<usize>,
    /// Each interval's closing offset.
    pub(crate) closes: Vec<usize>,
    /// The interval each one lies in.
    pub(crate) parents: Vec<Option<usize>>,
    /// Each interval's value.
    pub(crate) values: Vec<T>,
}

impl<T> NestedIntervals<T> {
    /// Adds the interval `(open, close)` holding `value`. One that is empty, opens at or before the last one added,
    /// or crosses one that holds it, is refused (false).
    pub fn add(&mut self, open: usize, close: usize, value: T) -> bool {
        if close <= open || self.opens.last().is_some_and(|&last| open <= last) {
            return false;
        }
        let parent = self.innermost(open);
        if parent.is_some_and(|p| close >= self.closes[p]) {
            return false;
        }
        self.opens.push(open);
        self.closes.push(close);
        self.parents.push(parent);
        self.values.push(value);
        true
    }
}

impl<T: Clone> NestedIntervals<T> {
    /// The values of the intervals holding `offset` (open < offset < close), outermost first.
    pub fn at(&self, offset: usize) -> Vec<T> {
        let mut out = Vec::new();
        let mut k = self.innermost(offset);
        while let Some(i) = k {
            out.push(self.values[i].clone());
            k = self.parents[i];
        }
        out.reverse();
        out
    }
}

impl<T> NestedIntervals<T> {
    /// The innermost interval holding `offset` (open < offset < close): the last one opening before it, or one of
    /// those around that one; None when no interval holds it.
    pub(crate) fn innermost(&self, offset: usize) -> Option<usize> {
        let mut k = self.opens.partition_point(|&o| o < offset).checked_sub(1);
        while let Some(i) = k {
            if self.closes[i] > offset {
                break;
            }
            k = self.parents[i];
        }
        k
    }
}

impl<T> NestedIntervals<T> {
    /// No intervals.
    pub fn new() -> Self {
        Self {
            opens: Vec::new(),
            closes: Vec::new(),
            parents: Vec::new(),
            values: Vec::new(),
        }
    }
}
