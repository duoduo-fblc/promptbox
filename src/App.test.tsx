import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "./App";

describe("PromptBox app shell", () => {
  it("lets users move between the Quick Panel, Library Window, and Settings without account or sync UI", async () => {
    const user = userEvent.setup();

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
});
