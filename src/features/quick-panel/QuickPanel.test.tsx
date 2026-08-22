import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { QuickPanel } from "./QuickPanel";
import {
  copyPromptToClipboard,
  listBuiltInPrompts,
  listMyPrompts,
  recordPromptUse,
  searchPromptLibrary
} from "../prompt-library/promptLibraryClient";

vi.mock("../prompt-library/promptLibraryClient", () => ({
  copyPromptToClipboard: vi.fn(),
  listBuiltInPrompts: vi.fn(),
  listMyPrompts: vi.fn(),
  recordPromptUse: vi.fn(),
  searchPromptLibrary: vi.fn()
}));

const prompts = [
  { id: "prompt-1", title: "Draft helper", content: "Polish this draft.", description: "", category: "Writing", tags: [], language: "en", platforms: [], notes: "", lastUsedAt: 1_700_000_000 },
  { id: "prompt-2", title: "Review helper", content: "Review this draft.", description: "", category: "Writing", tags: [], language: "en", platforms: [], notes: "", lastUsedAt: 1_600_000_000 }
];

describe("QuickPanel", () => {
  beforeEach(() => {
    vi.mocked(copyPromptToClipboard).mockReset();
    vi.mocked(listBuiltInPrompts).mockReset();
    vi.mocked(listMyPrompts).mockReset();
    vi.mocked(recordPromptUse).mockReset();
    vi.mocked(searchPromptLibrary).mockReset();
    vi.mocked(listBuiltInPrompts).mockResolvedValue([]);
    vi.mocked(listMyPrompts).mockResolvedValue(prompts);
    vi.mocked(recordPromptUse).mockResolvedValue(null);
  });

  it("focuses search and moves the read-only preview with arrow keys", async () => {
    const user = userEvent.setup();
    render(<QuickPanel onCopied={vi.fn()} />);

    const search = await screen.findByLabelText("Search prompts");
    expect(search).toHaveFocus();
    expect(await screen.findByText("Polish this draft.")).toBeInTheDocument();

    await user.keyboard("{ArrowDown}");
    expect(screen.getByRole("option", { name: "Review helper" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("Review this draft.")).toBeInTheDocument();
  });

  it("groups an empty query into favorites, recently used prompts, and starter prompts", async () => {
    vi.mocked(listMyPrompts).mockResolvedValue([
      {
        ...prompts[0],
        favorite: true,
        useCount: 3,
        lastUsedAt: 1_700_000_000
      },
      {
        ...prompts[1],
        favorite: false,
        useCount: 1,
        lastUsedAt: 1_600_000_000
      }
    ]);
    vi.mocked(listBuiltInPrompts).mockResolvedValue([
      {
        id: "starter-1",
        originId: "starter/writing-helper",
        title: "Starter helper",
        content: "Use this starter.",
        description: "",
        category: "Writing",
        tags: [],
        language: "en",
        platforms: [],
        notes: ""
      }
    ]);

    render(<QuickPanel onCopied={vi.fn()} />);

    expect(await screen.findByRole("heading", { name: "Favorites" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Recently Used" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Starter Prompts" })).toBeInTheDocument();
    expect(screen.getAllByRole("option", { name: "Draft helper" })).toHaveLength(1);
    expect(screen.getAllByRole("option", { name: "Review helper" })).toHaveLength(1);
    expect(screen.getByRole("option", { name: "Starter helper" })).toBeInTheDocument();
  });

  it("keeps the Starter Prompts section visible while starter prompts load", async () => {
    vi.mocked(listBuiltInPrompts).mockResolvedValue([]);

    render(<QuickPanel onCopied={vi.fn()} />);

    expect(
      await screen.findByRole("heading", { name: "Starter Prompts" })
    ).toBeInTheDocument();
  });

  it("uses the same arrow-key and Enter copy flow across empty-query sections", async () => {
    const user = userEvent.setup();
    const onCopied = vi.fn();
    vi.mocked(listMyPrompts).mockResolvedValue([
      { ...prompts[0], favorite: true },
      prompts[1]
    ]);
    vi.mocked(listBuiltInPrompts).mockResolvedValue([
      {
        id: "starter-1",
        originId: "starter/writing-helper",
        title: "Starter helper",
        content: "Use this starter.",
        description: "",
        category: "Writing",
        tags: [],
        language: "en",
        platforms: [],
        notes: ""
      }
    ]);
    vi.mocked(copyPromptToClipboard).mockResolvedValue();

    render(<QuickPanel onCopied={onCopied} />);
    await screen.findByRole("heading", { name: "Starter Prompts" });

    await user.keyboard("{ArrowDown}{ArrowDown}{Enter}");

    expect(copyPromptToClipboard).toHaveBeenCalledWith("Use this starter.");
    expect(recordPromptUse).toHaveBeenCalledWith("starter-1");
    expect(onCopied).toHaveBeenCalledOnce();
  });

  it("copies the selected prompt with Enter and reports success to its host", async () => {
    const user = userEvent.setup();
    const onCopied = vi.fn();
    vi.mocked(copyPromptToClipboard).mockResolvedValue();
    render(<QuickPanel onCopied={onCopied} />);

    await screen.findByLabelText("Search prompts");
    await user.keyboard("{Enter}");

    expect(copyPromptToClipboard).toHaveBeenCalledWith("Polish this draft.");
    expect(recordPromptUse).toHaveBeenCalledWith("prompt-1");
    expect(onCopied).toHaveBeenCalledOnce();
  });

  it("keeps the panel open and describes clipboard failures", async () => {
    const user = userEvent.setup();
    vi.mocked(copyPromptToClipboard).mockRejectedValue(new Error("clipboard unavailable"));
    render(<QuickPanel onCopied={vi.fn()} />);

    await screen.findByLabelText("Search prompts");
    await user.keyboard("{Enter}");

    expect(await screen.findByText("Could not copy prompt")).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Quick Panel" })).toBeInTheDocument();
  });
});
