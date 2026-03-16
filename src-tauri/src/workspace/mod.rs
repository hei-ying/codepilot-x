//! Workspace Management Module
//! 
//! Handles workspace indexing, file watching, and context management.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

pub mod file_utils;
pub mod indexer;

pub use file_utils::SearchResult;
pub use indexer::WorkspaceIndexer;

/// Workspace configuration
#[derive(Debug, Clone)]
pub struct WorkspaceConfig {
    pub root_path: PathBuf,
    pub exclude_patterns: Vec<String>,
    pub include_patterns: Vec<String>,
    pub max_file_size: usize,
    pub enable_indexing: bool,
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            root_path: PathBuf::new(),
            exclude_patterns: vec![
                ".git".to_string(),
                "node_modules".to_string(),
                "target".to_string(),
                "dist".to_string(),
                "build".to_string(),
                ".idea".to_string(),
                ".vscode".to_string(),
            ],
            include_patterns: vec![],
            max_file_size: 10 * 1024 * 1024, // 10MB
            enable_indexing: true,
        }
    }
}

/// Indexing status
#[derive(Debug, Clone)]
pub struct IndexingStatus {
    pub is_indexing: bool,
    pub total_files: usize,
    pub processed_files: usize,
    pub current_file: Option<String>,
    pub last_indexed: Option<chrono::DateTime<chrono::Utc>>,
}

impl Default for IndexingStatus {
    fn default() -> Self {
        Self {
            is_indexing: false,
            total_files: 0,
            processed_files: 0,
            current_file: None,
            last_indexed: None,
        }
    }
}

/// Workspace Manager
pub struct WorkspaceManager {
    config: WorkspaceConfig,
    indexer: WorkspaceIndexer,
    status: RwLock<IndexingStatus>,
    file_cache: RwLock<HashMap<String, FileCacheEntry>>,
}

/// Cached file entry
#[derive(Debug, Clone)]
struct FileCacheEntry {
    path: PathBuf,
    content: String,
    modified: std::time::SystemTime,
    tokens: Vec<String>,
}

impl WorkspaceManager {
    /// Create a new workspace manager
    pub fn new(app_dir: &Path) -> crate::Result<Self> {
        let workspace_dir = app_dir.join("workspace");
        std::fs::create_dir_all(&workspace_dir)?;

        let config = WorkspaceConfig {
            root_path: workspace_dir,
            ..Default::default()
        };

        let indexer = WorkspaceIndexer::new(&config.root_path)?;

        Ok(Self {
            config,
            indexer,
            status: RwLock::new(IndexingStatus::default()),
            file_cache: RwLock::new(HashMap::new()),
        })
    }

    /// Get workspace root path
    pub fn root_path(&self) -> &Path {
        &self.config.root_path
    }

    /// Resolve a relative path to full path (with security check)
    pub fn resolve_path(&self, path: &str) -> crate::Result<PathBuf> {
        let full_path = self.config.root_path.join(path);
        
        // Security: ensure path is within workspace
        let canonical = full_path.canonicalize()
            .unwrap_or_else(|_| full_path.clone());
        let root_canonical = self.config.root_path.canonicalize()
            .unwrap_or_else(|_| self.config.root_path.clone());
        
        if !canonical.starts_with(&root_canonical) {
            return Err(crate::CodePilotXError::Workspace(
                "Path is outside workspace".to_string()
            ));
        }

        Ok(full_path)
    }

    /// Start workspace indexing
    pub async fn start_indexing(&self,
    ) -> crate::Result<()> {
        info!("Starting workspace indexing...");

        let mut status = self.status.write().await;
        status.is_indexing = true;
        status.processed_files = 0;
        drop(status);

        // Scan for files
        let files = self.scan_files().await?;
        
        {
            let mut status = self.status.write().await;
            status.total_files = files.len();
        }

        // Index files
        for (i, file_path) in files.iter().enumerate() {
            {
                let mut status = self.status.write().await;
                status.current_file = Some(file_path.to_string_lossy().to_string());
                status.processed_files = i + 1;
            }

            if let Err(e) = self.index_file(file_path).await {
                warn!("Failed to index file {:?}: {}", file_path, e);
            }
        }

        let mut status = self.status.write().await;
        status.is_indexing = false;
        status.current_file = None;
        status.last_indexed = Some(chrono::Utc::now());

        info!("Workspace indexing complete. Indexed {} files", files.len());

        Ok(())
    }

    /// Scan for files to index
    async fn scan_files(&self,
    ) -> crate::Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let exclude_set: std::collections::HashSet<_> = self.config.exclude_patterns
            .iter()
            .map(|s| s.as_str())
            .collect();

