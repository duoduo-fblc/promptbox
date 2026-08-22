import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { listen } from "@tauri-apps/api/event";
import { App } from "./App";
import {
  createMyPrompt,
  duplicateBuiltInPrompt,
  exportPromptLibrary,
  listBuiltInPrompts,
  listMyPrompts,
  recordPromptUse,
  searchPromptLibrary,
  updateMyPrompt
} from "./features/prompt-library/promptLibraryClient";

vi.mock("./features/prompt-library/promptLibraryClient", () => ({
  createMyPrompt: vi.fn(),
  copyPromptToClipboard: vi.fn(),
  duplicateBuiltInPrompt: vi.fn(),
  exportPromptLibrary: vi.fn(),
  listBuiltInPrompts: vi.fn(),
  listMyPrompts: vi.fn(),
  recordPromptUse: vi.fn(),
  searchPromptLibrary: vi.fn(),
  updateMyPrompt: vi.fn()
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn()
}));

describe("PromptBox app shell", () => {
  beforeEach(() => {
    vi.mocked(createMyPrompt).mockReset();
    vi.mocked(duplicateBuiltInPrompt).mockReset();
    vi.mocked(exportPromptLibrary).mockReset();
    vi.mocked(listBuiltInPrompts).mockReset();
    vi.mocked(listMyPrompts).mockReset();
    vi.mocked(recordPromptUse).mockReset();
    vi.mocked(searchPromptLibrary).mockReset();
    vi.mocked(updateMyPrompt).mockReset();
    vi.mocked(listen).mockReset();
    vi.mocked(listen).mockResolvedValue(vi.fn());
    vi.mocked(listBuiltInPrompts).mockResolvedValue([]);
    vi.mocked(listMyPrompts).mockResolvedValue([]);
    vi.mocked(recordPromptUse).mockResolvedValue(null);
    vi.mocked(exportPromptLibrary).mockResolvedValue({ version: 1, prompts: [] });
  });

  it("lets users move between the Quick Panel, Library Window, and Settings without account or sync UI", async () => {
    const user = userEvent.setup();
    vi.mocked(listMyPrompts).mockResolvedValue([]);

    render(<App />);

    expect(
      screen.getByRole("heading", { name: /PromptBox/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole("region", { name: /Quick Panel/i })
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Library Window/i }));
    expect(
      screen.getByRole("region", { name: /Library Window/i })
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Settings/i }));
    expect(
      screen.getByRole("region", { name: /Settings/i })
    ).toBeInTheDocument();

    expect(screen.queryByText(/account/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/sync/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/billing/i)).not.toBeInTheDocument();
  });

  it("lets users create and edit a My Prompt from the Library Window", async () => {
    const user = userEvent.setup();
    vi.mocked(listMyPrompts).mockResolvedValue([]);
    vi.mocked(createMyPrompt).mockResolvedValue({
      id: "prompt-1",
      title: "Literature synthesis helper",
      content: "Summarize these papers as themes, tensions, and gaps.",
      description: "Organize literature notes",
      category: "Academic Writing",
      tags: ["literature", "synthesis"],
      language: "en",
      platforms: ["ChatGPT", "Claude"],
      notes: "Preserve source uncertainty."
    });
    vi.mocked(updateMyPrompt).mockResolvedValue({
      id: "prompt-1",
      title: "Edited literature synthesis helper",
      content: "Compare these papers by themes, methods, tensions, and gaps.",
      description: "Organize literature notes",
      category: "Academic Writing",
      tags: ["literature", "synthesis"],
      language: "en",
      platforms: ["ChatGPT", "Claude"],
      notes: "Preserve source uncertainty and verify claims."
    });

    render(<App />);

    await user.click(screen.getByRole("button", { name: /Library Window/i }));
    fireEvent.change(screen.getByLabelText(/Title/i), {
      target: { value: "Literature synthesis helper" }
    });
    fireEvent.change(screen.getByLabelText(/Content/i), {
      target: { value: "Summarize these papers as themes, tensions, and gaps." }
    });
    fireEvent.change(screen.getByLabelText(/Description/i), {
      target: { value: "Organize literature notes" }
    });
    fireEvent.change(screen.getByLabelText(/Category/i), {
      target: { value: "Academic Writing" }
    });
    fireEvent.change(screen.getByLabelText(/Tags/i), {
      target: { value: "literature, synthesis" }
    });
    await user.selectOptions(screen.getByLabelText(/Language/i), "en");
    fireEvent.change(screen.getByLabelText(/Platforms/i), {
      target: { value: "ChatGPT, Claude" }
    });
    fireEvent.change(screen.getByLabelText(/Notes/i), {
      target: { value: "Preserve source uncertainty." }
    });
    await user.click(screen.getByRole("button", { name: /Save prompt/i }));

    expect(createMyPrompt).toHaveBeenCalledWith({
      title: "Literature synthesis helper",
      content: "Summarize these papers as themes, tensions, and gaps.",
      description: "Organize literature notes",
      category: "Academic Writing",
      tags: ["literature", "synthesis"],
      language: "en",
      platforms: ["ChatGPT", "Claude"],
      notes: "Preserve source uncertainty."
    });
    expect(
      await screen.findByRole("button", { name: /Edit Literature synthesis helper/i })
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Edit Literature synthesis helper/i }));
    fireEvent.change(screen.getByLabelText(/Title/i), {
      target: { value: "Edited literature synthesis helper" }
    });
    fireEvent.change(screen.getByLabelText(/Content/i), {
      target: {
        value: "Compare these papers by themes, methods, tensions, and gaps."
      }
    });
    fireEvent.change(screen.getByLabelText(/Notes/i), {
      target: { value: "Preserve source uncertainty and verify claims." }
    });
    await user.click(screen.getByRole("button", { name: /Update prompt/i }));

    expect(updateMyPrompt).toHaveBeenCalledWith("prompt-1", {
      title: "Edited literature synthesis helper",
      content: "Compare these papers by themes, methods, tensions, and gaps.",
      description: "Organize literature notes",
      category: "Academic Writing",
      tags: ["literature", "synthesis"],
      language: "en",
      platforms: ["ChatGPT", "Claude"],
      notes: "Preserve source uncertainty and verify claims."
    });
    expect(
      await screen.findByText("Edited literature synthesis helper")
    ).toBeInTheDocument();
  });

  it("keeps Built-In Prompts read-only and duplicates one into an editable My Prompt", async () => {
    const user = userEvent.setup();
    vi.mocked(listMyPrompts).mockResolvedValue([]);
    vi.mocked(listBuiltInPrompts).mockResolvedValue([
      {
        id: "built-in-1",
        originId: "built-in-1",
        title: "Literature synthesis helper",
        content: "Summarize these papers.",
        description: "Organize literature notes",
        category: "Academic Writing",
        tags: ["literature"],
        language: "en",
        platforms: ["ChatGPT"],
        notes: "Preserve uncertainty."
      }
    ]);
    vi.mocked(duplicateBuiltInPrompt).mockResolvedValue({
      id: "my-prompt-1",
      title: "Literature synthesis helper",
      content: "Summarize these papers.",
      description: "Organize literature notes",
      category: "Academic Writing",
      tags: ["literature"],
      language: "en",
      platforms: ["ChatGPT"],
      notes: "Preserve uncertainty."
    });

    render(<App />);

    await user.click(screen.getByRole("button", { name: /Library Window/i }));
    expect(await screen.findByText("Literature synthesis helper")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Edit Literature synthesis helper/i })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Delete Literature synthesis helper/i })).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Duplicate Literature synthesis helper/i }));

    expect(duplicateBuiltInPrompt).toHaveBeenCalledWith("built-in-1");
    expect(await screen.findByRole("button", { name: /Edit Literature synthesis helper/i })).toBeInTheDocument();
  });

  it("searches the combined Prompt Library from the Library Window", async () => {
    const user = userEvent.setup();
    vi.mocked(listMyPrompts).mockResolvedValue([]);
    vi.mocked(searchPromptLibrary).mockResolvedValue([
      { id: "built-in-1", title: "Literature review", content: "", description: "", category: "Research", tags: [], language: "en", platforms: [], notes: "" }
    ]);
    render(<App />);
    await user.click(screen.getByRole("button", { name: /Library Window/i }));
    await user.type(screen.getByLabelText("Search Prompt Library"), "literature");
    expect(searchPromptLibrary).toHaveBeenCalledWith("literature");
    expect(await screen.findByText("Literature review")).toBeInTheDocument();
  });

  it("opens and focuses the Quick Panel when the desktop shortcut event arrives", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(screen.getByRole("button", { name: /Library Window/i }));
    expect(screen.getByRole("region", { name: "Library Window" })).toBeInTheDocument();

    await act(async () => {
      vi.mocked(listen).mock.calls[0]?.[1]({} as never);
    });

    const search = await screen.findByLabelText("Search prompts");
    expect(search).toHaveFocus();
  });

  it("lets users export their prompt library from Settings", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(screen.getByRole("button", { name: "Settings" }));
    await user.click(screen.getByRole("button", { name: "Export prompt library" }));

    expect(exportPromptLibrary).toHaveBeenCalledOnce();
    expect(await screen.findByText("Prompt library exported.")).toBeInTheDocument();
  });
});
