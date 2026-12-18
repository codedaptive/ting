use super::harness::Harness;

impl Harness {
    pub(crate) fn http_headers(self) -> Option<[(&'static str, &'static str); 3]> {
        match self {
            Harness::Claude => Some([
                ("Ccting-Launch-Dir", "${PWD}"),
                ("Ccting-Tools", "${CCTING_MCP_TOOLS:-}"),
                ("Ccting-Session", "${CODETEAM_SESSION:-}"),
            ]),
            Harness::Codex => Some([
                ("Ccting-Launch-Dir", "PWD"),
                ("Ccting-Tools", "CCTING_MCP_TOOLS"),
                ("Ccting-Session", "CODETEAM_SESSION"),
            ]),
            Harness::Grok => None,
        }
    }
}
