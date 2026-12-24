import { Languages } from "lucide-react";
import type { DevModule } from "../types";
import { TranslateView } from "./TranslateView";

export const translateModule: DevModule = {
  id: "translate",
  name: "Dịch",
  description: "Dịch nhanh Việt, Anh, Nhật, Hàn, Trung; ⌃⌥T dịch nội dung vừa copy",
  icon: Languages,
  View: TranslateView,
};
