# Conditions

- match_receiver stops on an authoritative miss: tests/fallback.rs::priority_miss_stops_the_search
- match_receiver permits exact lookup on an ordinary miss: tests/fallback.rs::ordinary_miss_permits_exact_but_empty_scope_skips_it
- match_receiver skips exact lookup for empty scope and proceeds to fuzzy: tests/fallback.rs::ordinary_miss_permits_exact_but_empty_scope_skips_it
- match_receiver tries the class alone for an unregistered language: tests/fallback.rs::absent_resolver_uses_class_search
- on_member: a typed miss stops guesses → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
- on_member: a typed hit wins → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
- on_member: scope separators bypass typing → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
- on_member: a class can answer an unsplit name → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
- on_member: without a split or class there is no answer → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
- on_member: an open type permits a receiver guess → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
- on_member: an enabled class outranks guesses → tests/fallback.rs::member_search_respects_typed_decisions_and_class_policy
