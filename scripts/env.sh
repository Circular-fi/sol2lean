# Shared settings, sourced by every script. Each can be overridden from the environment.
#   S2L_WORK          build outputs, mutant copies and agent workspaces (default ~/.cache/sol2lean)
#   CARGO_TARGET_DIR  the harness build (default $S2L_WORK/harness-target)
#   S2L_GEN_TARGET    the model builder's build (default $S2L_WORK/gen-target)
#   S2L_SBF_TARGET    `cargo build-sbf` of the original programs (default $S2L_WORK/sbf-target)
#   RPC_URL           Solana RPC for the captures (default: the public mainnet endpoint)
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export S2L_WORK="${S2L_WORK:-${XDG_CACHE_HOME:-$HOME/.cache}/sol2lean}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$S2L_WORK/harness-target}"
export S2L_GEN_TARGET="${S2L_GEN_TARGET:-$S2L_WORK/gen-target}"
export S2L_SBF_TARGET="${S2L_SBF_TARGET:-$S2L_WORK/sbf-target}"
export PATH="$HOME/.elan/bin:$PATH"
mkdir -p "$S2L_WORK"

# fetch_at <url> <dir> <commit>: the repository's tree at one commit, without its history
# (`git fetch --depth 1` of that commit). An existing clone that has the commit is reused.
fetch_at() {
  local url="$1" dir="$2" commit="$3"
  if [ ! -d "$dir/.git" ]; then
    git init -q "$dir"
    git -C "$dir" remote add origin "$url"
  fi
  if ! git -C "$dir" cat-file -e "$commit^{commit}" 2>/dev/null; then
    git -C "$dir" fetch -q --depth 1 origin "$commit"
  fi
  git -C "$dir" -c advice.detachedHead=false checkout -q "$commit"
}
