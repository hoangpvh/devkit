import { Languages } from "lucide-react";
import type { DevModule } from "../types";
import { TranslateView } from "./TranslateView";

export const translateModule: DevModule = {
  id: "translate",
  nameKey: "translate.name",
  descriptionKey: "translate.description",
  icon: Languages,
  View: TranslateView,
};
