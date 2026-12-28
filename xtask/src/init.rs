//! Turns a copy of the template into a project of its own: gives it a name
//! everywhere, and removes what only the template needs, this file included.
use super::{APP_NAME, PACKAGE};
use std::{
    collections::hash_map::RandomState,
    env,
    error::Error,
    fs,
    hash::{BuildHasher, Hasher},
    io,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) const HELP: &str = "\
Once, to turn the template into your project:
       cargo xtask init <app name> [--package <name>] [--id <bundle id>]
                        [--owner <GitHub owner>] [--description <text>]

  cargo xtask init \"Paper Boat\" --owner my-org
      names the package paper-boat and the macOS bundle dev.paper-boat.app";

const BUNDLE_ID: &str = "dev.starter.app";
const OWNER: &str = "OWNER";
const DESCRIPTION: &str = "A desktop app built with Rust and egui";
const UPGRADE_CODE: &str = "6B1E0C52-41D7-4C0B-9E0A-3B2B4C7A91D5";
const THIS_FILE: &str = "xtask/src/init.rs";
/// Never searched for names.
const SKIPPED: [&str; 4] = [".git", "target", "dist", "fonts"];
/// Names that Cargo or this workspace cannot use for the app.
const RESERVED: [&str; 7] = ["alloc", "build", "core", "deps", "std", "test", "xtask"];

#[derive(Debug, PartialEq)]
struct Project {
    name: String,
    package: String,
    id: String,
    owner: Option<String>,
    description: Option<String>,
}

pub(super) fn run(root: &Path, args: impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let project = Project::from_args(args)?;
    apply(root, &project)?;
    // A name of another length wraps lines elsewhere and sorts differently.
    cargo(root, &["fmt", "--all"])?;
    cargo(root, &["update", "--workspace", "--quiet"])?;
    println!(
        "This is now {} (package {}, bundle id {}).\n\n\
         Next: cargo run, then look through README.md, LICENSE and\n\
         tools/gen_app_icon.py. docs/DESIGN.md explains the look.",
        project.name, project.package, project.id
    );
    Ok(())
}

fn cargo(root: &Path, args: &[&str]) -> Result<(), Box<dyn Error>> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo).current_dir(root).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        let command = args.join(" ");
        Err(format!("The project is renamed, but `cargo {command}` failed; run it again.").into())
    }
}

impl Project {
    fn from_args(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let name = args.next().ok_or("Missing the name of the app")?;
        let (mut package, mut id, mut owner, mut description) = (None, None, None, None);
        while let Some(option) = args.next() {
            let value = match option.as_str() {
                "--package" => &mut package,
                "--id" => &mut id,
                "--owner" => &mut owner,
                "--description" => &mut description,
                _ => return Err(format!("Unknown option: {option}")),
            };
            *value = Some(args.next().ok_or(format!("{option} needs a value"))?);
        }
        let package = package.unwrap_or_else(|| name.to_lowercase().replace([' ', '_', '.'], "-"));
        let project = Self {
            id: id.unwrap_or_else(|| format!("dev.{package}.app")),
            name,
            package,
            owner,
            description,
        };
        project.check()?;
        Ok(project)
    }

