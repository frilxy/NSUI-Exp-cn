#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -f "$tmp/entry.o" "$tmp/font.o"; rmdir "$tmp"' EXIT
for src in entry.S font.c; do
    "${CC:-clang}" -target "${TARGET:-arm-none-eabi}" -mcpu=mpcore -marm -mfloat-abi=soft \
        -Oz -fpie -ffreestanding -fno-stack-protector -Wall -Werror -c "$src" -o "$tmp/${src%.*}.o"
done
"${LD:-ld.lld}" -flavor gnu -T font.ld --oformat=binary "$tmp/entry.o" "$tmp/font.o" -o font.bin
