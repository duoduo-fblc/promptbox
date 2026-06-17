import { useState } from "react";
import "./App.css";
import { LibraryWindow } from "./features/prompt-library/LibraryWindow";

type Workspace = "quick-panel" | "library-window" | "settings";

const workspaces: Array<{
  id: Workspace;
  label: string;
  summary: string;
}> = [
  {
    id: "quick-panel",
    label: "Quick Panel",
    summary: "Search, preview, and copy prompts from one keyboard-first launcher."
  },
  {
    id: "library-window",
    label: "Library Window",
    summary: "Create, edit, organize, import, and export your local prompt library."
  },
  {
    id: "settings",
    label: "Settings",
    summary: "Configure shortcut, startup, language, theme, data, and app details."
  }
];

export function App() {
  const [activeWorkspace, setActiveWorkspace] =
    useState<Workspace>("quick-panel");
  const active = workspaces.find((workspace) => workspace.id === activeWorkspace);

  return (
    <main className="app-shell">
      <header className="app-header">
        <div>
          <p className="app-kicker">Local-first prompt launcher</p>
          <h1>PromptBox</h1>
        </div>
        <kbd>Alt+Q</kbd>
      </header>

      <nav className="workspace-tabs" aria-label="PromptBox workspaces">
        {workspaces.map((workspace) => (
          <button
            aria-pressed={workspace.id === activeWorkspace}
            className="workspace-tab"
            key={workspace.id}
            onClick={() => setActiveWorkspace(workspace.id)}
            type="button"
          >
            {workspace.label}
          </button>
        ))}
      </nav>

      {activeWorkspace === "library-window" ? <LibraryWindow /> : null}

      {active && activeWorkspace !== "library-window" ? (
        <section
          aria-label={active.label}
          className="workspace-panel"
          role="region"
        >
          <p className="workspace-label">{active.label}</p>
          <h2>{active.summary}</h2>
          <p>
            This v0.1.0 shell is ready for future vertical slices to connect
            local data, search, clipboard copy, and desktop behavior.
          </p>
        </section>
      ) : null}
    </main>
  );
}
