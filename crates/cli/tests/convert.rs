use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use image::{ImageFormat, RgbImage};
use tempfile::tempdir;

fn rice(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rice"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn write_jpeg(path: &Path) {
    RgbImage::new(4, 4)
        .save_with_format(path, ImageFormat::Jpeg)
        .unwrap();
}

#[test]
fn converts_then_refuses_to_overwrite_without_force() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("photo.jpg"));

    let first = rice(dir.path(), &["convert", "photo.jpg", "--to", "png"]);
    assert!(first.status.success());
    assert!(first.stderr.is_empty());
    assert!(dir.path().join("photo.png").exists());

    let second = rice(dir.path(), &["convert", "photo.jpg", "--to", "png"]);
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("--force"));

    let forced = rice(
        dir.path(),
        &["convert", "photo.jpg", "--to", "png", "--force"],
    );
    assert!(forced.status.success());
}

#[test]
fn warns_when_the_extension_is_wrong() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("photo.pdf"));

    let result = rice(dir.path(), &["convert", "photo.pdf", "--to", "png"]);

    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("warning"));
}

#[test]
fn converts_png_to_jpeg_with_a_quality() {
    let dir = tempdir().unwrap();
    RgbImage::new(4, 4)
        .save(dir.path().join("photo.png"))
        .unwrap();
    let run = |extra: &[&str]| {
        let args = [&["convert", "photo.png", "--force", "--to"], extra].concat();
        rice(dir.path(), &args).status.success()
    };

    assert!(run(&["jpeg", "--quality", "60"]));
    assert!(dir.path().join("photo.jpg").exists());
    assert!(run(&["jpg"]));
    assert!(!run(&["jpeg", "--quality", "0"]));
    assert!(!run(&["jpeg", "--quality", "101"]));
}

#[test]
fn rejects_quality_for_png() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("photo.jpg"));

    let args = ["convert", "photo.jpg", "--to", "png", "--quality", "60"];
    let result = rice(dir.path(), &args);

    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--quality"));
    assert!(!dir.path().join("photo.png").exists());
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_batch_carries_on_past_failures_and_lists_them() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("a.jpg"));
    fs::write(dir.path().join("bad.jpg"), b"not an image").unwrap();
    write_jpeg(&dir.path().join("c.jpg"));

    let args = ["convert", "a.jpg", "bad.jpg", "gone.jpg", "c.jpg"];
    let result = rice(dir.path(), &[&args[..], &["--to", "png"]].concat());

    assert!(!result.status.success());
    assert!(dir.path().join("a.png").exists());
    assert!(dir.path().join("c.png").exists());
    let summary = stderr(&result);
    assert!(summary.contains("Converted 2, failed 2"), "{summary}");
    assert!(summary.contains("unknown file type: bad.jpg"), "{summary}");
    assert!(summary.contains("cannot read gone.jpg"), "{summary}");
}

#[test]
fn a_folder_converts_only_the_files_it_can() {
    let dir = tempdir().unwrap();
    let photos = dir.path().join("photos");
    fs::create_dir_all(photos.join("nested")).unwrap();
    write_jpeg(&photos.join("a.jpg"));
    write_jpeg(&photos.join("b.jpeg"));
    write_jpeg(&photos.join("nested/deep.jpg"));
    fs::write(photos.join("notes.txt"), b"hello").unwrap();
    RgbImage::new(4, 4).save(photos.join("done.png")).unwrap();

    let result = rice(dir.path(), &["convert", "photos", "--to", "png"]);

    assert!(result.status.success(), "{}", stderr(&result));
    assert!(stderr(&result).contains("Converted 2, failed 0"));
    assert!(photos.join("a.png").exists());
    assert!(photos.join("b.png").exists());
    assert!(!photos.join("nested/deep.png").exists());
}

#[test]
fn a_folder_with_nothing_to_convert_is_a_failure() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("empty")).unwrap();

    let result = rice(dir.path(), &["convert", "empty", "--to", "png"]);

    assert!(!result.status.success());
    assert!(stderr(&result).contains("nothing to convert"));
}

