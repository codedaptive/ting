# Conditions

- SwiftMemo::clear forgets the generation and cached supertype names: tests/clear.rs::clear_forgets_both_graph_generations_and_module_evidence
- SwiftMemo::clear forgets extensions and exported imports together: tests/clear.rs::clear_forgets_both_graph_generations_and_module_evidence
- SwiftMemo::clear leaves empty caches empty: tests/clear.rs::clear_forgets_both_graph_generations_and_module_evidence
- TsFieldMemo::clear drops class lines and positive or negative declaration caches: tests/clear.rs::field_clear_keeps_only_the_position_probe_counter
- TsFieldMemo::clear preserves the position probe counter: tests/clear.rs::field_clear_keeps_only_the_position_probe_counter
- RubyMemo::clear drops mixins and ancestry: tests/clear.rs::ruby_clear_drops_all_four_indexes
- RubyMemo::clear drops method owners and file scopes: tests/clear.rs::ruby_clear_drops_all_four_indexes
- RubyMemo::clear permits repeated resets: tests/clear.rs::ruby_clear_drops_all_four_indexes
