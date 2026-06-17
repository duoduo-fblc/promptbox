use rusqlite::{params, Connection, OptionalExtension, Result};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PromptSource {
    User,
    BuiltIn,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Prompt {
    pub id: String,
    pub title: String,
    pub content: String,
    pub description: Option<String>,
    pub category: Option<Category>,
    pub tags: Vec<Tag>,
    pub source: PromptSource,
    pub language: Option<String>,
    pub platforms: Vec<String>,
    pub notes: Option<String>,
    pub favorite: bool,
    pub use_count: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_used_at: Option<i64>,
    pub origin_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewPrompt {
    pub title: String,
    pub content: String,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub source: PromptSource,
    pub language: Option<String>,
    pub platforms: Vec<String>,
    pub notes: Option<String>,
    pub favorite: bool,
    pub origin_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdatePrompt {
    pub id: String,
    pub title: String,
    pub content: String,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub source: PromptSource,
    pub language: Option<String>,
    pub platforms: Vec<String>,
    pub notes: Option<String>,
    pub favorite: bool,
    pub use_count: i64,
    pub last_used_at: Option<i64>,
    pub origin_id: Option<String>,
}

pub struct PromptRepository {
    connection: Connection,
}

impl PromptRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let repository = Self {
            connection: Connection::open(path)?,
        };
        repository.migrate()?;
        Ok(repository)
    }

    pub fn open_in_memory() -> Result<Self> {
        let repository = Self {
            connection: Connection::open_in_memory()?,
        };
        repository.migrate()?;
        Ok(repository)
    }

    pub fn create_category(&self, name: &str) -> Result<Category> {
        let now = current_timestamp();
        let category = Category {
            id: make_id("category"),
            name: name.to_string(),
            created_at: now,
            updated_at: now,
        };

        self.connection.execute(
            "INSERT INTO categories (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                category.id,
                category.name,
                category.created_at,
                category.updated_at
            ],
        )?;

        Ok(category)
    }

    pub fn create_tag(&self, name: &str) -> Result<Tag> {
        let now = current_timestamp();
        let tag = Tag {
            id: make_id("tag"),
            name: name.to_string(),
            created_at: now,
            updated_at: now,
        };

        self.connection.execute(
            "INSERT INTO tags (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![tag.id, tag.name, tag.created_at, tag.updated_at],
        )?;

        Ok(tag)
    }

    pub fn list_categories(&self) -> Result<Vec<Category>> {
        let mut statement = self
            .connection
            .prepare("SELECT id, name, created_at, updated_at FROM categories ORDER BY name")?;

        let categories = statement
            .query_map([], |row| {
                Ok(Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            })?
            .collect();
        categories
    }

    pub fn list_tags(&self) -> Result<Vec<Tag>> {
        let mut statement = self
            .connection
            .prepare("SELECT id, name, created_at, updated_at FROM tags ORDER BY name")?;

        let tags = statement
            .query_map([], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            })?
            .collect();
        tags
    }

    pub fn create_prompt(&self, new_prompt: NewPrompt) -> Result<Prompt> {
        let now = current_timestamp();
        let id = make_id("prompt");
        let transaction = self.connection.unchecked_transaction()?;

        transaction.execute(
            "INSERT INTO prompts (
                id, title, content, description, category_id, source, language, notes,
                favorite, use_count, created_at, updated_at, last_used_at, origin_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11, NULL, ?12)",
            params![
                id,
                new_prompt.title,
                new_prompt.content,
                new_prompt.description,
                new_prompt.category_id,
                source_to_str(&new_prompt.source),
                new_prompt.language,
                new_prompt.notes,
                bool_to_i64(new_prompt.favorite),
                now,
                now,
                new_prompt.origin_id
            ],
        )?;

        replace_prompt_platforms(&transaction, &id, &new_prompt.platforms)?;
        replace_prompt_tags(&transaction, &id, &new_prompt.tag_ids)?;
        transaction.commit()?;

        self.get_prompt(&id).map(|prompt| {
            prompt.expect("newly inserted prompt should be readable from the repository")
        })
    }

    pub fn get_prompt(&self, id: &str) -> Result<Option<Prompt>> {
        let row = self
            .connection
            .query_row(
                "SELECT
                    id, title, content, description, category_id, source, language, notes,
                    favorite, use_count, created_at, updated_at, last_used_at, origin_id
                FROM prompts
                WHERE id = ?1",
                params![id],
                |row| {
                    Ok(StoredPromptRow {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        content: row.get(2)?,
                        description: row.get(3)?,
                        category_id: row.get(4)?,
                        source: str_to_source(row.get::<_, String>(5)?.as_str()),
                        language: row.get(6)?,
                        notes: row.get(7)?,
                        favorite: row.get::<_, i64>(8)? == 1,
                        use_count: row.get(9)?,
                        created_at: row.get(10)?,
                        updated_at: row.get(11)?,
                        last_used_at: row.get(12)?,
                        origin_id: row.get(13)?,
                    })
                },
            )
            .optional()?;

        row.map(|row| self.hydrate_prompt(row)).transpose()
    }

    pub fn list_prompts(&self) -> Result<Vec<Prompt>> {
        let mut statement = self
            .connection
            .prepare("SELECT id FROM prompts ORDER BY created_at, id")?;

        let prompt_ids: Vec<String> = statement
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>>>()?;

        prompt_ids
            .into_iter()
            .map(|id| {
                self.get_prompt(&id).map(|prompt| {
                    prompt.expect("listed prompt id should be readable from the repository")
                })
            })
            .collect()
    }

    pub fn update_prompt(&self, update: UpdatePrompt) -> Result<bool> {
        let updated_at = current_timestamp();
        let transaction = self.connection.unchecked_transaction()?;
        let updated = transaction.execute(
            "UPDATE prompts
            SET title = ?2,
                content = ?3,
                description = ?4,
                category_id = ?5,
                source = ?6,
                language = ?7,
                notes = ?8,
                favorite = ?9,
                use_count = ?10,
                updated_at = ?11,
                last_used_at = ?12,
                origin_id = ?13
            WHERE id = ?1",
            params![
                update.id,
                update.title,
                update.content,
                update.description,
                update.category_id,
                source_to_str(&update.source),
                update.language,
                update.notes,
                bool_to_i64(update.favorite),
                update.use_count,
                updated_at,
                update.last_used_at,
                update.origin_id
            ],
        )?;

        if updated == 0 {
            return Ok(false);
        }

        replace_prompt_platforms(&transaction, &update.id, &update.platforms)?;
        replace_prompt_tags(&transaction, &update.id, &update.tag_ids)?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn delete_prompt(&self, id: &str) -> Result<bool> {
        self.connection
            .execute("DELETE FROM prompts WHERE id = ?1", params![id])
            .map(|deleted| deleted > 0)
    }

    fn migrate(&self) -> Result<()> {
        self.connection.pragma_update(None, "foreign_keys", "ON")?;
        self.connection.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tags (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS prompts (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                content TEXT NOT NULL,
                description TEXT,
                category_id TEXT REFERENCES categories(id) ON DELETE SET NULL,
                source TEXT NOT NULL CHECK (source IN ('user', 'built-in')),
                language TEXT,
                notes TEXT,
                favorite INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0, 1)),
                use_count INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                last_used_at INTEGER,
                origin_id TEXT
            );

            CREATE TABLE IF NOT EXISTS prompt_tags (
                prompt_id TEXT NOT NULL REFERENCES prompts(id) ON DELETE CASCADE,
                tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                PRIMARY KEY (prompt_id, tag_id)
            );

            CREATE TABLE IF NOT EXISTS prompt_platforms (
                prompt_id TEXT NOT NULL REFERENCES prompts(id) ON DELETE CASCADE,
                platform TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (prompt_id, platform)
            );
            ",
        )
    }

    fn hydrate_prompt(&self, row: StoredPromptRow) -> Result<Prompt> {
        let category = match row.category_id {
            Some(category_id) => self.get_category(&category_id)?,
            None => None,
        };

        Ok(Prompt {
            tags: self.get_prompt_tags(&row.id)?,
            platforms: self.get_prompt_platforms(&row.id)?,
            id: row.id,
            title: row.title,
            content: row.content,
            description: row.description,
            category,
            source: row.source,
            language: row.language,
            notes: row.notes,
            favorite: row.favorite,
            use_count: row.use_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_used_at: row.last_used_at,
            origin_id: row.origin_id,
        })
    }

    fn get_category(&self, id: &str) -> Result<Option<Category>> {
        self.connection
            .query_row(
                "SELECT id, name, created_at, updated_at FROM categories WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Category {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                        updated_at: row.get(3)?,
                    })
                },
            )
            .optional()
    }

    fn get_prompt_tags(&self, prompt_id: &str) -> Result<Vec<Tag>> {
        let mut statement = self.connection.prepare(
            "SELECT tags.id, tags.name, tags.created_at, tags.updated_at
            FROM tags
            INNER JOIN prompt_tags ON prompt_tags.tag_id = tags.id
            WHERE prompt_tags.prompt_id = ?1
            ORDER BY prompt_tags.position",
        )?;

        let tags = statement
            .query_map(params![prompt_id], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            })?
            .collect();
        tags
    }

    fn get_prompt_platforms(&self, prompt_id: &str) -> Result<Vec<String>> {
        let mut statement = self.connection.prepare(
            "SELECT platform
            FROM prompt_platforms
            WHERE prompt_id = ?1
            ORDER BY position",
        )?;

        let platforms = statement
            .query_map(params![prompt_id], |row| row.get(0))?
            .collect();
        platforms
    }
}