#[test]
fn force_does_not_let_a_batch_replace_its_own_results() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("a.jpg"));
    RgbImage::new(9, 9)
        .save_with_format(dir.path().join("a.jpeg"), ImageFormat::Jpeg)
        .unwrap();

    let args = ["convert", "a.jpg", "./a.jpeg", "--to", "png", "--force"];
    let result = rice(dir.path(), &args);

    assert!(!result.status.success());
    assert!(stderr(&result).contains("Converted 1, failed 1"));
    let size = image::image_dimensions(dir.path().join("a.png")).unwrap();
    assert_eq!(size, (4, 4));
}

#[test]
fn a_folder_of_mixed_images_converts_to_webp() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("a.jpg"));
    RgbImage::new(4, 4).save(dir.path().join("b.png")).unwrap();

    let result = rice(dir.path(), &["convert", ".", "--to", "webp"]);

    assert!(result.status.success(), "{}", stderr(&result));
    assert!(dir.path().join("a.webp").exists());
    assert!(dir.path().join("b.webp").exists());
}

#[test]
fn output_names_the_file_for_one_input() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("a.jpg"));

    let args = ["convert", "a.jpg", "--to", "png", "-o", "new/cover.png"];
    let result = rice(dir.path(), &args);

    assert!(result.status.success(), "{}", stderr(&result));
    assert!(dir.path().join("new/cover.png").is_file());
    assert!(!dir.path().join("a.png").exists());
}

#[test]
fn output_folder_is_created_and_collects_the_batch() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("photos")).unwrap();
    write_jpeg(&dir.path().join("photos/a.jpg"));
    write_jpeg(&dir.path().join("b.jpg"));

    let args = ["convert", "photos", "b.jpg", "--to", "png", "--output"];
    let result = rice(dir.path(), &[&args[..], &["out/png"]].concat());

    assert!(result.status.success(), "{}", stderr(&result));
    assert!(dir.path().join("out/png/a.png").is_file());
    assert!(dir.path().join("out/png/b.png").is_file());
    assert!(!dir.path().join("photos/a.png").exists());
}

#[test]
fn a_dotted_output_folder_needs_to_exist_or_end_in_a_slash() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("a.jpg"));
    let run = |output: &str| {
        let args = ["convert", "a.jpg", "--to", "png", "--force", "-o", output];
        rice(dir.path(), &args)
    };

    let refused = run("trip.2026");
    assert!(!refused.status.success());
    assert!(stderr(&refused).contains("trip.2026/"));

    assert!(run("trip.2026/").status.success());
    assert!(run("trip.2026").status.success());
    assert!(dir.path().join("trip.2026/a.png").is_file());
}

