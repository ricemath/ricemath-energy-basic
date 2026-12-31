import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, symlinkSync, rmSync, existsSync, unlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve, join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
function repository(t, linter = "exit 0") {
  if (!existsSync(join(root, "tools"))) {
    t.skip("tools/ absent in the unpacked crate");
    return undefined;
  }
  const folder = mkdtempSync(join(tmpdir(), "energy-lint-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  for (const name of ["tools", "wasm", "capi", "bin", "home"]) mkdirSync(join(folder, name));
  copyFileSync(join(root, "tools/lint.sh"), join(folder, "tools/lint.sh"));
  const git = (...args) => {
    const result = spawnSync("/usr/bin/git", args, { cwd: folder, encoding: "utf8", env: { ...process.env, GIT_CONFIG_NOSYSTEM: "1", HOME: join(folder, "home") } });
    assert.equal(result.status, 0, result.stderr);
  };
  git("init", "-q");
  git("config", "user.email", "test@example.invalid");
  git("config", "user.name", "Lint test");
  writeFileSync(join(folder, "wasm/base.js"), "// syntax check\n");
  writeFileSync(join(folder, "capi/base.c"), "/* syntax check */\n");
  git("add", ".");
  git("commit", "-qm", "Initial files");
  git("update-ref", "refs/remotes/origin/main", "HEAD");
  for (const name of ["git", "dirname", "mktemp", "sort", "cut", "grep", "cat", "touch", "rm"]) {
    const program = `/usr/bin/${name}`;
    assert.ok(existsSync(program), program);
    symlinkSync(program, join(folder, "bin", name));
  }
  writeFileSync(join(folder, "bin/node"), `#!/bin/sh\n${linter}\n`, { mode: 0o755 });
  return { folder, git, run: (...args) => spawnSync("/bin/sh", ["tools/lint.sh", ...args], {
    cwd: folder, encoding: "utf8", env: { HOME: join(folder, "home"), PATH: join(folder, "bin") },
  }) };
}

test("clean shared branch selects no language", (t) => {
  const repo = repository(t);
  if (!repo) return;
  const result = repo.run();
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "");
});

test("untracked file selects only its language", (t) => {
  const repo = repository(t);
  if (!repo) return;
  writeFileSync(join(repo.folder, "wasm/new.js"), "// new file\n");
  const result = repo.run();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /lint: wasm is done/);
  assert.doesNotMatch(result.stdout, /capi/);
});

test("committed and tracked changes select only their language", (t) => {
  const repo = repository(t);
  if (!repo) return;
  writeFileSync(join(repo.folder, "wasm/base.js"), "// changed\n");
  assert.match(repo.run().stdout, /lint: wasm is done/);
  repo.git("add", "wasm/base.js");
  repo.git("commit", "-qm", "Change JavaScript");
  const result = repo.run();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /lint: wasm is done/);
  assert.doesNotMatch(result.stdout, /capi/);
});

test("finding exits one and names its language", (t) => {
  const repo = repository(t, "echo syntax-finding; exit 1");
  if (!repo) return;
  const result = repo.run("wasm");
  assert.equal(result.status, 1);
  assert.match(result.stdout, /syntax-finding/);
  assert.match(result.stdout, /lint: wasm has findings/);
});

test("missing required tool fails", (t) => {
  const repo = repository(t);
  if (!repo) return;
  const result = repo.run("capi");
  assert.equal(result.status, 1);
  assert.match(result.stdout, /lint: capi has findings/);
});

test("list names present languages without invoking linters", (t) => {
  const repo = repository(t, "exit 1");
  if (!repo) return;
  const result = repo.run("--list");
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "capi\nwasm\n");
});

// A new source must be checked as well as selecting its language.
test("untracked source reaches the linter", (t) => {
  const repo = repository(t, 'case "$2" in */new.js) echo new-source-finding; exit 1;; esac');
  if (!repo) return;
  writeFileSync(join(repo.folder, "wasm/new.js"), "invalid syntax\n");
  const result = repo.run();
  assert.equal(result.status, 1);
  assert.match(result.stdout, /new-source-finding/);
  assert.match(result.stdout, /lint: wasm has findings/);
});

test("missing selection utility fails instead of selecting nothing", (t) => {
  const repo = repository(t);
  if (!repo) return;
  unlinkSync(join(repo.folder, "bin/git"));
  const result = repo.run();
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required tool git is missing/);
});
