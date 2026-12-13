# Source content

- indexed_text distinguishes oversize, invalid UTF-8 and transport streams by name → tests/decoding.rs::indexed_text_distinguishes_oversize_lossy_text_and_transport_streams
- utf16_prefix_lossy replaces only a split surrogate → tests/decoding.rs::a_utf16_prefix_replaces_only_a_split_surrogate_pair
- hash_content gives the SHA-256 of empty and nonempty UTF-8 text → tests/decoding.rs::is_the_sha256_hex_of_the_utf8_text
