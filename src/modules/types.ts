import type { ComponentType } from "react";
import type { LucideIcon } from "lucide-react";

export interface DevModule {
  id: string;
  name: string;
  description: string;
  icon: LucideIcon;
  View: ComponentType;
  onEnabledChange?: (enabled: boolean) => void;
}
