use crate::search::corpus::build_base::PROGRESS_PULSE_EVERY;

pub(super) fn base_doc_rows<'a>(
    docs: &'a [(&'a str, &'a str, Vec<String>)],
    progress: &mut dyn FnMut(),
) -> Result<(Vec<(&'a str, &'a str, i64)>, i64), String> {
    let mut rows = Vec::with_capacity(docs.len());
    let mut total = 0;
    for (id, file, tokens) in docs {
        let length = tokens.len() as i64;
        rows.push((*id, *file, length));
        total += length;
        if rows.len() % PROGRESS_PULSE_EVERY == 0 {
            progress();
        }
    }
    rows.sort_unstable_by_key(|row| row.0);
    if let Some(pair) = rows.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        return Err(format!(
            "search sidecar: rebuild: duplicate node id {}",
            pair[0].0
        ));
    }
    Ok((rows, total))
}