    /// The names go into TOML, XML, YAML, shell and Rust. Allowing only what
    /// needs no escaping in any of them keeps this simple.
    fn check(&self) -> Result<(), String> {
        let starts_well = |text: &str| text.starts_with(|c: char| c.is_ascii_alphabetic());
        let plain = |c: char| c.is_ascii_alphanumeric();
        let name = |c: char| plain(c) || " -_.".contains(c);
        if !starts_well(&self.name) || !self.name.chars().all(name) || self.name.ends_with(' ') {
            return Err(
                "The app name must begin with a letter, and may contain ASCII letters, \
                        digits, spaces and . _ -"
                    .into(),
            );
        }
        let package = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if !starts_well(&self.package) || !self.package.chars().all(package) {
            return Err("The package name must be lowercase letters, digits and -".into());
        }
        if RESERVED.contains(&self.package.as_str()) || self.package == PACKAGE {
            return Err(format!("The package cannot be called {}", self.package));
        }
        let id = |c: char| plain(c) || c == '-' || c == '.';
        if !starts_well(&self.id) || !self.id.contains('.') || !self.id.chars().all(id) {
            return Err("The bundle id must look like com.example.app".into());
        }
        if let Some(owner) = &self.owner
            && (owner.is_empty() || !owner.chars().all(|c| plain(c) || c == '-'))
        {
            return Err("The owner must be a GitHub user or organization".into());
        }
        if let Some(description) = &self.description
            && (description.is_empty()
                || description.contains(|c: char| c.is_control() || "\"\\$`&<>#:".contains(c)))
        {
            return Err("The description must be one line without \" \\ $ ` & < > # :".into());
        }
        Ok(())
    }
}

fn apply(root: &Path, project: &Project) -> Result<(), Box<dyn Error>> {
    // Rust code writes the other crates with an underscore, like app_core.
    let (crates, new_crates) = (
        format!("{}_", PACKAGE.replace('-', "_")),
        format!("{}_", project.package.replace('-', "_")),
    );
    let upgrade_code = random_guid();
    // Where several match, the first one counts.
    let mut names = vec![
        (BUNDLE_ID, project.id.as_str()),
        (UPGRADE_CODE, upgrade_code.as_str()),
        (crates.as_str(), new_crates.as_str()),
        (APP_NAME, project.name.as_str()),
        (PACKAGE, project.package.as_str()),
    ];
    if let Some(owner) = &project.owner {
        names.push((OWNER, owner));
    }
    if let Some(description) = &project.description {
        names.push((DESCRIPTION, description));
    }
    let mut files = Vec::new();
    collect(root, &mut files)?;
    let mut changes = Vec::new();
    for path in files {
        if path == root.join(THIS_FILE) {
            continue;
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => continue,
            Err(error) => return Err(format!("{}: {error}", path.display()).into()),
        };
        let own = without_template_parts(&text)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let new = replace_all(&own, &names);
        if new != text {
            changes.push((path, new));
        }
    }
    for (path, text) in changes {
        fs::write(path, text)?;
    }
    fs::remove_file(root.join(THIS_FILE))?;
    Ok(())
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if SKIPPED.iter().any(|name| entry.file_name() == *name) {
            continue;
        }
        if kind.is_dir() {
            collect(&entry.path(), files)?;
        } else if kind.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}

/// In one pass, so that a new name that contains an old one stays as it is.
fn replace_all(text: &str, names: &[(&str, &str)]) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        if let Some((old, new)) = names.iter().find(|(old, _)| rest.starts_with(old)) {
            result.push_str(new);
            rest = &rest[old.len()..];
        } else {
            result.push(letter);
            rest = &rest[letter.len_utf8()..];
        }
    }
    result
}

/// Drop everything between lines that contain `template:begin` and `template:end`.
fn without_template_parts(text: &str) -> Result<String, String> {
    let mut result = String::with_capacity(text.len());
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        match (
            line.contains("template:begin"),
            line.contains("template:end"),
        ) {
            (true, false) if !inside => inside = true,
            (false, true) if inside => inside = false,
            (false, false) => {
                if !inside {
                    result.push_str(line);
                }
            }
            _ => return Err(format!("unexpected mark: {}", line.trim())),
        }
    }
    if inside {
        return Err("a template part does not end".into());
    }
    Ok(result)
}

