pub fn shell() -> Option<String> {
    std::env::var("SHELL")
        .ok()
        .and_then(|s| s.rsplit('/').next().map(str::to_owned))
        .filter(|s| !s.is_empty())
}

pub fn terminal() -> Option<String> {
    std::env::var("TERM_PROGRAM")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("TERM").ok().filter(|s| !s.is_empty()))
}

pub fn desktop() -> Option<String> {
    std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            std::env::var("DESKTOP_SESSION")
                .ok()
                .filter(|s| !s.is_empty())
        })
}
