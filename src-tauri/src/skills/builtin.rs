//! Built-in Skills Implementation

use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;

use crate::skills::{SkillContext, SkillHandler, SkillResult};

/// /doc skill - Generate documentation
pub struct DocSkill;

#[async_trait]
impl SkillHandler for DocSkill {
    async fn execute(
        &self,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult> {
        let file_path = args.get("file")
            .and_then(|v| v.as_str())
            .ok_or_else(|| crate::CodePilotXError::Skill("Missing 'file' argument".to_string()))?;

        let full_path = context.workspace_path.join(file_path);
        
        if !full_path.exists() {
            return Ok(SkillResult::error(format!("File not found: {}", file_path)));
        }

        let content = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| crate::CodePilotXError::Io(e))?;

        // Generate documentation prompt
        let doc_type = args.get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("auto");

        let prompt = format!(
            "Generate {} documentation for the following code:\n\n```\n{}\n```\n\nPlease provide:\n1. A brief description of what the code does\n2. Documentation for each function/class\n3. Parameter descriptions\n4. Return value descriptions",
            doc_type,
            content
        );

        Ok(SkillResult::success("Documentation generation request prepared")
            .with_output(prompt))
    }
}

/// /test skill - Generate tests
pub struct TestSkill;

#[async_trait]
impl SkillHandler for TestSkill {
    async fn execute(
        &self,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult> {
        let file_path = args.get("file")
            .and_then(|v| v.as_str())
            .ok_or_else(|| crate::CodePilotXError::Skill("Missing 'file' argument".to_string()))?;

        let full_path = context.workspace_path.join(file_path);
        
        if !full_path.exists() {
            return Ok(SkillResult::error(format!("File not found: {}", file_path)));
        }

        let content = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| crate::CodePilotXError::Io(e))?;

        let framework = args.get("framework")
            .and_then(|v| v.as_str())
            .unwrap_or("auto-detect");

        let prompt = format!(
            "Generate comprehensive unit tests for the following code using {} framework:\n\n```\n{}\n```\n\nPlease provide:\n1. Tests for normal cases\n2. Edge case tests\n3. Error handling tests\n4. Setup/teardown if needed",
            framework,
            content
        );

        Ok(SkillResult::success("Test generation request prepared")
            .with_output(prompt))
    }
}

/// /explain skill - Explain code
pub struct ExplainSkill;

#[async_trait]
impl SkillHandler for ExplainSkill {
    async fn execute(
        &self,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult> {
        let file_path = args.get("file")
            .and_then(|v| v.as_str())
            .ok_or_else(|| crate::CodePilotXError::Skill("Missing 'file' argument".to_string()))?;

        let full_path = context.workspace_path.join(file_path);
        
        if !full_path.exists() {
            return Ok(SkillResult::error(format!("File not found: {}", file_path)));
        }

        let content = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| crate::CodePilotXError::Io(e))?;

        // Extract specific lines if specified
        let lines_spec = args.get("lines").and_then(|v| v.as_str());
        let content_to_explain = if let Some(lines) = lines_spec {
            let line_numbers: Vec<usize> = lines.split('-')
                .filter_map(|n| n.parse().ok())
                .collect();
            
            if line_numbers.len() == 2 {
                let lines: Vec<&str> = content.lines().collect();
                let start = line_numbers[0].saturating_sub(1);
                let end = line_numbers[1].min(lines.len());
                lines[start..end].join("\n")
            } else {
                content
            }
        } else {
            content
        };

        let prompt = format!(
            "Explain the following code in plain English:\n\n```\n{}\n```\n\nPlease explain:\n1. What the code does overall\n2. How each function works\n3. Any important patterns or techniques used",
            content_to_explain
        );

        Ok(SkillResult::success("Explanation request prepared")
            .with_output(prompt))
    }
}

/// /refactor skill - Refactor code
pub struct RefactorSkill;

#[async_trait]
impl SkillHandler for RefactorSkill {
    async fn execute(
        &self,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult> {
        let file_path = args.get("file")
            .and_then(|v| v.as_str())
            .ok_or_else(|| crate::CodePilotXError::Skill("Missing 'file' argument".to_string()))?;

        let full_path = context.workspace_path.join(file_path);
        
        if !full_path.exists() {
            return Ok(SkillResult::error(format!("File not found: {}", file_path)));
        }

        let content = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| crate::CodePilotXError::Io(e))?;

        let goal = args.get("goal")
            .and_then(|v| v.as_str())
            .unwrap_or("improve readability and maintainability");

        let prompt = format!(
            "Refactor the following code to {}:\n\n```\n{}\n```\n\nPlease:\n1. Keep the same functionality\n2. Improve code quality\n3. Follow best practices\n4. Explain the changes made",
            goal,
            content
        );

        Ok(SkillResult::success("Refactoring request prepared")
            .with_output(prompt))
    }
}

/// /search skill - Search workspace
pub struct SearchSkill;

#[async_trait]
impl SkillHandler for SearchSkill {
    async fn execute(
        &self,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult> {
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .ok_or_else(|| crate::CodePilotXError::Skill("Missing 'query' argument".to_string()))?;

        let search_type = args.get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("all");

        // This is a simplified search - in production, use tantivy index
        let mut results = Vec::new();

        let walker = walkdir::WalkDir::new(&context.workspace_path)
            .max_depth(5)
            .into_iter()
            .filter_entry(|e| {
                // Skip common directories
                let name = e.file_name().to_string_lossy();
                !name.starts_with('.') && name != "node_modules" && name != "target" && name != "dist"
            });

        for entry in walker {
            if let Ok(entry) = entry {
                if entry.file_type().is_file() {
                    let path = entry.path();
                    
                    // Filter by type
                    let should_check = match search_type {
                        "code" => {
                            let ext = path.extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("");
                            matches!(ext, "rs" | "js" | "ts" | "py" | "java" | "go" | "cpp" | "c" | "h" | "hpp")
                        }
                        "text" => {
                            let ext = path.extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("");
                            matches!(ext, "txt" | "md" | "json" | "yaml" | "yml" | "toml")
                        }
                        _ => true,
                    };

                    if should_check {
                        if let Ok(content) = tokio::fs::read_to_string(path).await {
                            if content.contains(query) {
                                let relative_path = path.strip_prefix(&context.workspace_path)
                                    .unwrap_or(path)
                                    .to_string_lossy()
                                    .to_string();
                                results.push(relative_path);
                                
                                if results.len() >= 20 {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        if results.is_empty() {
            Ok(SkillResult::success("No matches found")
                .with_data(serde_json::json!({ "matches": [] })))
        } else {
            let message = format!("Found {} match(es)", results.len());
            Ok(SkillResult::success(message)
                .with_data(serde_json::json!({ "matches": results })))
        }
    }
}
