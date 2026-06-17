import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import {
  createMyPrompt,
  listMyPrompts,
  updateMyPrompt
} from "./features/prompt-library/promptLibraryClient";

vi.mock("./features/prompt-library/promptLibraryClient", () => ({
  createMyPrompt: vi.fn(),
  listMyPrompts: vi.fn(),
  updateMyPrompt: vi.fn()
}));

describe("PromptBox app shell", () => {
  beforeEach(() => {
    vi.mocked(createMyPrompt).mockReset();
    vi.mocked(listMyPrompts).mockReset();
    vi.mocked(updateMyPrompt).mockReset();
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
    vi.mocked(listMyPrompts).mockResolvedValueOnce([]).mockResolvedValueOnce([
      {
        id: "prompt-1",
        title: "Literature synthesis helper",
        content: "Summarize these papers as themes, tensions, and gaps.",
        description: "Organize literature notes",
        category: "Academic Writing",
        tags: ["literature", "synthesis"],
        language: "en",
        platforms: ["ChatGPT", "Claude"],
        notes: "Preserve source uncertainty."
      }
    ]);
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
});
