//! Skills System Module
//! 
//! Provides extensible slash commands for CodePilotX.
//! Skills can be registered and executed dynamically.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

/// Skill definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: Option<String>,
    /// Command prefix (e.g., "doc", "test")
    pub command: String,
    /// Parameters schema
    pub parameters: Value,
    /// Skill category
    pub category: SkillCategory,
    /// Whether the skill is enabled
    pub enabled: bool,
    /// Skill implementation type
    pub implementation: SkillImplementation,
}

/// Skill categories
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillCategory {
    Documentation,
    Code,
    Testing,
    Analysis,
    Utility,
    Integration,
    Custom,
}

/// Skill implementation types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SkillImplementation {
    /// Built-in Rust implementation
    Builtin { handler: String },
    /// External command/script
    External { command: String, args: Vec<String> },
    /// MCP tool call
    Mcp { server_id: String, tool_name: String },
    /// JavaScript/TypeScript code
    Script { code: String },
}

/// Skill execution context
#[derive(Debug, Clone)]
pub struct SkillContext {
    pub chat_id: String,
    pub user_id: Option<String>,
    pub workspace_path: std::path::PathBuf,
    pub settings: HashMap<String, Value>,
}

/// Skill execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillResult {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

impl SkillResult {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            data: None,
            output: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            data: None,
            output: None,
        }
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }

    pub fn with_output(mut self, output: impl Into<String>) -> Self {
        self.output = Some(output.into());
        self
    }
}

/// Skill handler trait
#[async_trait]
pub trait SkillHandler: Send + Sync {
    /// Execute the skill
    async fn execute(
        &self,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult>;
}

/// Skill registry
pub struct SkillRegistry {
    skills: HashMap<String, Skill>,
    handlers: HashMap<String, Box<dyn SkillHandler>>,
}

impl Default for SkillRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SkillRegistry {
    /// Create a new skill registry with built-in skills
    pub fn new() -> Self {
        let mut registry = Self {
            skills: HashMap::new(),
            handlers: HashMap::new(),
        };

        // Register built-in skills
        registry.register_builtin_skills();

        registry
    }

    /// Register a skill
    pub fn register(
        &mut self,
        skill: Skill,
        handler: Box<dyn SkillHandler>,
    ) {
        info!("Registering skill: {} (/{})", skill.name, skill.command);
        
        let command = skill.command.clone();
        self.skills.insert(command.clone(), skill);
        self.handlers.insert(command, handler);
    }

    /// Unregister a skill
    pub fn unregister(&mut self, command: &str) -> Option<Skill> {
        self.handlers.remove(command);
        self.skills.remove(command)
    }

    /// Get a skill by command
    pub fn get(&self, command: &str) -> Option<&Skill> {
        self.skills.get(command)
    }

    /// Get all skills
    pub fn list(&self) -> Vec<&Skill> {
        self.skills.values().collect()
    }

    /// Execute a skill
    pub async fn execute(
        &self,
        command: &str,
        args: HashMap<String, Value>,
        context: SkillContext,
    ) -> crate::Result<SkillResult> {
        let skill = self.skills.get(command)
            .ok_or_else(|| crate::CodePilotXError::Skill(
                format!("Skill '{}' not found", command)
            ))?;

        if !skill.enabled {
            return Err(crate::CodePilotXError::Skill(
                format!("Skill '{}' is disabled", command)
            ));
        }

        let handler = self.handlers.get(command)
            .ok_or_else(|| crate::CodePilotXError::Skill(
                format!("Handler for '{}' not found", command)
            ))?;

        debug!("Executing skill: {}", command);
        handler.execute(args, context).await
    }

