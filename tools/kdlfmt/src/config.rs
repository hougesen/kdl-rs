use miette::IntoDiagnostic;

use crate::error::KdlFmtError;

pub struct Config {
    pub indent: String,
}

impl Config {
    #[inline]
    pub fn load(path: Option<&std::path::Path>) -> Result<Self, KdlFmtError> {
        let partial_config = PartialConfig::load(path)?;

        Ok(Self {
            indent: Self::construct_indent(partial_config.use_tabs, partial_config.indent_size),
        })
    }

    #[inline]
    fn construct_indent(use_tabs: Option<bool>, indent_size: Option<usize>) -> String {
        let use_tabs = use_tabs.unwrap_or_default();

        let indent_size = indent_size.unwrap_or(if use_tabs { 1 } else { 4 });

        (0..indent_size)
            .map(|_| if use_tabs { '\t' } else { ' ' })
            .collect::<String>()
    }

    #[inline]
    pub fn get_formatter_config(&self) -> kdl::FormatConfig<'_> {
        kdl::FormatConfigBuilder::new().indent(&self.indent).build()
    }

    #[inline]
    pub const fn filename() -> &'static str {
        "kdlfmt.kdl"
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct PartialConfig {
    indent_size: Option<usize>,

    use_tabs: Option<bool>,
}

impl Default for PartialConfig {
    #[inline]
    fn default() -> Self {
        Self {
            indent_size: Some(4),
            use_tabs: Some(false),
        }
    }
}

impl PartialConfig {
    #[inline]
    fn load(path: Option<&std::path::Path>) -> Result<Self, KdlFmtError> {
        if let Some(config_from_path) = path.map(Self::load_from_specific_path) {
            return config_from_path;
        }

        if let Some(config) = Self::load_config_from_kdlfmt_kdl()? {
            return Ok(config);
        }

        if let Some(config) = Self::load_config_from_editorconfig(path) {
            return Ok(config);
        }

        Ok(Self::default())
    }

    #[inline]
    fn load_from_specific_path(path: &std::path::Path) -> Result<Self, KdlFmtError> {
        let contents = std::fs::read_to_string(path).map_err(|source| KdlFmtError::IoPath {
            path: path.into(),
            context: "reading config file".into(),
            source,
        })?;

        kdl::de::from_str(&contents)
            .into_diagnostic()
            .map_err(|report| KdlFmtError::ParseKdl {
                path: Some(path.to_path_buf()),
                report,
            })
    }

    #[inline]
    fn load_config_from_kdlfmt_kdl() -> Result<Option<Self>, KdlFmtError> {
        let path = std::path::Path::new(Config::filename());

        if let Ok(contents) = std::fs::read_to_string(path) {
            return kdl::de::from_str(&contents)
                .into_diagnostic()
                .map_err(|report| KdlFmtError::ParseKdl {
                    path: Some(path.to_path_buf()),
                    report,
                });
        }

        Ok(None)
    }

    #[inline]
    fn load_config_from_editorconfig(path: Option<&std::path::Path>) -> Option<Self> {
        ec4rs::properties_of(path.unwrap_or_else(|| std::path::Path::new("dummy.kdl")))
            .ok()
            .map(|properties| {
                let use_tabs = properties
                    .get::<ec4rs::property::IndentStyle>()
                    .ok()
                    .map(|indent_style| matches!(indent_style, ec4rs::property::IndentStyle::Tabs));

                let indent_size = properties
                    .get::<ec4rs::property::IndentSize>()
                    .ok()
                    .and_then(|value| match value {
                        ec4rs::property::IndentSize::Value(value) => Some(value),
                        ec4rs::property::IndentSize::UseTabWidth => properties
                            .get::<ec4rs::property::TabWidth>()
                            .ok()
                            .map(|x| match x {
                                ec4rs::property::TabWidth::Value(value) => value,
                            }),
                    });

                Self {
                    indent_size,
                    use_tabs,
                }
            })
    }
}
