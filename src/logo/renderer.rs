use super::registry::logo_by_name;

pub fn render_logo(name: &str, small: bool) -> Option<&'static str> {
    let logo = logo_by_name(name)?;

    if small {
        Some(logo.small.unwrap_or(logo.big))
    } else {
        Some(logo.big)
    }
}
