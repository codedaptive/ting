//! A seeded random corpus of node-like rows and queries for the FTS5 oracle: identifiers in every case style,
//! qualified names, `kind:hash` ids, docstrings and signatures mixing ASCII, accented, non-Latin, private-use,
//! uncovered and symbol code points with every separator the fork's queries meet.

use super::fts5_oracle_table::OracleRow;

/// A xorshift64* generator: the same corpus on every run, no crate needed.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1))
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in `0..n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const ASCII_WORDS: &[&str] = &[
    "get",
    "set",
    "user",
    "name",
    "User",
    "Name",
    "parse",
    "Parser",
    "index",
    "node",
    "graph",
    "search",
    "query",
    "token",
    "http",
    "URL",
    "id",
    "x",
    "a",
    "b",
    "fooBar",
    "FOO_BAR",
    "getUserName",
    "i18n",
    "a1b2",
    "123",
    "0x1F",
    "v2",
    "AND",
    "or",
    "near",
    "Ab",
    "AB",
    "ab",
    "abc",
];

const OTHER_WORDS: &[&str] = &[
    "café",
    "Café",
    "CAFÉ",
    "naïve",
    "straße",
    "STRASSE",
    "ẞig",
    "Ärger",
    "øre",
    "Ǖber",
    "ǖ",
    "ΣΊΣΥΦΟΣ",
    "σίσυφος",
    "Привет",
    "ПРИВЕТ",
    "日本語",
    "中文",
    "한국어",
    "e\u{301}cole",
    "\u{301}x",
    "x\u{305}y",
    "ﬁle",
    "Ａｂｃ",
    "\u{10400}\u{10428}",
    "\u{E000}priv",
    "\u{100001}x",
    "x\u{FFFF}y",
    "x\u{FFFE}",
    "😀smile",
    "Ⅻ",
    "٣٤",
    "İstanbul",
    "ǅemal",
    "\u{212A}elvin",
    "x\u{200B}y",
    "a\u{A0}b",
    "\u{30001}z",
    "Ωmega",
    "ǈ",
    "Ꙁ",
];

const SEPARATORS: &[&str] = &[
    " ", " ", " ", "  ", ".", "::", "_", "-", "->", "/", "(", ")", ", ", ": ", "\n", "<", ">", "&",
    "'", "\"", "*", "^", "\t",
];

fn word(rng: &mut Rng) -> String {
    if rng.below(4) == 0 {
        rng.pick(OTHER_WORDS).to_string()
    } else {
        rng.pick(ASCII_WORDS).to_string()
    }
}

/// An identifier of one to three words, joined camelCase, snake_case or plainly.
pub fn identifier(rng: &mut Rng) -> String {
    let words: Vec<String> = (0..1 + rng.below(3)).map(|_| word(rng)).collect();
    match rng.below(3) {
        0 => words.join("_"),
        1 => words
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let mut cs = w.chars();
                match (i, cs.next()) {
                    (0, _) | (_, None) => w.clone(),
                    (_, Some(f)) => f.to_uppercase().chain(cs).collect(),
                }
            })
            .collect(),
        _ => words.concat(),
    }
}

fn prose(rng: &mut Rng, max_words: usize) -> String {
    let mut out = String::new();
    for i in 0..1 + rng.below(max_words) {
        if i > 0 {
            out.push_str(rng.pick(SEPARATORS));
        }
        out.push_str(&word(rng));
    }
    out
}

/// `n` node rows: a `kind:<32 hex>` or `file:<path>` id, an identifier name, a qualified name, a docstring (NULL
/// in about 40%) and a signature (NULL in about 30%).
pub fn random_rows(seed: u64, n: usize) -> Vec<OracleRow> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let name = identifier(&mut rng);
            let id = if rng.below(8) == 0 {
                // The hex keeps ids unique (`nodes.id` is the primary key).
                format!(
                    "file:src/{}/{}-{:x}.ts",
                    identifier(&mut rng),
                    name,
                    rng.next()
                )
            } else {
                let kind = rng.pick(&["function", "method", "class", "variable", "import"]);
                format!("{kind}:{:016x}{:016x}", rng.next(), rng.next())
            };
            let parents: Vec<String> = (0..rng.below(4)).map(|_| identifier(&mut rng)).collect();
            let joiner = rng.pick(&["::", ".", "/"]);
            let qualified = parents
                .iter()
                .chain([&name])
                .cloned()
                .collect::<Vec<_>>()
                .join(joiner);
            let docstring = (rng.below(10) >= 4).then(|| prose(&mut rng, 20));
            let signature = (rng.below(10) >= 3).then(|| {
                format!(
                    "fn {name}({}: {}) -> {}",
                    word(&mut rng),
                    word(&mut rng),
                    identifier(&mut rng)
                )
            });
            [Some(id), Some(name), Some(qualified), docstring, signature]
        })
        .collect()
}

/// Queries whose terms tokenize to nothing or need special handling, always run.
pub const FIXED_QUERIES: &[&str] = &[
    "->",
    "-",
    "a - b",
    "",
    "   ",
    "AND",
    "get AND set",
    "\"quoted\"",
    "(paren)",
    "name*",
    "^start",
    "x:y",
    "a::b",
    "foo.bar",
    "e\u{301}",
    "CAFÉ",
    "straße",
    "ẞ",
    "日本",
    "😀",
    "\u{301}",
    "ǖ",
    "get_user",
    "getUser",
    "GETUSER",
    "user.name",
    "Parser::parse",
    "a-b-c",
    "-> get",
    "function",
    "file",
    "src/",
    "0x1f",
    "\u{10400}",
    "ı",
    "K",
];

/// `n` random queries drawn from `rows`: a token's prefix (case changed), a whole name, a qualified name, two or
/// three words with separators, a docstring fragment.
pub fn random_queries(seed: u64, rows: &[OracleRow], n: usize) -> Vec<String> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let row = &rows[rng.below(rows.len())];
            match rng.below(6) {
                0 => {
                    let w = word(&mut rng);
                    let cut = 1 + rng.below(w.chars().count());
                    let p: String = w.chars().take(cut).collect();
                    if rng.below(2) == 0 {
                        p.to_uppercase()
                    } else {
                        p
                    }
                }
                1 => row[1].clone().unwrap(),
                2 => row[2].clone().unwrap(),
                3 => format!(
                    "{}{}{}",
                    word(&mut rng),
                    rng.pick(SEPARATORS),
                    word(&mut rng)
                ),
                4 => format!(
                    "{} {} {}",
                    word(&mut rng),
                    identifier(&mut rng),
                    word(&mut rng)
                ),
                _ => row[3]
                    .clone()
                    .unwrap_or_else(|| prose(&mut rng, 3))
                    .chars()
                    .take(12)
                    .collect(),
            }
        })
        .collect()
}
