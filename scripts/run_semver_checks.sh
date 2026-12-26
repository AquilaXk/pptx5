#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

PRINT_PLAN=0
EXPLICIT_RELEASE_TYPE="${SEMVER_RELEASE_TYPE:-}"
OVERRIDE_BASELINE_REV="${SEMVER_BASELINE_REV:-}"
BASELINE_FILE="docs/api/semver-baseline.txt"

usage() {
  cat <<'EOF'
Usage: scripts/run_semver_checks.sh [--print-plan] [--release-type <major|minor|patch>] [--baseline-rev <rev>]

Runs cargo-semver-checks across all publishable library crates in the pptx5 workspace.
Automatically selects crates.io as the baseline once a crate is published, or falls back
to a prior git baseline (origin/<BASE_REF> on PRs, latest v* tag != HEAD, or
docs/api/semver-baseline.txt != HEAD).

Governance guards (Fail-Closed):
  - Forbids same-commit self-check bypass (baseline SHA == HEAD).
  - Forbids in-place baseline SHA advances within the same X.Y.Z version.
  - Requires a non-empty '### Breaking Changes' section under '## [X.Y.Z]' in CHANGELOG.md
    for any breaking version bump (0.x -> 0.(x+1) or X.y -> (X+1).0) or baseline advance.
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
      EXPLICIT_RELEASE_TYPE="$2"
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

if [[ -n "${EXPLICIT_RELEASE_TYPE}" ]]; then
  case "${EXPLICIT_RELEASE_TYPE}" in
    major|minor|patch) ;;
    *)
      echo "ERROR: unsupported --release-type '${EXPLICIT_RELEASE_TYPE}' (expected major|minor|patch)" >&2
      exit 2
      ;;
  esac
fi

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

HEAD_SHA="$(git rev-parse HEAD)"

# Resolve prior git baseline for pre-publish crates (never silently selecting HEAD).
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
      local pr_sha
      pr_sha="$(git rev-parse "origin/${base_ref}^{commit}")"
      if [[ "${pr_sha}" != "${HEAD_SHA}" ]]; then
        printf 'origin/%s\n' "${base_ref}"
        return 0
      fi
    fi
  fi

  while IFS= read -r tag; do
    [[ -z "${tag}" ]] && continue
    if git rev-parse --verify --quiet "${tag}^{commit}" >/dev/null; then
      local tag_sha
      tag_sha="$(git rev-parse "${tag}^{commit}")"
      if [[ "${tag_sha}" != "${HEAD_SHA}" ]]; then
        printf '%s\n' "${tag}"
        return 0
      fi
    fi
  done < <(git tag --list 'v*' --sort=-v:refname || true)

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

  echo "ERROR: could not resolve git semver baseline (no PR base ref, no prior v* tag, and missing ${BASELINE_FILE})" >&2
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

if [[ "${GIT_BASELINE_SHA}" == "${HEAD_SHA}" ]]; then
  echo "ERROR: SemVer baseline commit ${GIT_BASELINE_SHA} equals HEAD — same-commit bypass is forbidden" >&2
  exit 1
fi

# SemVer governance guard:
# 1. Verify workspace version matches CHANGELOG.md.
# 2. Forbid in-place baseline SHA advances within the same X.Y.Z version across
#    the entire range baseline_sha..HEAD (and uncommitted edits), not just HEAD.
# 3. Require a non-empty '### Breaking Changes' section in CHANGELOG.md naming the
#    affected breaking crates for any breaking version bump (0.x -> 0.(x+1) or
#    X.y -> (X+1).0) or intentional baseline advance.
# 4. Scope '--release-type major' ONLY to crates explicitly named in
#    '### Breaking Changes'; all other crates run '--release-type minor' (208 real checks).
POLICY_LINE="$(
  python3 - "${BASELINE_FILE}" "${GIT_BASELINE_SHA}" "${HEAD_SHA}" "${CRATES[*]}" <<'PY'
import pathlib, re, subprocess, sys

baseline_path = pathlib.Path(sys.argv[1])
baseline_sha = sys.argv[2]
head_sha = sys.argv[3]
all_crates = [c for c in sys.argv[4].split() if c]

def parse_semver(v: str):
    parts = [int(x) for x in v.split(".")]
    return (parts[0], parts[1], parts[2])

def is_breaking_bump(old_v: str, new_v: str) -> bool:
    o = parse_semver(old_v)
    n = parse_semver(new_v)
    if n <= o:
        return False
    if o[0] == 0:
        return n[0] > 0 or n[1] > o[1]
    return n[0] > o[0]

def extract_changelog_section(changelog: str, ver: str) -> str | None:
    m = re.search(rf"^## \[{re.escape(ver)}\][^\n]*\n([\s\S]*?)(?=^## \[|\Z)", changelog, flags=re.M)
    return m.group(1) if m else None

def extract_breaking_changes_body(section: str) -> str | None:
    m = re.search(r"^### Breaking Changes\s*\n([\s\S]*?)(?=^### |\Z)", section, flags=re.M)
    if not m:
        return None
    body = m.group(1)
    bullets = [ln.strip() for ln in body.splitlines() if ln.strip().startswith("-")]
    return body if bullets else None

