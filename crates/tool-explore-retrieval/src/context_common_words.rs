//! Context's stop words differ from search's term-expansion stop words.
pub(super) const CONTEXT_COMMON_WORDS: &str = concat!(
    "the and for with from this that have been will would could should does done make made ",
    "use used using work works find found show call called calling get set add all any ",
    "how what when where which who why not but are was were has had its can did may also ",
    "into than then them each other some such only same about after before between through ",
    "during without again further once here there both just more most very being having doing ",
    "system need needs want wants like look change changes changed changing layer handle handles ",
    "handling incoming outgoing data flow flows level levels request requests response responses ",
    "implement implements implementation interface interfaces class classes method methods ",
    "trigger triggers affected affect affects else code failing failed silently decide decides ",
    "return returns returned take takes taken check checks checked create creates created ",
    "read reads write writes written start starts stop stops run runs running"
);
