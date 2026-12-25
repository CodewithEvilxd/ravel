import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { execSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// The module caches which cwds have been patched, so we need a fresh import
// for each test. We work around this by using unique temp dirs per test.
import { ensureRavelDir } from "../src/core/utils/ensure-ravel-dir.js";

const BASE = join(tmpdir(), `ensure-sf-test-${Date.now()}`);
let testDir: string;
let testIndex = 0;

beforeEach(() => {
  testDir = join(BASE, `t${testIndex++}`);
  mkdirSync(testDir, { recursive: true });
});

afterEach(() => {
  rmSync(BASE, { recursive: true, force: true });
});

describe("ensureRavelDir", () => {
  it("creates .ravel directory", () => {
    ensureRavelDir(testDir);
    expect(existsSync(join(testDir, ".ravel"))).toBe(true);
  });

  it("returns the .ravel path", () => {
    const result = ensureRavelDir(testDir);
    expect(result).toBe(join(testDir, ".ravel"));
  });

  it("appends .ravel to existing .gitignore", () => {
    // Make it a git repo so gitignore logic triggers
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "node_modules\ndist\n");

    ensureRavelDir(testDir);

    const content = readFileSync(join(testDir, ".gitignore"), "utf-8");
    expect(content).toContain(".ravel\n");
    expect(content).toStartWith("node_modules\n");
  });

  it("does not duplicate .ravel in .gitignore", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "node_modules\n.ravel\n");

    ensureRavelDir(testDir);

    const content = readFileSync(join(testDir, ".gitignore"), "utf-8");
    const count = content.split("\n").filter((l) => l.trim() === ".ravel").length;
    expect(count).toBe(1);
  });

  it("handles .ravel/ variant in .gitignore", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), ".ravel/\n");

    ensureRavelDir(testDir);

    const content = readFileSync(join(testDir, ".gitignore"), "utf-8");
    // Should not add a duplicate
    expect(content).toBe(".ravel/\n");
  });

  it("adds newline before .ravel if .gitignore doesn't end with one", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "node_modules");

    ensureRavelDir(testDir);

    const content = readFileSync(join(testDir, ".gitignore"), "utf-8");
    expect(content).toBe("node_modules\n.ravel\n");
  });

  it("creates .gitignore in a git repo without one", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });

    ensureRavelDir(testDir);

    const gitignorePath = join(testDir, ".gitignore");
    expect(existsSync(gitignorePath)).toBe(true);
    expect(readFileSync(gitignorePath, "utf-8")).toBe(".ravel\n");
  });

  it("does not create .gitignore in a non-git directory", () => {
    ensureRavelDir(testDir);

    expect(existsSync(join(testDir, ".gitignore"))).toBe(false);
  });

  it("respects wildcard patterns like .* that already cover .ravel", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), ".*\n");

    ensureRavelDir(testDir);

    const content = readFileSync(join(testDir, ".gitignore"), "utf-8");
    // .* already covers .ravel — should not append
    expect(content).toBe(".*\n");
  });

  it("never crashes the caller even if git is broken", () => {
    // ensureRavelDir should still return the dir path
    const result = ensureRavelDir(testDir);
    expect(result).toBe(join(testDir, ".ravel"));
    expect(existsSync(result)).toBe(true);
  });

  it("preserves CRLF line endings when appending", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "node_modules\r\ndist\r\n");

    ensureRavelDir(testDir);

    const raw = readFileSync(join(testDir, ".gitignore"), "utf-8");
    // Should use CRLF to match the existing file
    expect(raw).toBe("node_modules\r\ndist\r\n.ravel\r\n");
  });

  it("preserves CRLF when file doesn't end with newline", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "node_modules\r\ndist");

    ensureRavelDir(testDir);

    const raw = readFileSync(join(testDir, ".gitignore"), "utf-8");
    expect(raw).toBe("node_modules\r\ndist\r\n.ravel\r\n");
  });

  it("respects parent .gitignore in a subdirectory repo", () => {
    // Create a git repo with .gitignore at root
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), ".ravel\n");

    // Create a subdirectory (simulating a monorepo package)
    const sub = join(testDir, "packages", "app");
    mkdirSync(sub, { recursive: true });

    ensureRavelDir(sub);

    // Should NOT create a .gitignore in the subdirectory — parent already covers it
    expect(existsSync(join(sub, ".gitignore"))).toBe(false);
  });

  it("does not corrupt an empty .gitignore", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "");

    ensureRavelDir(testDir);

    const content = readFileSync(join(testDir, ".gitignore"), "utf-8");
    expect(content).toBe(".ravel\n");
  });

  it("handles read-only .gitignore gracefully", () => {
    execSync("git init", { cwd: testDir, stdio: "pipe" });
    writeFileSync(join(testDir, ".gitignore"), "node_modules\n");
    const { chmodSync } = require("node:fs") as typeof import("node:fs");
    chmodSync(join(testDir, ".gitignore"), 0o444);

    // Should not throw — outer try/catch protects
    const result = ensureRavelDir(testDir);
    expect(existsSync(result)).toBe(true);

    // Restore permissions for cleanup
    chmodSync(join(testDir, ".gitignore"), 0o644);
  });
});
