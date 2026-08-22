import { FormEvent, useEffect, useMemo, useState } from "react";
import {
  createMyPrompt,
  duplicateBuiltInPrompt,
  listBuiltInPrompts,
  listMyPrompts,
  searchPromptLibrary,
  BuiltInPrompt,
  MyPrompt,
  MyPromptInput,
  updateMyPrompt
} from "./promptLibraryClient";

type PromptFormState = {
  title: string;
  content: string;
  description: string;
  category: string;
  tags: string;
  language: string;
  platforms: string;
  notes: string;
};

const emptyForm: PromptFormState = {
  title: "",
  content: "",
  description: "",
  category: "",
  tags: "",
  language: "en",
  platforms: "",
  notes: ""
};

function toPromptInput(form: PromptFormState): MyPromptInput {
  return {
    title: form.title.trim(),
    content: form.content.trim(),
    description: form.description.trim(),
    category: form.category.trim(),
    tags: splitCommaList(form.tags),
    language: form.language,
    platforms: splitCommaList(form.platforms),
    notes: form.notes.trim()
  };
}

function toFormState(prompt: MyPrompt): PromptFormState {
  return {
    title: prompt.title,
    content: prompt.content,
    description: prompt.description,
    category: prompt.category,
    tags: prompt.tags.join(", "),
    language: prompt.language,
    platforms: prompt.platforms.join(", "),
    notes: prompt.notes
  };
}

