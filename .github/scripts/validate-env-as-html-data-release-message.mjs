import fs from "node:fs";

const PACKAGE_DIRECTORY = "support/env-as-html-data/";
const RUST_DIRECTORIES = [
  "common/env_as_html_data/",
  "common/env_as_html_data_wasm/",
];
const NON_RELEASE_PACKAGE_FILES = new Set([
  `${PACKAGE_DIRECTORY}README.md`,
  `${PACKAGE_DIRECTORY}CHANGELOG.md`,
]);
const NON_RELEASE_PACKAGE_DIRECTORIES = [`${PACKAGE_DIRECTORY}test/`];
const RELEASE_TYPES = "feat|fix|deps|perf|revert|refactor";
const CONVENTIONAL_TYPES = `${RELEASE_TYPES}|docs|style|test|build|ci|chore`;

function isReleaseRelevantFile(file) {
  if (RUST_DIRECTORIES.some((directory) => file.startsWith(directory))) {
    return true;
  }

  return (
    file.startsWith(PACKAGE_DIRECTORY) &&
    !NON_RELEASE_PACKAGE_FILES.has(file) &&
    !NON_RELEASE_PACKAGE_DIRECTORIES.some((directory) => file.startsWith(directory))
  );
}

function matchesType(title, types) {
  return new RegExp(`^(?:${types})(?:\\([^()\\r\\n]+\\))?!?:\\s+\\S`, "i").test(
    title,
  );
}

export function validateReleaseMessage(title, files) {
  if (!files.some(isReleaseRelevantFile)) {
    return { valid: true };
  }

  if (
    matchesType(title, RELEASE_TYPES) &&
    !/^deps\(dev\)!?:\s+/i.test(title)
  ) {
    return { valid: true };
  }

  if (matchesType(title, CONVENTIONAL_TYPES)) {
    return {
      valid: false,
      message:
        "Release-relevant env-as-html-data changes require a releasable Conventional Commit title: feat:, fix:, deps:, perf:, revert:, or refactor:.",
    };
  }

  return {
    valid: false,
    message:
      "Release-relevant env-as-html-data changes require a Conventional Commit title with a releasable type: feat:, fix:, deps:, perf:, revert:, or refactor:.",
  };
}

if (import.meta.main) {
  const title = process.env.PR_TITLE ?? "";
  const files = fs
    .readFileSync(0, "utf8")
    .split(/\r?\n/)
    .filter(Boolean);
  const result = validateReleaseMessage(title, files);

  if (!result.valid) {
    console.error(result.message);
    process.exit(1);
  }
}
