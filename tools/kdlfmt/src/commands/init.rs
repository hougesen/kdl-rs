use miette::IntoDiagnostic;

use crate::{cli::InitCommandArguments, error::KdlFmtError, formatting::format_kdl};

pub fn run(args: &InitCommandArguments) -> Result<(), KdlFmtError> {
    let config_path = std::path::Path::new(crate::config::Config::filename());

    if !args.force
        && config_path
            .try_exists()
            .map_err(|source| KdlFmtError::IoPath {
                path: config_path.into(),
                context: "checking for an existing config file".into(),
                source,
            })?
    {
        return Err(KdlFmtError::ConfigAlreadyExist);
    }

    let config = crate::config::PartialConfig::default();

    let doc = kdl::se::to_document(&config)
        .into_diagnostic()
        .map_err(|report| KdlFmtError::SerializeKdl { report })?;

    let contents = format_kdl(
        doc,
        &kdl::FormatConfig::builder().build(),
        args.kdl_version.unwrap_or_default(),
    );

    std::fs::write(config_path, &contents).map_err(|source| KdlFmtError::IoPath {
        path: config_path.into(),
        context: "writing config file".into(),
        source,
    })
}
