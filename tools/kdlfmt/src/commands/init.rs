use miette::IntoDiagnostic;

use crate::{
    cli::InitCommandArguments,
    config::{Config, PartialConfig},
    error::KdlFmtError,
    formatting::format_kdl,
};

pub fn run(args: &InitCommandArguments) -> Result<(), KdlFmtError> {
    let path = std::path::Path::new(Config::filename());

    if !args.force && path.exists() {
        return Err(KdlFmtError::ConfigAlreadyExist);
    }

    let doc = kdl::se::to_document(&PartialConfig {
        indent_size: Some(4),
        use_tabs: Some(false),
    })
    .into_diagnostic()
    .map_err(KdlFmtError::SerializeConfig)?;

    let contents = format_kdl(
        doc,
        &kdl::FormatConfig::builder().build(),
        args.kdl_version.unwrap_or_default(),
    );

    std::fs::write(path, &contents).map_err(KdlFmtError::WriteConfig)
}
