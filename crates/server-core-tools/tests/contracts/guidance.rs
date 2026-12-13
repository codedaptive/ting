use server_core_tools::protocol::insert_bounded::insert_bounded;
use std::collections::HashMap;

#[test]
fn full_guidance_maps_clear_before_a_new_or_replacement_note() {
    for key in [42, 256] {
        let mut notes = HashMap::new();
        for i in 0..256 {
            insert_bounded(&mut notes, i, "old");
        }
        assert_eq!(notes.len(), 256);
        insert_bounded(&mut notes, key, "new");
        assert_eq!(notes, HashMap::from([(key, "new")]));
    }
}
