import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { fakeApi } from "../test/fakeApi";
import App from "./App";

test("通常はメイン画面を出す", async () => {
  render(<App api={fakeApi().api} route="" windowLabel="main" />);
  expect(await screen.findByRole("heading", { name: "LoopAct" })).toBeTruthy();
});

test("#picker では座標指定を出す", async () => {
  render(<App api={fakeApi().api} route="#picker" windowLabel="picker-1" />);
  expect(await screen.findByRole("application", { name: "座標指定" })).toBeTruthy();
});
