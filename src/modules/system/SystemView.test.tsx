import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { renderWithBackend } from "../../test/backend";
import type { SystemSnapshot } from "./api";
import { SystemView } from "./SystemView";

const GB = 1024 ** 3;

const snapshot: SystemSnapshot = {
  metrics: {
    cpuPercent: 12,
    cpuCores: 10,
    memoryUsed: 8 * GB,
    memoryTotal: 16 * GB,
    swapUsed: 0,
    memoryPressure: "normal",
    diskUsed: 100 * GB,
    diskTotal: 400 * GB,
    networkDownPerSec: 0,
    networkUpPerSec: 0,
    uptimeSecs: 3600,
  },
  apps: [
    { name: "Safari", pids: [10, 11], cpuPercent: 5, memory: GB },
    { name: "Notes", pids: [20], cpuPercent: 1, memory: 2 * GB },
  ],
};

const working = {
  system_snapshot: () => snapshot,
  system_tray_metrics: () => ({ cpu: false, memory: false }),
};

it("says it is measuring until the first numbers arrive", async () => {
  await renderWithBackend(<SystemView />, {
    commands: { ...working, system_snapshot: () => new Promise(() => undefined) },
  });
  expect(screen.getByText("Measuring…")).toBeInTheDocument();
});

it("replaces the measuring note with the reason when the numbers can't be read", async () => {
  await renderWithBackend(<SystemView />, {
    commands: {
      ...working,
      system_snapshot: () => {
        throw { code: "systemStatsUnavailable" };
      },
    },
  });
  expect(await screen.findByRole("alert")).toHaveTextContent("Could not read system information");
  expect(screen.queryByText("Measuring…")).not.toBeInTheDocument();
});

it("finds an app by name or process ID", async () => {
  await renderWithBackend(<SystemView />, { commands: working });
  const search = await screen.findByRole("textbox");
  await userEvent.type(search, "20");
  expect(await screen.findByText("Notes")).toBeInTheDocument();
  expect(screen.queryByText("Safari")).not.toBeInTheDocument();

  await userEvent.clear(search);
  await userEvent.type(search, "nothing like this");
  expect(screen.getByText("No app matches")).toBeInTheDocument();
});

it("reports a menu bar choice that could not be saved", async () => {
  const backend = await renderWithBackend(<SystemView />, {
    commands: {
      ...working,
      system_set_tray_metrics: () => {
        throw { code: "storageFailed" };
      },
    },
  });
  await userEvent.click(await screen.findByRole("checkbox", { name: "CPU" }));
  expect(backend.callsTo("system_set_tray_metrics")).toEqual([{ metrics: { cpu: true, memory: false } }]);
  expect(await screen.findByRole("alert")).toHaveTextContent("Could not save to disk");
});
