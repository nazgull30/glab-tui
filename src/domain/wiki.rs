use crate::domain::client::GitlabClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// One project-wiki page.
///
/// Metadata comes from `GET /projects/:id/wikis`; the Markdown body is
/// fetched lazily per page via `GET /projects/:id/wikis/:slug` and stored in
/// `content` once loaded. Wiki is GitLab-only (GitHub exposes no REST API for
/// wiki content), so the GhBackend never produces this struct.
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct WikiPage {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub encoding: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
}

pub async fn list_wiki_pages(client: &GitlabClient, project_path: &str) -> Result<Vec<WikiPage>> {
    client
        .backend
        .list_wiki_pages(project_path, client.page_size)
        .await
}

pub async fn get_wiki_page(
    client: &GitlabClient,
    project_path: &str,
    slug: &str,
) -> Result<WikiPage> {
    client.backend.get_wiki_page(project_path, slug).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list_entry_without_content() {
        // `with_content=0` responses omit the body; every other field must
        // still survive so the table can render metadata-only rows.
        let raw = r#"[{"slug":"home","title":"home","format":"markdown"}]"#;
        let pages: Vec<WikiPage> = serde_json::from_str(raw).unwrap();
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].slug, "home");
        assert_eq!(pages[0].title, "home");
        assert_eq!(pages[0].format.as_deref(), Some("markdown"));
        assert_eq!(pages[0].content, None);
    }

    #[test]
    fn parses_single_page_with_content() {
        let raw = r##"{
            "content": "# Hello\n\nbody",
            "format": "markdown",
            "slug": "dir/page_name",
            "title": "Page Name",
            "encoding": "UTF-8",
            "updated_at": "2026-01-02T03:04:05.000Z"
        }"##;
        let page: WikiPage = serde_json::from_str(raw).unwrap();
        assert_eq!(page.slug, "dir/page_name");
        assert_eq!(page.title, "Page Name");
        assert_eq!(page.encoding.as_deref(), Some("UTF-8"));
        assert_eq!(page.updated_at.as_deref(), Some("2026-01-02T03:04:05.000Z"));
        assert!(
            page.content
                .as_deref()
                .unwrap_or_default()
                .starts_with("# Hello")
        );
    }

    #[test]
    fn survives_cache_roundtrip() {
        let page = WikiPage {
            slug: "home".to_string(),
            title: "home".to_string(),
            format: Some("markdown".to_string()),
            updated_at: Some("2026-01-01T00:00:00Z".to_string()),
            encoding: Some("UTF-8".to_string()),
            content: Some("body".to_string()),
        };
        let json = serde_json::to_string(&page).unwrap();
        let back: WikiPage = serde_json::from_str(&json).unwrap();
        assert_eq!(back.slug, page.slug);
        assert_eq!(back.content.as_deref(), Some("body"));
    }
}
