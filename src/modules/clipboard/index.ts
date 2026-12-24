import { ClipboardList } from "lucide-react";
import type { DevModule } from "../types";
import { ClipboardView } from "./ClipboardView";

export const clipboardModule: DevModule = {
  id: "clipboard",
  nameKey: "clipboard.name",
  descriptionKey: "clipboard.description",
  icon: ClipboardList,
  View: ClipboardView,
};
