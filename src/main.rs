mod cli;
mod logo;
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
        OutputFormat::Human => {
            let logo_name = logo::registry::detect_logo();

            let logo = logo_name
                .and_then(|name| logo::renderer::render_logo(name, args.small_logo))
                .unwrap_or("");

            output::print_human(&info, !args.no_color, logo);
        }
        OutputFormat::Json => println!("{}", output::to_json(&info)),
    }
}
