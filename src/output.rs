use crate::modules::SystemInfo;

const RESET: &str = "\x1b[0m";
const CYAN: &str = "\x1b[36m";
const BOLD: &str = "\x1b[1m";

fn field<'a>(value: &'a Option<String>) -> &'a str {
    value.as_deref().unwrap_or("Unknown")
}

pub fn print_human(info: &SystemInfo, color: bool) {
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
    let logo = [
        "      .--.      ",
        "     |o_o |     ",
        "     |:_/ |     ",
        "    //   \\ \\    ",
        "   (|     | )   ",
        "  /'\\_   _/`\\   ",
        "  \\___)=(___/   ",
    ];

    for (index, line) in logo.iter().enumerate() {
        if index < 2 {
            print!("{cyan}{line}{reset}  ");
        } else {
            print!("{cyan}{line}{reset}  ");
        }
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

    for (label, value) in labels.iter().skip(5) {
        println!("{bold}{label:<9}{reset} {value}");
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
