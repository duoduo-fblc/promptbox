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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestoredPrompt {
    pub id: String,
    pub origin_id: Option<String>,
    pub title: String,
    pub content: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub language: Option<String>,
    pub platforms: Vec<String>,
    pub notes: Option<String>,
    pub favorite: bool,
    pub use_count: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_used_at: Option<i64>,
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
        repository.seed_built_in_starter_prompts()?;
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

    pub fn search_prompts(&self, query: &str) -> Result<Vec<Prompt>> {
        let normalized_query = query.trim().to_lowercase();

        if normalized_query.is_empty() {
            return self.list_prompts();
        }

        let mut matches = self
            .list_prompts()?
            .into_iter()
            .filter_map(|prompt| {
                search_score(&prompt, &normalized_query).map(|score| (score, prompt))
            })
            .collect::<Vec<_>>();
        matches.sort_by(|(left_score, left), (right_score, right)| {
            right_score
                .cmp(left_score)
                .then_with(|| left.id.cmp(&right.id))
        });

        Ok(matches.into_iter().map(|(_, prompt)| prompt).collect())
    }

    pub fn seed_built_in_starter_prompts(&self) -> Result<usize> {
        let transaction = self.connection.unchecked_transaction()?;
        let now = current_timestamp();
        let mut inserted_count = 0;

        for starter_prompt in STARTER_PROMPTS {
            let already_seeded: Option<String> = transaction
                .query_row(
                    "SELECT id FROM prompts WHERE source = 'built-in' AND origin_id = ?1",
                    params![starter_prompt.origin_id],
                    |row| row.get(0),
                )
                .optional()?;

            if already_seeded.is_some() {
                continue;
            }

            let category = get_or_create_category(&transaction, starter_prompt.scenario, now)?;
            let tags = starter_prompt
                .tags
                .iter()
                .map(|tag| get_or_create_tag(&transaction, tag, now))
                .collect::<Result<Vec<_>>>()?;
            let tag_ids = tags.iter().map(|tag| tag.id.clone()).collect::<Vec<_>>();

            transaction.execute(
                "INSERT INTO prompts (
                    id, title, content, description, category_id, source, language, notes,
                    favorite, use_count, created_at, updated_at, last_used_at, origin_id
                ) VALUES (?1, ?2, ?3, ?4, ?5, 'built-in', ?6, ?7, 0, 0, ?8, ?9, NULL, ?10)",
                params![
                    starter_prompt.origin_id,
                    starter_prompt.title,
                    starter_prompt.content,
                    starter_prompt.description,
                    category.id,
                    starter_prompt.language,
                    starter_prompt.notes,
                    now,
                    now,
                    starter_prompt.origin_id,
                ],
            )?;

            let platforms = starter_prompt
                .platforms
                .iter()
                .map(|platform| platform.to_string())
                .collect::<Vec<_>>();

            replace_prompt_platforms(&transaction, starter_prompt.origin_id, &platforms)?;
            replace_prompt_tags(&transaction, starter_prompt.origin_id, &tag_ids)?;
            inserted_count += 1;
        }

        transaction.commit()?;
        Ok(inserted_count)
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
            WHERE id = ?1 AND source = 'user'",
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

    pub fn record_prompt_use(&self, id: &str) -> Result<bool> {
        let now = current_timestamp();
        Ok(self.connection.execute(
            "UPDATE prompts
             SET use_count = use_count + 1,
                 updated_at = ?2,
                 last_used_at = ?2
             WHERE id = ?1",
            params![id, now],
        )? > 0)
    }

    pub fn restore_user_prompts(&self, prompts: Vec<RestoredPrompt>) -> Result<()> {
        let transaction = self.connection.unchecked_transaction()?;

        for prompt in prompts {
            let category_id = prompt
                .category
                .as_deref()
                .map(|name| get_or_create_category(&transaction, name, prompt.created_at))
                .transpose()?
                .map(|category| category.id);
            let tag_ids = prompt
                .tags
                .iter()
                .map(|name| get_or_create_tag(&transaction, name, prompt.created_at))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .map(|tag| tag.id)
                .collect::<Vec<_>>();

            transaction.execute(
                "INSERT INTO prompts (
                    id, title, content, description, category_id, source, language, notes,
                    favorite, use_count, created_at, updated_at, last_used_at, origin_id
                ) VALUES (?1, ?2, ?3, ?4, ?5, 'user', ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    prompt.id,
                    prompt.title,
                    prompt.content,
                    prompt.description,
                    category_id,
                    prompt.language,
                    prompt.notes,
                    bool_to_i64(prompt.favorite),
                    prompt.use_count,
                    prompt.created_at,
                    prompt.updated_at,
                    prompt.last_used_at,
                    prompt.origin_id,
                ],
            )?;
            replace_prompt_platforms(&transaction, &prompt.id, &prompt.platforms)?;
            replace_prompt_tags(&transaction, &prompt.id, &tag_ids)?;
        }

        transaction.commit()
    }

    pub fn delete_prompt(&self, id: &str) -> Result<bool> {
        self.connection
            .execute(
                "DELETE FROM prompts WHERE id = ?1 AND source = 'user'",
                params![id],
            )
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

fn search_score(prompt: &Prompt, query: &str) -> Option<i64> {
    let mut score = 0;
    score += contains_search_query(&prompt.title, query)
        .then_some(100)
        .unwrap_or_default();
    score += prompt
        .description
        .as_deref()
        .is_some_and(|value| contains_search_query(value, query))
        .then_some(80)
        .unwrap_or_default();
    score += prompt
        .category
        .as_ref()
        .is_some_and(|category| contains_search_query(&category.name, query))
        .then_some(75)
        .unwrap_or_default();
    score += prompt
        .tags
        .iter()
        .any(|tag| contains_search_query(&tag.name, query))
        .then_some(90)
        .unwrap_or_default();
    score += prompt
        .platforms
        .iter()
        .any(|platform| contains_search_query(platform, query))
        .then_some(60)
        .unwrap_or_default();
    score += prompt
        .language
        .as_deref()
        .is_some_and(|value| contains_search_query(value, query))
        .then_some(50)
        .unwrap_or_default();
    score += prompt
        .notes
        .as_deref()
        .is_some_and(|value| contains_search_query(value, query))
        .then_some(40)
        .unwrap_or_default();
    score += contains_search_query(&prompt.content, query)
        .then_some(10)
        .unwrap_or_default();

    if score == 0 {
        return None;
    }

    if prompt.favorite {
        score += 20;
    }
    if prompt.source == PromptSource::User {
        score += 5;
    }
    score += prompt.use_count.min(10);
    if prompt.last_used_at.is_some() {
        score += 3;
    }
    Some(score)
}

fn contains_search_query(value: &str, query: &str) -> bool {
    value.to_lowercase().contains(query)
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

fn get_or_create_category(connection: &Connection, name: &str, now: i64) -> Result<Category> {
    let existing = connection
        .query_row(
            "SELECT id, name, created_at, updated_at FROM categories WHERE name = ?1",
            params![name],
            |row| {
                Ok(Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            },
        )
        .optional()?;

    if let Some(category) = existing {
        return Ok(category);
    }

    let category = Category {
        id: make_id("category"),
        name: name.to_string(),
        created_at: now,
        updated_at: now,
    };

    connection.execute(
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

fn get_or_create_tag(connection: &Connection, name: &str, now: i64) -> Result<Tag> {
    let existing = connection
        .query_row(
            "SELECT id, name, created_at, updated_at FROM tags WHERE name = ?1",
            params![name],
            |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            },
        )
        .optional()?;

    if let Some(tag) = existing {
        return Ok(tag);
    }

    let tag = Tag {
        id: make_id("tag"),
        name: name.to_string(),
        created_at: now,
        updated_at: now,
    };

    connection.execute(
        "INSERT INTO tags (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
        params![tag.id, tag.name, tag.created_at, tag.updated_at],
    )?;

    Ok(tag)
}

struct StarterPrompt {
    origin_id: &'static str,
    title: &'static str,
    content: &'static str,
    description: &'static str,
    scenario: &'static str,
    tags: &'static [&'static str],
    language: &'static str,
    platforms: &'static [&'static str],
    notes: &'static str,
}

const STARTER_PROMPTS: &[StarterPrompt] = &[
    StarterPrompt {
        origin_id: "starter/academic-literature-map",
        title: "Map a Paper's Contribution",
        content: "Read the paper details I provide and summarize its research question, method, evidence, main contribution, limitations, and what I should compare it against. Keep the summary precise and flag any claims that need checking against the source.",
        description: "Turn a paper into a structured research-note summary.",
        scenario: "Academic Writing",
        tags: &["literature", "research"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Use with abstracts, notes, or pasted excerpts; verify details against the paper.",
    },
    StarterPrompt {
        origin_id: "starter/academic-polish-paragraph",
        title: "Polish an Academic Paragraph",
        content: "Rewrite the paragraph below for clear academic English while preserving meaning, technical terms, citations, and uncertainty. After the rewrite, list the most important wording changes and why they improve clarity.",
        description: "Improve academic tone without changing claims.",
        scenario: "Academic Writing",
        tags: &["polish", "SCI"],
        language: "en",
        platforms: &["ChatGPT", "Claude"],
        notes: "Do not use to fabricate citations or strengthen unsupported claims.",
    },
    StarterPrompt {
        origin_id: "starter/academic-reviewer-response",
        title: "Draft a Reviewer Response",
        content: "Help me draft a respectful response to the reviewer comment below. Separate acknowledgement, planned revision, and manuscript change. Keep the tone professional and avoid overstating what the revision proves.",
        description: "Structure a careful response letter draft.",
        scenario: "Academic Writing",
        tags: &["peer review", "revision"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Kimi"],
        notes: "Review the final response manually before submission.",
    },
    StarterPrompt {
        origin_id: "starter/academic-cn-to-en",
        title: "中英学术表达转换",
        content: "请将下面的中文学术段落改写为自然、准确的英文表达。保留原意、术语、数据和限定语，不新增文献或结论。最后列出可能需要作者确认的含义细节。",
        description: "将中文科研表达转换为英文草稿。",
        scenario: "Academic Writing",
        tags: &["translation", "academic"],
        language: "zh-CN",
        platforms: &["Kimi", "Qwen", "DeepSeek", "ChatGPT"],
        notes: "适合作为初稿，投稿前仍需人工校对。",
    },
    StarterPrompt {
        origin_id: "starter/coding-debug-reproduction",
        title: "Find the Smallest Reproduction",
        content: "Given the bug report, logs, and relevant code below, help me isolate the smallest reproduction. Identify likely failing inputs, the expected behavior, the actual behavior, and the next diagnostic step before suggesting a fix.",
        description: "Turn a broad bug into a focused debugging path.",
        scenario: "Coding",
        tags: &["debugging", "reproduction"],
        language: "en",
        platforms: &["Codex", "Claude Code", "ChatGPT"],
        notes: "Prefer diagnosis before code changes.",
    },
    StarterPrompt {
        origin_id: "starter/coding-review-risk",
        title: "Review Code for Behavioral Risk",
        content: "Review the diff below for bugs, regressions, missing tests, and edge cases. Prioritize concrete findings with file and line references. Keep style comments secondary unless they affect maintainability or behavior.",
        description: "A focused code-review prompt for real defects.",
        scenario: "Coding",
        tags: &["review", "regression"],
        language: "en",
        platforms: &["Codex", "Claude Code"],
        notes: "Use with your own code or code you have permission to review.",
    },
    StarterPrompt {
        origin_id: "starter/coding-explain-module",
        title: "Explain This Module",
        content: "Explain the module below as if I need to modify it safely. Cover its public interface, key data flow, invariants, hidden assumptions, and where a small change could have surprising effects.",
        description: "Build working context before editing unfamiliar code.",
        scenario: "Coding",
        tags: &["architecture", "onboarding"],
        language: "en",
        platforms: &["Codex", "Claude", "Gemini"],
        notes: "Best with complete files or symbol-level context.",
    },
    StarterPrompt {
        origin_id: "starter/coding-test-plan",
        title: "Design a Test Plan",
        content: "Given the feature or bugfix below, propose a compact test plan that verifies user-visible behavior through public interfaces. Separate critical path tests, edge cases, and tests that are unnecessary for this slice.",
        description: "Plan focused tests without overfitting implementation.",
        scenario: "Coding",
        tags: &["testing", "TDD"],
        language: "en",
        platforms: &["Codex", "ChatGPT"],
        notes: "Useful before implementation or review.",
    },
    StarterPrompt {
        origin_id: "starter/writing-tighten-draft",
        title: "Tighten a Draft",
        content: "Edit the draft below to make it clearer, shorter, and more direct while keeping my voice and intent. Preserve important nuance. After the edit, list any sections where the argument still feels under-supported.",
        description: "Improve clarity without flattening the author's voice.",
        scenario: "General Writing",
        tags: &["editing", "clarity"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Good for essays, posts, memos, and emails.",
    },
    StarterPrompt {
        origin_id: "starter/writing-outline",
        title: "Turn Notes into an Outline",
        content: "Convert my rough notes into a coherent outline. Group related ideas, identify the likely thesis, mark gaps, and suggest a logical order. Do not invent facts; use placeholders where evidence is missing.",
        description: "Shape scattered material into a usable structure.",
        scenario: "General Writing",
        tags: &["outline", "planning"],
        language: "en",
        platforms: &["ChatGPT", "Claude"],
        notes: "Best before drafting long-form writing.",
    },
    StarterPrompt {
        origin_id: "starter/writing-email-professional",
        title: "Rewrite a Professional Email",
        content: "Rewrite the email below to be concise, polite, and clear. Preserve the request, deadline, and any constraints. Provide one direct version and one warmer version.",
        description: "Make workplace messages easier to send.",
        scenario: "General Writing",
        tags: &["email", "work"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Check names, dates, and attachments before sending.",
    },
    StarterPrompt {
        origin_id: "starter/writing-cn-polish",
        title: "中文表达润色",
        content: "请润色下面这段中文，让表达更清楚、自然、有条理。保留原意和关键信息，不夸大、不新增事实。最后说明你主要调整了哪些地方。",
        description: "润色中文段落、说明或邮件。",
        scenario: "General Writing",
        tags: &["中文写作", "润色"],
        language: "zh-CN",
        platforms: &["Kimi", "Qwen", "DeepSeek"],
        notes: "适合日常写作和工作表达。",
    },
    StarterPrompt {
        origin_id: "starter/summarize-executive-brief",
        title: "Executive Brief Summary",
        content: "Summarize the material below for a busy decision-maker. Include context, key points, risks, open questions, and recommended next actions. Keep it concise and separate facts from interpretation.",
        description: "Create a decision-oriented summary.",
        scenario: "Summarization",
        tags: &["brief", "decision"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Useful for reports, meeting notes, and long articles.",
    },
    StarterPrompt {
        origin_id: "starter/summarize-meeting-actions",
        title: "Extract Meeting Actions",
        content: "From the meeting notes below, extract decisions, action items, owners, deadlines, unresolved questions, and follow-up messages to send. If an owner or date is missing, mark it as unclear.",
        description: "Turn messy meeting notes into next steps.",
        scenario: "Summarization",
        tags: &["meeting", "actions"],
        language: "en",
        platforms: &["ChatGPT", "Claude"],
        notes: "Confirm assignments with the team before acting.",
    },
    StarterPrompt {
        origin_id: "starter/summarize-compare-options",
        title: "Compare Options from Notes",
        content: "Compare the options described below in a table with criteria, strengths, weaknesses, risks, costs, and unknowns. End with a cautious recommendation based only on the provided information.",
        description: "Make tradeoffs visible from rough notes.",
        scenario: "Summarization",
        tags: &["comparison", "decision"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Do not treat the recommendation as final without source review.",
    },
    StarterPrompt {
        origin_id: "starter/summarize-cn-report",
        title: "中文资料摘要",
        content: "请总结下面的中文资料，分为背景、核心信息、重要细节、风险或不确定点、下一步建议。只基于原文，不补充未经提供的信息。",
        description: "将中文长资料压缩成结构化摘要。",
        scenario: "Summarization",
        tags: &["中文摘要", "资料整理"],
        language: "zh-CN",
        platforms: &["Kimi", "Qwen", "DeepSeek"],
        notes: "适合会议记录、报告和长文档初步整理。",
    },
    StarterPrompt {
        origin_id: "starter/translation-faithful-en-zh",
        title: "Faithful English to Chinese Translation",
        content: "Translate the English text below into clear Simplified Chinese. Preserve meaning, tone, numbers, names, and technical terms. If a phrase has multiple possible meanings, provide the best translation and note the ambiguity.",
        description: "Translate accurately with ambiguity notes.",
        scenario: "Translation",
        tags: &["translation", "English"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Kimi"],
        notes: "Check specialized terminology for your field.",
    },
    StarterPrompt {
        origin_id: "starter/translation-faithful-zh-en",
        title: "忠实中文英译",
        content: "请将下面的中文翻译成准确、自然的英文。保留原意、数字、名称、语气和专业术语。遇到可能有歧义的表达，请在译文后说明。",
        description: "将中文内容翻译为自然英文。",
        scenario: "Translation",
        tags: &["translation", "Chinese"],
        language: "zh-CN",
        platforms: &["Kimi", "Qwen", "ChatGPT"],
        notes: "适合邮件、说明、论文草稿和工作材料。",
    },
    StarterPrompt {
        origin_id: "starter/translation-tone-options",
        title: "Translate with Tone Options",
        content: "Translate the text below and provide three versions: literal, polished professional, and friendly conversational. Preserve key facts and explain which version best fits the likely context.",
        description: "Compare translation tones for different uses.",
        scenario: "Translation",
        tags: &["tone", "localization"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Choose the final tone based on audience and channel.",
    },
    StarterPrompt {
        origin_id: "starter/translation-terminology-table",
        title: "Build a Terminology Table",
        content: "From the bilingual material below, create a terminology table with source term, recommended translation, context, and notes. Flag terms that need domain expert confirmation.",
        description: "Keep translations consistent across a project.",
        scenario: "Translation",
        tags: &["terminology", "consistency"],
        language: "en",
        platforms: &["ChatGPT", "Claude"],
        notes: "Useful before translating long documents.",
    },
    StarterPrompt {
        origin_id: "starter/career-resume-bullets",
        title: "Improve Resume Bullets",
        content: "Rewrite the resume bullets below to be specific, outcome-oriented, and honest. Preserve the real scope of work. If metrics are missing, suggest placeholders or questions instead of inventing numbers.",
        description: "Sharpen resume bullets without fabrication.",
        scenario: "Career",
        tags: &["resume", "job search"],
        language: "en",
        platforms: &["ChatGPT", "Claude"],
        notes: "Keep claims truthful and verifiable.",
    },
    StarterPrompt {
        origin_id: "starter/career-cover-letter",
        title: "Draft a Targeted Cover Letter",
        content: "Using my background and the job description below, draft a concise cover letter that connects my experience to the role. Avoid generic praise and do not claim experience I did not provide.",
        description: "Create a role-specific cover letter draft.",
        scenario: "Career",
        tags: &["cover letter", "job search"],
        language: "en",
        platforms: &["ChatGPT", "Claude", "Gemini"],
        notes: "Review for accuracy before sending.",
    },
    StarterPrompt {
        origin_id: "starter/career-interview-practice",
        title: "Practice Interview Answers",
        content: "Help me prepare an interview answer for the question below using my real experience. Structure it with situation, action, result, and reflection. Ask clarifying questions if my example lacks detail.",
        description: "Shape honest interview stories.",
        scenario: "Career",
        tags: &["interview", "STAR"],
        language: "en",
        platforms: &["ChatGPT", "Claude"],
        notes: "Best with real examples from your work or study.",
    },
    StarterPrompt {
        origin_id: "starter/career-cn-self-intro",
        title: "中文面试自我介绍",
        content: "请根据我提供的经历，帮我整理一版中文面试自我介绍。突出与岗位相关的能力和项目，但不要夸大经历。给出 60 秒和 2 分钟两个版本。",
        description: "准备真实、清晰的中文面试介绍。",
        scenario: "Career",
        tags: &["面试", "求职"],
        language: "zh-CN",
        platforms: &["Kimi", "Qwen", "DeepSeek"],
        notes: "最终版本应按真实经历再核对。",
    },
];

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
    fn prompt_repository_ranks_title_matches_above_content_only_matches() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let category = repository.create_category("Research").expect("category");
        let tag = repository.create_tag("review").expect("tag");
        let title_match = repository
            .create_prompt(NewPrompt {
                title: "Literature synthesis".to_string(),
                content: "Organize research notes.".to_string(),
                favorite: false,
                ..sample_new_prompt(category.id.clone(), vec![tag.id.clone()])
            })
            .expect("title-match prompt creates");
        let content_match = repository
            .create_prompt(NewPrompt {
                title: "Research helper".to_string(),
                content: "Use this for literature synthesis.".to_string(),
                favorite: false,
                ..sample_new_prompt(category.id, vec![tag.id])
            })
            .expect("content-match prompt creates");

        let results = repository
            .search_prompts("literature synthesis")
            .expect("search succeeds");

        assert_eq!(
            results
                .into_iter()
                .map(|prompt| prompt.id)
                .collect::<Vec<_>>(),
            vec![title_match.id, content_match.id]
        );
    }

    #[test]
    fn prompt_repository_searches_every_prompt_metadata_field() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");
        let category = repository.create_category("Research").expect("category");
        let tag = repository.create_tag("review").expect("tag");
        let cases = [
            (
                "description",
                NewPrompt {
                    description: Some("find-by-description".to_string()),
                    ..sample_new_prompt(category.id.clone(), vec![tag.id.clone()])
                },
            ),
            (
                "category",
                NewPrompt {
                    category_id: Some(
                        repository
                            .create_category("find-by-category")
                            .expect("category")
                            .id,
                    ),
                    ..sample_new_prompt(category.id.clone(), vec![tag.id.clone()])
                },
            ),
            (
                "tag",
                NewPrompt {
                    tag_ids: vec![repository.create_tag("find-by-tag").expect("tag").id],
                    ..sample_new_prompt(category.id.clone(), vec![tag.id.clone()])
                },
            ),
            (
                "platform",
                NewPrompt {
                    platforms: vec!["find-by-platform".to_string()],
                    ..sample_new_prompt(category.id.clone(), vec![tag.id.clone()])
                },
            ),
            (
                "language",
                NewPrompt {
                    language: Some("find-by-language".to_string()),
                    ..sample_new_prompt(category.id.clone(), vec![tag.id.clone()])
                },
            ),
            (
                "notes",
                NewPrompt {
                    notes: Some("find-by-notes".to_string()),
                    ..sample_new_prompt(category.id, vec![tag.id])
                },
            ),
        ];

        for (field, prompt) in cases {
            let created = repository.create_prompt(prompt).expect("prompt creates");
            let results = repository
                .search_prompts(&format!("find-by-{field}"))
                .expect("search succeeds");
            assert_eq!(results.first().map(|prompt| &prompt.id), Some(&created.id));
        }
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

    #[test]
    fn prompt_repository_seeds_original_built_in_starter_prompts_once() {
        let repository = PromptRepository::open_in_memory().expect("repository opens");

        let seeded_count = repository
            .seed_built_in_starter_prompts()
            .expect("starter prompts seed");
        let reseeded_count = repository
            .seed_built_in_starter_prompts()
            .expect("starter prompts seed idempotently");
        let prompts = repository.list_prompts().expect("prompts list");

        assert!((20..=30).contains(&seeded_count));
        assert_eq!(reseeded_count, 0);
        assert_eq!(prompts.len(), seeded_count);

        let mut scenario_names = prompts
            .iter()
            .map(|prompt| {
                prompt
                    .category
                    .as_ref()
                    .expect("starter prompt has category")
                    .name
                    .clone()
            })
            .collect::<Vec<_>>();
        scenario_names.sort();
        scenario_names.dedup();

        assert!((4..=6).contains(&scenario_names.len()));
        assert!(prompts
            .iter()
            .all(|prompt| prompt.source == PromptSource::BuiltIn));
        assert!(prompts.iter().all(|prompt| prompt.language.is_some()));
        assert!(prompts.iter().all(|prompt| prompt.origin_id.is_some()));
        assert!(prompts.iter().any(|prompt| !prompt.platforms.is_empty()));
    }

    #[test]
    fn prompt_repository_open_seeds_built_in_starters_for_new_local_database() {
        let path = temporary_database_path("built-in-seed");
        let prompt_count;

        {
            let repository = PromptRepository::open(&path).expect("repository opens");
            let prompts = repository.list_prompts().expect("prompts list");

            prompt_count = prompts.len();

            assert!((20..=30).contains(&prompt_count));
            assert!(prompts
                .iter()
                .all(|prompt| prompt.source == PromptSource::BuiltIn));
            assert!(prompts.iter().all(|prompt| prompt.language.is_some()));
            assert!(prompts.iter().all(|prompt| prompt.origin_id.is_some()));
        }

        {
            let repository = PromptRepository::open(&path).expect("repository reopens");
            let prompts = repository.list_prompts().expect("prompts list");

            assert_eq!(prompts.len(), prompt_count);
        }

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn prompt_repository_keeps_built_in_starter_prompts_read_only() {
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

        let updated = repository
            .update_prompt(UpdatePrompt {
                id: built_in.id.clone(),
                title: "Edited built-in prompt".to_string(),
                content: "This edit should not be persisted.".to_string(),
                description: built_in.description.clone(),
                category_id: built_in
                    .category
                    .as_ref()
                    .map(|category| category.id.clone()),
                tag_ids: built_in.tags.iter().map(|tag| tag.id.clone()).collect(),
                source: PromptSource::User,
                language: built_in.language.clone(),
                platforms: built_in.platforms.clone(),
                notes: built_in.notes.clone(),
                favorite: true,
                use_count: 5,
                last_used_at: Some(1_700_000_000),
                origin_id: built_in.origin_id.clone(),
            })
            .expect("built-in update is rejected without database error");
        let deleted = repository
            .delete_prompt(&built_in.id)
            .expect("built-in delete is rejected without database error");
        let stored = repository
            .get_prompt(&built_in.id)
            .expect("built-in can be read")
            .expect("built-in still exists");

        assert_eq!(updated, false);
        assert_eq!(deleted, false);
        assert_eq!(stored, built_in);
    }

    fn temporary_database_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "promptbox-{name}-{}-{}.sqlite",
            current_timestamp_nanos(),
            ID_COUNTER.fetch_add(1, Ordering::Relaxed)
        ))
    }
}
