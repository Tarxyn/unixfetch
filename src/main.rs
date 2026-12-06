mod cli;
mod modules;
mod output;
mod system;

use cli::{Arguments, OutputFormat};
use modules::SystemInfo;

fn main() {
    let args = Arguments::parse();

    if args.help {
        cli::print_help();
        return;
    }
    if args.version {
        println!("unixfetch {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let info = SystemInfo::collect();

    match args.format {
        OutputFormat::Human => output::print_human(&info, !args.no_color),
        OutputFormat::Json => println!("{}", output::to_json(&info)),
    }
}
