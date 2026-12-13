/// Units are UTF-16 because picomatch emits JavaScript regular expressions without `u`.
#[derive(Clone, Debug)]
pub enum GlobNode {
    Never,
    Literal(Vec<u16>),
    Sequence(Vec<GlobNode>),
    Alternate(Vec<GlobNode>),
    Class {
        ranges: Vec<(u16, u16)>,
        negated: bool,
    },
    Any {
        slash: bool,
        dot: bool,
    },
    Star {
        globstar: bool,
    },
    Repeat {
        body: Box<GlobNode>,
        minimum: usize,
        once: bool,
    },
    Capture {
        body: Box<GlobNode>,
        slot: usize,
    },
    Backref(usize),
    DecimalEscape(Vec<u16>),
    NamedBackref(Vec<u16>),
    NamedBackrefs(Vec<usize>),
    NamedCapture {
        body: Box<GlobNode>,
        slot: usize,
        name: Vec<u16>,
    },
    LookBehind {
        body: Box<GlobNode>,
        positive: bool,
    },
    // Deferred subexpressions occupy an arena: parsing, matching, cloning and dropping do not recurse by nesting.
    Program(Vec<GlobNode>),
    Reference(usize),
    Look {
        body: Box<GlobNode>,
        positive: bool,
    },
    Boundary(bool),
    End,
    NonEmpty,
    NoDot,
    NoDotSegment,
}
