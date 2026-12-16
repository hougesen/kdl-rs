use crate::{cli::Commands, config::Config, error::KdlFmtError};

mod check;
mod completions;
mod format;
mod init;

pub fn execute_command(command: Commands) -> Result<(), KdlFmtError> {
    match command {
        Commands::Check(args) => {
            let config = Config::load(args.config.as_deref())?;

            check::run(&args, &config.get_formatter_config())
        }
        Commands::Completions(args) => {
            completions::run(&args, &mut std::io::stdout());

            Ok(())
        }
        Commands::Format(args) => {
            let config = Config::load(args.config.as_deref())?;

            format::run(&args, &config.get_formatter_config())
        }
        Commands::Init(args) => init::run(&args),
    }
}
