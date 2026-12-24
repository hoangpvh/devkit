import { invoke } from "@tauri-apps/api/core";

export type MemoryPressure = "normal" | "warning" | "critical";

export interface Metrics {
  cpuPercent: number;
  cpuCores: number;
  memoryUsed: number;
  memoryTotal: number;
  swapUsed: number;
  memoryPressure: MemoryPressure;
  diskUsed: number;
  diskTotal: number;
  networkDownPerSec: number;
  networkUpPerSec: number;
  uptimeSecs: number;
}

export interface AppUsage {
  name: string;
  pids: number[];
  cpuPercent: number;
  memory: number;
}

export interface SystemSnapshot {
  metrics: Metrics;
  apps: AppUsage[];
}

export interface TrayMetrics {
  cpu: boolean;
  memory: boolean;
}

export const systemSnapshot = () => invoke<SystemSnapshot>("system_snapshot");
export const trayMetrics = () => invoke<TrayMetrics>("system_tray_metrics");
export const setTrayMetrics = (metrics: TrayMetrics) => invoke<void>("system_set_tray_metrics", { metrics });
