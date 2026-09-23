use std::iter::Flatten;

const KDLFMT_IGNORE_FILE_NAME: &str = ".kdlfmtignore";

pub const KDL_FILE_EXTENSION: &str = "kdl";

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
            let file_path = entry.path();

            if !file_path.is_file() {
                continue;
            }

            if file_path
                .extension()
                .is_none_or(|ft| ft != KDL_FILE_EXTENSION)
            {
                continue;
            }

            files.push(file_path.to_path_buf());
        }
    }

    files
}

fn setup_walker(mut paths: Vec<std::path::PathBuf>) -> Flatten<ignore::Walk> {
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
