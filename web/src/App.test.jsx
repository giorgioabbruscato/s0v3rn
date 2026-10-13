import { describe, expect, it } from "vitest";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { App } from "./App.jsx";

describe("emergency web gate", () => {
  it("blocks app until warning accepted", async () => {
    const el = document.createElement("div");
    document.body.appendChild(el);
    const root = createRoot(el);
    await act(async () => {
      root.render(<App />);
    });
    expect(el.querySelector('[data-testid="security-gate"]')).toBeTruthy();
    expect(el.querySelector('[data-testid="create"]')).toBeFalsy();
    await act(async () => {
      el.querySelector('[data-testid="accept-risk"]').click();
    });
    expect(el.querySelector('[data-testid="create"]')).toBeTruthy();
    root.unmount();
    el.remove();
  });
});
