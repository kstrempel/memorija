use std::fs;
use std::path::{Path, PathBuf};

/// Starter content written to a freshly created memory root.
const SEED_FILENAME: &str = "MEMORY.md";

const SEED_TEXT: &str = r#"# Memory

This directory (`~/.memorija/memories`) is your persistent memory: everything
here survives between sessions. Before starting any task, view this directory
to recover earlier progress, and record new progress here as you work.

Suggested organization:

- One file per topic or project (e.g. `projects/alpha/notes.txt`).
- Keep a `progress.md` tracking what is done and what comes next.
- Rename or delete files that are no longer relevant; avoid clutter.

Use the `memory` tool's commands (`view`, `create`, `str_replace`, `insert`,
`delete`, `rename`) to read and maintain these files.
"#;

/// The memory root for a given home directory: `~/.memorija/memories`.
pub fn root_in(home: &Path) -> PathBuf {
    home.join(".memorija").join("memories")
}

/// The memory root in the current user's home directory.
///
/// `HOME` is preferred because it is the location macOS and Linux define and
/// the one tests point at a temporary directory; Windows normally defines only
/// `USERPROFILE`, so it is the fallback (design D8).
pub fn resolve() -> std::io::Result<PathBuf> {
    let home = home_from(std::env::var_os("HOME"), std::env::var_os("USERPROFILE"))?;
    Ok(root_in(Path::new(&home)))
}

/// Resolve the memory root with explicit overrides: `--root` takes precedence,
/// then a non-empty `MEMORIJA_ROOT` environment variable, then `~/.memorija/memories`.
pub fn resolve_with(cli_root: Option<&Path>) -> std::io::Result<PathBuf> {
    resolve_with_env(cli_root, std::env::var_os("MEMORIJA_ROOT"))
}

fn resolve_with_env(
    cli_root: Option<&Path>,
    env_root: Option<std::ffi::OsString>,
) -> std::io::Result<PathBuf> {
    if let Some(path) = cli_root {
        return Ok(path.to_path_buf());
    }
    if let Some(env) = env_root
        && !env.is_empty()
    {
        return Ok(PathBuf::from(env));
    }
    resolve()
}

/// The shared model cache directory (`~/.memorija/models`) when a home
/// directory is available, so overriding the memory root does not re-download
/// the embedding model.
pub fn default_models_dir() -> Option<PathBuf> {
    let home = home_from(std::env::var_os("HOME"), std::env::var_os("USERPROFILE")).ok()?;
    Some(Path::new(&home).join(".memorija").join("models"))
}

/// Pick the home directory from the variables that can define it, preferring
/// `HOME` so macOS and Linux are unaffected.
fn home_from(
    home: Option<std::ffi::OsString>,
    user_profile: Option<std::ffi::OsString>,
) -> std::io::Result<std::ffi::OsString> {
    home.or(user_profile)
        .ok_or_else(|| std::io::Error::other("neither HOME nor USERPROFILE is set"))
}

/// Create the memory root (and seed it) if it does not exist yet.
///
/// An existing root is left completely untouched — in particular, an existing
/// `MEMORY.md` is never overwritten.
pub fn ensure(root: &Path) -> std::io::Result<()> {
    if root.exists() {
        return Ok(());
    }
    fs::create_dir_all(root)?;
    fs::write(root.join(SEED_FILENAME), SEED_TEXT)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "memorija-test-{}-{}-{}",
            label,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn root_lives_under_home() {
        assert_eq!(
            root_in(Path::new("/home/tester")),
            PathBuf::from("/home/tester/.memorija/memories")
        );
    }

    #[test]
    fn home_prefers_home_over_userprofile() {
        assert_eq!(
            home_from(Some("/home/tester".into()), Some("/users/tester".into())).unwrap(),
            std::ffi::OsString::from("/home/tester")
        );
    }

    #[test]
    fn home_falls_back_to_userprofile() {
        assert_eq!(
            home_from(None, Some("/users/tester".into())).unwrap(),
            std::ffi::OsString::from("/users/tester")
        );
    }

    #[test]
    fn missing_home_names_both_variables() {
        let error = home_from(None, None).unwrap_err().to_string();
        assert!(
            error.contains("HOME") && error.contains("USERPROFILE"),
            "error should name both variables: {error}"
        );
    }

    #[test]
    fn fresh_start_creates_root_and_seed() {
        let home = temp_root("fresh");
        let root = root_in(&home);
        assert!(!root.exists());

        ensure(&root).unwrap();
        assert!(root.is_dir());
        let seed = fs::read_to_string(root.join(SEED_FILENAME)).unwrap();
        assert!(
            seed.contains("persistent memory"),
            "seed should give usage guidance"
        );
    }

    #[test]
    fn existing_root_is_untouched() {
        let home = temp_root("existing");
        let root = root_in(&home);
        ensure(&root).unwrap();

        // User content written after the first launch must survive.
        fs::write(root.join(SEED_FILENAME), "my own memory").unwrap();
        fs::create_dir_all(root.join("projects")).unwrap();
        fs::write(root.join("projects/notes.txt"), "kept").unwrap();

        ensure(&root).unwrap();

        assert_eq!(
            fs::read_to_string(root.join(SEED_FILENAME)).unwrap(),
            "my own memory"
        );
        assert_eq!(
            fs::read_to_string(root.join("projects/notes.txt")).unwrap(),
            "kept"
        );
    }

    #[test]
    fn resolve_with_prefers_cli_root_then_env_then_home() {
        let cli = Path::new("/tmp/cli-root");
        let env = std::ffi::OsString::from("/tmp/env-root");
        assert_eq!(
            resolve_with_env(Some(cli), Some(env.clone())).unwrap(),
            PathBuf::from("/tmp/cli-root")
        );
        assert_eq!(
            resolve_with_env(None, Some(env)).unwrap(),
            PathBuf::from("/tmp/env-root")
        );
        assert_eq!(
            resolve_with_env(None, Some(std::ffi::OsString::from(""))).unwrap(),
            resolve().unwrap()
        );
    }
}