/// Windows tells apps apart by this, so every project needs its own.
fn random_guid() -> String {
    // The standard library seeds its hash maps from the system's random source.
    let random = || RandomState::new().build_hasher().finish();
    let (high, low) = (random(), random());
    let high = high & !0xf000 | 0x4000;
    let low = low & !(0b11 << 62) | 0b10 << 62;
    format!(
        "{:08X}-{:04X}-{:04X}-{:04X}-{:012X}",
        high >> 32,
        high >> 16 & 0xffff,
        high & 0xffff,
        low >> 48,
        low & 0xffff_ffff_ffff
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(args: &[&str]) -> Result<Project, String> {
        Project::from_args(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn the_other_names_follow_from_the_first() {
        let named = project(&["Paper Boat"]).unwrap();
        assert_eq!(named.package, "paper-boat");
        assert_eq!(named.id, "dev.paper-boat.app");
        let named = project(&["Paper Boat", "--package", "boat", "--id", "com.a.b"]).unwrap();
        assert_eq!(
            (named.package.as_str(), named.id.as_str()),
            ("boat", "com.a.b")
        );
    }

    #[test]
    fn names_that_would_need_escaping_are_refused() {
        for args in [
            &[][..],
            &["1st"],
            &["A & B"],
            &["Core"],
            &["Café"],
            &["A", "--id", "app"],
            &["A", "--owner", "a/b"],
            &["A", "--description", "50% \"more\""],
            &["A", "--package"],
            &["A", "--what", "x"],
        ] {
            assert!(project(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn new_names_are_not_replaced_again() {
        let names = [("Old", "Older"), ("old", "Old")];
        assert_eq!(replace_all("Old old é", &names), "Older Old é");
    }

    #[test]
    fn marked_parts_are_removed_and_must_be_closed() {
        let text = "a\n# template:begin\nb\n# template:end\nc";
        assert_eq!(without_template_parts(text).unwrap(), "a\nc");
        assert!(without_template_parts("# template:begin\n").is_err());
        assert!(without_template_parts("# template:end\n").is_err());
    }

    #[test]
    fn upgrade_codes_are_random_and_well_formed() {
        let guid = random_guid();
        assert_ne!(guid, random_guid());
        let lengths: Vec<_> = guid.split('-').map(str::len).collect();
        assert_eq!(lengths, [8, 4, 4, 4, 12]);
        assert_eq!(guid.as_bytes()[14], b'4');
    }

    /// Run on a copy of the text files, nothing of the template is left.
    #[test]
    fn a_new_project_has_only_its_own_name() {
        let root = super::super::workspace_root().unwrap();
        let copy = env::temp_dir().join(format!("template-init-{}", std::process::id()));
        let mut files = Vec::new();
        collect(&root, &mut files).unwrap();
        for file in files {
            let target = copy.join(file.strip_prefix(&root).unwrap());
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(file, target).unwrap();
        }
        let project = project(&["Paper Boat", "--owner", "me", "--description", "It floats"]);
        apply(&copy, &project.unwrap()).unwrap();

        let mut files = Vec::new();
        collect(&copy, &mut files).unwrap();
        for file in files {
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            assert!(
                !text.to_lowercase().contains(PACKAGE),
                "{PACKAGE} in {}",
                file.display()
            );
            for old in ["template:", OWNER, DESCRIPTION, UPGRADE_CODE] {
                assert!(!text.contains(old), "{old} in {}", file.display());
            }
        }
        let plist = fs::read_to_string(copy.join("assets/macos/Info.plist")).unwrap();
        assert!(plist.contains("<string>dev.paper-boat.app</string>"));
        let manifest = fs::read_to_string(copy.join("Cargo.toml")).unwrap();
        assert!(manifest.starts_with("[package]\nname = \"paper-boat\"\n"));
        assert!(manifest.contains("https://github.com/me/paper-boat"));
        assert!(manifest.contains("paper-boat-editor = { path = \"crates/editor\" }"));
        let code = fs::read_to_string(copy.join("src/ui/editor.rs")).unwrap();
        assert!(code.contains("use paper_boat_editor::"));
        assert!(!copy.join(THIS_FILE).exists());
        fs::remove_dir_all(copy).unwrap();
    }
}
