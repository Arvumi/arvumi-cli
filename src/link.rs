//! The `.arvumi` project link file: a TOML file in the working directory that
//! records which project the directory deploys to.
//!
//! ```toml
//! [project]
//! id = "a8c9199b-69df-4cec-9b97-933159780d60"
//! ```
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const FILE_NAME: &str = ".arvumi";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectLink {
    pub project: LinkedProject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkedProject {
    pub id: uuid::Uuid,
}

impl ProjectLink {
    pub fn new(id: uuid::Uuid) -> Self {
        Self {
            project: LinkedProject { id },
        }
    }

    /// Reads the link in the current directory; `None` when there is none.
    pub fn load() -> eyre::Result<Option<Self>> {
        Self::load_from(&current_dir())
    }

    /// Writes the link to the current directory.
    pub fn save(&self) -> eyre::Result<()> {
        self.save_to(&current_dir())
    }

    fn load_from(dir: &Path) -> eyre::Result<Option<Self>> {
        let path = dir.join(FILE_NAME);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(eyre::eyre!("Could not read {}: {e}", path.display())),
        };
        toml::from_str(&text).map(Some).map_err(|e| {
            eyre::eyre!(
                "{} is not a valid project link ({}); run 'arvumi link <project-id>' again",
                path.display(),
                e.message()
            )
        })
    }

    fn save_to(&self, dir: &Path) -> eyre::Result<()> {
        std::fs::write(dir.join(FILE_NAME), toml::to_string(self)?)?;
        Ok(())
    }
}

/// The project named by `--project`, falling back to the linked project.
pub fn project_or_linked(flag: Option<String>) -> eyre::Result<String> {
    if let Some(project) = flag {
        return Ok(project);
    }
    match ProjectLink::load()? {
        Some(link) => Ok(link.project.id.to_string()),
        None => Err(eyre::eyre!(
            "No project specified. Use --project or run 'arvumi link <project-id>' first."
        )),
    }
}

fn current_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "a8c9199b-69df-4cec-9b97-933159780d60";

    #[test]
    fn round_trips_as_toml() {
        let dir = tempfile::tempdir().unwrap();
        let link = ProjectLink::new(ID.parse().unwrap());
        link.save_to(dir.path()).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.path().join(FILE_NAME)).unwrap(),
            format!("[project]\nid = \"{ID}\"\n")
        );
        assert_eq!(ProjectLink::load_from(dir.path()).unwrap(), Some(link));
    }

    #[test]
    fn missing_file_is_unlinked() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(ProjectLink::load_from(dir.path()).unwrap(), None);
    }

    #[test]
    fn invalid_files_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        for text in [ID, "", "[project]\nid = \"my-app\"\n"] {
            std::fs::write(dir.path().join(FILE_NAME), text).unwrap();
            let err = ProjectLink::load_from(dir.path()).unwrap_err();
            assert!(err.to_string().contains("arvumi link"), "{err}");
        }
    }
}