#[test]
fn rejects_an_output_file_that_cannot_be_right() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("a.jpg"));
    write_jpeg(&dir.path().join("b.jpg"));

    let wrong_type = ["convert", "a.jpg", "--to", "png", "-o", "x.webp"];
    let two_inputs = ["convert", "a.jpg", "b.jpg", "--to", "png", "-o", "x.png"];
    let folder_input = ["convert", ".", "--to", "png", "-o", "x.png"];

    for args in [&wrong_type[..], &two_inputs, &folder_input] {
        let result = rice(dir.path(), args);
        assert_eq!(result.status.code(), Some(2), "{args:?}");
        assert!(stderr(&result).contains("--output"), "{args:?}");
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn same_name_from_two_folders_does_not_overwrite() {
    let dir = tempdir().unwrap();
    for folder in ["one", "two"] {
        fs::create_dir(dir.path().join(folder)).unwrap();
        write_jpeg(&dir.path().join(folder).join("a.jpg"));
    }

    let args = ["convert", "one", "two", "--to", "png", "--force", "-o"];
    let result = rice(dir.path(), &[&args[..], &["out"]].concat());

    assert!(!result.status.success());
    let message = stderr(&result);
    assert!(message.contains("Converted 1, failed 1"), "{message}");
    assert!(message.contains("two/a.jpg"), "{message}");
}

#[test]
fn help_and_version_succeed() {
    let dir = tempdir().unwrap();

    for args in [&["--help"][..], &["-h"], &["convert", "--help"]] {
        let result = rice(dir.path(), args);
        assert!(result.status.success());
        assert!(String::from_utf8_lossy(&result.stdout).contains("Usage: rice convert"));
    }
    let version = rice(dir.path(), &["--version"]).stdout;
    assert!(String::from_utf8_lossy(&version).starts_with("rice "));
}

#[test]
fn bad_arguments_are_explained() {
    let dir = tempdir().unwrap();

    for (args, expected) in [
        (&[][..], "missing command"),
        (&["shrink"], "unknown command"),
        (&["convert", "--to", "png"], "no input files"),
        (&["convert", "a.jpg"], "missing --to"),
        (&["convert", "a.jpg", "--to"], "--to"),
        (&["convert", "a.jpg", "--to", "tiff"], "jpeg, png or webp"),
        (&["convert", "a.jpg", "--to", "png", "--wat"], "--wat"),
    ] {
        let result = rice(dir.path(), args);
        assert_eq!(result.status.code(), Some(2), "{args:?}");
        assert!(stderr(&result).contains(expected), "{}", stderr(&result));
    }
}

#[test]
fn accepts_equals_signs_and_names_that_look_like_options() {
    let dir = tempdir().unwrap();
    write_jpeg(&dir.path().join("--odd.jpg"));

    let args = ["convert", "--to=png", "-o=out", "--", "--odd.jpg"];
    let result = rice(dir.path(), &args);

    assert!(result.status.success(), "{}", stderr(&result));
    assert!(dir.path().join("out/--odd.png").is_file());
}

/// Makes `photos/a.jpg`, `photos/2024/a.jpg` and `photos/2024/may/b.jpg`.
fn write_photo_tree(dir: &Path) {
    fs::create_dir_all(dir.join("photos/2024/may")).unwrap();
    for name in ["a.jpg", "2024/a.jpg", "2024/may/b.jpg"] {
        write_jpeg(&dir.join("photos").join(name));
    }
}

#[test]
fn recursive_converts_subfolders_in_place() {
    let dir = tempdir().unwrap();
    write_photo_tree(dir.path());

    let result = rice(dir.path(), &["convert", "photos", "-r", "--to", "png"]);

    assert!(result.status.success(), "{}", stderr(&result));
    for name in ["a.png", "2024/a.png", "2024/may/b.png"] {
        assert!(dir.path().join("photos").join(name).is_file(), "{name}");
    }
}

#[test]
fn recursive_keeps_the_layout_in_the_output_folder() {
    let dir = tempdir().unwrap();
    write_photo_tree(dir.path());
    fs::create_dir(dir.path().join("photos/empty")).unwrap();

    let args = ["convert", "photos", "--recursive", "--to", "png", "-o=out"];
    let result = rice(dir.path(), &args);

    assert!(result.status.success(), "{}", stderr(&result));
    for name in ["a.png", "2024/a.png", "2024/may/b.png"] {
        assert!(dir.path().join("out").join(name).is_file(), "{name}");
    }
    assert!(!dir.path().join("out/empty").exists());
}

#[test]
fn recursive_does_not_convert_its_own_output_folder() {
    let dir = tempdir().unwrap();
    write_photo_tree(dir.path());
    let run = |to| {
        let args = ["convert", ".", "-r", "--to", to, "-o", "out"];
        rice(dir.path(), &args)
    };

    assert!(run("png").status.success());
    let second = run("webp");

    assert!(stderr(&second).contains("Converted 3, failed 0"));
    assert!(!dir.path().join("out/out").exists());
}

#[cfg(unix)]
#[test]
fn recursive_does_not_follow_folder_links() {
    let dir = tempdir().unwrap();
    write_photo_tree(dir.path());
    std::os::unix::fs::symlink("..", dir.path().join("photos/2024/loop")).unwrap();

    let args = ["convert", "photos", "-r", "--to", "png", "-o", "out"];
    let result = rice(dir.path(), &args);

    assert!(stderr(&result).contains("Converted 3, failed 0"));
}

#[cfg(unix)]
#[test]
fn recursive_reports_an_unreadable_subfolder_and_carries_on() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    write_photo_tree(dir.path());
    let locked = dir.path().join("photos/2024/may");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // Root can read it anyway, so there is nothing to test.
    let is_root = fs::read_dir(&locked).is_ok();

    let result = rice(dir.path(), &["convert", "photos", "-r", "--to", "png"]);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();

    if !is_root {
        let message = stderr(&result);
        assert!(message.contains("Converted 2, failed 1"), "{message}");
        assert!(message.contains("may"), "{message}");
    }
}
