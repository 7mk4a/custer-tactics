#!/bin/sh
set -e; cd "$(dirname "$0")"; cargo build --release --target x86_64-pc-windows-gnu; cp target/x86_64-pc-windows-gnu/release/CusterTactics.exe . 2>/dev/null || cp "$(find target -name CusterTactics.exe -path '*release*' | head -1)" .; ls -l CusterTactics.exe
