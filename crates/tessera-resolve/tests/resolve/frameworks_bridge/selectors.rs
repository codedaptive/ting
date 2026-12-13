use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("set_name_tries_the_raw_setter_keyword_before_the_property_base_name", || {
        let setter = hand_node(NodeKind::Method, "setName", "setName", "Sources/Person.swift", Language::Swift, 1);
        let getter = hand_node(NodeKind::Method, "name", "name", "Sources/Person.swift", Language::Swift, 2);
        assert_eq!(
            answer_in(
                &[("Sources/Person.swift", "@objc func setName(_ n: String) {}\n@objc func name() {}\n")],
                &[setter.clone(), getter],
                "setName:",
                Language::Objc
            ),
            Some((setter.id.clone(), 0.6))
        );
    }),
    ("table_view_reaches_its_base_name_for_a_multi_keyword_selector", || {
        let table = swift_method("tableView", "Sources/Table.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Table.swift", "@objc func tableView(_ t: UITableView, didSelectRowAt p: IndexPath) {}\n")],
                &[table.clone()],
                "tableView:didSelectRowAtIndexPath:",
                Language::Objc
            ),
            Some((table.id.clone(), 0.6))
        );
    }),
    ("play_by_reaches_the_swift_play_with_an_unlabelled_first_parameter", || {
        let play = swift_method("play", "Sources/Play.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Play.swift", "@objc func play(_ song: String, by artist: String) {}\n")],
                &[play.clone()],
                "play:by:",
                Language::Objc
            ),
            Some((play.id.clone(), 0.6))
        );
    }),
    ("play_with_song_by_reaches_the_swift_play_with_a_labelled_first_parameter", || {
        let play = swift_method("play", "Sources/Play.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Play.swift", "@objc func play(song: String, by artist: String) {}\n")],
                &[play.clone()],
                "playWithSong:by:",
                Language::Objc
            ),
            Some((play.id.clone(), 0.6))
        );
    }),
    ("object_for_key_and_fetch_entry_for_key_reach_their_preposition_bases", || {
        let object = swift_method("object", "Sources/Store.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Store.swift", "@objc func object(forKey key: String) -> Any? { nil }\n")],
                &[object.clone()],
                "objectForKey:",
                Language::Objc
            ),
            Some((object.id.clone(), 0.6))
        );
        let fetch = swift_method("fetchEntry", "Sources/Cache.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Cache.swift", "@objc func fetchEntry(forKey key: String) {}\n")],
                &[fetch.clone()],
                "fetchEntryForKey:",
                Language::Objc
            ),
            Some((fetch.id.clone(), 0.6))
        );
    }),
    ("image_named_in_bundle_has_no_image_candidate_but_its_own_base_name_is_reached", || {
        let image = swift_method("image", "Sources/Image.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Image.swift", "@objc func image(named n: String, in b: Bundle) {}\n")],
                &[image],
                "imageNamed:inBundle:",
                Language::Objc
            ),
            None
        );
        let image_named = swift_method("imageNamed", "Sources/Image.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Image.swift", "@objc func imageNamed(_ n: String, inBundle b: Bundle) {}\n")],
                &[image_named.clone()],
                "imageNamed:inBundle:",
                Language::Objc
            ),
            Some((image_named.id.clone(), 0.6))
        );
    }),
    ("a_selector_without_a_preposition_and_a_bare_empty_or_colon_only_name_follow_the_fork", || {
        let play = swift_method("play", "Sources/Play.swift", 1);
        let files = [("Sources/Play.swift", "@objc func play(_ s: String) {}\n")];
        assert_eq!(answer_in(&files, &[play.clone()], "play:", Language::Objc), Some((play.id.clone(), 0.6)));
        assert_eq!(answer_in(&files, &[play.clone()], "play", Language::Objc), None, "a bare name has no colon");
        assert_eq!(answer_in(&files, &[play.clone()], "", Language::Objc), None, "an empty name");
        assert_eq!(answer_in(&files, &[play], ":", Language::Objc), None, "a colon alone has no keyword");
    }),
    ("a_receiver_prefix_is_stripped_in_both_directions", || {
        let fetch = swift_method("fetchEntry", "Sources/Cache.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Cache.swift", "@objc func fetchEntry(forKey k: String) {}\n")],
                &[fetch.clone()],
                "cache.fetchEntryForKey:",
                Language::Objc
            ),
            Some((fetch.id.clone(), 0.6))
        );
        let objc = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
        assert_eq!(
            answer_in(&[("Sources/Cache.m", CACHE_M)], &[objc.clone()], "cache.fetchEntry", Language::Swift),
            Some((objc.id.clone(), 0.6))
        );
    }),
];
