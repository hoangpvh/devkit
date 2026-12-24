import { Activity } from "lucide-react";
import type { DevModule } from "../types";
import { SystemView } from "./SystemView";

export const systemModule: DevModule = {
  id: "system",
  nameKey: "system.name",
  descriptionKey: "system.description",
  icon: Activity,
  View: SystemView,
};
