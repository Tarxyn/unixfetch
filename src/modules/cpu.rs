pub fn collect() -> Option<String> {
    let contents = std::fs::read_to_string("/proc/cpuinfo").ok()?;

    // Prefer the first human-readable model field. Different architectures use
    // different keys, so keep a small fallback set.
    for key in ["model name", "Hardware", "Model", "Processor"] {
        if let Some(value) = contents.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name.trim() == key).then(|| value.trim().to_owned())
        }) {
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}
