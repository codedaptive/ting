pub(super) struct ParentPlace<'a> {
    pub(super) moved: &'a dyn Fn(&str) -> bool,
    pub(super) in_scope: &'a dyn Fn(&str) -> bool,
    pub(super) in_scope_now: &'a dyn Fn(&str) -> bool,
}