fn replace_prompt_tags(connection: &Connection, prompt_id: &str, tag_ids: &[String]) -> Result<()> {
    connection.execute(
        "DELETE FROM prompt_tags WHERE prompt_id = ?1",
        params![prompt_id],
    )?;

    for (position, tag_id) in tag_ids.iter().enumerate() {
        connection.execute(
            "INSERT INTO prompt_tags (prompt_id, tag_id, position) VALUES (?1, ?2, ?3)",
            params![prompt_id, tag_id, position as i64],
        )?;
    }

    Ok(())
}

fn replace_prompt_platforms(
    connection: &Connection,
    prompt_id: &str,
    platforms: &[String],
) -> Result<()> {
    connection.execute(
        "DELETE FROM prompt_platforms WHERE prompt_id = ?1",
        params![prompt_id],
    )?;

    for (position, platform) in platforms.iter().enumerate() {
        connection.execute(
            "INSERT INTO prompt_platforms (prompt_id, platform, position) VALUES (?1, ?2, ?3)",
            params![prompt_id, platform, position as i64],
        )?;
    }

    Ok(())
}

struct StoredPromptRow {
    id: String,
    title: String,
    content: String,
    description: Option<String>,
    category_id: Option<String>,
    source: PromptSource,
    language: Option<String>,
    notes: Option<String>,
    favorite: bool,
    use_count: i64,
    created_at: i64,
    updated_at: i64,
    last_used_at: Option<i64>,
    origin_id: Option<String>,
}

