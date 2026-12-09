import type { Api } from "../api/client";
import { MainScreen } from "../main/MainScreen";
import { PickerScreen } from "../picker/PickerScreen";

export default function App({
  api,
  route,
  windowLabel,
}: {
  api: Api;
  route: string;
  windowLabel: string;
}) {
  if (route === "#picker")
    return <PickerScreen api={api} primary={windowLabel === "picker-0"} />;
  return <MainScreen api={api} />;
}
