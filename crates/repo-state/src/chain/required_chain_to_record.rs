use super::RequiredChain;

impl RequiredChain {
    pub fn to_record(&self) -> String {
        match self {
            Self::Flat => "flat".into(),
            Self::OwnLayer => "own".into(),
            Self::Layers { head, branch, steps } => {
                let rows: Vec<_> = steps.iter().map(|s| (&s.branch, &s.commit.0)).collect();
                serde_json::json!([head.0, branch, rows]).to_string()
            }
        }
    }
}
