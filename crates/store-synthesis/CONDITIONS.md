# SQLite synthesis

- has_synthesized_edges_touching_file matches a registration site → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- A partial path does not match → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- A node endpoint also counts → graph-api/tests/contract/sync.rs::synthesis_writes
- An empty graph has no synthesized edges → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- was_synthesis_input finds a recorded path → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- Unindexed paths are excluded → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- replace_synthesized_edges counts duplicate edges separately → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- Repeated input paths count once → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- A reader refuses replacement without losing prior inputs → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- Empty replacement removes generated edges and inputs → tests/replacement.rs::registration_sites_and_inputs_follow_the_replacement
- Original edges survive a replacement → graph-api/tests/contract/sync.rs::synthesis_writes
