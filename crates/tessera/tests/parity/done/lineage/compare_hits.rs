use serde_json::Value;
use std::fmt::Write;

use crate::done::freshness::split_raw;
use crate::done::RuleOutcome;

use super::exit_code;

struct Hit {
    name: String,
    body: String,
    score: Value,
}

type Trailer = (Vec<String>, Option<String>);

fn parse(answer: &str) -> Option<(Trailer, String, Vec<Hit>)> {
    let raw = split_raw(answer);
    let mut object: Value = serde_json::from_str(&raw.stdout.join("\n")).ok()?;
    let Value::Array(results) = object.get_mut("results")?.take() else {
        return None;
    };
    let mut hits = Vec::with_capacity(results.len());
    for mut body in results {
        let score = body.get_mut("score")?.take();
        score.as_f64()?;
        hits.push(Hit {
            name: body["node"]["name"].as_str().unwrap_or("?").to_owned(),
            body: serde_json::to_string(&body).ok()?,
            score,
        });
    }
    Some(((raw.stderr, exit_code(answer).map(str::to_owned)), serde_json::to_string(&object).ok()?, hits))
}

fn order_differs(ting: &[Hit], expected: &[Hit], positions: &[usize]) -> bool {
    (0..ting.len()).any(|i| {
        (i + 1..ting.len()).any(|j| {
            let (p, q) = (positions[i], positions[j]);
            p > q && !(ting[i].score == ting[j].score && expected[p].score == expected[q].score)
        })
    })
}

pub fn compare_hits(ting: &str, expected: &str) -> Option<RuleOutcome> {
    let (trailer, other, ting) = parse(ting)?;
    let (expected_trailer, expected_other, expected) = parse(expected)?;
    if trailer != expected_trailer || other != expected_other || ting.len() != expected.len() {
        return None;
    }
    let mut remaining: Vec<_> = expected.iter().enumerate().collect();
    let mut positions = Vec::with_capacity(ting.len());
    let mut differences = String::new();
    for (i, hit) in ting.iter().enumerate() {
        let index = remaining.iter().position(|(_, e)| e.body == hit.body && e.score == hit.score)
            .or_else(|| remaining.iter().position(|(_, e)| e.body == hit.body))?;
        let (position, matched) = remaining.remove(index);
        positions.push(position);
        let score = &matched.score;
        if hit.score != *score {
            let e = score.as_f64()?;
            write!(
                differences,
                "; #{} {} ting {} expected {score} rel {:.1e}",
                i + 1,
                hit.name,
                hit.score,
                (hit.score.as_f64()? - e).abs() / e.abs()
            ).ok()?;
        }
    }
    let differs = order_differs(&ting, &expected, &positions);
    if differences.is_empty() && !differs {
        return Some(RuleOutcome::Pass);
    }
    let names = |hits: &[Hit]| hits.iter().map(|hit| hit.name.as_str()).collect::<Vec<_>>().join(", ");
    let order = if differs {
        format!("hit order differs: ting {} / expected {}", names(&ting), names(&expected))
    } else {
        "hit order matches".to_owned()
    };
    Some(RuleOutcome::Fail(order + &differences))
}
