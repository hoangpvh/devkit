import { Wrench } from "lucide-react";
import type { DevModule } from "../types";
import { UtilitiesView } from "./UtilitiesView";

export const utilitiesModule: DevModule = {
  id: "utilities",
  name: "Tiện ích",
  description: "Khoá bàn phím để lau máy, giữ máy không ngủ",
  icon: Wrench,
  View: UtilitiesView,
};
