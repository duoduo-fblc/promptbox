import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import "./App.css";
import { ImportExportPanel } from "./features/import-export/ImportExportPanel";
import { LibraryWindow } from "./features/prompt-library/LibraryWindow";
import { QuickPanel } from "./features/quick-panel/QuickPanel";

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
  const [quickPanelOpen, setQuickPanelOpen] = useState(true);
  const [copiedFeedback, setCopiedFeedback] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    void listen("quick-panel:open", () => {
      setActiveWorkspace("quick-panel");
      setQuickPanelOpen(true);
      setCopiedFeedback(false);
    }).then((stopListening) => {
      unlisten = stopListening;
    });

    return () => unlisten?.();
  }, []);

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
            onClick={() => {
              setActiveWorkspace(workspace.id);
              if (workspace.id === "quick-panel") setQuickPanelOpen(true);
            }}
            type="button"
          >
            {workspace.label}
          </button>
        ))}
      </nav>

      {activeWorkspace === "quick-panel" && quickPanelOpen ? (
        <QuickPanel
          onCopied={() => {
            setQuickPanelOpen(false);
            setCopiedFeedback(true);
          }}
        />
      ) : null}
      {activeWorkspace === "library-window" ? <LibraryWindow /> : null}
      {activeWorkspace === "settings" ? <ImportExportPanel /> : null}
      {copiedFeedback ? <p aria-live="polite">Copied</p> : null}
    </main>
  );
}
