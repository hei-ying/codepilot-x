//! File Utilities
//! 
//! Helper functions for file operations and search.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub file_path: String,
    pub line_number: usize,
    pub column: usize,
    pub content: String,
    pub score: f32,
}

/// Get file language from extension
pub fn get_language(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| match ext.to_lowercase().as_str() {
            "rs" => "rust",
            "js" => "javascript",
            "ts" => "typescript",
            "jsx" => "jsx",
            "tsx" => "tsx",
            "py" => "python",
            "java" => "java",
            "go" => "go",
            "rb" => "ruby",
            "php" => "php",
            "cpp" | "cc" | "cxx" => "cpp",
            "c" => "c",
            "h" | "hpp" => "c++",
            "cs" => "csharp",
            "swift" => "swift",
            "kt" => "kotlin",
            "scala" => "scala",
            "html" => "html",
            "css" => "css",
            "scss" => "scss",
            "sass" => "sass",
            "less" => "less",
            "json" => "json",
            "yaml" | "yml" => "yaml",
            "toml" => "toml",
            "md" | "markdown" => "markdown",
            "sql" => "sql",
            "sh" | "bash" => "bash",
            "zsh" => "zsh",
            "ps1" => "powershell",
            "dockerfile" => "dockerfile",
            _ => "text",
        }.to_string())
}

/// Check if a file is binary
pub fn is_binary_file(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        let ext = ext.to_string_lossy().to_lowercase();
        return matches!(ext.as_str(),
            "exe" | "dll" | "so" | "dylib" | "bin" | "o" | "a" | "lib" |
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "ico" | "svg" |
            "mp3" | "mp4" | "wav" | "avi" | "mov" | "mkv" |
            "zip" | "tar" | "gz" | "bz2" | "7z" | "rar" |
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx"
        );
    }
    false
}

/// Format file size
pub fn format_size(size: u64) -> String {
    const UNITS: &[str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = size as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.1} {}", size, UNITS[unit_index])
}

/// Get line count for a file
pub async fn count_lines(path: &Path) -> std::io::Result<usize> {
    let content = tokio::fs::read_to_string(path).await?;
    Ok(content.lines().count())
}

/// Read file with line limit
pub async fn read_file_limit(path: &Path, max_lines: usize) -> std::io::Result<String> {
    let content = tokio::fs::read_to_string(path).await?;
    let lines: Vec<&str> = content.lines().collect();
    
    if lines.len() <= max_lines {
        Ok(content)
    } else {
        let truncated: Vec<&str> = lines.into_iter().take(max_lines).collect();
        Ok(truncated.join("\n"))
    }
}

/// Find files matching pattern
pub fn find_files(dir: &Path, pattern: &str) -> Vec<std::path::PathBuf> {
    let mut results = Vec::new();

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy();

            if name.contains(pattern) {
                results.push(path);
            }

            if path.is_dir() {
                results.extend(find_files(&path, pattern));
            }
        }
    }

    results
}

/// Get file icon based on extension
pub fn get_file_icon(path: &Path) -> &'static str {
    if let Some(ext) = path.extension() {
        match ext.to_string_lossy().to_lowercase().as_str() {
            "rs" => "🦀",
            "js" | "jsx" | "ts" | "tsx" => "📜",
            "py" => "🐍",
            "go" => "🐹",
            "java" => "☕",
            "rb" => "💎",
            "php" => "🐘",
            "html" => "🌐",
            "css" | "scss" | "sass" | "less" => "🎨",
            "json" | "yaml" | "yml" | "toml" => "⚙️",
            "md" => "📝",
            "sql" => "🗄️",
            "sh" | "bash" | "zsh" | "ps1" => "⌨️",
            "dockerfile" => "🐳",
            "gitignore" => "🙈",
            _ => "📄",
        }
    } else {
        "📄"
    }
}

/// Escape special regex characters
pub fn escape_regex(s: &str) -> String {
    regex::escape(s)
}

/// Normalize line endings to LF
pub fn normalize_line_endings(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Truncate text with ellipsis
pub fn truncate(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        format!("{}...", &text[..max_len.saturating_sub(3)])
    }
}
