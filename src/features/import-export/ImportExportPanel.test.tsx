import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ImportExportPanel } from "./ImportExportPanel";
import {
  exportPromptLibrary,
  importPromptLibrary
} from "../prompt-library/promptLibraryClient";

vi.mock("../prompt-library/promptLibraryClient", () => ({
  exportPromptLibrary: vi.fn(),
  importPromptLibrary: vi.fn()
}));

describe("ImportExportPanel", () => {
  beforeEach(() => {
    vi.mocked(exportPromptLibrary).mockReset();
    vi.mocked(importPromptLibrary).mockReset();
  });

  it("imports a supported PromptBox JSON file", async () => {
    const promptLibrary = { version: 1, prompts: [] };
    vi.mocked(importPromptLibrary).mockResolvedValue([]);
    render(<ImportExportPanel />);

    fireEvent.change(screen.getByLabelText("Import prompt library"), {
      target: {
        files: [
          {
            text: async () => JSON.stringify(promptLibrary)
          }
        ]
      }
    });

    expect(await screen.findByText("0 prompts imported.")).toBeInTheDocument();
    expect(importPromptLibrary).toHaveBeenCalledWith(promptLibrary);
  });

  it("explains when a selected file is not supported", async () => {
    render(<ImportExportPanel />);

    fireEvent.change(screen.getByLabelText("Import prompt library"), {
      target: {
        files: [
          {
            text: async () => "not JSON"
          }
        ]
      }
    });

    expect(
      await screen.findByText(
        "Unable to import prompt library. Choose a supported PromptBox JSON file."
      )
    ).toBeInTheDocument();
  });
});