fn make_id(prefix: &str) -> String {
    let counter = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{}-{counter}", current_timestamp_nanos())
}

fn current_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_secs() as i64
}

fn current_timestamp_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos()
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

fn source_to_str(source: &PromptSource) -> &'static str {
    match source {
        PromptSource::User => "user",
        PromptSource::BuiltIn => "built-in",
    }
}

fn str_to_source(source: &str) -> PromptSource {
    match source {
        "built-in" => PromptSource::BuiltIn,
        _ => PromptSource::User,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_new_prompt(category_id: String, tag_ids: Vec<String>) -> NewPrompt {
        NewPrompt {
            title: "Polish SCI paragraph".to_string(),
            content: "Rewrite this paragraph for clarity while preserving meaning.".to_string(),
            description: Some("Academic editing helper".to_string()),
            category_id: Some(category_id),
            tag_ids,
            source: PromptSource::User,
            language: Some("en".to_string()),
            platforms: vec!["ChatGPT".to_string(), "Claude".to_string()],
            notes: Some("Keep claims unchanged.".to_string()),
            favorite: true,
            origin_id: None,
        }
    }

    #[test]
    fn prompt_repository_persists_prompt_with_category_tags_and_metadata() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");

        let category = repository
            .create_category("Academic writing")
            .expect("category is persisted");
        let tag = repository.create_tag("SCI").expect("tag is persisted");

        let created = repository
            .create_prompt(sample_new_prompt(category.id.clone(), vec![tag.id.clone()]))
            .expect("prompt is persisted");

        let stored = repository
            .get_prompt(&created.id)
            .expect("prompt can be read")
            .expect("prompt exists");

        assert_eq!(stored.title, "Polish SCI paragraph");
        assert_eq!(
            stored.content,
            "Rewrite this paragraph for clarity while preserving meaning."
        );
        assert_eq!(
            stored.description.as_deref(),
            Some("Academic editing helper")
        );
        assert_eq!(stored.category, Some(category));
        assert_eq!(stored.tags, vec![tag]);
        assert_eq!(stored.source, PromptSource::User);
        assert_eq!(stored.language.as_deref(), Some("en"));
        assert_eq!(stored.platforms, vec!["ChatGPT", "Claude"]);
        assert_eq!(stored.notes.as_deref(), Some("Keep claims unchanged."));
        assert!(stored.favorite);
        assert_eq!(stored.use_count, 0);
        assert!(stored.created_at > 0);
        assert!(stored.updated_at >= stored.created_at);
        assert_eq!(stored.last_used_at, None);
        assert_eq!(stored.origin_id, None);
    }

    #[test]
    fn prompt_repository_updates_usage_and_all_editable_prompt_fields() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let first_category = repository.create_category("Writing").expect("category");
        let second_category = repository.create_category("Coding").expect("category");
        let first_tag = repository.create_tag("draft").expect("tag");
        let second_tag = repository.create_tag("debug").expect("tag");
        let created = repository
            .create_prompt(sample_new_prompt(
                first_category.id.clone(),
                vec![first_tag.id.clone()],
            ))
            .expect("prompt is persisted");

        repository
            .update_prompt(UpdatePrompt {
                id: created.id.clone(),
                title: "Debug failing test".to_string(),
                content: "Find the smallest reproduction and explain the fix.".to_string(),
                description: None,
                category_id: Some(second_category.id.clone()),
                tag_ids: vec![second_tag.id.clone()],
                source: PromptSource::BuiltIn,
                language: Some("en-US".to_string()),
                platforms: vec!["Codex".to_string()],
                notes: None,
                favorite: false,
                use_count: 7,
                last_used_at: Some(1_700_000_000),
                origin_id: Some("starter/debug-test".to_string()),
            })
            .expect("prompt updates");

        let stored = repository
            .get_prompt(&created.id)
            .expect("prompt can be read")
            .expect("prompt exists");

        assert_eq!(stored.title, "Debug failing test");
        assert_eq!(
            stored.content,
            "Find the smallest reproduction and explain the fix."
        );
        assert_eq!(stored.description, None);
        assert_eq!(stored.category, Some(second_category));
        assert_eq!(stored.tags, vec![second_tag]);
        assert_eq!(stored.source, PromptSource::BuiltIn);
        assert_eq!(stored.platforms, vec!["Codex"]);
        assert_eq!(stored.favorite, false);
        assert_eq!(stored.use_count, 7);
        assert_eq!(stored.last_used_at, Some(1_700_000_000));
        assert_eq!(stored.origin_id.as_deref(), Some("starter/debug-test"));
        assert!(stored.updated_at >= created.updated_at);
    }

    #[test]
    fn prompt_repository_deletes_prompts_without_deleting_categories_or_tags() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let category = repository.create_category("General").expect("category");
        let tag = repository.create_tag("favorite").expect("tag");
        let created = repository
            .create_prompt(sample_new_prompt(category.id.clone(), vec![tag.id.clone()]))
            .expect("prompt is persisted");

        assert!(repository
            .delete_prompt(&created.id)
            .expect("prompt deletes"));

        assert_eq!(
            repository.get_prompt(&created.id).expect("read deleted"),
            None
        );
        assert_eq!(
            repository.list_categories().expect("categories remain"),
            vec![category]
        );
        assert_eq!(repository.list_tags().expect("tags remain"), vec![tag]);
    }

    #[test]
    fn prompt_repository_rolls_back_create_when_association_write_fails() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let category = repository.create_category("General").expect("category");

        let result = repository.create_prompt(sample_new_prompt(
            category.id,
            vec!["missing-tag".to_string()],
        ));

        assert!(result.is_err());
        assert_eq!(repository.list_prompts().expect("list prompts"), Vec::new());
    }

    #[test]
    fn prompt_repository_keeps_existing_prompt_when_update_association_write_fails() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let category = repository.create_category("General").expect("category");
        let tag = repository.create_tag("stable").expect("tag");
        let created = repository
            .create_prompt(sample_new_prompt(category.id.clone(), vec![tag.id.clone()]))
            .expect("prompt is persisted");

        let result = repository.update_prompt(UpdatePrompt {
            id: created.id.clone(),
            title: "Broken update".to_string(),
            content: "This should not be saved.".to_string(),
            description: None,
            category_id: Some(category.id),
            tag_ids: vec!["missing-tag".to_string()],
            source: PromptSource::BuiltIn,
            language: None,
            platforms: vec!["Codex".to_string()],
            notes: None,
            favorite: false,
            use_count: 99,
            last_used_at: Some(1_700_000_000),
            origin_id: Some("starter/broken".to_string()),
        });

        assert!(result.is_err());

        let stored = repository
            .get_prompt(&created.id)
            .expect("prompt can be read")
            .expect("prompt exists");

        assert_eq!(stored.title, created.title);
        assert_eq!(stored.content, created.content);
        assert_eq!(stored.tags, vec![tag]);
        assert_eq!(stored.source, PromptSource::User);
        assert_eq!(stored.favorite, true);
        assert_eq!(stored.use_count, 0);
        assert_eq!(stored.last_used_at, None);
        assert_eq!(stored.origin_id, None);
    }
}
