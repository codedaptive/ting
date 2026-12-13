//! `FILE_LEVEL_LANGUAGES`: the languages tracked as file records only.

use super::language::Language;

/// The fork's `isFileLevelOnlyLanguage` (`src/extraction/grammars.ts`): yaml, twig and properties. Extraction gives
/// them an empty result, no file node included (the extract lane's `extract_markup_file`). In the fork the file is
/// still stored and counted as indexed rather than skipped, and its framework extractors (Spring config, the resolve
/// lane's here) may add nodes and references for it. XML is not here: its extractor gives a file node.
pub const FILE_LEVEL_LANGUAGES: [Language; 3] = [Language::Yaml, Language::Twig, Language::Properties];
