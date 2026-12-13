# Conditions

- match_receiver stops on an authoritative miss: tests/fallback.rs::priority_miss_stops_the_search
- match_receiver permits exact lookup on an ordinary miss: tests/fallback.rs::ordinary_miss_permits_exact_but_empty_scope_skips_it
- match_receiver skips exact lookup for empty scope and proceeds to fuzzy: tests/fallback.rs::ordinary_miss_permits_exact_but_empty_scope_skips_it
- match_receiver tries the class alone for an unregistered language: tests/fallback.rs::absent_resolver_uses_class_search
