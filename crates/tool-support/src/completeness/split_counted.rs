use ::store::StateRead;

pub(crate) fn split_counted<T>(read: StateRead<(T, usize)>) -> (StateRead<T>, usize) {
    match read {
        StateRead::Read { value: (value, waiting), states } => (StateRead::Read { value, states }, waiting),
        StateRead::Unsettled { states } => (StateRead::Unsettled { states }, 0),
    }
}
