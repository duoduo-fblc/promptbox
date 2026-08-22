import { ChangeEvent, useState } from "react";
import {
  exportPromptLibrary,
  importPromptLibrary,
  PromptLibraryExport
} from "../prompt-library/promptLibraryClient";

function downloadPromptLibrary(promptLibrary: PromptLibraryExport) {
  const blob = new Blob([JSON.stringify(promptLibrary, null, 2)], {
    type: "application/json"
  });

  if (typeof URL.createObjectURL !== "function") return;

  const downloadUrl = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = downloadUrl;
  link.download = "promptbox-library.json";
  link.click();
  URL.revokeObjectURL(downloadUrl);
}

export function ImportExportPanel() {
  const [status, setStatus] = useState("Ready");

  async function handleExport() {
    try {
      downloadPromptLibrary(await exportPromptLibrary());
      setStatus("Prompt library exported.");
    } catch {
      setStatus("Unable to export prompt library.");
    }
  }

  async function handleImport(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (!file) return;

    try {
      const promptLibrary = JSON.parse(await file.text()) as PromptLibraryExport;
      const imported = await importPromptLibrary(promptLibrary);
      setStatus(`${imported.length} prompt${imported.length === 1 ? "" : "s"} imported.`);
    } catch {
      setStatus("Unable to import prompt library. Choose a supported PromptBox JSON file.");
    } finally {
      event.target.value = "";
    }
  }

  return (
    <section aria-label="Settings" className="workspace-panel" role="region">
      <p className="workspace-label">Settings</p>
      <h2>Data</h2>
      <p>Back up or restore your local My Prompts. Built-In Prompts stay intact.</p>
      <button onClick={() => void handleExport()} type="button">
        Export prompt library
      </button>
      <label>
        Import prompt library
        <input accept="application/json" onChange={(event) => void handleImport(event)} type="file" />
      </label>
      <p aria-live="polite">{status}</p>
    </section>
  );
}
