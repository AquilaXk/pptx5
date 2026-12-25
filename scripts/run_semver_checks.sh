#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

PRINT_PLAN=0
RELEASE_TYPE="${SEMVER_RELEASE_TYPE:-minor}"
OVERRIDE_BASELINE_REV="${SEMVER_BASELINE_REV:-}"
BASELINE_FILE="docs/api/semver-baseline.txt"

usage() {
  cat <<'EOF'
Usage: scripts/run_semver_checks.sh [--print-plan] [--release-type <major|minor|patch>] [--baseline-rev <rev>]

Runs cargo-semver-checks across all publishable library crates in the pptx5 workspace.
Automatically selects crates.io as the baseline once a crate is published, or falls back
to a git baseline (origin/<BASE_REF> on PRs, latest v* tag, or docs/api/semver-baseline.txt).
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --print-plan)
      PRINT_PLAN=1
      shift
      ;;
    --release-type)
      if [[ $# -lt 2 ]]; then
        echo "ERROR: --release-type requires a value" >&2
        exit 2
      fi
      RELEASE_TYPE="$2"
      shift 2
      ;;
    --baseline-rev)
      if [[ $# -lt 2 ]]; then
        echo "ERROR: --baseline-rev requires a value" >&2
        exit 2
      fi
      OVERRIDE_BASELINE_REV="$2"
      shift 2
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

case "${RELEASE_TYPE}" in
  major|minor|patch) ;;
  *)
    echo "ERROR: unsupported --release-type '${RELEASE_TYPE}' (expected major|minor|patch)" >&2
    exit 2
    ;;
esac

# Discover all publishable library crates from cargo metadata (facade pptx5 first, then sorted).
CRATES=()
while IFS= read -r crate_name; do
  [[ -n "${crate_name}" ]] && CRATES+=("${crate_name}")
done < <(
  python3 - <<'PY'
import json, subprocess, sys

meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        text=True,
    )
)
members = set(meta["workspace_members"])
crates = []
for pkg in meta["packages"]:
    if pkg["id"] not in members:
        continue
    publish = pkg.get("publish")
    if publish is not None and len(publish) == 0:
        continue
    has_lib = any(
        any(k in ("lib", "rlib") for k in t.get("kind", []))
        for t in pkg.get("targets", [])
    )
    if has_lib:
        crates.append(pkg["name"])

crates.sort(key=lambda name: (0 if name == "pptx5" else 1, name))
if not crates:
    sys.stderr.write("ERROR: no publishable library crates found\n")
    sys.exit(1)
for name in crates:
    print(name)
PY
)

