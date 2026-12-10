#!/bin/sh
set -eu
check=$(cd "$(dirname "$0")" && pwd)/notice-ships.sh
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

build() {
  /bin/rm -rf "$dir/repo"
  mkdir -p "$dir/repo/.github/workflows"
  cd "$dir/repo"
  cp "$check" .github/notice-ships.sh
  echo notice > NOTICE
  for crate in cli engine sentences; do
    mkdir -p engines/rust/$crate
    ln -s ../../../NOTICE engines/rust/$crate/NOTICE
    echo 'include = ["src/**", "LICENSE", "NOTICE"]' > engines/rust/$crate/Cargo.toml
  done
  cat > .github/workflows/release.yml <<'YML'
          cp ergo.exe LICENSE NOTICE "$RUNNER_TEMP/stage/"
          7z a -tzip ../pack/ergo.zip ergo.exe LICENSE NOTICE
          tar -czf ../pack/ergo.tar.gz ergo LICENSE NOTICE
YML
}

fails() {
  if out=$(sh .github/notice-ships.sh 2>&1); then
    echo "notice-ships.sh should fail when $1, and passed" >&2
    exit 1
  fi
  case $out in
    *"$2"*) ;;
    *)
      echo "notice-ships.sh should say '$2' when $1, and said: $out" >&2
      exit 1
      ;;
  esac
}

echo "notice-ships.sh passes when every crate links NOTICE and lists it, and release.yml packs it"
build
sh .github/notice-ships.sh

echo "notice-ships.sh fails and names the crate when its NOTICE link is missing"
build
/bin/rm -f engines/rust/engine/NOTICE
fails "the engine has no NOTICE link" "engines/rust/engine/NOTICE"

echo "notice-ships.sh fails and names the crate when its NOTICE link points elsewhere"
build
/bin/rm -f engines/rust/cli/NOTICE
ln -s ../../LICENSE engines/rust/cli/NOTICE
fails "the CLI NOTICE links to another file" "engines/rust/cli/NOTICE"

echo "notice-ships.sh fails and names the crate when Cargo.toml leaves NOTICE out of include"
build
echo 'include = ["src/**", "LICENSE"]' > engines/rust/sentences/Cargo.toml
fails "sentences leaves NOTICE out of include" "engines/rust/sentences/Cargo.toml"

echo "notice-ships.sh fails when release.yml packs NOTICE in the zip but not in the tar"
build
sed -i.bak 's/ergo LICENSE NOTICE$/ergo LICENSE/' .github/workflows/release.yml
fails "the tar line has no NOTICE" "tar"

echo "notice-ships.sh fails when release.yml copies no NOTICE to the stage"
build
sed -i.bak 's/LICENSE NOTICE "/LICENSE "/' .github/workflows/release.yml
fails "the cp line has no NOTICE" "cp"

echo "notice-ships.sh tests passed"
