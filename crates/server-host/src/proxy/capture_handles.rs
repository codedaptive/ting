pub(super) fn capture_handles(handles: [isize; 3]) -> Vec<isize> {
    let mut handles = handles.to_vec();
    handles.retain(|&handle| !matches!(handle, 0 | -1));
    handles.sort_unstable();
    handles.dedup();
    handles
}
