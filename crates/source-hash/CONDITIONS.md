# Indexed content hashes

- hash_content returns lowercase SHA-256 of UTF-8 text → tests/bytes.rs::utf8_and_empty_text
- hash_content accepts empty input → tests/bytes.rs::utf8_and_empty_text
- has_mpeg_ts_extension accepts a case-insensitive .ts with a stem only → tests/content.rs::packets
- is_mpeg_transport_stream requires sixteen aligned sync bytes → tests/content.rs::packets
- is_mpeg_transport_stream accepts exactly 1/64 control bytes and rejects one fewer → tests/content.rs::packets
- indexed_text substitutes the size stamp for absent bytes → tests/content.rs::indexed_bytes
- indexed_text rejects transport streams only at a .ts path → tests/content.rs::indexed_bytes
- indexed_text decodes empty and invalid UTF-8 lossily → tests/content.rs::indexed_bytes
- oversize_stamp formats zero through the largest byte count → tests/content.rs::stamps_and_hash_input
- indexed_hash_input requests contents through the inclusive limit → tests/content.rs::stamps_and_hash_input
- indexed_hash_input never requests contents above the limit → tests/content.rs::stamps_and_hash_input
- indexed_hash uses the size stamp above the limit → tests/content.rs::indexed_bytes
- indexed_hash hashes empty and lossily decoded text within the limit → tests/content.rs::indexed_bytes
