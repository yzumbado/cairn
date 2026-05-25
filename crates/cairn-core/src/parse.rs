use anyhow::{Context, Result};
use miette::{Diagnostic, SourceSpan};
use serde::de::DeserializeOwned;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedDoc<T> {
    pub frontmatter: T,
    pub body: String,
}

#[derive(Error, Diagnostic, Debug)]
#[error("Failed to parse frontmatter")]
#[diagnostic(help("Ensure the document starts with '---' and has a closing '---' delimiter"))]
pub struct FrontmatterError {
    #[source_code]
    pub src: String,
    #[label("expected '---' delimiter here")]
    pub span: SourceSpan,
}

pub fn parse_doc<T: DeserializeOwned>(content: &str) -> Result<ParsedDoc<T>> {
    let trimmed = content.trim_start();

    if !trimmed.starts_with("---") {
        return Err(FrontmatterError {
            src: content.to_string(),
            span: (0, 3.min(content.len())).into(),
        }
        .into());
    }

    let after_first = &trimmed[3..];
    let after_first = after_first.strip_prefix('\n').unwrap_or(after_first);

    let closing = after_first
        .find("\n---")
        .context("No closing '---' delimiter found")?;

    let yaml_content = &after_first[..closing];
    let body_start = closing + 4; // skip "\n---"
    let body = if body_start < after_first.len() {
        after_first[body_start..]
            .strip_prefix('\n')
            .unwrap_or(&after_first[body_start..])
    } else {
        ""
    };

    let frontmatter: T =
        serde_yaml::from_str(yaml_content).context("Failed to parse YAML frontmatter")?;

    Ok(ParsedDoc {
        frontmatter,
        body: body.to_string(),
    })
}
