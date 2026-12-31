use ::tool_support::completeness::index_block_start;
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;

pub fn write_signed_answer(
    answer: &str,
    signed: bool,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> std::io::Result<()> {
    if !signed {
        return out.write_all(answer.as_bytes());
    }
    if json {
        out.write_all(answer.as_bytes())?;
        return writeln!(err, "{PARTIAL_INDEX_SIGN}");
    }
    match index_block_start(answer) {
        Some(start) => {
            let (before, block) = answer.split_at(start);
            let sep = if before.is_empty() || before.ends_with("\n\n") {
                ""
            } else {
                "\n"
            };
            write!(out, "{before}{sep}{PARTIAL_INDEX_SIGN}\n\n{block}")
        }
        None => {
            let sep = match answer {
                "" => "",
                text if text.ends_with('\n') => "\n",
                _ => "\n\n",
            };
            writeln!(out, "{answer}{sep}{PARTIAL_INDEX_SIGN}")
        }
    }
}
