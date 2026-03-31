#![allow(dead_code, unused_imports)]
use crate::app::AppError;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Known dependency manifest filenames mapped to their ecosystem label.
const KNOWN_MANIFESTS: &[(&str, &str)] = &[
    ("Cargo.toml", "Rust/Cargo"),
    ("package.json", "Node.js/npm"),
    ("yarn.lock", "Node.js/yarn"),
    ("pnpm-lock.yaml", "Node.js/pnpm"),
    ("go.mod", "Go modules"),
    ("go.sum", "Go modules"),
    ("requirements.txt", "Python/pip"),
    ("Pipfile", "Python/pipenv"),
    ("pyproject.toml", "Python/pyproject"),
    ("mix.exs", "Elixir/mix"),
    ("Gemfile", "Ruby/bundler"),
    ("pom.xml", "Java/Maven"),
    ("build.gradle", "Java/Gradle"),
    ("build.gradle.kts", "Kotlin/Gradle"),
    ("Package.swift", "Swift/SPM"),
    ("composer.json", "PHP/Composer"),
    ("pubspec.yaml", "Dart/Flutter"),
    ("Cargo.lock", "Rust/Cargo lock"),
];

/// Source file extensions to include in the index.
const SOURCE_EXTENSIONS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "py", "go", "ex", "exs", "rb", "java", "kt", "swift", "cs",
    "cpp", "c", "h", "hpp", "php", "dart", "scala", "clj", "zig",
];

/// A discovered file entry in the repository.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// Path relative to the repository root.
    pub relative_path: String,
    /// Absolute path.
    pub absolute_path: PathBuf,
    /// File size in bytes.
    pub size_bytes: u64,
}

/// Repository workspace ready for analysis.
#[derive(Debug, Clone)]
pub struct RepositoryWorkspace {
    pub root_path: PathBuf,
    pub detected_manifests: Vec<(String, String)>, // (filename, ecosystem)
    pub source_files: Vec<FileEntry>,
    pub directory_tree: Vec<String>,
    pub is_ready: bool,
    pub warnings: Vec<String>,
}

impl RepositoryWorkspace {
    /// Return a concise summary string suitable for injecting into LLM system prompts.
    pub fn summary(&self) -> String {
        let root = self.root_path.display();
        let manifest_list: Vec<String> = self
            .detected_manifests
            .iter()
            .map(|(f, eco)| format!("  - {} ({})", f, eco))
            .collect();
        let file_count = self.source_files.len();
        let top_dirs: Vec<&str> = self
            .directory_tree
            .iter()
            .take(20)
            .map(|s| s.as_str())
            .collect();

        let warnings_section = if self.warnings.is_empty() {
            String::new()
        } else {
            format!(
                "\n\nIndex Warnings:\n{}",
                self.warnings
                    .iter()
                    .map(|w| format!("  - {}", w))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };

        format!(
            r#"Repository root: {root}

Detected dependency manifests:
{manifests}

Source files indexed: {count}

Top-level directory structure:
{dirs}{warnings}"#,
            root = root,
            manifests = if manifest_list.is_empty() {
                "  (none found)".to_string()
            } else {
                manifest_list.join("\n")
            },
            count = file_count,
            dirs = top_dirs.join("\n"),
            warnings = warnings_section,
        )
    }

    /// Return the manifest content for a specific file (for dependency analysis).
    pub fn manifest_content(&self, filename: &str) -> Option<String> {
        self.detected_manifests
            .iter()
            .find(|(f, _)| f == filename)
            .and_then(|_| {
                let path = self.root_path.join(filename);
                std::fs::read_to_string(path).ok()
            })
    }

    /// Return a list of all relative source file paths (for grounding).
    pub fn source_file_paths(&self) -> Vec<&str> {
        self.source_files
            .iter()
            .map(|f| f.relative_path.as_str())
            .collect()
    }
}

/// Scan a repository directory and build a `RepositoryWorkspace`.
pub fn scan_repository(root: &str) -> Result<RepositoryWorkspace, AppError> {
    let root_path = Path::new(root)
        .canonicalize()
        .map_err(|e| AppError::RepoScan(format!("Cannot canonicalize '{}': {}", root, e)))?;

    if !root_path.is_dir() {
        return Err(AppError::RepoScan(format!(
            "'{}' is not a directory",
            root_path.display()
        )));
    }

    let mut detected_manifests = Vec::new();
    let mut source_files = Vec::new();
    let mut directory_set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut warnings = Vec::new();

    // Check for known manifest files at repo root
    for (manifest_name, ecosystem) in KNOWN_MANIFESTS {
        let manifest_path = root_path.join(manifest_name);
        if manifest_path.exists() {
            detected_manifests.push((manifest_name.to_string(), ecosystem.to_string()));
        }
    }

    if detected_manifests.is_empty() {
        warnings.push("No known dependency manifests found — tech stack detection limited.".into());
    }

    // Walk source files
    let walker = WalkDir::new(&root_path)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            // Skip hidden dirs, build dirs, vendor dirs
            let skipped = [
                "target",
                "node_modules",
                ".git",
                "vendor",
                "dist",
                "build",
                "__pycache__",
                ".venv",
                "venv",
            ];
            !(e.file_type().is_dir() && skipped.iter().any(|s| name == *s))
        });

    for entry in walker.filter_map(|e| e.ok()) {
        if entry.file_type().is_dir() {
            if let Ok(rel) = entry.path().strip_prefix(&root_path) {
                let rel_str = rel.to_string_lossy().to_string();
                if !rel_str.is_empty() {
                    directory_set.insert(rel_str);
                }
            }
            continue;
        }

        if let Some(ext) = entry.path().extension() {
            let ext_str = ext.to_string_lossy().to_lowercase();
            if SOURCE_EXTENSIONS.contains(&ext_str.as_str()) {
                let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if let Ok(rel) = entry.path().strip_prefix(&root_path) {
                    source_files.push(FileEntry {
                        relative_path: rel.to_string_lossy().to_string(),
                        absolute_path: entry.path().to_path_buf(),
                        size_bytes,
                    });
                }
            }
        }
    }

    if source_files.is_empty() && detected_manifests.is_empty() {
        warnings.push(
            "Repository appears to contain very little recognisable source code. \
             Analysis quality may be limited."
                .into(),
        );
    }

    let directory_tree: Vec<String> = directory_set.into_iter().take(50).collect();

    Ok(RepositoryWorkspace {
        root_path,
        detected_manifests,
        source_files,
        directory_tree,
        is_ready: true,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn scans_simple_rust_repo() {
        let dir = tempdir().unwrap();
        // Create a Cargo.toml
        let mut f = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
        writeln!(f, "[package]\nname = \"test\"\nversion = \"0.1.0\"").unwrap();
        // Create a source file
        std::fs::create_dir(dir.path().join("src")).unwrap();
        let mut sf = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
        writeln!(sf, "fn main() {{}}").unwrap();

        let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
        assert!(ws.is_ready);
        assert_eq!(ws.detected_manifests.len(), 1);
        assert_eq!(ws.source_files.len(), 1);
    }

    #[test]
    fn fails_on_nonexistent_path() {
        let result = scan_repository("/nonexistent/path/that/does/not/exist");
        assert!(result.is_err());
    }
}