if [[ ${#CRATES[@]} -eq 0 ]]; then
  echo "ERROR: no publishable library crates discovered" >&2
  exit 1
fi

# Resolve git fallback baseline for pre-publish crates.
resolve_git_baseline() {
  if [[ -n "${OVERRIDE_BASELINE_REV}" ]]; then
    if git rev-parse --verify --quiet "${OVERRIDE_BASELINE_REV}^{commit}" >/dev/null; then
      printf '%s\n' "${OVERRIDE_BASELINE_REV}"
      return 0
    fi
    echo "ERROR: specified baseline rev '${OVERRIDE_BASELINE_REV}' is not a valid commit" >&2
    return 1
  fi

  local event_name="${GITHUB_EVENT_NAME:-}"
  local base_ref="${BASE_REF:-${GITHUB_BASE_REF:-}}"
  if [[ "${event_name}" == "pull_request" && -n "${base_ref}" ]]; then
    if git rev-parse --verify --quiet "origin/${base_ref}^{commit}" >/dev/null; then
      printf 'origin/%s\n' "${base_ref}"
      return 0
    fi
  fi

  local latest_tag=""
  latest_tag="$(git tag --list 'v*' --sort=-v:refname | head -n 1 || true)"
  if [[ -n "${latest_tag}" ]] && git rev-parse --verify --quiet "${latest_tag}^{commit}" >/dev/null; then
    printf '%s\n' "${latest_tag}"
    return 0
  fi

  if [[ -f "${BASELINE_FILE}" ]]; then
    local file_rev=""
    file_rev="$(grep -Ev '^[[:space:]]*(#|$)' "${BASELINE_FILE}" | head -n 1 | tr -d '[:space:]')"
    if [[ -n "${file_rev}" ]] && git rev-parse --verify --quiet "${file_rev}^{commit}" >/dev/null; then
      printf '%s\n' "${file_rev}"
      return 0
    fi
    echo "ERROR: invalid or unknown commit '${file_rev}' in ${BASELINE_FILE}" >&2
    return 1
  fi

  echo "ERROR: could not resolve git semver baseline (no PR base ref, no v* tag, and missing ${BASELINE_FILE})" >&2
  return 1
}

# Check whether a crate already has a non-yanked release in the crates.io sparse index.
is_published_on_crates_io() {
  local crate_name="$1"
  if [[ -n "${OVERRIDE_BASELINE_REV}" || "${SEMVER_FORCE_GIT_BASELINE:-0}" == "1" ]]; then
    return 1
  fi
  if ! command -v curl >/dev/null 2>&1; then
    return 1
  fi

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
  if ! body="$(curl -fsS --max-time 5 --user-agent "pptx5-semver-checks" "https://index.crates.io/${prefix}/${lower}" 2>/dev/null)"; then
    return 1
  fi

  python3 - "${body}" <<'PY'
import json, sys
for line in sys.argv[1].splitlines():
    line = line.strip()
    if not line:
        continue
    try:
        rec = json.loads(line)
    except json.JSONDecodeError:
        continue
    if not rec.get("yanked", False):
        sys.exit(0)
sys.exit(1)
PY
}

GIT_BASELINE_REF="$(resolve_git_baseline)"
GIT_BASELINE_SHA="$(git rev-parse "${GIT_BASELINE_REF}^{commit}")"

# SemVer governance guard: verify docs/api/semver-baseline.txt version boundary matches
# Cargo.toml [workspace.package].version AND is documented in CHANGELOG.md (no silent resets).
verify_semver_governance_policy() {
  python3 - "${BASELINE_FILE}" <<'PY'
import pathlib, re, sys

baseline_path = pathlib.Path(sys.argv[1])
cargo_toml = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
m_ver = re.search(r'^\[workspace\.package\][\s\S]*?^version\s*=\s*"([^"]+)"', cargo_toml, flags=re.M)
if not m_ver:
    sys.stderr.write("ERROR: could not read [workspace.package].version from Cargo.toml\n")
    sys.exit(1)
ws_ver = m_ver.group(1)

changelog_path = pathlib.Path("CHANGELOG.md")
if not changelog_path.is_file():
    sys.stderr.write("ERROR: CHANGELOG.md is missing\n")
    sys.exit(1)
changelog = changelog_path.read_text(encoding="utf-8")
if not re.search(rf"^## \[{re.escape(ws_ver)}\]", changelog, flags=re.M):
    sys.stderr.write(
        f"ERROR: workspace version {ws_ver} has no matching '## [{ws_ver}]' entry in CHANGELOG.md\n"
    )
    sys.exit(1)

if baseline_path.is_file():
    base_txt = baseline_path.read_text(encoding="utf-8")
    m_bv = re.search(r"^#\s*baseline-version:\s*([0-9]+\.[0-9]+\.[0-9]+)\s*$", base_txt, flags=re.M)
    if not m_bv:
        sys.stderr.write(
            f"ERROR: {baseline_path} must declare '# baseline-version: X.Y.Z' matching a documented CHANGELOG.md entry\n"
        )
        sys.exit(1)
    base_ver = m_bv.group(1)
    if not re.search(rf"^## \[{re.escape(base_ver)}\]", changelog, flags=re.M):
        sys.stderr.write(
            f"ERROR: {baseline_path} baseline-version {base_ver} is not documented in CHANGELOG.md (silent baseline reset forbidden)\n"
        )
        sys.exit(1)
    print(f"SEMVER_GOVERNANCE_POLICY=PASS workspace_version={ws_ver} baseline_version={base_ver}")
PY
}
verify_semver_governance_policy

if [[ "${PRINT_PLAN}" -eq 1 ]]; then
  echo "SEMVER_PLAN crates=${#CRATES[@]} release_type=${RELEASE_TYPE} git_baseline_ref=${GIT_BASELINE_REF} git_baseline_sha=${GIT_BASELINE_SHA}"
fi

if [[ "${PRINT_PLAN}" -eq 0 ]]; then
  if ! cargo semver-checks --version >/dev/null 2>&1; then
    echo "ERROR: cargo-semver-checks is not installed (install via: cargo install cargo-semver-checks --locked)" >&2
    exit 1
  fi
fi

for crate in "${CRATES[@]}"; do
  if is_published_on_crates_io "${crate}"; then
    mode="crates-io"
    cmd=(cargo semver-checks check-release --package "${crate}" --release-type "${RELEASE_TYPE}")
  else
    mode="git-baseline"
    cmd=(cargo semver-checks check-release --package "${crate}" --release-type "${RELEASE_TYPE}" --baseline-rev "${GIT_BASELINE_REF}")
  fi

  if [[ "${PRINT_PLAN}" -eq 1 ]]; then
    printf '  - crate=%s mode=%s cmd=%s\n' "${crate}" "${mode}" "${cmd[*]}"
  else
    echo ">>> [${mode}] ${cmd[*]}"
    "${cmd[@]}"
  fi
done

if [[ "${PRINT_PLAN}" -eq 0 ]]; then
  echo "SEMVER_CHECKS=PASS crates=${#CRATES[@]} release_type=${RELEASE_TYPE}"
fi
