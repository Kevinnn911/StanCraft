// File: packages/stancraft-ui/src/__tests__/components.test.tsx

import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import {
  Badge,
  Button,
  Card,
  CommandDialog,
  Input,
  Kbd,
  Modal,
  Toggle,
  applyThemeToDocument,
} from "../index";

describe("@stancraft/ui primitives", () => {
  it("applies dark and light theme attributes to documentElement", () => {
    applyThemeToDocument("light");
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    applyThemeToDocument("dark");
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("renders Button variants and respects disabled state", () => {
    const onClick = vi.fn();
    render(
      <Button variant="primary" disabled onClick={onClick}>
        Launch
      </Button>,
    );
    const btn = screen.getByRole("button", { name: "Launch" });
    expect(btn).toBeDisabled();
    fireEvent.click(btn);
    expect(onClick).not.toHaveBeenCalled();
  });

  it("toggles Toggle switch state via click", () => {
    const onChange = vi.fn();
    render(<Toggle checked={false} onChange={onChange} label="Portable mode" />);
    const sw = screen.getByRole("switch", { name: "Portable mode" });
    expect(sw).toHaveAttribute("aria-checked", "false");
    fireEvent.click(sw);
    expect(onChange).toHaveBeenCalledWith(true);
  });

  it("filters CommandDialog items and closes on Escape", () => {
    const onClose = vi.fn();
    const onRun = vi.fn();
    render(
      <CommandDialog
        open
        onClose={onClose}
        items={[
          { id: "bc", label: "Launch BeyondCraft", shortcut: "Ctrl+1", onSelect: onRun },
          { id: "ca", label: "Launch Craft Anything", onSelect: vi.fn() },
        ]}
      />,
    );
    const search = screen.getByPlaceholderText("Type a command or search...");
    fireEvent.change(search, { target: { value: "Beyond" } });
    expect(screen.getByText("Launch BeyondCraft")).toBeInTheDocument();
    expect(screen.queryByText("Launch Craft Anything")).not.toBeInTheDocument();
    fireEvent.click(screen.getByText("Launch BeyondCraft"));
    expect(onRun).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).toHaveBeenCalled();
  });

  it("renders Badge, Card, Input, Kbd, and Modal", () => {
    render(
      <Card>
        <Badge tone="ok">Running</Badge>
        <Input aria-label="Search" value="" onChange={vi.fn()} />
        <Kbd>Ctrl+K</Kbd>
        <Modal open title="Add App" onClose={vi.fn()}>
          <div>Modal Body</div>
        </Modal>
      </Card>,
    );
    expect(screen.getByText("Running")).toBeInTheDocument();
    expect(screen.getByText("Ctrl+K")).toBeInTheDocument();
    expect(screen.getByText("Modal Body")).toBeInTheDocument();
  });
});
