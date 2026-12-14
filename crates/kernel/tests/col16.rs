use kernel::textutil::{col16, line_starts, utf16_len};

/// 10 bytes, 5 UTF-16 units: 1 + 2 + 3 + 4 bytes; 1 + 1 + 1 + 2 units.
const UNIT: &str = "a\u{e9}\u{20ac}\u{1d11e}";

/// Char boundaries of `src` at every `step`th byte, from 0 to `src.len()`;
/// positions that are not boundaries are skipped.
fn boundaries(src: &str, step: usize) -> Vec<usize> {
    (0..=src.len()).step_by(step).filter(|&i| src.is_char_boundary(i)).collect()
}

#[test]
fn col16_long_lines() {
    let long = UNIT.repeat(40_000); // 400,000 bytes on one line
    let multi = format!("{long}\nshort\n{}", UNIT.repeat(30_000));
    let other = "x\u{1F600}\u{4e2d}".repeat(50_000); // 8 bytes, 4 units each
    let (s_long, s_multi, s_other) = (line_starts(&long), line_starts(&multi), line_starts(&other));
    let forward = boundaries(&long, 997);
    let backward: Vec<usize> = forward.iter().rev().copied().collect();
    let cases: [(&str, Vec<(&str, &[usize], usize, usize)>); 4] = [
        ("forward", forward.iter().map(|&p| (long.as_str(), &s_long[..], 0, p)).collect()),
        ("backward", backward.iter().map(|&p| (long.as_str(), &s_long[..], 0, p)).collect()),
        (
            "across rows",
            boundaries(&multi, 1_201)
                .into_iter()
                .flat_map(|p| [0, 1, 2].map(|r| (r, p)))
                .filter(|&(r, p)| s_multi.get(r + 1).map_or(true, |&next| p < next))
                .map(|(r, p)| (multi.as_str(), &s_multi[..], r, p))
                .collect(),
        ),
        (
            "alternating sources",
            forward
                .iter()
                .zip(boundaries(&other, 1_009).into_iter().rev())
                .flat_map(|(&a, b)| [(long.as_str(), &s_long[..], 0, a), (other.as_str(), &s_other[..], 0, b)])
                .collect(),
        ),
    ];
    for (name, calls) in cases {
        assert!(calls.len() > 100, "{name}: too few positions");
        for (src, starts, row, pos) in calls {
            let ls = starts[row];
            let want = if pos <= ls { 0 } else { utf16_len(&src[ls..pos]) as u32 };
            assert_eq!(col16(src, starts, row, pos), want, "{name}: row {row} byte {pos}");
        }
    }
    // Worked values from UNIT's 10 bytes = 5 units.
    for (pos, want) in [(400_000, 200_000), (10, 5), (123_450, 61_725), (6, 3), (399_996, 199_998)] {
        assert_eq!(col16(&long, &s_long, 0, pos), want, "byte {pos}");
    }
}

/// Spans of 512 bytes or more take the cache path; these must still panic
/// as the slice `&src[ls..byte_pos]` does.
#[test]
fn col16_long_line_past_end_panics() {
    let long = UNIT.repeat(100); // 1,000 bytes
    let starts = line_starts(&long);
    assert!(std::panic::catch_unwind(|| col16(&long, &starts, 0, 1_001)).is_err());
}

#[test]
fn col16_long_line_inside_char_panics() {
    let long = UNIT.repeat(100);
    let starts = line_starts(&long);
    assert!(std::panic::catch_unwind(|| col16(&long, &starts, 0, 994)).is_err()); // inside the 3-byte U+20AC at 993..996
}

/// Before/after measurement, not a test: run with
/// `CARGO_PROFILE_RELEASE_LTO=false cargo test --release -- --ignored
/// col16_three_min_js --nocapture` after copying three.min.js into
/// `codegraph-kernel/target-scratch/`.
#[test]
#[ignore]
fn col16_three_min_js() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/target-scratch/three.min.js");
    let src = std::fs::read_to_string(path).expect("copy three.min.js into target-scratch/");
    let t0 = std::time::Instant::now();
    let out = kernel::tsjs::extract("three.min.js", &src, "javascript");
    println!("three.min.js: {} bytes, extract {:?}, ok={}", src.len(), t0.elapsed(), out.is_ok());
}
