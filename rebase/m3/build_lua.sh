#!/bin/sh
# 32-bitowa Lua 5.1.2 z liczbami float: tak zapisany jest bajtkod gry.
# Źródło Lua (MIT): kopia w ../lib/. Kompilator: clang z Windhawk, bo na dysku nie ma Windows SDK.
set -e
cd "$(dirname "$0")"
CC=${CC:-/c/Program Files/Windhawk/Compiler/bin/clang-20.exe}
SRC=../lib/lua/src
mkdir -p out
"$CC" --target=i686-w64-windows-gnu -O2 -w -static -o out/lua32.exe \
  $(ls $SRC/*.c | grep -v -e luac.c -e print.c)
