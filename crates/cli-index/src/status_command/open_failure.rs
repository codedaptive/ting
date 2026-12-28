pub(super) enum OpenFailure {
    Building,
    Busy,
    Fenced,
    StaleLayer(::store::StateRead<::tool_support::handlers::OneStateAnswer>),
    Error(String),
}
