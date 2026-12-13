//! `STRUCTURAL_WORDS`: the fork's exact-word structural keywords (`directory.ts` at `4fdda779`), entry for entry.
//! Each entry is a case-insensitive regex fragment.

/// Structural keywords matched as EXACT words (no letter, digit or underscore on either side): short or ambiguous
/// tokens where prefix matching would false-positive ("flow" in "flower", "path" in "pathological"). Grouped by
/// language; a term appears once even when several languages share it. Ambiguous everyday words like PT/ES "como" and
/// DE "wie" are excluded: the hook instead requires another strong keyword or a verified code token (fork #1654).
pub(super) const STRUCTURAL_WORDS: &[&str] = &[
    // English — the bare-stem entries moved to STRUCTURAL_STEMS never matched their own derived forms
    // (`\barchitect\b` can't match "architecture"), and "what calls" is subsumed by the "call" stem.
    "how", "where", "tracing", "flows?", "paths?", "reach(?:es|ed)?", "wired?", "breaks?", "why does",
    // French (où=where, flux=flow, chemin=path, casse=breaks)
    "comment", "où", "flux", "chemins?", "casse",
    // Spanish (cómo=how, dónde/donde=where, flujo=flow, ruta/camino=path, rompe=breaks, llaman / quién llama =
    // call(s) — bare "llama" is excluded: it's also the animal/model name in English prompts)
    "cómo", "dónde", "donde", "flujos?", "rutas?", "caminos?", "rompe", "llaman", "quién llama", "quien llama",
    // Portuguese (onde=where, fluxo=flow, caminho=path)
    "onde", "fluxos?", "caminhos?",
    // German (wo/woher/wohin=where, Pfad=path, Fluss/Ablauf=flow, bricht/kaputt=breaks, ruft=calls, hängt=depends —
    // "hängt … von X ab" splits the separable verb "abhängen", so the "abhäng" stem can't catch it)
    "wo", "woher", "wohin", "pfade?", "fluss", "ablauf", "bricht", "kaputt", "ruft", "hängt",
    // Italian (dove=where, flusso=flow, percorso/i=path)
    "dove", "flusso", "percors[oi]",
    // Russian (как=how, где=where, путь/пути=path, работает=works)
    "как", "где", "путь", "пути", "работает",
    // Ukrainian (як=how, де=where, потік=flow — oblique cases reuse the RU "поток" stem; працює=works)
    "як", "де", "потік", "працює",
    // Dutch (hoe=how, waar=where, roept=calls, werkt=works, aangeroepen=called — the ge- participle escapes the
    // "aanroep" stem)
    "hoe", "waar", "roept", "werkt", "aangeroepen",
    // Polish + Czech (jak=how — shared; gdzie/kde=where, cesta=path)
    "jak", "gdzie", "kde", "cesta",
    // Romanian (cum=how, unde=where; flux is shared with French)
    "cum", "unde",
    // Hungarian (hogyan=how, hol=where)
    "hogyan", "hol",
    // Turkish (nasıl=how, mimari=architecture, takip=trace/follow)
    "nasıl", "mimari", "takip",
    // Indonesian/Malay (bagaimana=how, di mana/dimana=where, alur=flow, jalur=path)
    "bagaimana", "di mana", "dimana", "alur", "jalur",
    // Vietnamese — spaced Latin with heavy diacritics, the exact class ASCII `\b` breaks (làm sao/thế nào=how,
    // ở đâu=where, gọi=call, phụ thuộc=depend, ảnh hưởng=affect, kiến trúc=architecture, cấu trúc=structure,
    // luồng=flow, đường dẫn=path, hoạt động=works, giải thích=explain, theo dõi=trace)
    "làm sao", "thế nào", "ở đâu", "gọi", "phụ thuộc", "ảnh hưởng", "kiến trúc",
    "cấu trúc", "luồng", "đường dẫn", "hoạt động", "giải thích", "theo dõi",
    // Swedish / Danish / Norwegian (hur/hvordan=how, hvor=where, beror=depends, flöde=flow)
    "hur", "hvordan", "hvor", "beror", "flöde",
    // Finnish (miten=how, missä=where, toimii=works)
    "miten", "missä", "toimii",
    // Greek (πώς=how, πού=where — accented forms only: unaccented πως/που are ubiquitous conjunctions; καλεί=calls,
    // δομή=structure, ροή=flow)
    "πώς", "πού", "καλεί", "δομή", "ροή",
    // Hindi (कैसे=how, कहाँ/कहां=where, कॉल=call, निर्भर=depends, संरचना=structure, प्रवाह=flow)
    "कैसे", "कहाँ", "कहां", "कॉल", "निर्भर", "संरचना", "प्रवाह",
];
