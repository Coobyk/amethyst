import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export type RegistryFile = { path: string; target: string; type: string; content: string };
export type RegistryItem = {
  name: string;
  title: string;
  description: string;
  registryDependencies: string[];
  files: RegistryFile[];
};

const root = fileURLToPath(new URL("../../../", import.meta.url));

export const registryUrl = "https://blood-ui.com/r";

export function loadItems(): RegistryItem[] {
  const index = JSON.parse(readFileSync(`${root}registry.json`, "utf8"));
  return index.items.map((entry: { name: string; title?: string; description?: string; registryDependencies?: string[]; files: { path: string; target: string; type: string }[] }) => ({
    name: entry.name,
    title: entry.title ?? entry.name,
    description: entry.description ?? "",
    registryDependencies: entry.registryDependencies ?? [],
    files: entry.files.map((file) => ({ ...file, content: readFileSync(`${root}${file.path}`, "utf8") })),
  }));
}
