import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import App from "./App";

test("アプリ名を表示する", () => {
  render(<App />);
  expect(screen.getByRole("heading", { name: "LoopAct" })).toBeTruthy();
});