        let walker = walkdir::WalkDir::new(&self.config.root_path)
            .max_depth(10)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                !exclude_set.contains(name.as_ref())
            });

        for entry in walker {
            if let Ok(entry) = entry {
                if entry.file_type().is_file() {
                    let path = entry.path();
                    
                    // Check file size
                    if let Ok(metadata) = entry.metadata() {
                        if metadata.len() > self.config.max_file_size as u64 {
                            continue;
                        }
                    }

                    // Check extension
                    if let Some(ext) = path.extension() {
                        let ext = ext.to_string_lossy().to_lowercase();
                        if is_code_file(&ext) {
                            files.push(path.to_path_buf());
                        }
                    }
                }
            }
        }

        Ok(files)
    }

    /// Index a single file
    async fn index_file(
        &self,
        path: &Path,
    ) -> crate::Result<()> {
        let content = match tokio::fs::read_to_string(path).await {
            Ok(c) => c,
            Err(_) => return Ok(()), // Skip binary files
        };

        let relative_path = path.strip_prefix(&self.config.root_path)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        // Tokenize content
        let tokens = tokenize(&content);

        let entry = FileCacheEntry {
            path: path.to_path_buf(),
            content,
            modified: std::fs::metadata(path)
                .and_then(|m| m.modified())
                .unwrap_or_else(|_| std::time::SystemTime::now()),
            tokens,
        };

        let mut cache = self.file_cache.write().await;
        cache.insert(relative_path, entry);

        Ok(())
    }

    /// Handle file change event
    pub async fn file_changed(
        &self,
        path: &str,
    ) -> crate::Result<()> {
        debug!("File changed: {}", path);

        let full_path = self.resolve_path(path)?;
        if full_path.exists() {
            self.index_file(&full_path).await?;
        } else {
            let mut cache = self.file_cache.write().await;
            cache.remove(path);
        }

        Ok(())
    }

    /// Search in workspace
    pub async fn search(
        &self,
        query: &str,
        file_pattern: Option<&str>,
        max_results: usize,
    ) -> crate::Result<Vec<SearchResult>> {
        let cache = self.file_cache.read().await;
        let mut results = Vec::new();

        // Simple text search (in production, use tantivy)
        let query_lower = query.to_lowercase();

        for (relative_path, entry) in cache.iter() {
            // Filter by pattern if specified
            if let Some(pattern) = file_pattern {
                if !relative_path.contains(pattern) {
                    continue;
                }
            }

            // Search in content
            if let Some(line_num) = entry.content.to_lowercase().find(&query_lower) {
                let line_start = entry.content[..line_num].rfind('\n')
                    .map(|i| i + 1)
                    .unwrap_or(0);
                let line_end = entry.content[line_num..].find('\n')
                    .map(|i| line_num + i)
                    .unwrap_or(entry.content.len());

                let line_content = entry.content[line_start..line_end].to_string();
                let line_number = entry.content[..line_num].matches('\n').count() + 1;

                results.push(SearchResult {
                    file_path: relative_path.clone(),
                    line_number,
                    column: line_num - line_start,
                    content: line_content,
                    score: 1.0,
                });

                if results.len() >= max_results {
                    break;
                }
            }
        }

        Ok(results)
    }

    /// Get context string for AI
    pub async fn get_context_string(&self,
    ) -> String {
        let cache = self.file_cache.read().await;
        
        if cache.is_empty() {
            return String::new();
        }

        let mut context = format!("Workspace contains {} files. ", cache.len());
        
        // List some file types
        let mut extensions: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for entry in cache.values() {
            if let Some(ext) = entry.path.extension() {
                let ext = ext.to_string_lossy().to_lowercase();
                *extensions.entry(ext).or_insert(0) += 1;
            }
        }

        let mut ext_vec: Vec<_> = extensions.into_iter().collect();
        ext_vec.sort_by(|a, b| b.1.cmp(&a.1));
        
        context.push_str("File types: ");
        for (ext, count) in ext_vec.iter().take(5) {
            context.push_str(&format!("{} ({} files), ", ext, count));
        }

        context
    }

    /// Get index statistics
    pub async fn get_index_stats(&self,
    ) -> (usize, usize) {
        let cache = self.file_cache.read().await;
        (cache.len(), cache.len()) // Simplified
    }

    /// Get current indexing status
    pub async fn get_indexing_status(&self,
    ) -> IndexingStatus {
        self.status.read().await.clone()
    }
}

/// Check if file extension is a code file
fn is_code_file(ext: &str) -> bool {
    matches!(ext,
        "rs" | "js" | "ts" | "jsx" | "tsx" | "py" | "java" | "go" | "rb" |
        "php" | "cpp" | "c" | "h" | "hpp" | "cs" | "swift" | "kt" | "scala" |
        "html" | "css" | "scss" | "sass" | "less" | "json" | "yaml" | "yml" |
        "toml" | "md" | "sql" | "sh" | "bash" | "zsh" | "ps1" | "dockerfile"
    )
}

/// Simple tokenization
fn tokenize(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|s| s.to_lowercase())
        .filter(|s| s.len() > 2)
        .collect()
}
