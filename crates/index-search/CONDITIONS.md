# Conditions

- existing matching stamp → no write: tests/sidecar.rs::only_an_existing_sidecar_stamped_with_the_content_revision_is_kept
- missing, stale or newly created sidecar → rebuild then stamp: tests/sidecar.rs::only_an_existing_sidecar_stamped_with_the_content_revision_is_kept
- second check → no work: tests/sidecar.rs::only_an_existing_sidecar_stamped_with_the_content_revision_is_kept
- failed begin → warning without commit: tests/sidecar.rs::the_first_failure_ends_the_batch_without_commit
- no files and no requested stamp → no transaction: tests/sidecar.rs::publish_changes
- stamp only → begin, revision, commit: tests/sidecar.rs::publish_changes
- replace and remove → apply in order then stamp and commit: tests/sidecar.rs::publish_changes
- empty graph → no nodes or file callbacks: tests/sidecar.rs::publish_changes
- warning text → one prefix and correct classification: tests/sidecar.rs::publish_changes
- removes database before discarding sidecar: tests/sidecar.rs::discard
- failed sidecar discard → warning: tests/sidecar.rs::discard
- failed database removal → skip sidecar: tests/sidecar.rs::discard
- NoSearchSink accepts all writes without retaining stamps → tests/sidecar.rs::a_sink_on_the_defaults_keeps_no_stamp
