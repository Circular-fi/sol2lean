#!/usr/bin/env bash
# anchor-vault upgraded in place on a cluster, under Anchor's TypeScript client
# (docs/upgrade/REPORT.md): the original, then its port over it, then the original again.
#
#   scripts/upgrade-cluster.sh            on a test validator started here, on 127.0.0.1
#   scripts/upgrade-cluster.sh devnet     on devnet: the authority it prints needs 4 SOL of devnet
#
# The program gets an id of ours: its source is built again with it, and so is its port. Keys, builds
# and the validator's ledger stay in $S2L_WORK/upgrade/cluster.
# On the PATH: node, npm, solana and solana-test-validator ≥ 4, cargo-build-sbf ≥ 4.4 (SBPF v3).
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
W="$S2L_WORK/upgrade/cluster"
mkdir -p "$W/crate/src"
chmod 700 "$W"
case "${1:-local}" in
  local) url=http://127.0.0.1:18899 ws=ws://127.0.0.1:18900 ;;
  devnet) url=https://api.devnet.solana.com ws=wss://api.devnet.solana.com ;;
  *) echo "usage: scripts/upgrade-cluster.sh [local|devnet]" >&2; exit 2 ;;
esac
for tool in solana cargo-build-sbf; do
  major=$("$tool" --version | sed -nE "1s/^[a-z-]+ ([0-9]+)\..*/\1/p")
  [ "${major:-0}" -ge 4 ] || { echo "$tool ${major:-?}.x does not know SBPF v3: put a version ≥ 4 first on the PATH" >&2; exit 2; }
done

for k in program authority; do
  [ -f "$W/$k.json" ] || solana-keygen new --no-bip39-passphrase --silent -o "$W/$k.json" > /dev/null
done
id=$(solana-keygen pubkey "$W/program.json")
authority=$(solana-keygen pubkey "$W/authority.json")
# our own configuration: the user's is neither read nor written
printf 'json_rpc_url: "%s"\nwebsocket_url: "%s"\nkeypair_path: "%s"\ncommitment: confirmed\n' "$url" "$ws" "$W/authority.json" > "$W/cli.yml"
# solana says nothing of a file it cannot read, and takes its defaults: mainnet, and the user's own key
seen=$(solana -C "$W/cli.yml" config get | sed -nE 's/^(RPC URL|Keypair Path): ([^ ]+).*/\2/p' | tr '\n' ' ')
[ "$seen" = "$url $W/authority.json " ] || { echo "solana does not read $W/cli.yml: it would use $seen" >&2; exit 2; }

echo "== the original and the port, with the id $id"
cp programs/anchor-vault/Cargo.toml programs/anchor-vault/Cargo.lock "$W/crate/"
sed "s/declare_id!(\"[^\"]*\")/declare_id!(\"$id\")/" programs/anchor-vault/src/lib.rs > "$W/crate/src/lib.rs"
CARGO_TARGET_DIR="$S2L_SBF_TARGET" cargo build-sbf --manifest-path "$W/crate/Cargo.toml" --arch v3 --sbf-out-dir "$W/original" 2>&1 | grep -E "^error|Finished"
cp "$W/original/anchor_vault.so" "$W/original.so"
(cd gen && CARGO_TARGET_DIR="$S2L_GEN_TARGET" cargo build -q --release)
"$S2L_GEN_TARGET/release/s2l-model" "$W/crate" -o "$W/model.json"
trap 'rm -rf "$ROOT/ports/Gen/UpgradeVault"' EXIT
python3 -I tools/s2l_gen.py "$W/model.json" UpgradeVault > /dev/null
sed 's/Gen\.AnchorVault/Gen.UpgradeVault/g' ports/Gen/AnchorVault/Handlers.lean > ports/Gen/UpgradeVault/Handlers.lean
(cd ports && lake build Gen.UpgradeVault.Program | tail -1 \
  && lake exe lean-svm build Gen.UpgradeVault.Program Gen.UpgradeVault.Program.entrypoint -o "$W/port.so" | grep "ELF .so size")

# Anchor's client, as locked in tools/upgrade, without running any install script
export S2L_CLIENT="$S2L_WORK/client"
if ! cmp -s tools/upgrade/package-lock.json "$S2L_CLIENT/package-lock.json" || [ ! -d "$S2L_CLIENT/node_modules" ]; then
  mkdir -p "$S2L_CLIENT"
  cp tools/upgrade/package.json tools/upgrade/package-lock.json "$S2L_CLIENT/"
  (cd "$S2L_CLIENT" && npm ci --ignore-scripts --no-audit --no-fund)
fi

if [ "$url" = http://127.0.0.1:18899 ]; then
  solana-test-validator --ledger "$W/ledger" --reset --quiet --bind-address 127.0.0.1 --rpc-port 18899 --faucet-port 19900 \
    --gossip-port 18001 --dynamic-port-range 18002-18040 --mint "$authority" > "$W/validator.log" 2>&1 &
  validator=$!
  trap 'kill "$validator" 2>/dev/null; rm -rf "$ROOT/ports/Gen/UpgradeVault"' EXIT
  for _ in $(seq 120); do solana -C "$W/cli.yml" slot > /dev/null 2>&1 && break; sleep 0.5; done
fi
sol=$(solana -C "$W/cli.yml" balance | cut -d' ' -f1)
[ "${sol%%.*}" -ge 4 ] || { echo "$authority holds $sol SOL on $url: it needs 4" >&2; exit 2; }
echo "== $url, $(solana -C "$W/cli.yml" cluster-version)"
node tools/upgrade/client.mjs "$url" "$W" tools/upgrade/anchor-vault.idl.json programs/elf/v0/anchor_vault.so "$W/result.json"
