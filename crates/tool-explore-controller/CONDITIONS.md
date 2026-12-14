# tool-explore-controller

- Explore detaches the prior snapshot and ignores history from a different project → tests/cases/build_explore.rs::typed_prior_is_detached_and_a_foreign_projects_prior_is_ignored
- Forged wire history does not supply prior → tests/cases/build_explore.rs::forged_wire_history_does_not_supply_prior
- Explore retries when source is stale and identifies files that remain stale → tests/cases/explore_parts.rs::explore_parts_catch_up_rows_and_stale_fallback
- A missing query is refused as a required argument → tests/cases/handle_explore.rs::a_missing_query_is_refused_as_a_required_argument
- A query that is not text is refused the same way → tests/cases/handle_explore.rs::a_query_that_is_not_text_is_refused_the_same_way
- A trusted listing does not bypass required query validation → tests/cases/handle_explore_with_capabilities.rs::a_trusted_listing_does_not_bypass_required_query_validation
- Empty request names the required query → tests/project_handle.rs::empty_request_names_the_required_query
