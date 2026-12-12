pub fn thousands(count: usize) -> String {
    let mut digits = count.to_string();
    for index in (1..=digits.len().saturating_sub(3)).rev().step_by(3) {
        digits.insert(index, ',');
    }
    digits
}
