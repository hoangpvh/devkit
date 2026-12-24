import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { renderWithBackend } from "../../test/backend";
import type { ListeningPort } from "./api";
import { PortsView } from "./PortsView";

const port = (overrides: Partial<ListeningPort>): ListeningPort => ({
  port: 5173,
  addresses: ["127.0.0.1"],
  pid: 42,
  process: "node",
  user: "me",
  executable: "/usr/local/bin/node",
  command: "node vite",
  cwd: "/Users/me/app",
  isSystem: false,
  ...overrides,
});

const ports = { list_ports: () => [port({}), port({ port: 5000, pid: 7, process: "ControlCenter", isSystem: true })] };

it("hides macOS ports until asked", async () => {
  await renderWithBackend(<PortsView />, { commands: ports });
  expect(await screen.findByText("5173")).toBeInTheDocument();
  expect(screen.queryByText("5000")).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole("checkbox", { name: "Hide 1 macOS port" }));
  expect(screen.getByText("5000")).toBeInTheDocument();
});

it("stops a process only after confirmation, gently first", async () => {
  const backend = await renderWithBackend(<PortsView />, { commands: ports });
  await userEvent.click(await screen.findByRole("button", { name: "Stop process" }));
  expect(backend.callsTo("kill_process")).toHaveLength(0);
  await userEvent.click(screen.getByRole("button", { name: "Stop?" }));
  expect(backend.callsTo("kill_process")).toEqual([{ pid: 42, force: false }]);
  await userEvent.click(await screen.findByRole("button", { name: "Force stop" }));
  expect(backend.callsTo("kill_process")).toContainEqual({ pid: 42, force: true });
});

it("explains why a process could not be stopped", async () => {
  await renderWithBackend(<PortsView />, {
    commands: {
      ...ports,
      kill_process: () => {
        throw { code: "processNotPermitted" };
      },
    },
  });
  await userEvent.click(await screen.findByRole("button", { name: "Stop process" }));
  await userEvent.click(screen.getByRole("button", { name: "Stop?" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("No permission to stop this process");
});

it("does not claim there are no ports when they could not be read", async () => {
  await renderWithBackend(<PortsView />, {
    commands: {
      list_ports: () => {
        throw { code: "commandFailed" };
      },
    },
  });
  expect(await screen.findByRole("alert")).toBeInTheDocument();
  expect(screen.queryByText(/ports in use/)).not.toBeInTheDocument();
  expect(screen.queryByText(/Nothing is listening/)).not.toBeInTheDocument();
});

it("does not say nothing is listening while macOS ports are hidden", async () => {
  await renderWithBackend(<PortsView />, {
    commands: { list_ports: () => [port({ port: 5000, process: "ControlCenter", isSystem: true })] },
  });
  expect(await screen.findByText("Only macOS itself is listening")).toBeInTheDocument();
});

it("offers no browser link for a database", async () => {
  await renderWithBackend(<PortsView />, {
    commands: { list_ports: () => [port({ port: 5432, process: "postgres", command: "postgres" })] },
  });
  expect(await screen.findByRole("button", { name: "Copy localhost:5432" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: /^Open/ })).not.toBeInTheDocument();
});
