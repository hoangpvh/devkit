import { Activity } from "lucide-react";
import type { DevModule } from "../types";
import { SystemView } from "./SystemView";

export const systemModule: DevModule = {
  id: "system",
  name: "Hệ thống",
  description: "CPU, bộ nhớ, ổ đĩa, mạng và app tốn tài nguyên",
  icon: Activity,
  View: SystemView,
};
