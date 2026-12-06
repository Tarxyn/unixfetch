#[derive(Clone, Copy)]
pub enum OutputFormat {
    Human,
    Json,
}

pub struct Arguments {
    pub format: OutputFormat,
    pub no_color: bool,
    pub small_logo: bool,
    pub help: bool,
    pub version: bool,
}

impl Arguments {
    pub fn parse() -> Self {
        let mut result = Self {
            format: OutputFormat::Human,
            no_color: false,
            small_logo: false,
            help: false,
            version: false,
        };

        for arg in std::env::args().skip(1) {
            match arg.as_str() {
                "--json" => result.format = OutputFormat::Json,
                "--no-color" => result.no_color = true,
                "--small" => result.small_logo = true,
                "-h" | "--help" => result.help = true,
                "-V" | "--version" => result.version = true,
                _ => {
                    eprintln!("unixfetch: unknown argument: {arg}");
                    eprintln!("Try 'unixfetch --help' for usage.");
                    std::process::exit(2);
                }
            }
        }

        result
    }
}

pub fn print_help() {
    println!(
        "unixfetch {}\n\nA portable, dependency-free Linux system information tool.\n\n\
         USAGE:\n    unixfetch [OPTIONS]\n\n\
         OPTIONS:\n    --json       Print machine-readable JSON\n\
         --no-color   Disable ANSI colors\n\
         --small      Use small ASCII logo\n\
         -h, --help   Print help\n\
         -V, --version Print version",
        env!("CARGO_PKG_VERSION")
    );
}
