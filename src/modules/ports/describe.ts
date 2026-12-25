import type { ListeningPort } from "./api";

const FRAMEWORK_RULES: [RegExp, string][] = [
  [/\bnext(-server|\s+(dev|start))\b|\/next\//, "Next.js"],
  [/\bvite\b/, "Vite"],
  [/\bnuxt\b/, "Nuxt"],
  [/\bastro\b/, "Astro"],
  [/\bremix\b/, "Remix"],
  [/\bstorybook\b/, "Storybook"],
  [/\bwebpack\b/, "Webpack"],
  [/\breact-scripts\b/, "CRA"],
  [/\bexpo\b|\bmetro\b/, "Expo"],
  [/\btauri\b/, "Tauri"],
  [/\bnest\b/, "NestJS"],
  [/\buvicorn\b/, "Uvicorn"],
  [/\bgunicorn\b/, "Gunicorn"],
  [/manage\.py\s+runserver/, "Django"],
  [/\bflask\b/, "Flask"],
  [/\bpuma\b|\brails\b/, "Rails"],
  [/\bartisan\s+serve\b|\bphp\b/, "PHP"],
  [/\bpostgres\b/, "PostgreSQL"],
  [/\bmysqld\b/, "MySQL"],
  [/\bredis-server\b/, "Redis"],
  [/\bmongod\b/, "MongoDB"],
  [/com\.docker|\bdocker\b|vpnkit/, "Docker"],
  [/\bbun\b/, "Bun"],
  [/\bdeno\b/, "Deno"],
  [/\bnode\b/, "Node"],
  [/\bpython[\d.]*\b/, "Python"],
  [/\bjava\b/, "Java"],
];

const DATABASES = new Set(["PostgreSQL", "MySQL", "Redis", "MongoDB"]);

const ALL_INTERFACES = new Set(["*", "0.0.0.0", "::"]);

export function detectFramework(port: ListeningPort): string | null {
  const haystack = `${port.executable} ${port.command}`.toLowerCase().replace(/\\/g, "/");
  return FRAMEWORK_RULES.find(([pattern]) => pattern.test(haystack))?.[1] ?? null;
}

/** Databases don't speak HTTP, so a browser link to one only leads to an error page. */
export function webUrl(port: ListeningPort): string | null {
  return DATABASES.has(detectFramework(port) ?? "") ? null : `http://localhost:${port.port}`;
}

export function isExposedToNetwork(port: ListeningPort): boolean {
  return port.addresses.some((address) => ALL_INTERFACES.has(address));
}

export function matchesQuery(port: ListeningPort, query: string): boolean {
  const needle = query.trim().toLowerCase();
  if (!needle) return true;
  return [String(port.port), String(port.pid), port.process, port.command, port.cwd ?? "", detectFramework(port) ?? ""]
    .some((field) => field.toLowerCase().includes(needle));
}
