import { invoke } from "@tauri-apps/api/core";

export interface ListeningPort {
  port: number;
  addresses: string[];
  pid: number;
  process: string;
  user: string;
  executable: string;
  command: string;
  cwd: string | null;
  isSystem: boolean;
}

export const listPorts = () => invoke<ListeningPort[]>("list_ports");

export const killProcess = (pid: number, force: boolean) =>
  invoke<void>("kill_process", { pid, force });
