use std::path::{Path, PathBuf};
use std::{fs, io};

use rice_engine::{FileType, detect_file_type_from_contents};

/// An input and why it was not converted.
pub type Failure = (PathBuf, String);

/// A file to convert.
pub struct Input {
    pub path: PathBuf,
    /// The path below the folder the user named, or just the file name.
    pub relative: PathBuf,
}

pub struct Finder<'a> {
    pub to: FileType,
    pub recursive: bool,
    /// The output folder, so that a later run does not convert earlier results.
    pub skip: Option<&'a Path>,
}

impl Finder<'_> {
    /// Replaces each folder with the files in it that can be converted.
    pub fn find(&self, inputs: Vec<PathBuf>, failures: &mut Vec<Failure>) -> Vec<Input> {
        let skip = self.skip.and_then(|folder| folder.canonicalize().ok());
        let mut files = Vec::new();
        for path in inputs {
            if !path.is_dir() {
                let relative = path.file_name().unwrap_or_default().into();
                files.push(Input { path, relative });
                continue;
            }

            let before = (files.len(), failures.len());
            // Folders still to visit; a list, so deep trees cannot overflow the stack.
            let mut pending = vec![path.clone()];
            while let Some(folder) = pending.pop() {
                if let Err(error) =
                    self.read_folder(&folder, &path, skip.as_deref(), &mut files, &mut pending)
                {
                    failures.push((folder, format!("cannot read folder: {error}")));
                }
            }
            files[before.0..].sort_by(|a, b| a.path.cmp(&b.path));

            if before == (files.len(), failures.len()) {
                let hint = if self.recursive {
                    ""
                } else {
                    " (--recursive includes subfolders)"
                };
                failures.push((path, format!("nothing to convert to {}{hint}", self.to)));
            }
        }
        files
    }

    fn read_folder(
        &self,
        folder: &Path,
        root: &Path,
        skip: Option<&Path>,
        files: &mut Vec<Input>,
        pending: &mut Vec<PathBuf>,
    ) -> io::Result<()> {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            // Unlike `Path::is_dir`, this is false for links, which could form a loop.
            if entry.file_type()?.is_dir() {
                let is_output = skip.is_some() && path.canonicalize().ok().as_deref() == skip;
                if self.recursive && !is_output {
                    pending.push(path);
                }
            } else if path.is_file() && self.is_wanted(&path) {
                let relative = path.strip_prefix(root).unwrap_or(&path).into();
                files.push(Input { path, relative });
            }
        }
        Ok(())
    }

    fn is_wanted(&self, path: &Path) -> bool {
        match detect_file_type_from_contents(path) {
            Ok(found) => found.is_some_and(|from| from.can_convert_to(self.to)),
            // Keep it, so the unreadable file is reported instead of skipped.
            Err(_) => true,
        }
    }
}
