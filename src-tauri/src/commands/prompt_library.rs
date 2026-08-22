use crate::db::{NewPrompt, Prompt, PromptRepository, PromptSource, RestoredPrompt, UpdatePrompt};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;
use tauri::State;
use tauri_plugin_clipboard_manager::ClipboardExt;

pub struct PromptRepositoryState {
    repository: Mutex<PromptRepository>,
}

impl PromptRepositoryState {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        PromptRepository::open(path)
            .map(|repository| Self {
                repository: Mutex::new(repository),
            })
            .map_err(|error| error.to_string())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyPromptInput {
    pub title: String,
    pub content: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub language: String,
    pub platforms: Vec<String>,
    pub notes: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyPrompt {
    pub id: String,
    pub origin_id: Option<String>,
    pub title: String,
    pub content: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub language: String,
    pub platforms: Vec<String>,
    pub notes: String,
    pub favorite: bool,
    pub use_count: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptLibraryExport {
    pub version: u32,
    pub prompts: Vec<ExportedPrompt>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedPrompt {
    pub id: String,
    pub origin_id: Option<String>,
    pub title: String,
    pub content: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub language: String,
    pub platforms: Vec<String>,
    pub notes: String,
    pub favorite: bool,
    pub use_count: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_used_at: Option<i64>,
}

#[tauri::command]
pub fn list_my_prompts(state: State<'_, PromptRepositoryState>) -> Result<Vec<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    list_my_prompts_in_repository(&repository).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn export_prompt_library(
    state: State<'_, PromptRepositoryState>,
) -> Result<PromptLibraryExport, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    export_prompt_library_in_repository(&repository).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn import_prompt_library(
    state: State<'_, PromptRepositoryState>,
    prompt_library: PromptLibraryExport,
) -> Result<Vec<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    import_prompt_library_in_repository(&repository, prompt_library)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_built_in_prompts(
    state: State<'_, PromptRepositoryState>,
) -> Result<Vec<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    list_built_in_prompts_in_repository(&repository).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn search_prompt_library(
    state: State<'_, PromptRepositoryState>,
    query: String,
) -> Result<Vec<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;
    repository
        .search_prompts(&query)
        .and_then(|prompts| prompts.into_iter().map(prompt_to_my_prompt).collect())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn copy_prompt_to_clipboard(app: tauri::AppHandle, content: String) -> Result<(), String> {
    app.clipboard()
        .write_text(content)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn record_prompt_use(
    state: State<'_, PromptRepositoryState>,
    id: String,
) -> Result<Option<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    record_prompt_use_in_repository(&repository, &id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_my_prompt(
    state: State<'_, PromptRepositoryState>,
    input: MyPromptInput,
) -> Result<MyPrompt, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    create_my_prompt_in_repository(&repository, input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_my_prompt(
    state: State<'_, PromptRepositoryState>,
    id: String,
    input: MyPromptInput,
) -> Result<Option<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    update_my_prompt_in_repository(&repository, id, input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn duplicate_built_in_prompt(
    state: State<'_, PromptRepositoryState>,
    id: String,
) -> Result<Option<MyPrompt>, String> {
    let repository = state
        .repository
        .lock()
        .map_err(|_| "prompt repository lock is poisoned".to_string())?;

    duplicate_built_in_prompt_in_repository(&repository, &id).map_err(|error| error.to_string())
}

pub fn list_my_prompts_in_repository(
    repository: &PromptRepository,
) -> rusqlite::Result<Vec<MyPrompt>> {
    repository
        .list_prompts()?
        .into_iter()
        .filter(|prompt| prompt.source == PromptSource::User)
        .map(prompt_to_my_prompt)
        .collect()
}

pub fn export_prompt_library_in_repository(
    repository: &PromptRepository,
) -> rusqlite::Result<PromptLibraryExport> {
    repository
        .list_prompts()
        .map(|prompts| PromptLibraryExport {
            version: 1,
            prompts: prompts
                .into_iter()
                .filter(|prompt| prompt.source == PromptSource::User)
                .map(prompt_to_exported_prompt)
                .collect(),
        })
}

pub fn import_prompt_library_in_repository(
    repository: &PromptRepository,
    prompt_library: PromptLibraryExport,
) -> rusqlite::Result<Vec<MyPrompt>> {
    if prompt_library.version != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }

    let ids = prompt_library
        .prompts
        .iter()
        .map(|prompt| prompt.id.clone())
        .collect::<Vec<_>>();
    let prompts = prompt_library
        .prompts
        .into_iter()
        .map(exported_prompt_to_restored_prompt)
        .collect();

    repository.restore_user_prompts(prompts)?;
    ids.into_iter()
        .map(|id| {
            repository
                .get_prompt(&id)?
                .map(prompt_to_my_prompt)
                .transpose()
                .map(|prompt| prompt.expect("imported prompt should be readable"))
        })
        .collect()
}

pub fn list_built_in_prompts_in_repository(
    repository: &PromptRepository,
) -> rusqlite::Result<Vec<MyPrompt>> {
    repository
        .list_prompts()?
        .into_iter()
        .filter(|prompt| prompt.source == PromptSource::BuiltIn)
        .map(prompt_to_my_prompt)
        .collect()
}

pub fn record_prompt_use_in_repository(
    repository: &PromptRepository,
    id: &str,
) -> rusqlite::Result<Option<MyPrompt>> {
    if !repository.record_prompt_use(id)? {
        return Ok(None);
    }

    repository
        .get_prompt(id)?
        .map(prompt_to_my_prompt)
        .transpose()
}

pub fn create_my_prompt_in_repository(
    repository: &PromptRepository,
    input: MyPromptInput,
) -> rusqlite::Result<MyPrompt> {
    let category_id = find_or_create_category_id(repository, &input.category)?;
    let tag_ids = find_or_create_tag_ids(repository, &input.tags)?;

    repository
        .create_prompt(NewPrompt {
            title: input.title,
            content: input.content,
            description: empty_string_to_option(input.description),
            category_id,
            tag_ids,
            source: PromptSource::User,
            language: empty_string_to_option(input.language),
            platforms: input.platforms,
            notes: empty_string_to_option(input.notes),
            favorite: false,
            origin_id: None,
        })
        .and_then(prompt_to_my_prompt)
}

pub fn update_my_prompt_in_repository(
    repository: &PromptRepository,
    id: String,
    input: MyPromptInput,
) -> rusqlite::Result<Option<MyPrompt>> {
    let Some(existing_prompt) = repository.get_prompt(&id)? else {
        return Ok(None);
    };

    let category_id = find_or_create_category_id(repository, &input.category)?;
    let tag_ids = find_or_create_tag_ids(repository, &input.tags)?;
    let updated = repository.update_prompt(UpdatePrompt {
        id: id.clone(),
        title: input.title,
        content: input.content,
        description: empty_string_to_option(input.description),
        category_id,
        tag_ids,
        source: PromptSource::User,
        language: empty_string_to_option(input.language),
        platforms: input.platforms,
        notes: empty_string_to_option(input.notes),
        favorite: existing_prompt.favorite,
        use_count: existing_prompt.use_count,
        last_used_at: existing_prompt.last_used_at,
        origin_id: existing_prompt.origin_id,
    })?;

    if !updated {
        return Ok(None);
    }

    repository
        .get_prompt(&id)?
        .map(prompt_to_my_prompt)
        .transpose()
}

pub fn duplicate_built_in_prompt_in_repository(
    repository: &PromptRepository,
    id: &str,
) -> rusqlite::Result<Option<MyPrompt>> {
    let Some(built_in) = repository.get_prompt(id)? else {
        return Ok(None);
    };

    if built_in.source != PromptSource::BuiltIn {
        return Ok(None);
    }

    let origin_id = built_in.id.clone();
    repository
        .create_prompt(NewPrompt {
            title: built_in.title,
            content: built_in.content,
            description: built_in.description,
            category_id: built_in.category.map(|category| category.id),
            tag_ids: built_in.tags.into_iter().map(|tag| tag.id).collect(),
            source: PromptSource::User,
            language: built_in.language,
            platforms: built_in.platforms,
            notes: built_in.notes,
            favorite: false,
            origin_id: Some(origin_id),
        })
        .and_then(prompt_to_my_prompt)
        .map(Some)
}

fn find_or_create_category_id(
    repository: &PromptRepository,
    category: &str,
) -> rusqlite::Result<Option<String>> {
    let trimmed = category.trim();

    if trimmed.is_empty() {
        return Ok(None);
    }

    if let Some(existing_category) = repository
        .list_categories()?
        .into_iter()
        .find(|existing_category| existing_category.name == trimmed)
    {
        return Ok(Some(existing_category.id));
    }

    repository
        .create_category(trimmed)
        .map(|category| Some(category.id))
}

fn find_or_create_tag_ids(
    repository: &PromptRepository,
    tags: &[String],
) -> rusqlite::Result<Vec<String>> {
    let existing_tags = repository.list_tags()?;
    let mut tag_ids = Vec::new();
    let mut seen_tag_names = HashSet::new();

    for tag in tags {
        let trimmed = tag.trim();

        if trimmed.is_empty() {
            continue;
        }

        if !seen_tag_names.insert(trimmed.to_string()) {
            continue;
        }

        if let Some(existing_tag) = existing_tags
            .iter()
            .find(|existing_tag| existing_tag.name == trimmed)
        {
            tag_ids.push(existing_tag.id.clone());
            continue;
        }

        tag_ids.push(repository.create_tag(trimmed)?.id);
    }

    Ok(tag_ids)
}

fn prompt_to_my_prompt(prompt: Prompt) -> rusqlite::Result<MyPrompt> {
    Ok(MyPrompt {
        id: prompt.id,
        origin_id: prompt.origin_id,
        title: prompt.title,
        content: prompt.content,
        description: prompt.description.unwrap_or_default(),
        category: prompt
            .category
            .map(|category| category.name)
            .unwrap_or_default(),
        tags: prompt.tags.into_iter().map(|tag| tag.name).collect(),
        language: prompt.language.unwrap_or_default(),
        platforms: prompt.platforms,
        notes: prompt.notes.unwrap_or_default(),
        favorite: prompt.favorite,
        use_count: prompt.use_count,
        last_used_at: prompt.last_used_at,
    })
}

fn prompt_to_exported_prompt(prompt: Prompt) -> ExportedPrompt {
    ExportedPrompt {
        id: prompt.id,
        origin_id: prompt.origin_id,
        title: prompt.title,
        content: prompt.content,
        description: prompt.description.unwrap_or_default(),
        category: prompt
            .category
            .map(|category| category.name)
            .unwrap_or_default(),
        tags: prompt.tags.into_iter().map(|tag| tag.name).collect(),
        language: prompt.language.unwrap_or_default(),
        platforms: prompt.platforms,
        notes: prompt.notes.unwrap_or_default(),
        favorite: prompt.favorite,
        use_count: prompt.use_count,
        created_at: prompt.created_at,
        updated_at: prompt.updated_at,
        last_used_at: prompt.last_used_at,
    }
}

fn exported_prompt_to_restored_prompt(prompt: ExportedPrompt) -> RestoredPrompt {
    RestoredPrompt {
        id: prompt.id,
        origin_id: prompt.origin_id,
        title: prompt.title,
        content: prompt.content,
        description: Some(prompt.description),
        category: Some(prompt.category),
        tags: prompt.tags,
        language: Some(prompt.language),
        platforms: prompt.platforms,
        notes: Some(prompt.notes),
        favorite: prompt.favorite,
        use_count: prompt.use_count,
        created_at: prompt.created_at,
        updated_at: prompt.updated_at,
        last_used_at: prompt.last_used_at,
    }
}

fn empty_string_to_option(value: String) -> Option<String> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::PromptRepository;

    fn sample_input() -> MyPromptInput {
        MyPromptInput {
            title: "Literature synthesis helper".to_string(),
            content: "Summarize these papers as themes, tensions, and gaps.".to_string(),
            description: "Organize literature notes".to_string(),
            category: "Academic Writing".to_string(),
            tags: vec!["literature".to_string(), "synthesis".to_string()],
            language: "en".to_string(),
            platforms: vec!["ChatGPT".to_string(), "Claude".to_string()],
            notes: "Preserve source uncertainty.".to_string(),
        }
    }

    #[test]
    fn prompt_library_commands_create_and_edit_my_prompt_through_repository() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");

        let created =
            create_my_prompt_in_repository(&repository, sample_input()).expect("prompt creates");
        let listed = list_my_prompts_in_repository(&repository).expect("prompts list");

        assert_eq!(listed, vec![created.clone()]);
        assert_eq!(created.title, "Literature synthesis helper");
        assert_eq!(created.category, "Academic Writing");
        assert_eq!(created.tags, vec!["literature", "synthesis"]);
        assert_eq!(created.language, "en");
        assert_eq!(created.platforms, vec!["ChatGPT", "Claude"]);
        assert_eq!(created.notes, "Preserve source uncertainty.");

        let updated = update_my_prompt_in_repository(
            &repository,
            created.id.clone(),
            MyPromptInput {
                title: "Edited literature synthesis helper".to_string(),
                content: "Compare these papers by themes, methods, tensions, and gaps.".to_string(),
                notes: "Preserve source uncertainty and verify claims.".to_string(),
                ..sample_input()
            },
        )
        .expect("prompt updates")
        .expect("prompt exists");

        assert_eq!(updated.id, created.id);
        assert_eq!(updated.title, "Edited literature synthesis helper");
        assert_eq!(
            updated.content,
            "Compare these papers by themes, methods, tensions, and gaps."
        );
        assert_eq!(
            updated.notes,
            "Preserve source uncertainty and verify claims."
        );
        assert_eq!(
            list_my_prompts_in_repository(&repository).expect("prompts list"),
            vec![updated]
        );
    }

    #[test]
    fn prompt_library_commands_accept_repeated_tag_input_once() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let created = create_my_prompt_in_repository(
            &repository,
            MyPromptInput {
                tags: vec!["literature".to_string(), "literature".to_string()],
                ..sample_input()
            },
        )
        .expect("prompt creates with repeated tag input");

        assert_eq!(created.tags, vec!["literature"]);
    }

    #[test]
    fn prompt_library_commands_record_prompt_use_preserves_favorite_and_increments_usage() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let created =
            create_my_prompt_in_repository(&repository, sample_input()).expect("prompt creates");
        repository
            .update_prompt(UpdatePrompt {
                id: created.id.clone(),
                title: created.title.clone(),
                content: created.content.clone(),
                description: Some(created.description.clone()),
                category_id: None,
                tag_ids: vec![],
                source: PromptSource::User,
                language: Some(created.language.clone()),
                platforms: created.platforms.clone(),
                notes: Some(created.notes.clone()),
                favorite: true,
                use_count: 7,
                last_used_at: Some(1),
                origin_id: created.origin_id.clone(),
            })
            .expect("prompt metadata updates");

        let used = record_prompt_use_in_repository(&repository, &created.id)
            .expect("prompt use records")
            .expect("prompt exists");

        assert!(used.favorite);
        assert_eq!(used.use_count, 8);
        assert!(used.last_used_at.is_some_and(|timestamp| timestamp > 1));
    }

    #[test]
    fn prompt_library_commands_duplicate_built_in_prompt_as_an_editable_my_prompt() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        repository
            .seed_built_in_starter_prompts()
            .expect("starter prompts seed");
        let built_in = repository
            .list_prompts()
            .expect("prompts list")
            .into_iter()
            .find(|prompt| prompt.source == PromptSource::BuiltIn)
            .expect("built-in prompt exists");

        assert!(
            update_my_prompt_in_repository(&repository, built_in.id.clone(), sample_input())
                .expect("built-in prompt update is rejected")
                .is_none()
        );
        assert!(!repository
            .delete_prompt(&built_in.id)
            .expect("built-in prompt delete is rejected"));

        let duplicated = duplicate_built_in_prompt_in_repository(&repository, &built_in.id)
            .expect("built-in prompt duplicates")
            .expect("built-in prompt exists");

        assert_ne!(duplicated.id, built_in.id);
        assert_eq!(duplicated.title, built_in.title);
        assert_eq!(duplicated.content, built_in.content);
        assert_eq!(duplicated.origin_id.as_deref(), Some(built_in.id.as_str()));

        let edited = update_my_prompt_in_repository(
            &repository,
            duplicated.id.clone(),
            MyPromptInput {
                title: "My edited starter prompt".to_string(),
                ..sample_input()
            },
        )
        .expect("duplicated prompt updates")
        .expect("duplicated prompt remains editable");

        assert_eq!(edited.title, "My edited starter prompt");
        assert_eq!(
            repository
                .get_prompt(&built_in.id)
                .expect("built-in prompt lookup works")
                .expect("built-in prompt remains")
                .title,
            built_in.title
        );
    }

    #[test]
    fn prompt_library_export_is_versioned_and_excludes_built_in_prompts() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let user_prompt = create_my_prompt_in_repository(&repository, sample_input())
            .expect("user prompt creates");
        repository
            .update_prompt(UpdatePrompt {
                id: user_prompt.id.clone(),
                title: user_prompt.title.clone(),
                content: user_prompt.content.clone(),
                description: Some(user_prompt.description.clone()),
                category_id: None,
                tag_ids: vec![],
                source: PromptSource::User,
                language: Some(user_prompt.language.clone()),
                platforms: user_prompt.platforms.clone(),
                notes: Some(user_prompt.notes.clone()),
                favorite: true,
                use_count: 4,
                last_used_at: Some(1_700_000_000),
                origin_id: user_prompt.origin_id.clone(),
            })
            .expect("prompt metadata updates");
        repository
            .seed_built_in_starter_prompts()
            .expect("starter prompts seed");

        let exported = export_prompt_library_in_repository(&repository).expect("library exports");

        assert_eq!(exported.version, 1);
        assert_eq!(exported.prompts.len(), 1);
        assert_eq!(exported.prompts[0].title, user_prompt.title);
        assert!(exported.prompts[0].favorite);
        assert_eq!(exported.prompts[0].use_count, 4);
    }

    #[test]
    fn prompt_library_import_restores_user_prompts_without_changing_built_in_prompts() {
        let source = PromptRepository::open_in_memory().expect("source repository opens");
        let created =
            create_my_prompt_in_repository(&source, sample_input()).expect("user prompt creates");
        source
            .update_prompt(UpdatePrompt {
                id: created.id.clone(),
                title: created.title.clone(),
                content: created.content.clone(),
                description: Some(created.description.clone()),
                category_id: Some(
                    source
                        .list_categories()
                        .expect("categories list")
                        .into_iter()
                        .find(|category| category.name == "Academic Writing")
                        .expect("category exists")
                        .id,
                ),
                tag_ids: vec![
                    source
                        .list_tags()
                        .expect("tags list")
                        .into_iter()
                        .find(|tag| tag.name == "literature")
                        .expect("tag exists")
                        .id,
                ],
                source: PromptSource::User,
                language: Some("en".to_string()),
                platforms: vec!["ChatGPT".to_string(), "Claude".to_string()],
                notes: Some("Preserve uncertainty.".to_string()),
                favorite: true,
                use_count: 6,
                last_used_at: Some(1_700_000_000),
                origin_id: Some("built-in/literature-synthesis".to_string()),
            })
            .expect("prompt metadata updates");
        let exported = export_prompt_library_in_repository(&source).expect("library exports");

        let destination = PromptRepository::open_in_memory().expect("destination repository opens");
        destination
            .seed_built_in_starter_prompts()
            .expect("starter prompts seed");
        let built_in_before =
            list_built_in_prompts_in_repository(&destination).expect("built-in prompts list");

        let imported =
            import_prompt_library_in_repository(&destination, exported).expect("library imports");

        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].title, created.title);
        assert_eq!(imported[0].category, "Academic Writing");
        assert_eq!(imported[0].tags, vec!["literature"]);
        assert!(imported[0].favorite);
        assert_eq!(imported[0].use_count, 6);
        assert_eq!(imported[0].last_used_at, Some(1_700_000_000));
        assert_eq!(
            list_built_in_prompts_in_repository(&destination)
                .expect("built-in prompts stay intact"),
            built_in_before
        );
    }

    #[test]
    fn prompt_library_json_round_trip_preserves_the_complete_user_library() {
        let source = PromptRepository::open_in_memory().expect("source repository opens");
        let created =
            create_my_prompt_in_repository(&source, sample_input()).expect("user prompt creates");
        let mut exported = export_prompt_library_in_repository(&source).expect("library exports");
        exported.prompts[0].description = "  Preserve exact text.  ".to_string();
        exported.prompts[0].category = "  Research notes  ".to_string();
        exported.prompts[0].language = " en ".to_string();
        exported.prompts[0].notes = "  Keep whitespace.  ".to_string();
        let json = serde_json::to_string(&exported).expect("library serializes to JSON");
        let parsed: PromptLibraryExport =
            serde_json::from_str(&json).expect("library parses from JSON");

        let destination = PromptRepository::open_in_memory().expect("destination repository opens");
        import_prompt_library_in_repository(&destination, parsed).expect("library imports");

        let restored =
            export_prompt_library_in_repository(&destination).expect("library re-exports");
        assert_eq!(restored, exported);
        assert_eq!(restored.prompts[0].id, created.id);
    }

    #[test]
    fn prompt_library_import_rolls_back_when_any_prompt_conflicts() {
        let source = PromptRepository::open_in_memory().expect("source repository opens");
        create_my_prompt_in_repository(&source, sample_input()).expect("user prompt creates");
        let mut exported = export_prompt_library_in_repository(&source).expect("library exports");
        let conflicting = exported.prompts[0].clone();
        exported.prompts.push(conflicting);

        let destination = PromptRepository::open_in_memory().expect("destination repository opens");

        assert!(import_prompt_library_in_repository(&destination, exported).is_err());
        assert!(list_my_prompts_in_repository(&destination)
            .expect("my prompts list")
            .is_empty());
    }
}
