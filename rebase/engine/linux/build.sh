# Builds a published tag for Linux inside the image of the Dockerfile beside it: bash build.sh v0.1.7. /spv: engine/target/spv of Windows, /out: where the program goes. Steps: the skill redsf-release
set -e
git clone -q --branch "$1" https://github.com/Refilewski/ReDSF.git /build && cd /build/rebase/engine
mkdir -p target/spv && cp /spv/* target/spv/ && touch target/spv/*
export CARGO_INCREMENTAL=0
rustc --version; ldd --version | head -1
cargo build --release --locked 2>&1 | grep -v Compiling | tail -15
cargo test --release --locked --lib 2>&1 | grep -E "test result|FAILED|panicked|error" || true
cp target/release/ReDSF /out/ReDSF && strip /out/ReDSF
git status --short | head; objdump -T /out/ReDSF | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1; ls -la /out
