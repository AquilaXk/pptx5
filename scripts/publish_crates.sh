#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

MODE="dry-run"
POLL_TIMEOUT_SECS="${CRATES_IO_POLL_TIMEOUT_SECS:-180}"
POLL_INTERVAL_SECS="${CRATES_IO_POLL_INTERVAL_SECS:-5}"

usage() {
  cat <<'EOF'
Usage: scripts/publish_crates.sh [--list | --dry-run | --execute]

Computes the Kahn topological publish order for all publishable crates in the
pptx5 workspace, failing closed on dependency cycles or dependencies on
publish = false crates.

Modes:
  --list      Print the topological publish order and versions.
  --dry-run   Validate workspace packaging & resolution via cargo publish --workspace --dry-run (default).
  --execute   Publish crates to crates.io in topological order with idempotent skip and index polling.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --list)
      MODE="list"
      shift
      ;;
    --dry-run)
      MODE="dry-run"
      shift
      ;;
    --execute)
      MODE="execute"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

# Compute deterministic Kahn topological publish order from cargo metadata.
ORDERED_ENTRIES=()
while IFS= read -r entry; do
  [[ -n "${entry}" ]] && ORDERED_ENTRIES+=("${entry}")
done < <(
  python3 - <<'PY'
import heapq
import json
import subprocess
import sys

meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        text=True,
    )
)
member_ids = set(meta["workspace_members"])
workspace_pkgs = {
    pkg["name"]: pkg
    for pkg in meta["packages"]
    if pkg["id"] in member_ids
}

publishable = {}
non_publishable = set()
for name, pkg in workspace_pkgs.items():
    publish = pkg.get("publish")
    if publish is not None and len(publish) == 0:
        non_publishable.add(name)
    else:
        publishable[name] = pkg

if not publishable:
    sys.stderr.write("ERROR: no publishable crates found in workspace\n")
    sys.exit(1)

# Fail-closed check: no publishable crate may depend (normal or build) on a publish = false crate.
violations = []
in_degree = {name: 0 for name in publishable}
dependents = {name: [] for name in publishable}

for name, pkg in publishable.items():
    seen_deps = set()
    for dep in pkg.get("dependencies", []):
        kind = dep.get("kind")
        if kind == "dev":
            continue
        dep_name = dep["name"]
        if dep_name in non_publishable:
            violations.append(f"{name} depends on publish=false crate {dep_name} (kind={kind or 'normal'})")
            continue
        if dep_name in publishable and dep_name not in seen_deps:
            seen_deps.add(dep_name)
            dependents[dep_name].append(name)
            in_degree[name] += 1

if violations:
    for v in violations:
        sys.stderr.write(f"ERROR: publishability violation: {v}\n")
    sys.exit(1)

# Kahn's algorithm with deterministic lexicographical tie-breaking.
ready = [name for name, deg in in_degree.items() if deg == 0]
heapq.heapify(ready)
ordered = []

while ready:
    cur = heapq.heappop(ready)
    ordered.append(cur)
    for nxt in sorted(dependents[cur]):
        in_degree[nxt] -= 1
        if in_degree[nxt] == 0:
            heapq.heappush(ready, nxt)

if len(ordered) != len(publishable):
    remaining = sorted(name for name, deg in in_degree.items() if deg > 0)
    sys.stderr.write(f"ERROR: dependency cycle detected among publishable crates: {', '.join(remaining)}\n")
    sys.exit(1)

for name in ordered:
    print(f"{name}\t{publishable[name]['version']}")
PY
)

if [[ ${#ORDERED_ENTRIES[@]} -eq 0 ]]; then
  echo "ERROR: topological sort yielded 0 publishable crates" >&2
  exit 1
fi

crates_io_has_version() {
  local crate_name="$1"
  local version="$2"
  local lower
  lower="$(printf '%s' "${crate_name}" | tr '[:upper:]' '[:lower:]')"
  local len="${#lower}"
  local prefix=""
  if [[ "${len}" -eq 1 ]]; then
    prefix="1"
  elif [[ "${len}" -eq 2 ]]; then
    prefix="2"
  elif [[ "${len}" -eq 3 ]]; then
    prefix="3/${lower:0:1}"
  else
    prefix="${lower:0:2}/${lower:2:2}"
  fi

  local body=""
  if ! body="$(curl -fsS --max-time 10 --user-agent "pptx5-publish-crates" "https://index.crates.io/${prefix}/${lower}" 2>/dev/null)"; then
    return 1
  fi

  python3 - "${version}" "${body}" <<'PY'
import json, sys
target = sys.argv[1]
for line in sys.argv[2].splitlines():
    line = line.strip()
    if not line:
        continue
    try:
        rec = json.loads(line)
    except json.JSONDecodeError:
        continue
    if rec.get("vers") == target:
        sys.exit(0)
sys.exit(1)
PY
}

wait_for_crates_io_index() {
  local crate_name="$1"
  local version="$2"
  local elapsed=0
  while (( elapsed < POLL_TIMEOUT_SECS )); do
    if crates_io_has_version "${crate_name}" "${version}"; then
      echo "INDEX_VISIBLE ${crate_name} ${version} (${elapsed}s)"
      return 0
    fi
    sleep "${POLL_INTERVAL_SECS}"
    elapsed=$(( elapsed + POLL_INTERVAL_SECS ))
  done
  echo "ERROR: timed out after ${POLL_TIMEOUT_SECS}s waiting for ${crate_name} ${version} on crates.io index" >&2
  return 1
}

print_order() {
  local idx=1
  for entry in "${ORDERED_ENTRIES[@]}"; do
    IFS=$'\t' read -r crate_name version <<< "${entry}"
    printf '%d. %s %s\n' "${idx}" "${crate_name}" "${version}"
    idx=$(( idx + 1 ))
  done
}

case "${MODE}" in
  list)
    echo "PUBLISH_ORDER crates=${#ORDERED_ENTRIES[@]}"
    print_order
    ;;
  dry-run)
    echo "PUBLISH_DRY_RUN crates=${#ORDERED_ENTRIES[@]}"
    print_order
    cargo publish --workspace --dry-run --locked
    echo "PUBLISH_DRY_RUN=PASS crates=${#ORDERED_ENTRIES[@]}"
    ;;
  execute)
    if [[ -z "${CARGO_REGISTRY_TOKEN:-}" ]]; then
      echo "ERROR: CARGO_REGISTRY_TOKEN must be set for --execute" >&2
      exit 1
    fi
    if ! command -v curl >/dev/null 2>&1; then
      echo "ERROR: curl is required for crates.io index polling" >&2
      exit 1
    fi

    echo "PUBLISH_EXECUTE crates=${#ORDERED_ENTRIES[@]}"
    print_order
    for entry in "${ORDERED_ENTRIES[@]}"; do
      IFS=$'\t' read -r crate_name version <<< "${entry}"
      if crates_io_has_version "${crate_name}" "${version}"; then
        echo "SKIP ${crate_name} ${version} (already present on crates.io)"
        continue
      fi
      echo "PUBLISHING ${crate_name} ${version}"
      cargo publish -p "${crate_name}" --locked
      wait_for_crates_io_index "${crate_name}" "${version}"
    done
    echo "PUBLISH_EXECUTE=PASS crates=${#ORDERED_ENTRIES[@]}"
    ;;
esac
