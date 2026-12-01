#!/usr/bin/env bash
#
# Refresh buildpacks/static-web-server/inventory.toml against the latest
# Caddy release on GitHub. Also updates the WEB_SERVER_VERSION constant
# in src/main.rs and writes a one-line changelog entry.
#
# The pinned checksums come from GitHub's release-asset `digest` field,
# which GitHub computes server-side at upload. That gives us a trust
# anchor independent of upstream's own `caddy_<v>_checksums.txt` file.
#
# Always rewrites inventory.toml as a pure projection of upstream state.
# When nothing changed, all three edited files are byte-identical to
# their committed versions and the downstream caller (e.g.
# peter-evans/create-pull-request) opens no PR.
#
# Required tools: gh, jq, awk.
# Optional env: GH_TOKEN (or GITHUB_TOKEN), to avoid the unauthenticated
# GitHub API rate limit. gh picks these up automatically.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
INVENTORY="${REPO_ROOT}/buildpacks/static-web-server/inventory.toml"
MAIN_RS="${REPO_ROOT}/buildpacks/static-web-server/src/main.rs"
CHANGELOG="${REPO_ROOT}/buildpacks/static-web-server/CHANGELOG.md"
UPSTREAM_REPO="caddyserver/caddy"

# Architectures we ship in inventory.toml. The order is preserved when
# the file is rewritten.
ARCHES=(amd64 arm64)

main() {
    local release_json new old
    release_json="$(gh api "repos/${UPSTREAM_REPO}/releases/latest")"
    new="$(jq -er '.tag_name | sub("^v"; "")' <<<"$release_json")" || {
        echo "Failed to read latest Caddy version from upstream." >&2
        exit 1
    }

    old="$(awk -F'"' '/^version = / { print $2; exit }' "$INVENTORY")"

    echo "Latest upstream Caddy is v${new} (currently pinned: v${old:-unknown})."

    # Rewrite inventory.toml from upstream. For each arch we ship,
    # extract the matching asset's browser_download_url + digest.
    {
        local first=1
        for arch in "${ARCHES[@]}"; do
            local tarball="caddy_${new}_linux_${arch}.tar.gz"
            local url digest
            read -r url digest < <(jq -er --arg name "$tarball" '
                .assets[]
                | select(.name == $name)
                | "\(.browser_download_url) \(.digest)"
            ' <<<"$release_json") || {
                echo "No release asset named ${tarball} with both browser_download_url and digest." >&2
                exit 1
            }
            if (( first )); then first=0; else echo; fi
            cat <<EOF
[[artifacts]]
version = "${new}"
os = "linux"
arch = "${arch}"
url = "${url}"
checksum = "${digest}"
EOF
        done
    } > "$INVENTORY"

    # Update the WEB_SERVER_VERSION constant in main.rs to match.
    # Idempotent: if the constant already equals ${new}, the rewrite is
    # a no-op.
    local updated_main_rs
    updated_main_rs="$(awk -v ver="$new" '
        /^pub\(crate\) const WEB_SERVER_VERSION:/ {
            print "pub(crate) const WEB_SERVER_VERSION: &str = \"" ver "\";"
            next
        }
        { print }
    ' "$MAIN_RS")"
    printf '%s\n' "$updated_main_rs" > "$MAIN_RS"

    # Add a changelog entry under the `### Changed` heading of [Unreleased]
    # (creating the heading if it's missing), but only when the version
    # actually changed. Otherwise a re-run on an already-current inventory
    # would inject a duplicate entry and trick create-pull-request into
    # opening a no-op PR.
    if [[ "$old" != "$new" ]]; then
        local has_changed_heading=0 updated_changelog
        if awk '
            /^## \[Unreleased\]$/ { in_unreleased = 1; next }
            /^## / { in_unreleased = 0 }
            in_unreleased && /^### Changed$/ { found = 1 }
            END { exit !found }
        ' "$CHANGELOG"; then
            has_changed_heading=1
        fi
        updated_changelog="$(awk -v ver="$new" -v has_changed_heading="$has_changed_heading" '
            BEGIN { entry = "- Update Caddy web server version to " ver "." }
            # Entry goes first in the section, after the blank line that
            # follows the heading.
            after_heading {
                after_heading = 0
                if ($0 == "") {
                    print
                    print entry
                    next
                }
                print ""
                print entry
                print ""
            }
            /^## \[Unreleased\]$/ && !done {
                in_unreleased = 1
                print
                if (!has_changed_heading) {
                    print ""
                    print "### Changed"
                    print ""
                    print entry
                    done = 1
                }
                next
            }
            /^## / { in_unreleased = 0 }
            in_unreleased && has_changed_heading && /^### Changed$/ && !done {
                print
                after_heading = 1
                done = 1
                next
            }
            { print }
        ' "$CHANGELOG")"
        printf '%s\n' "$updated_changelog" > "$CHANGELOG"
    fi

    # Expose old/new versions so the workflow can include them in the PR
    # title, commit message, and body.
    if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
        {
            echo "old_version=${old}"
            echo "new_version=${new}"
        } >> "$GITHUB_OUTPUT"
    fi
}

main "$@"
