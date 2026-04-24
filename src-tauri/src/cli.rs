use std::path::PathBuf;

pub struct CliArgs {
    pub initial_directory: Option<PathBuf>,
}

pub fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let initial_directory = args.next().map(|p| {
        let path = PathBuf::from(&p);
        if path.is_absolute() {
            path
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        }
    });
    CliArgs { initial_directory }
}
