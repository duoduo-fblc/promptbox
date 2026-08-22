import { KeyboardEvent, useEffect, useRef, useState } from "react";
import {
  copyPromptToClipboard,
  BuiltInPrompt,
  listBuiltInPrompts,
  listMyPrompts,
  MyPrompt,
  recordPromptUse,
  searchPromptLibrary
} from "../prompt-library/promptLibraryClient";

type PromptSection = {
  heading: string;
  prompts: MyPrompt[];
};

export function QuickPanel({ onCopied }: { onCopied: () => void }) {
  const searchInput = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [myPrompts, setMyPrompts] = useState<MyPrompt[]>([]);
  const [builtInPrompts, setBuiltInPrompts] = useState<BuiltInPrompt[]>([]);
  const [searchResults, setSearchResults] = useState<MyPrompt[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [status, setStatus] = useState("");

  async function loadAllPrompts() {
    const [loadedMyPrompts, loadedBuiltInPrompts] = await Promise.all([
      listMyPrompts(),
      listBuiltInPrompts()
    ]);
    setMyPrompts(loadedMyPrompts);
    setBuiltInPrompts(loadedBuiltInPrompts);
  }

  useEffect(() => {
    searchInput.current?.focus();
    void loadAllPrompts().catch(() => setStatus("Could not load prompts"));
  }, []);

  async function changeQuery(value: string) {
    setQuery(value);
    setSelectedIndex(0);
    try {
      if (value.trim()) {
        setSearchResults(await searchPromptLibrary(value));
      } else {
        await loadAllPrompts();
      }
    } catch {
      setStatus("Could not search prompts");
    }
  }

  async function copySelectedPrompt() {
    const selected = displayedPrompts[selectedIndex];
    if (!selected) return;
    try {
      await copyPromptToClipboard(selected.content);
      await recordPromptUse(selected.id);
      onCopied();
    } catch {
      setStatus("Could not copy prompt");
    }
  }

  function handleKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelectedIndex((index) => Math.min(index + 1, displayedPrompts.length - 1));
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelectedIndex((index) => Math.max(index - 1, 0));
    }
    if (event.key === "Enter") {
      event.preventDefault();
      void copySelectedPrompt();
    }
  }

  const isSearching = query.trim().length > 0;
  const favorites = myPrompts.filter((prompt) => prompt.favorite);
  const favoriteIds = new Set(favorites.map((prompt) => prompt.id));
  const recentlyUsed = myPrompts
    .filter((prompt) => prompt.lastUsedAt && !favoriteIds.has(prompt.id))
    .sort((left, right) => (right.lastUsedAt ?? 0) - (left.lastUsedAt ?? 0));
  const sections: PromptSection[] = isSearching
    ? [{ heading: "Prompt results", prompts: searchResults }]
    : [
        { heading: "Favorites", prompts: favorites },
        { heading: "Recently Used", prompts: recentlyUsed },
        { heading: "Starter Prompts", prompts: builtInPrompts }
      ].filter(
        (section) =>
          section.heading === "Starter Prompts" || section.prompts.length > 0
      );
  const displayedPrompts = sections.flatMap((section) => section.prompts);
  const selected = displayedPrompts[selectedIndex];
  return (
    <section aria-label="Quick Panel" className="workspace-panel" role="region">
      <label>
        Search prompts
        <input
          ref={searchInput}
          value={query}
          onChange={(event) => void changeQuery(event.target.value)}
          onKeyDown={handleKeyDown}
        />
      </label>
      <div className="quick-panel-results">
        <div aria-label="Prompt results" role="listbox">
          {sections.map((section) => (
            <section aria-label={section.heading} key={section.heading}>
              {!isSearching ? <h2>{section.heading}</h2> : null}
              <ul>
                {section.prompts.map((prompt) => {
                  const index = displayedPrompts.indexOf(prompt);
                  return (
                    <li
                      aria-selected={index === selectedIndex}
                      key={prompt.id}
                      role="option"
                    >
                      {prompt.title}
                    </li>
                  );
                })}
              </ul>
            </section>
          ))}
        </div>
        {selected ? (
          <aside aria-label="Prompt preview">
            <h2>{selected.title}</h2>
            <pre>{selected.content}</pre>
          </aside>
        ) : null}
      </div>
      <p aria-live="polite">{status}</p>
    </section>
  );
}
