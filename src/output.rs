use crate::modules::SystemInfo;

const RESET: &str = "\x1b[0m";
const CYAN: &str = "\x1b[36m";
const BOLD: &str = "\x1b[1m";

fn field(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("Unknown")
}

fn strip_color_tags(line: &str) -> String {
    let mut result = String::with_capacity(line.len());
    let mut rest = line;

    while let Some(start) = rest.find("{c:") {
        result.push_str(&rest[..start]);

        let after_tag = &rest[start..];

        if let Some(end) = after_tag.find('}') {
            rest = &after_tag[end + 1..];
        } else {
            result.push_str(after_tag);
            return result;
        }
    }

    result.push_str(rest);
    result
}

pub fn print_human(info: &SystemInfo, color: bool, logo: &str) {
    let labels = [
        ("OS", field(&info.os)),
        ("Kernel", field(&info.kernel)),
        ("Host", field(&info.hostname)),
        ("Uptime", field(&info.uptime)),
        ("CPU", field(&info.cpu)),
        ("Memory", field(&info.memory)),
        ("Shell", field(&info.shell)),
        ("Terminal", field(&info.terminal)),
        ("Desktop", field(&info.desktop)),
    ];

    let (cyan, bold, reset) = if color {
        (CYAN, BOLD, RESET)
    } else {
        ("", "", "")
    };

    let logo_lines: Vec<String> = logo.lines().map(strip_color_tags).collect();
    let logo_width = logo_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let row_count = logo_lines.len().max(labels.len() + 2).max(2);

    for index in 0..row_count {
        if let Some(line) = logo_lines.get(index) {
            print!("{cyan}{line}{reset}");

            let line_width = line.chars().count();
            for _ in line_width..logo_width {
                print!(" ");
            }
        } else {
            for _ in 0..logo_width {
                print!(" ");
            }
        }

        print!("  ");

        if index == 0 {
            println!("{bold}unixfetch{reset}");
        } else if index == 1 {
            println!("----------------");
        } else if let Some((label, value)) = labels.get(index - 2) {
            println!("{bold}{label:<9}{reset} {value}");
        } else {
            println!();
        }
    }
}

pub fn to_json(info: &SystemInfo) -> String {
    let fields = [
        ("os", &info.os),
        ("kernel", &info.kernel),
        ("hostname", &info.hostname),
        ("uptime", &info.uptime),
        ("cpu", &info.cpu),
        ("memory", &info.memory),
        ("shell", &info.shell),
        ("terminal", &info.terminal),
        ("desktop", &info.desktop),
    ];

    let body = fields
        .iter()
        .map(|(key, value)| {
            let value = value
                .as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".to_owned());

            format!("  \"{key}\": {value}")
        })
        .collect::<Vec<_>>()
        .join(",\n");

    format!("{{\n{body}\n}}")
}

fn json_escape(value: &str) -> String {
    let mut out = String::from("\"");

    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }

    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::json_escape;

    #[test]
    fn escapes_json_strings() {
        assert_eq!(json_escape("a\"b\n"), "\"a\\\"b\\n\"");
    }
}
