//! Sets one variable of a run's environment, replacing an earlier value of the same name.
pub fn set_var(env: &mut Vec<(String, String)>, key: &str, value: &str) {
    env.retain(|(k, _)| k.as_str() != key);
    env.push((key.to_string(), value.to_string()));
}
