import assert from "node:assert/strict";
import test from "node:test";

import { validateReleaseMessage } from "./validate-env-as-html-data-release-message.mjs";

const PACKAGE = "support/env-as-html-data/";

test("accepts releasable conventional titles for Rust and package changes", () => {
  for (const [title, file] of [
    ["deps: update html5ever", "common/env_as_html_data/Cargo.toml"],
    ["fix(wasm): handle invalid HTML", "common/env_as_html_data_wasm/src/lib.rs"],
    ["feat: add a transform option", `${PACKAGE}lib/transform-html.js`],
    ["refactor!: remove legacy behavior", `${PACKAGE}index.js`],
    ["perf: speed up parsing", `${PACKAGE}rust_dependencies_shasums.txt`],
  ]) {
    assert.deepEqual(validateReleaseMessage(title, [file]), { valid: true });
  }
});

test("rejects non-releasable conventional titles for release-relevant changes", () => {
  for (const title of [
    "chore: refresh generated hashes",
    "deps(dev): update a test dependency",
  ]) {
    const result = validateReleaseMessage(title, [
      `${PACKAGE}rust_dependencies_shasums.txt`,
    ]);

    assert.equal(result.valid, false);
    assert.match(result.message, /releasable Conventional Commit/);
  }
});

test("rejects Dependabot's default non-conventional title", () => {
  const result = validateReleaseMessage(
    "Bump the html5ever group across 1 directory with 2 updates",
    [`${PACKAGE}rust_dependencies_shasums.txt`],
  );

  assert.equal(result.valid, false);
  assert.match(result.message, /Conventional Commit/);
});

test("allows conventional non-release titles for documentation and tests only", () => {
  for (const [title, file] of [
    ["docs: clarify release instructions", `${PACKAGE}README.md`],
    ["test: cover an edge case", `${PACKAGE}test/env-as-html-data.test.js`],
    ["chore: reorganize documentation", `${PACKAGE}CHANGELOG.md`],
  ]) {
    assert.deepEqual(validateReleaseMessage(title, [file]), { valid: true });
  }
});

test("ignores unrelated pull requests", () => {
  assert.deepEqual(
    validateReleaseMessage("Bump unrelated dependency", ["Cargo.lock"]),
    { valid: true },
  );
});
