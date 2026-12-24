// File: packages/stancraft-ui/src/__tests__/components.test.ts

import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import { CommandDialog, Toggle, applyThemeToDocument } from "../index";
import TestPrimitives from "./TestPrimitives.svelte";

describe("@stancraft/ui Svelte 5 primitives", () => {
  it("applies dark and light theme attributes to documentElement", () => {
    applyThemeToDocument("light");
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    applyThemeToDocument("dark");
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("renders Button variants and respects disabled state", async () => {
    const onButtonClick = vi.fn();
    render(TestPrimitives, {
      props: {
        buttonDisabled: true,
        onButtonClick,
        modalOpen: false,
        onModalClose: vi.fn(),
      },
    });
    const btn = screen.getByRole("button", { name: "Launch" });
    expect(btn).toBeDisabled();
    await fireEvent.click(btn);
    expect(onButtonClick).not.toHaveBeenCalled();
  });

  it("toggles Toggle switch state via click", async () => {
    const onchange = vi.fn();
    render(Toggle, {
      props: { checked: false, onchange, label: "Portable mode" },
    });
    const sw = screen.getByRole("switch", { name: "Portable mode" });
    expect(sw).toHaveAttribute("aria-checked", "false");
    await fireEvent.click(sw);
    expect(onchange).toHaveBeenCalledWith(true);
  });

  it("filters CommandDialog items and closes on Escape", async () => {
    const onclose = vi.fn();
    const onRun = vi.fn();
    render(CommandDialog, {
      props: {
        open: true,
        onclose,
        items: [
          { id: "bc", label: "Launch BeyondCraft", shortcut: "Ctrl+1", onSelect: onRun },
          { id: "ca", label: "Launch Craft Anything", onSelect: vi.fn() },
        ],
      },
    });
    const search = screen.getByPlaceholderText("Type a command or search...");
    await fireEvent.input(search, { target: { value: "Beyond" } });
    expect(screen.getByText("Launch BeyondCraft")).toBeInTheDocument();
    expect(screen.queryByText("Launch Craft Anything")).not.toBeInTheDocument();
    await fireEvent.click(screen.getByText("Launch BeyondCraft"));
    expect(onRun).toHaveBeenCalledTimes(1);
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(onclose).toHaveBeenCalled();
  });

  it("renders Badge, Card, Input, Kbd, and Modal", () => {
    render(TestPrimitives, {
      props: {
        buttonDisabled: false,
        onButtonClick: vi.fn(),
        modalOpen: true,
        onModalClose: vi.fn(),
      },
    });
    expect(screen.getByText("Running")).toBeInTheDocument();
    expect(screen.getByText("Ctrl+K")).toBeInTheDocument();
    expect(screen.getByText("Modal Body")).toBeInTheDocument();
  });
});
