mod args;
mod inputs;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{fs, io};

use args::{ConvertArgs, HELP, Request, Target};
use inputs::{Failure, Finder, Input};
use rice_engine::{
    ConvertOptions, Error, convert, detect_file_type, detect_file_type_from_contents,
};

fn main() -> ExitCode {
    let args = match args::parse(std::env::args_os().skip(1)) {
        Ok(Request::Convert(args)) => args,
        Ok(Request::Help) => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Ok(Request::Version) => {
            println!("rice {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(error) => return reject_arguments(&error.to_string()),
    };
    let ConvertArgs {
        inputs,
        to,
        output,
        recursive,
        force,
        quality,
    } = args;
    let destination = match output {
        None => Destination::BesideInput,
        Some(output) => match Destination::parse(output, &inputs, to) {
            Ok(destination) => destination,
            Err(reason) => return reject_arguments(&reason),
        },
    };

    let mut options = ConvertOptions {
        overwrite: force,
        ..Default::default()
    };
    if let Some(quality) = quality {
        options.quality = quality;
    }

    let mut failures = Vec::new();
    let finder = Finder {
        to: to.file_type(),
        recursive,
        skip: match &destination {
            Destination::Folder(folder) => Some(folder),
            _ => None,
        },
    };
    let files = finder.find(inputs, &mut failures);
    let total = files.len() + failures.len();
    if !files.is_empty()
        && let Err(error) = destination.create_folder_for(Path::new(""))
    {
        eprintln!("error: cannot create the --output folder: {error}");
        return ExitCode::FAILURE;
    }
    let mut saved = HashSet::new();
    for input in files {
        let output = destination.output_for(&input, to);
        warn_if_misnamed(&input.path);
        let result = destination
            .create_folder_for(&input.relative)
            .map_err(|error| format!("cannot create a folder for the result: {error}"))
            .and_then(|()| convert_once(&input.path, &output, &options, &mut saved));
        match result {
            Ok(()) => println!("Saved {}", output.display()),
            Err(reason) => failures.push((input.path, reason)),
        }
    }

    report(total, &failures);
    if failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn reject_arguments(reason: &str) -> ExitCode {
    eprintln!("error: {reason}\n\nFor more information, try 'rice --help'.");
    ExitCode::from(2)
}

/// Where results go.
enum Destination {
    BesideInput,
    Folder(PathBuf),
    File(PathBuf),
}

impl Destination {
    /// Reads `--output` as a folder if it exists as one, ends in a slash or has no
    /// extension. Anything else is a file name, which must suit `inputs` and `to`.
    fn parse(output: PathBuf, inputs: &[PathBuf], to: Target) -> Result<Self, String> {
        let ends_in_slash = output.to_string_lossy().ends_with(std::path::is_separator);
        if output.is_dir() || ends_in_slash || output.extension().is_none() {
            return Ok(Self::Folder(output));
        }

        let name = output.display();
        if detect_file_type(&output) != Some(to.file_type()) {
            return Err(format!(
                "--output {name} is not a {} file name; for a folder, write {name}/",
                to.file_type()
            ));
        }
        if inputs.len() > 1 || inputs[0].is_dir() {
            return Err(format!(
                "--output {name} names one file, so it needs exactly one input file"
            ));
        }
        Ok(Self::File(output))
    }

    /// Creates the folder that will hold the result for `relative`.
    fn create_folder_for(&self, relative: &Path) -> io::Result<()> {
        match self {
            Self::BesideInput => Ok(()),
            Self::Folder(folder) => {
                fs::create_dir_all(folder.join(relative.parent().unwrap_or(Path::new(""))))
            }
            Self::File(file) => file.parent().map_or(Ok(()), fs::create_dir_all),
        }
    }

    fn output_for(&self, input: &Input, to: Target) -> PathBuf {
        match self {
            Self::BesideInput => input.path.with_extension(to.extension()),
            Self::Folder(folder) => folder.join(input.relative.with_extension(to.extension())),
            Self::File(file) => file.clone(),
        }
    }
}

/// Converts one file, unless this run already saved something at `output`.
///
/// Without this check, `--force` would let `a.jpeg` replace the result of `a.jpg`.
fn convert_once(
    input: &Path,
    output: &Path,
    options: &ConvertOptions,
    saved: &mut HashSet<PathBuf>,
) -> Result<(), String> {
    if output
        .canonicalize()
        .is_ok_and(|path| saved.contains(&path))
    {
        return Err(format!(
            "{} was already saved from another input",
            output.display()
        ));
    }
    convert(input, output, options).map_err(|error| match error {
        Error::OutputExists { .. } => format!("{error} (use --force to replace it)"),
        Error::OutputIsInput { .. } => format!("{error}, or use --output"),
        _ => error.to_string(),
    })?;
    saved.extend(output.canonicalize());
    Ok(())
}

fn report(total: usize, failures: &[Failure]) {
    if total > 1 {
        let converted = total - failures.len();
        eprintln!("Converted {converted}, failed {}", failures.len());
    }
    for (input, reason) in failures {
        // Some decoder messages end in a newline, and most reasons already name the input.
        let (input, reason) = (input.display().to_string(), reason.trim_end());
        if reason.contains(&input) {
            eprintln!("error: {reason}");
        } else {
            eprintln!("error: {input}: {reason}");
        }
    }
}

fn warn_if_misnamed(input: &Path) {
    // `convert` reports read failures, so they are ignored here.
    let contents = detect_file_type_from_contents(input);
    if let (Some(named), Ok(Some(actual))) = (detect_file_type(input), contents)
        && named != actual
    {
        eprintln!(
            "warning: {} is named as {named} but contains {actual}",
            input.display()
        );
    }
}
