use crate::{
    cli::{FormatCommandArguments, read_stdin},
    error::KdlFmtError,
    formatting::{format_kdl, parse_kdl},
    fs::find_files_to_handle,
    terminal::print_check_changed_file,
};

/// Run the check subcommand with the file to format being passed in via stdin.
fn run_from_stdin(
    args: &FormatCommandArguments,
    config: &kdl::FormatConfig<'_>,
) -> Result<(), KdlFmtError> {
    let input = read_stdin().map_err(|source| KdlFmtError::ReadStdin { source })?;

    let (parsed, version) = parse_kdl(&input, args.kdl_version)
        .map_err(|report| KdlFmtError::ParseKdl { path: None, report })?;

    let formatted = format_kdl(parsed, config, version);

    if input == formatted {
        Ok(())
    } else {
        Err(KdlFmtError::CheckModeChanges)
    }
}

/// Run the check subcommand with thepaths to the files to format being provided as arguments.
///
/// Each path is individually checked, while directories are walked through recursively.
pub fn run_from_args(
    args: &FormatCommandArguments,
    config: &kdl::FormatConfig<'_>,
) -> Result<(), KdlFmtError> {
    let file_paths = find_files_to_handle(args.input.as_slice());

    let mut formatted_file_count = 0;

    for file_path in file_paths {
        let input = std::fs::read_to_string(&file_path).map_err(|source| KdlFmtError::IoPath {
            path: file_path.clone(),
            context: "reading file".into(),
            source,
        })?;

        let (parsed, version) =
            parse_kdl(&input, args.kdl_version).map_err(|report| KdlFmtError::ParseKdl {
                path: Some(file_path.clone()),
                report,
            })?;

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

/// Helper wrapper that decides whether we should read from stdin or check specific files
pub fn run(args: &FormatCommandArguments, config: &kdl::FormatConfig) -> Result<(), KdlFmtError> {
    if args.stdin || (args.input.len() == 1 && args.input.first().is_some_and(|v| v == "-")) {
        run_from_stdin(args, config)
    } else {
        run_from_args(args, config)
    }
}
