pub fn collect() -> Option<String> {
    crate::system::read_trimmed("/etc/hostname").or_else(|| {
        std::env::var("HOSTNAME")
            .ok()
            .filter(|s| !s.trim().is_empty())
    })
}
