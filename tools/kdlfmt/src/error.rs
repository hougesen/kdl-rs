#[derive(Debug)]
pub enum KdlFmtError {
    CheckModeChanges,
    ConfigAlreadyExist,
    DeserializeConfig(miette::Report),
    ParseKdl(Option<std::path::PathBuf>, miette::Error),
    ReadConfig(std::io::Error),
    ReadFile(std::io::Error),
    ReadStdin(std::io::Error),
    SerializeConfig(miette::Report),
    WriteConfig(std::io::Error),
    WriteFile(std::io::Error),
}

impl core::fmt::Display for KdlFmtError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CheckModeChanges => write!(
                f,
                "Some files are not formatted (check mode is on, so no files were changed)"
            ),
            Self::ConfigAlreadyExist => write!(f, "A config file already exists in this directory"),
            Self::DeserializeConfig(err) => write!(f, "Could not parse the config file: {err}"),
            Self::ParseKdl(maybe_path, err) => {
                if let Some(path) = maybe_path {
                    write!(f, "Could not parse '{}' as KDL: {err:?}", path.display())
                } else {
                    write!(f, "Could not parse the input as KDL: {err:?}")
                }
            }
            Self::ReadConfig(err) => write!(f, "Could not read the config file: {err}"),
            Self::ReadFile(err) => write!(f, "Could not read the file: {err}"),
            Self::ReadStdin(err) => write!(f, "Could not read from stdin: {err}"),
            Self::SerializeConfig(err) => write!(f, "Could not serialize the config: {err}"),
            Self::WriteConfig(err) => write!(f, "Could not write the config file: {err}"),
            Self::WriteFile(err) => write!(f, "Could not write the file: {err}"),
        }
    }
}

impl core::error::Error for KdlFmtError {}
