import type { ComponentType } from "react";
import type { LucideIcon } from "lucide-react";
import type { MessageKey } from "../i18n/messages";
import type { ModuleId } from "../lib/preferences";

export interface DevModule {
  id: ModuleId;
  nameKey: MessageKey;
  descriptionKey: MessageKey;
  icon: LucideIcon;
  View: ComponentType;
}
