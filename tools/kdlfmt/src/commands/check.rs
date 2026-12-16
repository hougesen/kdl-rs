use crate::{
    cli::{FormatCommandArguments, read_stdin},
    config::KdlFmtConfig,
    error::KdlFmtError,
    formatting::{format_kdl, parse_kdl},
    fs::find_files_to_handle,
    terminal::print_check_changed_file,
};

fn run_from_stdin(args: &FormatCommandArguments, config: &KdlFmtConfig) -> Result<(), KdlFmtError> {
    let input = read_stdin().map_err(KdlFmtError::ReadStdin)?;

    let (parsed, version) =
        parse_kdl(&input, args.kdl_version).map_err(|error| KdlFmtError::ParseKdl(None, error))?;

    let actual_config =
        KdlFmtConfig::get_editorconfig_or_default(config, &std::path::PathBuf::from("dummy.kdl"));

    let format_config = actual_config.get_formatter_config();

    let formatted = format_kdl(parsed, &format_config, version);

    if input == formatted {
        Ok(())
    } else {
        Err(KdlFmtError::CheckModeChanges)
    }
}

pub fn run_from_args(
    args: &FormatCommandArguments,
    config: &KdlFmtConfig,
) -> Result<(), KdlFmtError> {
    let files = find_files_to_handle(args.input.as_slice());
    let file_count = files.len();

    for file_path in files {
        let input = std::fs::read_to_string(&file_path).map_err(KdlFmtError::Io)?;

        let (parsed, version) = parse_kdl(&input, args.kdl_version)
            .map_err(|error| KdlFmtError::ParseKdl(Some(file_path.clone()), error))?;

        let actual_config = KdlFmtConfig::get_editorconfig_or_default(config, &file_path);

        let format_config = actual_config.get_formatter_config();

        let formatted = format_kdl(parsed, &format_config, version);

        if formatted != input {
            print_check_changed_file(&file_path);
        }
    }

    if file_count == 0 {
        Ok(())
    } else {
        Err(KdlFmtError::CheckModeChanges)
    }
}

pub fn run(args: &FormatCommandArguments, config: &KdlFmtConfig) -> Result<(), KdlFmtError> {
    if args.stdin || (args.input.len() == 1 && args.input.first().is_some_and(|v| v == "-")) {
        run_from_stdin(args, config)
    } else {
        run_from_args(args, config)
    }
}
