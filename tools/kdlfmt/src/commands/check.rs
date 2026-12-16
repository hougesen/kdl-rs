use crate::{
    cli::{FormatCommandArguments, read_stdin},
    error::KdlFmtError,
    formatting::{format_kdl, parse_kdl},
    fs::find_files_to_handle,
    terminal::print_check_changed_file,
};

fn run_from_stdin(
    args: &FormatCommandArguments,
    config: &kdl::FormatConfig<'_>,
) -> Result<(), KdlFmtError> {
    let input = read_stdin().map_err(KdlFmtError::ReadStdin)?;

    let (parsed, version) =
        parse_kdl(&input, args.kdl_version).map_err(|error| KdlFmtError::ParseKdl(None, error))?;

    let formatted = format_kdl(parsed, config, version);

    if input == formatted {
        Ok(())
    } else {
        Err(KdlFmtError::CheckModeChanges)
    }
}

pub fn run_from_args(
    args: &FormatCommandArguments,
    config: &kdl::FormatConfig<'_>,
) -> Result<(), KdlFmtError> {
    let files = find_files_to_handle(args.input.as_slice());

    let mut formatted_file_count = 0;

    for file_path in files {
        let input = std::fs::read_to_string(&file_path).map_err(KdlFmtError::ReadFile)?;

        let (parsed, version) = parse_kdl(&input, args.kdl_version)
            .map_err(|error| KdlFmtError::ParseKdl(Some(file_path.clone()), error))?;

        let formatted = format_kdl(parsed, config, version);

        if formatted != input {
            print_check_changed_file(&file_path);

            formatted_file_count += 1;
        }
    }

    if formatted_file_count == 0 {
        Ok(())
    } else {
        Err(KdlFmtError::CheckModeChanges)
    }
}

pub fn run(args: &FormatCommandArguments, config: &kdl::FormatConfig) -> Result<(), KdlFmtError> {
    if args.stdin || (args.input.len() == 1 && args.input.first().is_some_and(|v| v == "-")) {
        run_from_stdin(args, config)
    } else {
        run_from_args(args, config)
    }
}
