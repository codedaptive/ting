# Conditions

- match_reference skips unrelated registrations and respects an exclusive miss: tests/dispatch.rs::first_owner_can_refuse_before_qualified_lookup
- match_reference skips receiver search after a qualified hit: tests/dispatch.rs::qualified_hit_skips_receiver_and_still_crosses_gate
- match_reference does not retry a rejected target: tests/dispatch.rs::qualified_hit_skips_receiver_and_still_crosses_gate
- match_reference uses the common searches without a registration: tests/dispatch.rs::missing_registration_still_uses_common_searches
- match_reference disables fuzzy lookup with no registration: tests/dispatch.rs::missing_registration_still_uses_common_searches
- A registered rule can enable fuzzy lookup → tests/dispatch.rs::registered_rule_controls_fuzzy_lookup
