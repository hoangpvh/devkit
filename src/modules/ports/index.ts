import { Network } from "lucide-react";
import type { DevModule } from "../types";
import { PortsView } from "./PortsView";

export const portsModule: DevModule = {
  id: "ports",
  name: "Ports",
  description: "Xem và tắt tiến trình đang chiếm port",
  icon: Network,
  View: PortsView,
};
