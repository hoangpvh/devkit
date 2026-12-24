import { Network } from "lucide-react";
import type { DevModule } from "../types";
import { PortsView } from "./PortsView";

export const portsModule: DevModule = {
  id: "ports",
  nameKey: "ports.name",
  descriptionKey: "ports.description",
  icon: Network,
  View: PortsView,
};
