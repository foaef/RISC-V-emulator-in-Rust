#!/bin/sh
# Builds the official rv64ui/um/ua/uc tests and runs each one on our emulator.
# Run from anywhere:  ./rvtests/run.sh
cd "$(dirname "$0")"

if [ ! -f riscv-tests/isa/macros/scalar/test_macros.h ]; then
	echo "riscv-tests is missing. Run this from the project folder:"
	echo "    git submodule update --init"
	exit 1
fi

cargo build -q --bin cpu_bin || exit 1
mkdir -p out

pass=0
fail=0
for suite in "rv64ui rv64i" "rv64um rv64im" "rv64ua rv64ia" "rv64uc rv64ic"; do
	set -- $suite
	for src in riscv-tests/isa/$1/*.S; do
		name=$(basename "$src" .S)
		[ "$name" = fence_i ] && continue  # needs fence.i, which we don't support yet

		riscv64-linux-gnu-gcc -march=$2 -mabi=lp64 -nostdlib -static \
			-Wl,--build-id=none -Wl,--no-warn-rwx-segments \
			-I env -I riscv-tests/isa/macros/scalar -T link.ld \
			-o "out/$name.elf" "$src" || exit 1
		riscv64-linux-gnu-objcopy -O binary "out/$name.elf" "out/$name.bin"

		if ../target/debug/cpu_bin -m 65536 "out/$name.bin" > /dev/null 2>&1; then
			echo "PASS $1/$name"
			pass=$((pass + 1))
		else
			echo "FAIL $1/$name (check number $?)"
			fail=$((fail + 1))
		fi
	done
done

echo "$pass passed, $fail failed"
