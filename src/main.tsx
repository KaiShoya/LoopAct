import { getCurrentWindow } from "@tauri-apps/api/window";
import { createRoot } from "react-dom/client";
import { tauriApi } from "./api/client";
import App from "./app/App";
import "./styles.css";

createRoot(document.getElementById("root")!).render(
  <App
    api={tauriApi}
    route={window.location.hash}
    windowLabel={getCurrentWindow().label}
  />,
);
