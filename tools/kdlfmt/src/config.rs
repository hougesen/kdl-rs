use miette::IntoDiagnostic;

use crate::error::KdlFmtError;

pub struct Config {
    pub indent: String,
}

impl Config {
    /// The name of the default kdlfmt config file.
    pub const FILENAME: &str = "kdlfmt.kdl";

    #[inline]
    pub fn load(path: Option<&std::path::Path>) -> Result<Self, KdlFmtError> {
        let partial_config = PartialConfig::load(path)?;

        Ok(Self {
            indent: Self::construct_indent(partial_config.use_tabs, partial_config.indent_size),
        })
    }

    /// Return the indentation prefix for a given width and type.
    #[inline]
    fn construct_indent(use_tabs: Option<bool>, indent_size: Option<usize>) -> String {
        let use_tabs = use_tabs.unwrap_or_default();

        let indent_size = indent_size.unwrap_or(if use_tabs { 1 } else { 4 });

        let ch = if use_tabs { '\t' } else { ' ' };

        core::iter::repeat_n(ch, indent_size).collect::<String>()
    }

    #[inline]
    pub fn get_formatter_config(&self) -> kdl::FormatConfig<'_> {
        kdl::FormatConfigBuilder::new().indent(&self.indent).build()
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct PartialConfig {
    /// Width of a single level of indentation.
    ///
    /// Defaults to `1` (tab) when `use_tabs` is `true`.
    ///
    /// Defaults to `4` (spaces) when `use_tabs` is `false`.
    indent_size: Option<usize>,

    /// Indent with tabs instead of spaces.
    ///
    /// Set to `false` by default.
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
    /// Attempts to load a [`Config`] from a given path.
    ///
    /// If no path is specified, we fall back to the default config name (`kdlfmt.kdl`) in the current
    /// directory.
    ///
    /// If a default config isn't found, the code looks for an EditorConfig instead.
    ///
    /// If that isn't found either, we fallback to the default config.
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

    /// Load a [`Config`] from the specified path.
    ///
    /// A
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
        let path = std::path::Path::new(Config::FILENAME);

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

    /// Return the config that applies for a file at the given `path`, if an EditorConfig is present.
    ///
    /// The following properties are deduced from the editorconfig:
    ///
    /// - `indent_style`
    /// - `indent_size`
    /// - `tab_width`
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