def extract_breaking_crates(body: str, crates: list[str]) -> list[str]:
    found = []
    for c in crates:
        pat = rf"(?<![A-Za-z0-9_-])(?:{re.escape(c)}|{re.escape(c.replace('-', '_'))})(?![A-Za-z0-9_-])"
        if re.search(pat, body):
            found.append(c)
    return found

def parse_baseline_txt(txt: str):
    m_bv = re.search(r"^#\s*baseline-version:\s*([0-9]+\.[0-9]+\.[0-9]+)\s*$", txt, flags=re.M)
    sha = next(
        (ln.strip() for ln in txt.splitlines() if ln.strip() and not ln.strip().startswith("#")),
        "",
    )
    return (m_bv.group(1) if m_bv else None, sha)

def validate_baseline_transition(prev_txt: str, next_txt: str, changelog: str, context: str):
    prev_ver, prev_sha = parse_baseline_txt(prev_txt)
    next_ver, next_sha = parse_baseline_txt(next_txt)
    if not next_ver:
        sys.stderr.write(
            f"ERROR: {baseline_path} ({context}) must declare '# baseline-version: X.Y.Z'\n"
        )
        sys.exit(1)
    if prev_ver and prev_ver == next_ver and prev_sha != next_sha:
        sys.stderr.write(
            f"ERROR: forbidden in-place SemVer baseline advance within the same version {next_ver} "
            f"({prev_sha[:8]} -> {next_sha[:8]}, {context}). Bump workspace version and document '### Breaking Changes' in CHANGELOG.md.\n"
        )
        sys.exit(1)
    if prev_sha != next_sha and parse_semver(next_ver) >= (0, 9, 0):
        bsec = extract_changelog_section(changelog, next_ver) or ""
        if extract_breaking_changes_body(bsec) is None:
            sys.stderr.write(
                f"ERROR: advancing {baseline_path} to {next_ver} ({context}) requires a non-empty '### Breaking Changes' section in CHANGELOG.md\n"
            )
            sys.exit(1)

cargo_toml = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
m_ver = re.search(r'^\[workspace\.package\][\s\S]*?^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"', cargo_toml, flags=re.M)
if not m_ver:
    sys.stderr.write("ERROR: could not read [workspace.package].version from Cargo.toml\n")
    sys.exit(1)
ws_ver = m_ver.group(1)

changelog_path = pathlib.Path("CHANGELOG.md")
if not changelog_path.is_file():
    sys.stderr.write("ERROR: CHANGELOG.md is missing\n")
    sys.exit(1)
changelog = changelog_path.read_text(encoding="utf-8")
ws_section = extract_changelog_section(changelog, ws_ver)
if ws_section is None:
    sys.stderr.write(f"ERROR: workspace version {ws_ver} has no matching '## [{ws_ver}]' entry in CHANGELOG.md\n")
    sys.exit(1)

base_ver = ws_ver
if baseline_path.is_file():
    base_txt = baseline_path.read_text(encoding="utf-8")
    parsed_bv, _ = parse_baseline_txt(base_txt)
    if not parsed_bv:
        sys.stderr.write(
            f"ERROR: {baseline_path} must declare '# baseline-version: X.Y.Z' matching a documented CHANGELOG.md entry\n"
        )
        sys.exit(1)
    base_ver = parsed_bv
    if extract_changelog_section(changelog, base_ver) is None:
        sys.stderr.write(
            f"ERROR: {baseline_path} baseline-version {base_ver} is not documented in CHANGELOG.md\n"
        )
        sys.exit(1)

    # Check every commit in baseline_sha..HEAD that touched baseline_path (catches multi-commit branches),
    # plus any uncommitted local modification to baseline_path.
    range_commits = subprocess.check_output(
        ["git", "rev-list", "--reverse", f"{baseline_sha}..{head_sha}", "--", str(baseline_path)],
        text=True,
    ).splitlines()
    for c in range_commits:
        try:
            prev_c_txt = subprocess.check_output(
                ["git", "show", f"{c}^:{baseline_path.as_posix()}"],
                stderr=subprocess.DEVNULL,
                text=True,
            )
        except subprocess.CalledProcessError:
            prev_c_txt = None
        curr_c_txt = subprocess.check_output(
            ["git", "show", f"{c}:{baseline_path.as_posix()}"], text=True
        )
        if prev_c_txt is not None:
            validate_baseline_transition(prev_c_txt, curr_c_txt, changelog, f"commit {c[:12]}")

    # Also compare baseline_sha's copy directly against current working tree in case of rebase/squash.
    try:
        at_base_txt = subprocess.check_output(
            ["git", "show", f"{baseline_sha}:{baseline_path.as_posix()}"],
            stderr=subprocess.DEVNULL,
            text=True,
        )
    except subprocess.CalledProcessError:
        at_base_txt = None
    if at_base_txt is not None and at_base_txt != base_txt:
        validate_baseline_transition(at_base_txt, base_txt, changelog, f"range {baseline_sha[:12]}..working-tree")

    dirty_diff = subprocess.check_output(
        ["git", "diff", "HEAD", "--", str(baseline_path)], text=True
    )
    if dirty_diff.strip():
        head_txt = subprocess.check_output(
            ["git", "show", f"HEAD:{baseline_path.as_posix()}"], text=True
        )
        validate_baseline_transition(head_txt, base_txt, changelog, "working-tree")

