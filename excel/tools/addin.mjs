import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src")).sort()) {
    if (!file.endsWith(".ts")) continue;
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([\w[\]]+)/g,
    )) {
      const doc = match[1].split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = doc.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const fail = (reason) => {
        throw new Error(`${id}: ${reason}`);
      };
      const description = doc
        .slice(
          0,
          doc.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail("missing description");
      const parameters = match[3]
        .split(",")
        .filter((part) => part.trim())
        .map((part) => {
          const [name, type] = part.trim().split(/\s*:\s*/);
          const text = doc
            .find((line) => line.startsWith(`@param ${name} `))
            ?.slice(name.length + 8)
            .trim();
          if (!text) fail(`missing @param text for ${name}`);
          return { name, description: text, ...valueType(type) };
        });
      functions.push({ id, name: id, description, parameters, result: valueType(match[4]) });
    }
  }
  if (!functions.length || new Set(functions.map((fn) => fn.id)).size !== functions.length)
    throw new Error("Missing or duplicate custom function ids");
  return { functions };
}
function valueType(type) {
  if (type === "Cell[][]") return { type: "any", dimensionality: "matrix" };
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type))
    throw new Error(`Unsupported type ${type}`);
  return {
    type: type.replace(/\[\]/g, ""),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
}
function functionsJson(check) {
  const output = `${JSON.stringify(metadata(), null, 2)}\n`;
  if (check) {
    const actual = read("excel/generated/functions.json").split("\n");
    const expected = output.split("\n");
    const line = expected.findIndex((text, i) => text !== actual[i]);
    if (line !== -1 || actual.length !== expected.length) {
      const index = line === -1 ? expected.length : line;
      const id = expected
        .slice(0, index + 1)
        .reverse()
        .find((text) => text.includes('"id":'));
      throw new Error(`functions.json differs at line ${index + 1} (${id?.trim() ?? "metadata"})`);
    }
  } else {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, "excel/generated/functions.json"), output);
  }
}
// Validate the XML subset used here without a parser dependency or external entities.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  let roots = 0;
  const content = xml.replace(/<\?xml[^?]*\?>|<!--[\s\S]*?-->/g, "");
  const tokens = content.match(/<[^>]*>|[^<]+/g) ?? [];
  if (
    tokens.join("") !== content ||
    /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(content)
  )
    throw new Error("Malformed XML content");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) throw new Error("XML text outside root");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<>]*"|'[^'<>]*'))*)\s*(\/?)>$/.exec(
      token,
    );
    if (!tag) throw new Error(`Malformed XML: ${token}`);
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) throw new Error("Mismatched XML tag");
    } else {
      if (!stack.length && ++roots > 1) throw new Error("Multiple XML roots");
      const attrs = Object.fromEntries(
        Array.from(tag[3].matchAll(/([\w:.-]+)\s*=\s*["']([^"']*)["']/g), (m) => [m[1], m[2]]),
      );
      elements.push({ name: tag[2], attrs });
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) throw new Error("Incomplete XML document");
  return elements;
}
const resources = {
  "/excel/src/functions.html": "excel/src/functions.html",
  "/excel/src/register.js": "excel/src/register.ts",
  "/excel/generated/functions.json": "excel/generated/functions.json",
};
function checkManifest() {
  const xml = read("excel/manifest.xml");
  const elements = xmlElements(xml);
  if (!/<Id>[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(xml))
    throw new Error("Invalid manifest Id");
  const version = JSON.parse(read("excel/package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`))
    throw new Error("Manifest Version mismatch");
  const namespace = elements.find((el) => el.name === "Namespace")?.attrs.resid;
  if (
    !namespace ||
    !elements.some((el) => el.attrs.id === namespace && el.attrs.DefaultValue === "ENERGYBASIC")
  )
    throw new Error("Manifest namespace must be ENERGYBASIC");
  const ids = new Set(elements.map((el) => el.attrs.id));
  for (const el of elements) {
    if (el.attrs.resid && !ids.has(el.attrs.resid))
      throw new Error(`Missing resource ${el.attrs.resid}`);
    if (el.name !== "bt:Url" && el.name !== "SourceLocation") continue;
    const url = el.attrs.DefaultValue;
    if (!url) continue;
    const parsed = new URL(url);
    const source = resources[parsed.pathname];
    if (parsed.origin !== "https://localhost:3000" || !source || !existsSync(resolve(root, source)))
      throw new Error(`Missing build resource ${url}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) throw new Error("tsc build failed");
  const copy = (source, target = source) => {
    const path = resolve(dest, target);
    mkdirSync(dirname(path), { recursive: true });
    cpSync(resolve(root, source), path);
  };
  copy("wasm/js/energy-basic.js");
  copy("wasm/js/package.json");
  copy("excel/package.json");
  for (const source of [
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(source);
  const wasm = "target/wasm/ricemath_energy_basic_wasm.wasm";
  if (existsSync(resolve(root, wasm))) copy(wasm, "excel/src/ricemath_energy_basic_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built; add-in module copy");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(arg);
  else throw new Error("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
