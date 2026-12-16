use crate::{
    cli::{FormatCommandArguments, read_stdin},
    error::KdlFmtError,
    formatting::{format_kdl, parse_kdl},
    fs::find_files_to_handle,
    terminal::{print_format_changed_file, print_format_finished, print_format_unchanged_file},
};

fn run_from_stdin(
    args: &FormatCommandArguments,
    config: &kdl::FormatConfig<'_>,
) -> Result<(), KdlFmtError> {
    let input = read_stdin().map_err(|source| KdlFmtError::ReadStdin { source })?;

    let (parsed, version) = parse_kdl(&input, args.kdl_version)
        .map_err(|report| KdlFmtError::ParseKdl { path: None, report })?;

    let formatted = format_kdl(parsed, config, version);

    print!("{formatted}");

    Ok(())
}

fn run_from_args(
    args: &FormatCommandArguments,
    config: &kdl::FormatConfig<'_>,
) -> Result<(), KdlFmtError> {
    let overall_start_time = std::time::Instant::now();

    let file_paths = find_files_to_handle(args.input.as_slice());
    let file_count = file_paths.len();

    for file_path in file_paths {
        let file_start_time = std::time::Instant::now();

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

        let time_elapsed = file_start_time.elapsed();

        if formatted == input {
            print_format_unchanged_file(&file_path, time_elapsed);
        } else {
            std::fs::write(&file_path, &formatted).map_err(|source| KdlFmtError::IoPath {
                path: file_path.clone(),
                context: "writing formatted file".into(),
                source,
            })?;

            print_format_changed_file(&file_path, time_elapsed);
        }
    }

    print_format_finished(file_count, overall_start_time.elapsed());

    Ok(())
}

pub fn run(args: &FormatCommandArguments, config: &kdl::FormatConfig) -> Result<(), KdlFmtError> {
    if args.stdin || (args.input.len() == 1 && args.input.first().is_some_and(|v| v == "-")) {
        run_from_stdin(args, config)
    } else {
        run_from_args(args, config)
    }
}
