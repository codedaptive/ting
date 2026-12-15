# cli-host-layers

- catch_up_layers skips plain indexes and current layers: tests/cases/catch_up_layers_tests.rs::catch_up_layers_asks_stale_overlays_bottom_first_and_stops_at_the_first_answer_not_caught_up
- catch_up_layers visits stale overlays from the bottom up: tests/cases/catch_up_layers_tests.rs::catch_up_layers_asks_stale_overlays_bottom_first_and_stops_at_the_first_answer_not_caught_up
- catch_up_layers stops on the first unsuccessful catch-up: tests/cases/catch_up_layers_tests.rs::catch_up_layers_asks_stale_overlays_bottom_first_and_stops_at_the_first_answer_not_caught_up
- catch_up_layers asks nothing with a zero deadline: tests/cases/catch_up_layers_tests.rs::catch_up_layers_asks_stale_overlays_bottom_first_and_stops_at_the_first_answer_not_caught_up
- layer_bases returns no bases for an unregistered root: tests/cases/layer_bases_tests.rs::layer_bases_follows_overlays_down_to_the_first_plain_index
- layer_bases ignores the base field of a plain index: tests/cases/layer_bases_tests.rs::layer_bases_follows_overlays_down_to_the_first_plain_index
- layer_bases follows overlays in descending order until a plain or missing entry: tests/cases/layer_bases_tests.rs::layer_bases_follows_overlays_down_to_the_first_plain_index
- layer_bases stops after eight bases even on a cycle: tests/cases/layer_bases_tests.rs::layer_bases_follows_overlays_down_to_the_first_plain_index
