#!/usr/bin/env python3
"""Line coverage of the Rust code from the three Arm test variants.

Run through "make -C tests coverage". QEMU logs every block of code it
translates, which is every block that was executed; the addresses are mapped
back to source lines with the debug information in the ELF files. The lines
that did not run are listed in build/coverage_missed.txt.

This is a report: it does not fail on a low figure. The code is optimised, so a
line counts only if the compiler left code for it, and a line counts as run if
any of that code ran.
"""
import collections
import os
import re
import subprocess
import sys

TESTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(TESTS)
AREA = 'rust/'
MISSED = os.path.join(TESTS, 'build', 'coverage_missed.txt')


def output(*cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, check=True, **kw).stdout


def executed(log):
    ran, addr = set(), 0
    with open(log) as f:
        for line in f:
            if line.startswith('0x'):
                addr = int(line.split(':')[0], 16)
            elif line.startswith('OBJD-T:'):
                size = len(line.split()[1]) // 2
                ran.update(range(addr, addr + size, 2))
                addr += size
    if not ran:
        sys.exit(f'{log}: no executed code found (QEMU log format changed?)')
    return ran


def source_lines(elf):
    """Yield (address, file, line) for the code that comes from AREA."""
    dis = output('arm-none-eabi-objdump', '-d', elf)
    addrs = [m.group(1) for m in
             re.finditer(r'^\s+([0-9a-f]+):\t[0-9a-f ]+\t(?!\.)', dis, re.M)]
    # -a starts each answer with its address; -i adds the functions that the
    # code was inlined into, so their call lines count too
    where = output('arm-none-eabi-addr2line', '-a', '-i', '-e', elf,
                   input='\n'.join(addrs))
    addr = None
    for loc in where.splitlines():
        if loc.startswith('0x'):
            addr = int(loc, 16)
            continue
        path, _, num = loc.split(' ')[0].rpartition(':')
        path = os.path.relpath(os.path.normpath(path), ROOT)
        if path.startswith(AREA) and num.isdigit() and num != '0':
            yield addr, path, int(num)


def main(variants):
    lines = collections.defaultdict(bool)
    for v in variants:
        elf = os.path.join(TESTS, 'build', v, 'kernel_tests.elf')
        ran = executed(os.path.join(TESTS, 'build', v, 'in_asm.log'))
        for addr, path, num in source_lines(elf):
            lines[path, num] |= addr in ran
    if not lines:
        sys.exit(f'no lines of {AREA} found: are the ELF files built with debug information?')

    files = collections.defaultdict(lambda: [0, 0])
    for (path, _), hit in lines.items():
        files[path][0] += hit
        files[path][1] += 1
    width = max(map(len, files))
    for path, (run, total) in sorted(files.items()):
        print(f'{path:{width}}  {run:5} of {total:5}  {100 * run / total:6.2f}%')
    run, total = sum(lines.values()), len(lines)
    print(f'{"total":{width}}  {run:5} of {total:5}  {100 * run / total:6.2f}%')

    with open(MISSED, 'w') as f:
        for path, num in sorted(k for k, hit in lines.items() if not hit):
            f.write(f'{path}:{num}\n')
    print(f'lines not run: {os.path.relpath(MISSED, ROOT)}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
