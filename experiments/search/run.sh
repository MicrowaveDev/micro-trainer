#!/usr/bin/env bash
# Use a clean export of Memora. Never source project .env files.
set -euo pipefail
umask 077
cd "$(dirname "$0")/../.."
root=$PWD
source_repo=$(cd "${1:?pass the Memora git checkout}" && pwd)
contracts=$(cd "${2:-contracts}" && pwd)
mkdir -p .local
scratch=$(mktemp -d "$root/.local/m.XXXXXX")
cleanup() {
  if [[ -f "$scratch/pg/postmaster.pid" ]]; then
    pg_ctl -D "$scratch/pg" -m immediate -w stop >/dev/null || return
  fi
  rm -rf "$scratch"
}
trap cleanup EXIT
case ${MT_SEARCH_REPLAY:-legacy} in
  legacy) revision=e34f9dbaac242ec6d0331d1975edff68fd3accd2 ;;
  filtered) revision=6847a1debd5d863f5f6fa0f644c0325df920421f ;;
  prepared) revision=621604e3afa0411da2e083277f28b9f7d52ce85f ;;
  *) echo "Expected legacy, filtered or prepared" >&2; exit 1 ;;
esac
git -C "$source_repo" archive "$revision" src prisma package.json pnpm-lock.yaml prisma.config.ts tsconfig.json | tar -xf - -C "$scratch"
cp experiments/search/server.mjs "$scratch/"
if [[ -n ${3:-} ]]; then cp "$3" "$scratch/replay.jsonl"; fi
cargo build --manifest-path crates/memora-client/Cargo.toml --example compare
target=$(cargo metadata --format-version 1 --no-deps --manifest-path crates/memora-client/Cargo.toml | node -pe 'JSON.parse(require("fs").readFileSync(0)).target_directory')
env -i MT_SEARCH_REPLAY="${MT_SEARCH_REPLAY:-legacy}" LC_ALL=C HOME="$HOME" PATH="$PATH" bash -eu -o pipefail -s -- "$scratch" "$contracts" "$target/debug/examples/compare" "${4:-}" "${5:-tiny.bin}" "$root/src-tauri/target/debug/micro-trainer" <<'ISOLATED'
cd "$1"
pnpm install --offline --frozen-lockfile >/dev/null
DATABASE_URL=postgresql://unused@127.0.0.1:1/db pnpm prisma:generate >/dev/null
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=TrainerTestCA -addext basicConstraints=critical,CA:TRUE -keyout ca.key -out ca.pem 2>/dev/null
openssl req -new -newkey rsa:2048 -nodes -subj /CN=127.0.0.1 -keyout leaf.key -out leaf.csr 2>/dev/null
printf 'subjectAltName=IP:127.0.0.1\nbasicConstraints=CA:FALSE\n' > leaf.ext
openssl x509 -req -in leaf.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 1 -out leaf.pem -extfile leaf.ext
initdb -U trainer -D pg -A trust --locale=C -E UTF8 >/dev/null
pg_ctl -D pg -l pg.log -o "-h '' -k '$PWD'" -w start >/dev/null
for file in prisma/migrations/*/migration.sql; do
  psql -X -v ON_ERROR_STOP=1 -U trainer -h "$PWD" -d postgres -f "$file" >/dev/null
done
node --import tsx server.mjs "$2" "$3" "$4" "$5" "$6"
ISOLATED
