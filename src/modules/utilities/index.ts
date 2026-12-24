import { Wrench } from "lucide-react";
import type { DevModule } from "../types";
import { UtilitiesView } from "./UtilitiesView";

export const utilitiesModule: DevModule = {
  id: "utilities",
  nameKey: "utilities.name",
  descriptionKey: "utilities.description",
  icon: Wrench,
  View: UtilitiesView,
};