# Determine whether baseline commit Cargo.toml version is strictly older across a breaking boundary.
base_cargo = subprocess.check_output(
    ["git", "show", f"{baseline_sha}:Cargo.toml"], text=True
)
m_bc = re.search(r'^\[workspace\.package\][\s\S]*?^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"', base_cargo, flags=re.M)
baseline_crate_ver = m_bc.group(1) if m_bc else base_ver

breaking_crates: list[str] = []
if is_breaking_bump(baseline_crate_ver, ws_ver):
    breaking_body = extract_breaking_changes_body(ws_section)
    if breaking_body is None:
        sys.stderr.write(
            f"ERROR: breaking version bump {baseline_crate_ver} -> {ws_ver} requires a non-empty "
            f"'### Breaking Changes' subsection under '## [{ws_ver}]' in CHANGELOG.md\n"
        )
        sys.exit(1)
    breaking_crates = extract_breaking_crates(breaking_body, all_crates)
    if not breaking_crates:
        sys.stderr.write(
            f"ERROR: '### Breaking Changes' under '## [{ws_ver}]' in CHANGELOG.md must name at least one "
            f"affected workspace crate ({', '.join(all_crates)})\n"
        )
        sys.exit(1)
    effective_release_type = "major"
else:
    effective_release_type = "minor"

sys.stderr.write(
    f"SEMVER_GOVERNANCE_POLICY=PASS workspace_version={ws_ver} baseline_version={baseline_crate_ver} "
    f"baseline_sha={baseline_sha[:12]} head_sha={head_sha[:12]} derived_release_type={effective_release_type} "
    f"breaking_crates={','.join(breaking_crates) if breaking_crates else 'none'}\n"
)
print(f"{effective_release_type}|{','.join(breaking_crates)}")
PY
)"

DERIVED_RELEASE_TYPE="${POLICY_LINE%%|*}"
BREAKING_CRATES_CSV="${POLICY_LINE#*|}"
RELEASE_TYPE="${EXPLICIT_RELEASE_TYPE:-${DERIVED_RELEASE_TYPE}}"

crate_release_type() {
  local crate_name="$1"
  if [[ -n "${EXPLICIT_RELEASE_TYPE}" ]]; then
    printf '%s\n' "${EXPLICIT_RELEASE_TYPE}"
    return 0
  fi
  if [[ "${DERIVED_RELEASE_TYPE}" == "major" && ",${BREAKING_CRATES_CSV}," == *",${crate_name},"* ]]; then
    printf 'major\n'
  else
    printf 'minor\n'
  fi
}

if [[ "${PRINT_PLAN}" -eq 1 ]]; then
  echo "SEMVER_PLAN crates=${#CRATES[@]} release_type=${RELEASE_TYPE} breaking_crates=${BREAKING_CRATES_CSV:-none} git_baseline_ref=${GIT_BASELINE_REF} git_baseline_sha=${GIT_BASELINE_SHA}"
fi

if [[ "${PRINT_PLAN}" -eq 0 ]]; then
  if ! cargo semver-checks --version >/dev/null 2>&1; then
    echo "ERROR: cargo-semver-checks is not installed (install via: cargo install cargo-semver-checks --locked)" >&2
    exit 1
  fi
fi

MINOR_CHECKED=0
MAJOR_CHECKED=0
for crate in "${CRATES[@]}"; do
  crate_rt="$(crate_release_type "${crate}")"
  if [[ "${crate_rt}" == "major" ]]; then
    MAJOR_CHECKED=$((MAJOR_CHECKED + 1))
  else
    MINOR_CHECKED=$((MINOR_CHECKED + 1))
  fi
  if is_published_on_crates_io "${crate}"; then
    mode="crates-io"
    cmd=(cargo semver-checks check-release --package "${crate}" --release-type "${crate_rt}")
  else
    mode="git-baseline"
    cmd=(cargo semver-checks check-release --package "${crate}" --release-type "${crate_rt}" --baseline-rev "${GIT_BASELINE_REF}")
  fi

  if [[ "${PRINT_PLAN}" -eq 1 ]]; then
    printf '  - crate=%s release_type=%s mode=%s cmd=%s\n' "${crate}" "${crate_rt}" "${mode}" "${cmd[*]}"
  else
    echo ">>> [${mode}] ${cmd[*]}"
    "${cmd[@]}"
  fi
done

if [[ "${PRINT_PLAN}" -eq 0 ]]; then
  echo "SEMVER_CHECKS=PASS crates=${#CRATES[@]} minor_checked=${MINOR_CHECKED} major_checked=${MAJOR_CHECKED} breaking_crates=${BREAKING_CRATES_CSV:-none} baseline_sha=${GIT_BASELINE_SHA}"
fi
