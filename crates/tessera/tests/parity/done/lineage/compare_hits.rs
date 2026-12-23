use serde_json::Value;
use std::fmt::Write;

use crate::done::RuleOutcome;

struct Hit {
    body: Value,
    score: Value,
}

impl Hit {
    fn name(&self) -> &str {
        self.body["node"]["name"].as_str().unwrap_or("?")
    }
}

fn parse(answer: &str) -> Option<(&str, Value, Vec<Hit>)> {
    let (stdout, trailer) = super::judge_step::split_trailer(answer);
    let mut object: Value = serde_json::from_str(stdout).ok()?;
    let Value::Array(results) = object.as_object_mut()?.remove("results")? else {
        return None;
    };
    let mut hits = Vec::with_capacity(results.len());
    for mut body in results {
        let score = body.as_object_mut()?.remove("score")?;
        score.as_f64()?;
        hits.push(Hit { body, score });
    }
    Some((trailer, object, hits))
}

pub fn compare_hits(ting: &str, expected: &str) -> Option<RuleOutcome> {
    let (trailer, other, ting) = parse(ting)?;
    let (expected_trailer, expected_other, expected) = parse(expected)?;
    if trailer != expected_trailer || other != expected_other || ting.len() != expected.len() {
        return None;
    }
    let mut remaining: Vec<_> = expected.iter().collect();
    let mut differences = String::new();
    for (i, hit) in ting.iter().enumerate() {
        let index = remaining.iter().position(|e| e.body == hit.body && e.score == hit.score)
            .or_else(|| remaining.iter().position(|e| e.body == hit.body))?;
        let score = &remaining.remove(index).score;
        if hit.score != *score {
            let e = score.as_f64()?;
            write!(
                differences,
                "; #{} {} ting {} expected {score} rel {:.1e}",
                i + 1,
                hit.name(),
                hit.score,
                (hit.score.as_f64()? - e).abs() / e.abs()
            ).ok()?;
        }
    }
    if differences.is_empty() && ting.iter().zip(&expected).all(|(t, e)| t.score == e.score) {
        return Some(RuleOutcome::Pass);
    }
    let names = |hits: &[Hit]| hits.iter().map(Hit::name).collect::<Vec<_>>().join(", ");
    let order = if ting.iter().zip(&expected).all(|(t, e)| t.body == e.body) {
        "hit order matches".to_owned()
    } else {
        format!("hit order differs: ting {} / expected {}", names(&ting), names(&expected))
    };
    Some(RuleOutcome::Fail(order + &differences))
}
