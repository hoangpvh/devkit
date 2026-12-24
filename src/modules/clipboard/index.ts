import { ClipboardList } from "lucide-react";
import type { DevModule } from "../types";
import { setRecording } from "./api";
import { ClipboardView } from "./ClipboardView";

export const clipboardModule: DevModule = {
  id: "clipboard",
  name: "Clipboard",
  description: "Lịch sử copy chữ và ảnh, ghim, tìm, dán nhanh (bỏ qua mật khẩu)",
  icon: ClipboardList,
  View: ClipboardView,
  onEnabledChange: (enabled) => {
    setRecording(enabled);
  },
};
