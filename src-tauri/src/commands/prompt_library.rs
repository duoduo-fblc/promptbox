use crate::db::{NewPrompt, Prompt, PromptRepository, PromptSource, UpdatePrompt};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;
use tauri::State;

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
    pub title: String,
    pub content: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub language: String,
    pub platforms: Vec<String>,
    pub notes: String,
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
    })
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
}
