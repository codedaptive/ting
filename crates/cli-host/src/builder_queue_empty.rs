use ::server_host::builder::ProjectBuilder;

pub(crate) fn builder_queue_empty(builder: Option<&dyn ProjectBuilder>) -> bool {
    match builder {
        None => true,
        Some(builder) => builder.queue_empty().unwrap_or(false),
    }
}
