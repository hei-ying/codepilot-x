//! Workspace Indexer
//! 
//! Full-text search indexing using Tantivy.

use std::path::Path;
use tantivy::{
    schema::{Field, Schema, STORED, TEXT},
    Index, IndexReader, IndexWriter, ReloadPolicy, Term,
};
use tracing::{debug, error, info, warn};

/// Workspace Indexer using Tantivy
pub struct WorkspaceIndexer {
    index: Index,
    reader: IndexReader,
    path_field: Field,
    content_field: Field,
    language_field: Field,
}

impl WorkspaceIndexer {
    /// Create a new indexer
    pub fn new(workspace_path: &Path) -> crate::Result<Self> {
        let index_path = workspace_path.join(".codepilotx/index");
        std::fs::create_dir_all(&index_path)?;

        // Define schema
        let mut schema_builder = Schema::builder();
        let path_field = schema_builder.add_text_field("path", TEXT | STORED);
        let content_field = schema_builder.add_text_field("content", TEXT);
        let language_field = schema_builder.add_text_field("language", STORED);
        let schema = schema_builder.build();

        // Open or create index
        let index = Index::open_or_create(
            tantivy::directory::MmapDirectory::open(&index_path)
                .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?,
            schema,
        ).map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        // Create reader
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        info!("Workspace indexer initialized at {:?}", index_path);

        Ok(Self {
            index,
            reader,
            path_field,
            content_field,
            language_field,
        })
    }

    /// Index a file
    pub fn index_file(
        &self,
        file_path: &Path,
        content: &str,
    ) -> crate::Result<()> {
        use tantivy::doc;

        let mut index_writer: IndexWriter = self.index
            .writer(50_000_000)
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        let language = super::file_utils::get_language(file_path)
            .unwrap_or_else(|| "text".to_string());

        // Remove old document if exists
        let term = Term::from_field_text(self.path_field, &file_path.to_string_lossy());
        index_writer.delete_term(term);

        // Add new document
        index_writer.add_document(doc!(
            self.path_field => file_path.to_string_lossy().to_string(),
            self.content_field => content,
            self.language_field => language,
        )).map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        index_writer.commit()
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        Ok(())
    }

    /// Search the index
    pub fn search(
        &self,
        query: &str,
        limit: usize,
    ) -> crate::Result<Vec<SearchResult>> {
        use tantivy::collector::TopDocs;
        use tantivy::query::QueryParser;

        let searcher = self.reader.searcher();

        let query_parser = QueryParser::for_index(
            &self.index,
            vec![self.content_field, self.path_field],
        );

        let query = query_parser.parse_query(query)
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        let top_docs = searcher.search(&query, &TopDocs::with_limit(limit))
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        let mut results = Vec::new();

        for (score, doc_address) in top_docs {
            let retrieved_doc = searcher.doc(doc_address)
                .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

            let path = retrieved_doc.get_first(self.path_field)
                .and_then(|v| v.as_text())
                .unwrap_or("");

            let language = retrieved_doc.get_first(self.language_field)
                .and_then(|v| v.as_text())
                .unwrap_or("text");

            results.push(SearchResult {
                file_path: path.to_string(),
                language: language.to_string(),
                score,
            });
        }

        Ok(results)
    }

    /// Remove file from index
    pub fn remove_file(
        &self,
        file_path: &Path,
    ) -> crate::Result<()> {
        let mut index_writer: IndexWriter = self.index
            .writer(50_000_000)
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        let term = Term::from_field_text(self.path_field, &file_path.to_string_lossy());
        index_writer.delete_term(term);

        index_writer.commit()
            .map_err(|e| crate::CodePilotXError::Workspace(e.to_string()))?;

        Ok(())
    }

    /// Get indexed document count
    pub fn document_count(&self,
    ) -> usize {
        self.reader.searcher().num_docs()
    }
}

/// Search result from indexer
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub file_path: String,
    pub language: String,
    pub score: f32,
}
