#![allow(dead_code, unused_imports)]
use crate::repo::scanner::RepositoryWorkspace;
use regex::Regex;
use std::path::Path;
use uuid::Uuid;

/// A code reference used to ground a technical claim.
#[derive(Debug, Clone)]
pub struct CodeReference {
    pub ref_id: String,
    pub path: String,
    pub symbol: Option<String>,
    pub line_start: Option<u32>,
    pub line_end: Option<u32>,
    pub excerpt: Option<String>,
}

impl CodeReference {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            ref_id: Uuid::new_v4().to_string(),
            path: path.into(),
            symbol: None,
            line_start: None,
            line_end: None,
            excerpt: None,
        }
    }

    pub fn with_symbol(mut self, symbol: impl Into<String>) -> Self {
        self.symbol = Some(symbol.into());
        self
    }

    pub fn with_lines(mut self, start: u32, end: u32) -> Self {
        self.line_start = Some(start);
        self.line_end = Some(end);
        self
    }

    pub fn with_excerpt(mut self, excerpt: impl Into<String>) -> Self {
        self.excerpt = Some(excerpt.into());
        self
    }

    /// Validate that the referenced path exists under the workspace root.
    pub fn validate(&self, workspace: &RepositoryWorkspace) -> Result<(), String> {
        let full = workspace.root_path.join(&self.path);
        if !full.exists() {
            return Err(format!(
                "Code reference path '{}' does not exist under '{}'",
                self.path,
                workspace.root_path.display()
            ));
        }
        Ok(())
    }

    pub fn display(&self) -> String {
        let loc = match (self.line_start, self.line_end) {
            (Some(s), Some(e)) => format!(":{}–{}", s, e),
            (Some(s), None) => format!(":{}", s),
            _ => String::new(),
        };
        let sym = self
            .symbol
            .as_ref()
            .map(|s| format!(" ({})", s))
            .unwrap_or_default();
        format!("`{}{}`{}", self.path, loc, sym)
    }
}

/// Search a response text for file path mentions that correspond to actual workspace files.
/// Returns evidence references for files mentioned in the text.
pub fn extract_grounding_refs(
    response_text: &str,
    workspace: &RepositoryWorkspace,
) -> Vec<CodeReference> {
    let mut refs = Vec::new();
    let source_paths: Vec<&str> = workspace.source_file_paths();

    for file_path in &source_paths {
        // Check if the response text mentions this file path (or its filename)
        let filename = Path::new(file_path)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default();

        if response_text.contains(file_path)
            || (!filename.is_empty() && response_text.contains(filename.as_str()))
        {
            refs.push(CodeReference::new(file_path.to_string()));
        }
    }

    // Also look for function/method references in backtick notation
    let backtick_re = Regex::new(r"`([a-zA-Z_][a-zA-Z0-9_::<>]+)`").unwrap();
    for cap in backtick_re.captures_iter(response_text) {
        let symbol = &cap[1];
        // See if any source file could plausibly contain this symbol
        for file_path in &source_paths {
            if refs.iter().any(|r| &r.path == file_path) {
                // Already have a ref for this file, add symbol info
                continue;
            }
            // Check if the file actually exists and contains the symbol name
            let full_path = workspace.root_path.join(file_path);
            if let Ok(content) = std::fs::read_to_string(&full_path) {
                if content.contains(symbol) {
                    refs.push(
                        CodeReference::new(file_path.to_string()).with_symbol(symbol.to_string()),
                    );
                    break;
                }
            }
        }
    }

    refs
}

/// Build a grounding context string for inclusion in agent prompts.
/// Lists the most relevant source files from the workspace.
pub fn build_grounding_context(workspace: &RepositoryWorkspace, max_files: usize) -> String {
    let files: Vec<&str> = workspace.source_file_paths();
    if files.is_empty() {
        return "No source files found in repository.".to_string();
    }

    let shown: Vec<&str> = files.iter().take(max_files).copied().collect();
    let remaining = files.len().saturating_sub(max_files);

    let mut out = format!("Available source files ({} total):\n", files.len());
    for f in &shown {
        out.push_str(&format!("  - {}\n", f));
    }
    if remaining > 0 {
        out.push_str(&format!("  ... and {} more files\n", remaining));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::scanner::scan_repository;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn extracts_ref_when_filename_mentioned() {
        let dir = tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        let mut f = std::fs::File::create(dir.path().join("src/auth.rs")).unwrap();
        writeln!(f, "pub fn check_auth() {{}}").unwrap();
        let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
        writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();

        let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
        let refs = extract_grounding_refs("Look at src/auth.rs for details.", &ws);
        assert!(!refs.is_empty(), "Should find auth.rs reference");
    }

    #[test]
    fn no_refs_for_unrelated_text() {
        let dir = tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        let mut f = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
        writeln!(f, "fn main() {{}}").unwrap();
        let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
        writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();

        let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
        let refs = extract_grounding_refs("This is a completely generic statement.", &ws);
        assert!(refs.is_empty());
    }
}
