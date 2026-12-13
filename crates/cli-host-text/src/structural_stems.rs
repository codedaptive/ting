//! `STRUCTURAL_STEMS`: the fork's structural keyword stems (`directory.ts` at `4fdda779`), entry for entry. Each
//! entry is a case-insensitive regex fragment; `(?-i:[^\p{L}\p{N}_]|$)` is the fork's `NOT_WORD_AFTER` lookahead,
//! written as a consumed character or the end of text since Rust's regex has no lookaround.

/// Structural keyword STEMS matched as word PREFIXES (no letter, digit or underscore before them), so derived forms
/// match without enumerating each: "architect" fires on architecture/architectural, "depend" on
/// depends/dependency/dependencies, "вызыва" on вызывает/вызывается. Mid-word occurrences stay excluded —
/// "restructure"/"independent" don't fire. Add a stem only when every plausible completion is still a structural
/// word; a stem with ordinary-English completions must instead enumerate its structural suffixes and re-assert the
/// right boundary (the four bounded English entries below, fork #1138).
pub(super) const STRUCTURAL_STEMS: &[&str] = &[
    // English + the Latin-script languages that share the spelling (French architecture/structure/trace/impact,
    // Spanish depende/implementa/impacto, …). call/trace/affect/connect are NOT safe as open prefixes — callus,
    // calligraphy, Connecticut, connective, affectionate, Tracey are ordinary words that would false-fire the
    // full-explore tier (#1138) — so they carry an enumerated suffix set + right boundary. "tracing" lives in
    // STRUCTURAL_WORDS (the e is dropped, so no trace-prefix form matches it).
    "architect", "structur", "depend", "implement", "impact", "explain",
    r"call(?:s|ing|ed|ers?|backs?|able|sites?)?(?-i:[^\p{L}\p{N}_]|$)",
    r"trace(?:s|d|rs?)?(?-i:[^\p{L}\p{N}_]|$)",
    r"affect(?:s|ed|ing)?(?-i:[^\p{L}\p{N}_]|$)",
    r"connect(?:s|ed|ing|ions?|ors?|ivity)?(?-i:[^\p{L}\p{N}_]|$)",
    // French (appel(le)=call, dépend=depends, implément(e)=implement, connex(ion)=connection, expliqu(e)=explain,
    // fonctionn(e/ement)=works)
    "appel", "dépend", "implément", "connex", "expliqu", "fonctionn",
    // Spanish (llamad(a)=call, afect(a)=affect, conect(a)/conexi(ón)=connect, arquitec(tura)=architecture,
    // estructur(a)=structure, funcion(a)=works, traza(r)=trace, explica=explain)
    "llamad", "afect", "conect", "conexi", "arquitec", "estructur", "funcion", "traza", "explica",
    // Portuguese (chama(da)=call, afeta=affect, arquitet(ura)=architecture, estrutur(a)=structure, quebra(do)=breaks)
    "chama", "afeta", "arquitet", "estrutur", "quebra",
    // German (abhäng(t)=depend, Auswirkung=impact, beeinfluss(t)=affect, verbind(et)=connect, Architektur, Struktur,
    // funktionier(t)=works, Aufruf/aufgerufen=call, erklär(t)=explain, verfolg(en)=trace)
    "abhäng", "auswirkung", "beeinfluss", "verbind", "architekt", "struktur", "funktionier", "aufruf", "aufgerufen",
    "erklär", "verfolg",
    // Italian (chiam(a/ata)=call, dipend(e/enza)=depend, impatt(o)=impact, connett(e)/conness(ione)=connect,
    // architett(ura), struttur(a), funzion(a/amento)=works, tracci(a)=trace, spiega(mi)=explain)
    "chiam", "dipend", "impatt", "connett", "conness", "architett", "struttur", "funzion", "tracci", "spiega",
    // Russian (вызыва(ет)=calls, завис(ит)=depends, влия(ет)=affects, реализ(ация)=implementation, структур(а),
    // архитектур(а), трассир(овка)=trace, лома(ет)=breaks, объясн(и)=explain, поток=flow)
    "вызыва", "завис", "влия", "реализ", "структур", "архитектур", "трассир", "лома", "объясн", "поток",
    // Ukrainian — і/и spellings diverge from Russian (виклика(є)=calls, залеж(ить)=depends, вплива(є)=affects,
    // архітектур(а), реаліз(ація), поясн(и)=explain, шлях(у)=path; структур(а) is shared with Russian)
    "виклика", "залеж", "вплива", "архітектур", "реаліз", "поясн", "шлях",
    // Dutch (aanroep(en)=call, afhankelijk(heid)=depends, beïnvloed(t)=affects, structuur — "structur" can't reach
    // the uu; uitleg(gen)=explain)
    "aanroep", "afhankelijk", "beïnvloed", "structuur", "uitleg",
    // Polish (wywoł(uje)=calls, zależ(y)=depends, wpływ(a)=affects/impact, przepływ=flow, ścieżk(a)=path,
    // działa(nie)=works, wyjaśni(j)=explain, śledz(enie)=trace; architektura/struktura fire via the German stems)
    "wywoł", "zależ", "wpływ", "przepływ", "ścieżk", "działa", "wyjaśni", "śledz",
    // Czech (volá(ní)=calls, závis(í)=depends, ovlivň(uje)=affects, funguj(e)=works, vysvětl(i)=explain)
    "volá", "závis", "ovlivň", "funguj", "vysvětl",
    // Romanian (apel(ează)=calls, depind(e)=depends — i not e, so "depend" misses it; arhitectur(a) — no c;
    // funcțion(ează)=works, explică=explain)
    "apel", "depind", "arhitectur", "funcțion", "explică",
    // Hungarian (hív(ja)=calls, függ(őség)=depends, működ(ik)=works, struktúr(a) — ú escapes "struktur";
    // magyaráz(d)=explain; architektúra fires via the German stem)
    "hív", "függ", "működ", "struktúr", "magyaráz",
    // Turkish — agglutinative, so stems beat exact words (nere(de/ye/den)=where, çağır/çağrı=call,
    // bağıml(ı)=depends, bağlant(ı)=connection, akış(ı)=flow, etkile(r)/etkisi=affects/impact)
    "nere", "çağır", "çağrı", "bağıml", "bağlant", "akış", "etkile", "etkisi",
    // Indonesian/Malay — me-/di-/ber- prefixes block a bare stem, so affixed forms are listed too
    // (panggil(an)/memanggil/dipanggil=call, bergantung/tergantung=depends, pengaruh/mempengaruhi/memengaruhi=affect,
    // arsitektur=architecture, fungsi/berfungsi=works, jelaskan/menjelaskan=explain)
    "panggil", "memanggil", "dipanggil", "bergantung", "tergantung", "pengaruh",
    "mempengaruhi", "memengaruhi", "arsitektur", "fungsi", "berfungsi", "jelaskan", "menjelaskan",
    // Swedish / Danish / Norwegian (anrop(ar)=calls, påverk(ar)/påvirk(er)=affects, afhæng(er)/avheng(er)=depends,
    // förklar(a)/forklar=explain, arkitektur — k not ch; funger(ar/er)=works)
    "anrop", "påverk", "påvirk", "afhæng", "avheng", "förklar", "forklar", "arkitektur", "funger",
    // Finnish (kutsu(u)=calls, riippu(u)=depends, arkkitehtuur(i), rakente(en)=structure, selit(ä)=explain)
    "kutsu", "riippu", "arkkitehtuur", "rakente", "selit",
    // Greek — accented and unaccented stem spellings both occur (εξαρτ(άται)=depends, επηρε(άζει)=affects,
    // αρχιτεκτονικ(ή), διαδρομ(ή)=path, εξηγ/εξήγ(ησε)=explain)
    "εξαρτ", "επηρε", "αρχιτεκτονικ", "διαδρομ", "εξηγ", "εξήγ",
    // Hindi (समझा(ओ/इए)=explain, आर्किटेक्चर=architecture)
    "समझा", "आर्किटेक्चर",
];
