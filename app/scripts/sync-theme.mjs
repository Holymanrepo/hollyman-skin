// Copies the colour tokens from skin/hollyman-27/styles/theme.uss into
// app/src/styles/tokens.css so the Companion UI mirrors the signature theme.

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const appRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = resolve(appRoot, "..");
const output = join(appRoot, "src", "styles", "tokens.css");

const exact = [
  "--hollyman-primary",
  "--hollyman-secondary",
  "--hollyman-on-primary",
  "--hollyman-positive-foreground",
  "--hollyman-negative-foreground",
  "--hollyman-warning-foreground",
  "--hollyman-surface-hover",
  "--hollyman-surface-light",
  "--hollyman-surface-raised",
  "--hollyman-surface",
  "--hollyman-surface-dark",
  "--hollyman-background",
  "--hollyman-background-dark",
];
const families = [/^--colours-alpha-light-\d+$/];

const args = process.argv.slice(2);
const check = args.includes("--check");
const explicit = args.find((arg) => !arg.startsWith("--"));

const candidates = [
  explicit,
  process.env.HOLLYMAN_SKIN_SOURCE,
  join(repoRoot, "skin", "hollyman-27"),
].filter(Boolean);

const skinRoot = candidates.find((dir) => existsSync(join(dir, "styles", "theme.uss")));
if (!skinRoot) {
  console.error("Could not find styles/theme.uss. Pass the skin folder or set HOLLYMAN_SKIN_SOURCE.");
  process.exit(1);
}

const uss = readFileSync(join(skinRoot, "styles", "theme.uss"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
const declared = new Map();
for (const match of uss.matchAll(/(--[a-z0-9-]+)\s*:\s*([^;]+);/gi)) {
  declared.set(match[1], match[2].trim());
}

const missing = exact.filter((name) => !declared.has(name));
if (missing.length > 0) {
  console.error(`theme.uss is missing required tokens: ${missing.join(", ")}`);
  process.exit(1);
}

const picked = [...declared.entries()].filter(
  ([name]) => exact.includes(name) || families.some((pattern) => pattern.test(name)),
);

const lines = [
  "/* Generated from skin/hollyman-27/styles/theme.uss (Hollyman Crown Gold). */",
  "/* Run: npm run sync-theme */",
  "",
  ":root {",
  ...picked.map(([name, value]) => `  ${name}: ${value};`),
  "}",
  "",
];
const css = lines.join("\n");

if (check) {
  const current = existsSync(output) ? readFileSync(output, "utf8").replace(/\r\n/g, "\n") : "";
  if (current !== css) {
    console.error("src/styles/tokens.css is out of date with theme.uss. Run: npm run sync-theme");
    process.exit(1);
  }
  console.log("tokens.css matches theme.uss.");
} else {
  writeFileSync(output, css);
  console.log(`Wrote ${picked.length} tokens from ${skinRoot} to ${output}`);
}