function splitCommaList(value: string): string[] {
  return value
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

export function LibraryWindow() {
  const [form, setForm] = useState<PromptFormState>(emptyForm);
  const [builtInPrompts, setBuiltInPrompts] = useState<BuiltInPrompt[]>([]);
  const [prompts, setPrompts] = useState<MyPrompt[]>([]);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<MyPrompt[]>([]);
  const [editingPromptId, setEditingPromptId] = useState<string | null>(null);
  const [status, setStatus] = useState("Ready");

  useEffect(() => {
    let active = true;

    Promise.all([listMyPrompts(), listBuiltInPrompts()])
      .then(([loadedPrompts, loadedBuiltInPrompts]) => {
        if (active) {
          setPrompts(loadedPrompts);
          setBuiltInPrompts(loadedBuiltInPrompts);
          setStatus("Ready");
        }
      })
      .catch(() => {
        if (active) {
          setStatus("Could not load prompts");
        }
      });

    return () => {
      active = false;
    };
  }, []);

  const editingPrompt = useMemo(
    () => prompts.find((prompt) => prompt.id === editingPromptId) ?? null,
    [editingPromptId, prompts]
  );

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const input = toPromptInput(form);

    if (editingPrompt) {
      const updatedPrompt = await updateMyPrompt(editingPrompt.id, input);
      setPrompts((currentPrompts) =>
        currentPrompts.map((prompt) =>
          prompt.id === updatedPrompt.id ? updatedPrompt : prompt
        )
      );
      setEditingPromptId(null);
      setForm(emptyForm);
      setStatus("Prompt updated");
      return;
    }

    const createdPrompt = await createMyPrompt(input);
    setPrompts((currentPrompts) => [...currentPrompts, createdPrompt]);
    setForm(emptyForm);
    setStatus("Prompt saved");
  }

  function updateField(field: keyof PromptFormState, value: string) {
    setForm((currentForm) => ({
      ...currentForm,
      [field]: value
    }));
  }

  async function handleDuplicateBuiltInPrompt(prompt: BuiltInPrompt) {
    const duplicated = await duplicateBuiltInPrompt(prompt.id);

    if (!duplicated) {
      setStatus("Built-In Prompt was not duplicated / 内置提示词未复制");
      return;
    }

    setPrompts((currentPrompts) => [...currentPrompts, duplicated]);
    setStatus("Built-In Prompt duplicated / 内置提示词已复制");
  }

  async function handleSearch(query: string) {
    setSearchQuery(query);
    setSearchResults(query.trim() ? await searchPromptLibrary(query) : []);
  }

  return (
    <section aria-label="Library Window" className="workspace-panel" role="region">
      <div className="library-layout">
        <form className="prompt-form" onSubmit={handleSubmit}>
          <div>
            <p className="workspace-label">Library Window</p>
            <h2>{editingPrompt ? "Edit My Prompt" : "Create My Prompt"}</h2>
          </div>

          <label>
            Title
            <input
              required
              value={form.title}
              onChange={(event) => updateField("title", event.target.value)}
            />
          </label>

          <label>
            Content
            <textarea
              required
              rows={8}
              value={form.content}
              onChange={(event) => updateField("content", event.target.value)}
            />
          </label>

          <label>
            Description
            <input
              value={form.description}
              onChange={(event) => updateField("description", event.target.value)}
            />
          </label>

          <div className="form-grid">
            <label>
              Category
              <input
                value={form.category}
                onChange={(event) => updateField("category", event.target.value)}
              />
            </label>

            <label>
              Language
              <select
                value={form.language}
                onChange={(event) => updateField("language", event.target.value)}
              >
                <option value="en">English</option>
                <option value="zh-CN">Simplified Chinese</option>
              </select>
            </label>
          </div>

          <label>
            Tags
            <input
              value={form.tags}
              onChange={(event) => updateField("tags", event.target.value)}
            />
          </label>

          <label>
            Platforms
            <input
              value={form.platforms}
              onChange={(event) => updateField("platforms", event.target.value)}
            />
          </label>

          <label>
            Notes
            <textarea
              rows={4}
              value={form.notes}
              onChange={(event) => updateField("notes", event.target.value)}
            />
          </label>

          <div className="form-actions">
            <button className="primary-button" type="submit">
              {editingPrompt ? "Update prompt" : "Save prompt"}
            </button>
            {editingPrompt ? (
              <button
                className="secondary-button"
                onClick={() => {
                  setEditingPromptId(null);
                  setForm(emptyForm);
                }}
                type="button"
              >
                Cancel
              </button>
            ) : null}
          </div>
        </form>

        <aside className="prompt-list" aria-label="My Prompts">
          <div>
            <p className="workspace-label">My Prompts</p>
            <p aria-live="polite">{status}</p>
          </div>

          <label>
            Search Prompt Library
            <input
              value={searchQuery}
              onChange={(event) => void handleSearch(event.target.value)}
            />
          </label>

          {searchQuery.trim() ? (
            <ul aria-label="Search results">
              {searchResults.map((prompt) => (
                <li key={prompt.id}>
                  <strong>{prompt.title}</strong>
                  <p>{prompt.description || prompt.category}</p>
                </li>
              ))}
            </ul>
          ) : null}

          {prompts.length === 0 ? (
            <p className="empty-state">No prompts yet.</p>
          ) : (
            <ul>
              {prompts.map((prompt) => (
                <li key={prompt.id}>
                  <div>
                    <strong>{prompt.title}</strong>
                    <p>{prompt.description || prompt.category}</p>
                  </div>
                  <button
                    className="secondary-button"
                    onClick={() => {
                      setEditingPromptId(prompt.id);
                      setForm(toFormState(prompt));
                    }}
                    type="button"
                  >
                    Edit {prompt.title}
                  </button>
                </li>
              ))}
            </ul>
          )}

          <div aria-label="Built-In Prompts" className="built-in-prompt-list">
            <p className="workspace-label">Built-In Prompts</p>
            {builtInPrompts.length === 0 ? (
              <p className="empty-state">No built-in prompts yet.</p>
            ) : (
              <ul>
                {builtInPrompts.map((prompt) => (
                  <li key={prompt.id}>
                    <div>
                      <strong>{prompt.title}</strong>
                      <p>{prompt.description || prompt.category}</p>
                    </div>
                    <button
                      className="secondary-button"
                      onClick={() => void handleDuplicateBuiltInPrompt(prompt)}
                      type="button"
                    >
                      Duplicate {prompt.title}
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </aside>
      </div>
    </section>
  );
}
