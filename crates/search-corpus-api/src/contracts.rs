use crate::{CorpusRead, Fts5CorpusStats, PhraseMatches};

/// Start with z=user_name, a=user_names, x=users_name, all in a.ts, qualified as a.ts::name.
/// Discard the corpus after the successful reads.
pub fn corpus<R: CorpusRead>(reader: &mut R, discard: impl FnOnce(&mut R)) {
    let words = ["user".to_owned(), "name".to_owned()];
    assert_eq!(reader.phrase_matches(&[], true).unwrap(), PhraseMatches::default());
    assert_eq!(reader.phrase_matches(&["gone".into()], false).unwrap(), PhraseMatches::default());
    assert_eq!(reader.phrase_matches(&words, false).unwrap().ids, ["z"]);
    assert_eq!(
        reader.phrase_matches(&words, true).unwrap(),
        PhraseMatches { ids: vec!["a".into(), "z".into()], base: 2, delta: 0 }
    );
    assert_eq!(reader.corpus_stats().unwrap(), Fts5CorpusStats { rows: 3, tokens: 21 });
    discard(reader);
    assert!(reader.phrase_matches(&words, true).is_err());
    assert!(reader.corpus_stats().is_err());
}
