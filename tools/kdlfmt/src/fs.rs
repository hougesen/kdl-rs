const KDLFMT_IGNORE_FILE_NAME: &str = ".kdlfmtignore";

const KDL_FILE_EXTENSION: &str = "kdl";

/// Traverses through all given paths.
///
/// Directories are traversed recursively.
// TODO: We should probably add a parameter to disable recursive traversal.
#[inline]
pub fn find_files_to_handle(input_paths: &[String]) -> Vec<std::path::PathBuf> {
    let walker = setup_walker(input_paths);

    walker
        .into_iter()
        .filter_map(|entry| {
            if !is_kdl_file(&entry) {
                return None;
            }

            Some(entry.into_path())
        })
        .collect()
}

#[inline]
fn setup_walker(paths: &[String]) -> core::iter::Flatten<ignore::Walk> {
    let path = paths
        .first()
        .map_or_else(|| std::path::PathBuf::from("."), std::path::PathBuf::from);

    let mut walker = ignore::WalkBuilder::new(path);

    if paths.len() > 1 {
        for path in paths.iter().skip(1) {
            walker.add(std::path::PathBuf::from(path));
        }
    }

    walker
        .standard_filters(true)
        .parents(true)
        .hidden(true)
        .add_custom_ignore_filename(KDLFMT_IGNORE_FILE_NAME)
        .build()
        .flatten()
}

/// Returns whether a walked entry is a kdl file that should be processed.
#[inline]
fn is_kdl_file(entry: &ignore::DirEntry) -> bool {
    let path = entry.path();

    // Only parse files
    if !path.is_file() {
        return false;
    }

    // In case of `depth == 0`, this file was explicitly specified and should always be linted.
    if entry.depth() == 0 {
        return true;
    }

    // For all cases where a directory is walked (i.e. `depth >= 1`), only `.kdl` files should be
    // checked.
    path.extension().is_some_and(|ft| ft == KDL_FILE_EXTENSION)
}
