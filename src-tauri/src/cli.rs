use std::path::PathBuf;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HELP: &str = "\
Usage: symlink-gui [OPTIONS] [DIRECTORY]

Arguments:
  [DIRECTORY]  Directory to open on launch (overrides saved last directory)

Options:
  -h, --help     Print help
  -V, --version  Print version
";

pub struct CliArgs {
    pub initial_directory: Option<PathBuf>,
}

pub fn parse_args() -> CliArgs {
    let mut initial_directory = None;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("symlink-gui {VERSION}");
                std::process::exit(0);
            }
            flag if flag.starts_with('-') => {
                eprintln!("error: unexpected argument '{flag}'\n\n{HELP}");
                std::process::exit(1);
            }
            path => {
                let p = PathBuf::from(path);
                initial_directory = Some(if p.is_absolute() {
                    p
                } else {
                    std::env::current_dir().unwrap_or_default().join(p)
                });
            }
        }
    }

    CliArgs { initial_directory }
}
