use std::ffi::OsString;
use std::path::PathBuf;

use lexopt::prelude::*;
use rice_engine::FileType;

pub const HELP: &str = "\
Convert images locally.

Usage: rice convert <INPUTS>... --to <TYPE> [OPTIONS]

Inputs are files, or folders to convert the files inside.
Each result is saved next to its original unless --output is given.

Options:
      --to <TYPE>      Type to convert to: jpeg, png or webp (lossless)
  -o, --output <PATH>  Folder to save in, or a file name when converting one file
  -r, --recursive      Include subfolders, keeping their layout under --output
      --force          Replace the output file if it already exists
      --quality <N>    JPEG quality, from 1 to 100 [default: 90]
  -h, --help           Print help
  -V, --version        Print version
";

pub enum Request {
    Help,
    Version,
    Convert(ConvertArgs),
}

pub struct ConvertArgs {
    pub inputs: Vec<PathBuf>,
    pub to: Target,
    pub output: Option<PathBuf>,
    pub recursive: bool,
    pub force: bool,
    pub quality: Option<u8>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Jpeg,
    Png,
    Webp,
}

impl Target {
    fn parse(name: &str) -> Result<Self, &'static str> {
        match name {
            "jpeg" | "jpg" => Ok(Self::Jpeg),
            "png" => Ok(Self::Png),
            "webp" => Ok(Self::Webp),
            _ => Err("--to accepts jpeg, png or webp"),
        }
    }

    pub fn file_type(self) -> FileType {
        match self {
            Self::Jpeg => FileType::Jpeg,
            Self::Png => FileType::Png,
            Self::Webp => FileType::WebP,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
        }
    }
}

/// Reads the arguments that follow the program name.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Request, lexopt::Error> {
    let mut parser = lexopt::Parser::from_args(args);
    let mut has_command = false;
    let mut inputs = Vec::new();
    let (mut to, mut output, mut quality) = (None, None, None);
    let (mut recursive, mut force) = (false, false);

    while let Some(argument) = parser.next()? {
        match argument {
            Short('h') | Long("help") => return Ok(Request::Help),
            Short('V') | Long("version") => return Ok(Request::Version),
            Value(command) if !has_command => {
                if command != "convert" {
                    return Err(format!("unknown command {command:?}").into());
                }
                has_command = true;
            }
            Value(input) => inputs.push(input.into()),
            Long("to") => to = Some(parser.value()?.parse_with(Target::parse)?),
            Short('o') | Long("output") => output = Some(parser.value()?.into()),
            Short('r') | Long("recursive") => recursive = true,
            Long("force") => force = true,
            Long("quality") => {
                quality = Some(parser.value()?.parse_with(|text| match text.parse() {
                    Ok(quality @ 1..=100) => Ok(quality),
                    _ => Err("--quality must be from 1 to 100"),
                })?);
            }
            _ => return Err(argument.unexpected()),
        }
    }

    if !has_command {
        return Err("missing command: convert".into());
    }
    if inputs.is_empty() {
        return Err("no input files given".into());
    }
    let to = to.ok_or("missing --to jpeg, png or webp")?;
    if quality.is_some() && to != Target::Jpeg {
        return Err("--quality only applies to --to jpeg".into());
    }
    Ok(Request::Convert(ConvertArgs {
        inputs,
        to,
        output,
        recursive,
        force,
        quality,
    }))
}
