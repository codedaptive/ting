pub(super) enum OpenFailure {
    Building,
    Fenced,
    StaleLayer(::store::StateRead<::tool_support::handlers::OneStateAnswer>),
    Error(String),
}
