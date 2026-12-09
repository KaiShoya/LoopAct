import { fireEvent, screen } from "@testing-library/react";

export function openAppMenu(name = "アプリメニュー") {
  const button = screen.getByRole("button", { name });
  fireEvent.click(button);
  return button;
}

export function openAppSettings(locale: "ja" | "en" = "ja") {
  const menu = openAppMenu(locale === "ja" ? "アプリメニュー" : "App menu");
  fireEvent.click(
    screen.getByRole("button", {
      name: locale === "ja" ? "アプリ設定" : "App settings",
    }),
  );
  return menu;
}
