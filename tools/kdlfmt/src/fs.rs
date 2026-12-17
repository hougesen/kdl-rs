const KDLFMT_IGNORE_FILE_NAME: &str = ".kdlfmtignore";

pub const KDL_FILE_EXTENSION: &str = "kdl";

/// Traverses through all given paths.
///
/// Directories are traversed recursively.
// TODO: We should probably add a parameter to disable recursive traversal.
pub fn find_files_to_handle(input_paths: &[String]) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();

    let mut folders = Vec::new();

    for input_path in input_paths {
        let path_buf = std::path::PathBuf::from(input_path);

        if path_buf.is_file() {
            files.push(path_buf);
        } else {
            folders.push(path_buf);
        }
    }

    if !folders.is_empty() {
        let walker = setup_walker(folders);

        for entry in walker {
            if !is_kdl_file(&entry) {
                continue;
            }

            files.push(entry.into_path());
        }
    }

    files
}

fn setup_walker(mut paths: Vec<std::path::PathBuf>) -> core::iter::Flatten<ignore::Walk> {
    let path = paths.pop().unwrap_or_else(|| std::path::PathBuf::from("."));

    let mut walker = ignore::WalkBuilder::new(path);

    for path in paths {
        walker.add(path);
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
    entry.depth() == 0 ||
    // For all cases where a directory is walked (i.e. `depth >= 1`), only `.kdl` files should be
    // checked.
        path.extension().is_some_and(|ft| ft == KDL_FILE_EXTENSION)
}