    /// Parse a slash command string
    pub fn parse_command(&self,
        input: &str,
    ) -> Option<(String, HashMap<String, Value>)> {
        if !input.starts_with('/') {
            return None;
        }

        let parts: Vec<&str> = input[1..].split_whitespace().collect();
        if parts.is_empty() {
            return None;
        }

        let command = parts[0].to_lowercase();
        
        // Parse arguments (simple key=value or positional)
        let mut args = HashMap::new();
        for (i, part) in parts[1..].iter().enumerate() {
            if let Some(pos) = part.find('=') {
                let key = part[..pos].to_string();
                let value = part[pos + 1..].to_string();
                args.insert(key, Value::String(value));
            } else {
                args.insert(format!("arg{}", i), Value::String(part.to_string()));
            }
        }

        Some((command, args))
    }

    /// Register built-in skills
    fn register_builtin_skills(&mut self,
    ) {
        use crate::skills::builtin::*;

        // /doc skill - Generate documentation
        self.register(
            Skill {
                id: "builtin::doc".to_string(),
                name: "Generate Documentation".to_string(),
                description: "Generate documentation for code files".to_string(),
                version: "1.0.0".to_string(),
                author: Some("CodePilotX".to_string()),
                command: "doc".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "file": { "type": "string", "description": "Path to file" },
                        "type": { "type": "string", "enum": ["jsdoc", "rustdoc", "pydoc"] }
                    },
                    "required": ["file"]
                }),
                category: SkillCategory::Documentation,
                enabled: true,
                implementation: SkillImplementation::Builtin { handler: "doc".to_string() },
            },
            Box::new(DocSkill),
        );

        // /test skill - Generate tests
        self.register(
            Skill {
                id: "builtin::test".to_string(),
                name: "Generate Tests".to_string(),
                description: "Generate unit tests for code".to_string(),
                version: "1.0.0".to_string(),
                author: Some("CodePilotX".to_string()),
                command: "test".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "file": { "type": "string", "description": "Path to file" },
                        "framework": { "type": "string" }
                    },
                    "required": ["file"]
                }),
                category: SkillCategory::Testing,
                enabled: true,
                implementation: SkillImplementation::Builtin { handler: "test".to_string() },
            },
            Box::new(TestSkill),
        );

        // /explain skill - Explain code
        self.register(
            Skill {
                id: "builtin::explain".to_string(),
                name: "Explain Code".to_string(),
                description: "Explain what code does in plain English".to_string(),
                version: "1.0.0".to_string(),
                author: Some("CodePilotX".to_string()),
                command: "explain".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "file": { "type": "string" },
                        "lines": { "type": "string" }
                    },
                    "required": ["file"]
                }),
                category: SkillCategory::Analysis,
                enabled: true,
                implementation: SkillImplementation::Builtin { handler: "explain".to_string() },
            },
            Box::new(ExplainSkill),
        );

        // /refactor skill - Refactor code
        self.register(
            Skill {
                id: "builtin::refactor".to_string(),
                name: "Refactor Code".to_string(),
                description: "Refactor and improve code quality".to_string(),
                version: "1.0.0".to_string(),
                author: Some("CodePilotX".to_string()),
                command: "refactor".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "file": { "type": "string" },
                        "goal": { "type": "string" }
                    },
                    "required": ["file"]
                }),
                category: SkillCategory::Code,
                enabled: true,
                implementation: SkillImplementation::Builtin { handler: "refactor".to_string() },
            },
            Box::new(RefactorSkill),
        );

        // /search skill - Search workspace
        self.register(
            Skill {
                id: "builtin::search".to_string(),
                name: "Search Workspace".to_string(),
                description: "Search for patterns in the workspace".to_string(),
                version: "1.0.0".to_string(),
                author: Some("CodePilotX".to_string()),
                command: "search".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "type": { "type": "string", "enum": ["code", "text", "all"] }
                    },
                    "required": ["query"]
                }),
                category: SkillCategory::Utility,
                enabled: true,
                implementation: SkillImplementation::Builtin { handler: "search".to_string() },
            },
            Box::new(SearchSkill),
        );
    }
}

/// Built-in skills module
pub mod builtin;
