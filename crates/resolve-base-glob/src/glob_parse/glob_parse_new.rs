use super::GlobParse;

impl<'a> GlobParse<'a> {
    pub(in super::super) fn new(input: &'a [u16]) -> Self {
        let mut ends = vec![None; input.len()];
        let mut parens = Vec::new();
        let mut braces = Vec::new();
        let mut bracket = false;
        let mut quoted = false;
        let mut escaped = false;
        for (index, unit) in input.iter().copied().enumerate() {
            if escaped {
                escaped = false;
                continue;
            }
            if unit == 92 {
                escaped = true;
                continue;
            }
            if unit == 34 && !bracket {
                quoted = !quoted;
            }
            if quoted {
                continue;
            }
            if unit == 91 {
                bracket = true;
            }
            if unit == 93 {
                bracket = false;
                continue;
            }
            if bracket {
                continue;
            }
            match unit {
                40 => parens.push(index),
                123 => braces.push(index),
                41 => {
                    if let Some(open) = parens.pop() {
                        ends[open] = Some(index);
                    }
                }
                125 => {
                    if let Some(open) = braces.pop() {
                        ends[open] = Some(index);
                    }
                }
                _ => {}
            }
        }
        Self {
            input,
            ends,
            requests: Vec::new(),
        }
    }
}
