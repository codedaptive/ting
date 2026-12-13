use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_bridge_candidate_is_the_one_first_by_file_then_line_whatever_the_index_order", || {
        // `play:` (A.m, line 9) and `playWithSong:` (B.m, line 5) both bridge to the Swift base name `play`. Both files are
        // indexed, so both candidates are in the map.
        let ctx = with_nodes(
            &[("Sources/A.m", PLAY_ON_NINE), ("Sources/B.m", PLAY_WITH_SONG_ON_FIVE)],
            vec![
                hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/B.m", Language::Objc, 5),
                hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9),
            ],
        );
        assert_eq!(
            bridge_answer("play", Language::Swift, "Sources/Caller.swift", &ctx),
            Some(("Sources/A.m:play:".into(), 0.6))
        );
    }),
    ("the_first_candidate_is_the_same_node_by_id_for_either_index_order", || {
        let play_a = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9);
        let play_b = hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/B.m", Language::Objc, 5);
        let files = [("Sources/A.m", PLAY_ON_NINE), ("Sources/B.m", PLAY_WITH_SONG_ON_FIVE)];
        let bridge = bridge();
        let from_b = with_nodes(&files, vec![play_b.clone(), play_a.clone()]);
        let from_a = with_nodes(&files, vec![play_a.clone(), play_b.clone()]);
        assert_eq!(
            bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &from_b),
            Some((play_a.id.clone(), 0.6))
        );
        assert_eq!(
            bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &from_a),
            Some((play_a.id.clone(), 0.6))
        );
    }),
    ("candidates_on_one_line_of_one_file_keep_the_index_order", || {
        let play = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9);
        let play_with = hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/A.m", Language::Objc, 9);
        // Both declarations are written on line 9.
        let files = [(
            "Sources/A.m",
            "@implementation A\n\n\n\n\n\n\n\n- (void)play:(id)s { } - (void)playWithSong:(id)s { }\n@end\n",
        )];
        let bridge = bridge();
        let first_play = with_nodes(&files, vec![play.clone(), play_with.clone()]);
        let first_play_with = with_nodes(&files, vec![play_with.clone(), play.clone()]);
        assert_eq!(
            bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &first_play),
            Some((play.id.clone(), 0.6))
        );
        assert_eq!(
            bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &first_play_with),
            Some((play_with.id.clone(), 0.6))
        );
    }),
    ("of_two_candidates_in_one_file_the_earlier_line_is_first_whatever_the_index_order", || {
        // `playWithSong:` (line 2) and `play:` (line 4) of one file both bridge to `play`; the later one is indexed first.
        let early = hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/A.m", Language::Objc, 2);
        let late = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 4);
        let files = [(
            "Sources/A.m",
            "@implementation A\n- (void)playWithSong:(id)s { }\n\n- (void)play:(id)s { }\n@end\n",
        )];
        let bridge = bridge();
        let reversed = with_nodes(&files, vec![late.clone(), early.clone()]);
        let ordered = with_nodes(&files, vec![early.clone(), late]);
        for ctx in [&reversed, &ordered] {
            assert_eq!(
                bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", ctx),
                Some((early.id.clone(), 0.6))
            );
        }
    }),
    ("one_bridge_answers_each_context_by_its_own_nodes_across_reuse_and_clear_caches", || {
        // Two contexts hold the same file names and a `play:` method on different lines, so their node IDs differ.
        let early = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9);
        let late = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 2);
        let one = with_nodes(&[("Sources/A.m", PLAY_ON_NINE)], vec![early.clone()]);
        let two = with_nodes(&[("Sources/A.m", PLAY_ON_TWO)], vec![late.clone()]);
        let shared = bridge();
        let ask = |ctx: &MemoryContext| bridge_target(shared.as_ref(), "play", Language::Swift, "Sources/Caller.swift", ctx);
        assert_eq!(ask(&one), Some((early.id.clone(), 0.6)));
        assert_eq!(ask(&two), Some((late.id.clone(), 0.6)));
        assert_eq!(ask(&one), Some((early.id.clone(), 0.6)), "a repeat answers from the same context");
        shared.clear_caches();
        assert_eq!(ask(&two), Some((late.id.clone(), 0.6)), "after clear_caches the other context is not leaked");
        assert_eq!(ask(&one), Some((early.id.clone(), 0.6)), "after clear_caches the first context answers its own node");
    }),
    ("a_generic_cocoa_name_is_never_bridged", || {
        // The map is built from these indexed files, so the positive companion (`fetchEntryForKey:`) shows it was reached.
        let ctx = with_nodes(
            &[
                ("Sources/View.m", "- (id)initWithFrame:(CGRect)f { return nil; }\n- (NSInteger)countOfItems:(id)x { return 0; }\n"),
                ("Sources/Cache.m", "- (id)fetchEntryForKey:(NSString *)k { return nil; }\n"),
            ],
            vec![
                objc_method("initWithFrame:", "Sources/View.m", 1),
                objc_method("countOfItems:", "Sources/View.m", 2),
                objc_method("fetchEntryForKey:", "Sources/Cache.m", 1),
            ],
        );
        assert_eq!(bridge_answer("init", Language::Swift, "Sources/Caller.swift", &ctx), None);
        assert_eq!(bridge_answer("count", Language::Swift, "Sources/Caller.swift", &ctx), None);
        assert_eq!(
            bridge_answer("fetchEntry", Language::Swift, "Sources/Caller.swift", &ctx),
            Some(("Sources/Cache.m:fetchEntryForKey:".into(), 0.6))
        );
        assert_eq!(
            bridge_answer("initWithFrame", Language::Swift, "Sources/Caller.swift", &ctx),
            Some(("Sources/View.m:initWithFrame:".into(), 0.6)),
            "only the generic base is suppressed; the selector's own keyword is not"
        );
    }),
];
