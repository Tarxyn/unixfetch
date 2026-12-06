pub fn collect() -> Option<String> {
    let contents = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kib = None;
    let mut available_kib = None;

    for line in contents.lines() {
        let (key, rest) = match line.split_once(':') {
            Some(parts) => parts,
            None => continue,
        };
        let value = rest.split_whitespace().next()?.parse::<u64>().ok()?;
        match key {
            "MemTotal" => total_kib = Some(value),
            "MemAvailable" => available_kib = Some(value),
            _ => {}
        }
    }

    let total = total_kib? * 1024;
    let used = total.saturating_sub(available_kib? * 1024);
    Some(format!(
        "{} / {}",
        crate::system::human_bytes(used),
        crate::system::human_bytes(total)
    ))
}
