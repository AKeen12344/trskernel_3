#!/usr/bin/env python3
"""Line and branch coverage of the Rust code from the three Arm test variants.

Run through "make -C tests coverage". It fails if any file has more lines not
run, or more branch outcomes not taken, than coverage_baseline.txt allows.
"make -C tests coverage-baseline" rewrites that file. What was missed is listed
in build/coverage_missed.txt.

QEMU logs the code it runs, and the addresses are mapped back to source lines
with the debug information in the ELF files. The code is optimised, so a line
counts only if the compiler left code for it, and counts as run if any of that
code ran. A branch here is a conditional branch instruction, which has two
outcomes: one "if" in the source can become several, or none. Conditions that
the compiler turned into conditional instructions are not counted.

The emulator counts instructions instead of time, so a run repeats exactly.
"""
import bisect
import collections
import os
import re
import subprocess
import sys

TESTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(TESTS)
BUILD = os.path.join(TESTS, 'build')
AREA = 'rust/'
# Tests, not code under test
NOT_MEASURED = 'rust/selftest/'
MISSED = os.path.join(BUILD, 'coverage_missed.txt')
BASELINE = os.path.join(TESTS, 'coverage_baseline.txt')
# The idle loop: assembly with nothing to measure, and most of the log
NOT_TRACED = {'knl_dispatch_entry'}

CONDITIONAL = re.compile(r'(b(eq|ne|cs|cc|hs|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le)|cbn?z)(\.[nw])?$')
JUMP = re.compile(r'(b|bl|bx|blx|tbb|tbh|svc)(\.[nw])?$')


def output(*cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, check=True, **kw).stdout


def run_tests(variant, *flags):
    """Run one variant in QEMU, which is given extra flags."""
    return subprocess.run(['make', '-s', '-C', TESTS, 'run', f'VARIANT={variant}',
                           'TIMEOUT=900', 'QEMUFLAGS=' + ' '.join(flags)],
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)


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


def locate(elf, addrs, inlined):
    """Yield (address, file, line) for those of the addresses in AREA. With
    inlined, also for the calls that the code was inlined from."""
    flags = ['-a', '-i'] if inlined else ['-a']
    where = output('arm-none-eabi-addr2line', *flags, '-e', elf,
                   input='\n'.join(map(hex, addrs)))
    addr = None
    for loc in where.splitlines():
        if loc.startswith('0x'):
            addr = int(loc, 16)
            continue
        path, _, num = loc.split(' ')[0].rpartition(':')
        path = os.path.relpath(os.path.normpath(path), ROOT)
        if path.startswith(AREA) and not path.startswith(NOT_MEASURED) and num.isdigit() and num != '0':
            yield addr, path, int(num)


def disassemble(elf):
    """Return the instruction addresses, the conditional branches as
    {address: (target, next)}, and the addresses of all other jumps."""
    addrs, branches, jumps = [], {}, []
    for m in re.finditer(r'^\s+([0-9a-f]+):\t([0-9a-f ]+)\t(\S+)[ \t]*(.*)$',
                         output('arm-none-eabi-objdump', '-d', elf), re.M):
        addr, code, name, args = int(m[1], 16), m[2], m[3], m[4]
        if name.startswith('.'):
            continue                    # data among the code
        addrs.append(addr)
        if CONDITIONAL.match(name):
            target = re.search(r'\b([0-9a-f]+) <', args)
            branches[addr] = (int(target[1], 16), addr + len(code.replace(' ', '')) // 2)
        elif JUMP.match(name) or re.search(r'\bpc\b', args.split(';')[0].split('[')[0]) \
                or (name.startswith(('pop', 'ldm')) and 'pc' in args):
            jumps.append(addr)
    return addrs, branches, jumps


def rust_ranges(elf):
    """The address ranges of the functions written in Rust."""
    functions = []
    for line in output('arm-none-eabi-nm', '-S', '--defined-only', elf).splitlines():
        part = line.split()
        if len(part) == 4 and part[2] in 'tT' and part[3] not in NOT_TRACED:
            functions.append((int(part[0], 16), int(part[1], 16)))
    rust = {addr for addr, _, _ in locate(elf, [a for a, _ in functions], True)}
    return ','.join(f'{a:#x}+{size:#x}' for a, size in functions if a in rust and size)


def edges(variant, elf):
    """Run the variant again, tracing which block of code follows which."""
    tool = os.path.join(BUILD, 'edges')
    pipe = os.path.join(BUILD, variant, 'exec.pipe')
    result = os.path.join(BUILD, variant, 'edges.txt')
    if os.path.exists(pipe):
        os.remove(pipe)
    os.mkfifo(pipe)
    with open(result, 'w') as out:
        reader = subprocess.Popen([tool, pipe], stdout=out)
        run = run_tests(variant, '-d exec,nochain', '-dfilter', rust_ranges(elf), '-D', pipe)
        if reader.poll() is None:
            try:                        # let it end if QEMU never opened the pipe
                os.close(os.open(pipe, os.O_WRONLY | os.O_NONBLOCK))
            except OSError:
                pass
        if reader.wait() or run.returncode:
            sys.exit(f'{variant}: tracing failed\n{run.stdout[-2000:]}')
    os.remove(pipe)
    with open(result) as f:
        return [tuple(int(x, 16) for x in line.split()) for line in f]


def measure(variants):
    """Return {(file, line): ran} and {(file, line, n): [taken, not taken]}."""
    lines = collections.defaultdict(bool)
    outcomes = collections.defaultdict(lambda: [False, False])
    output('cc', '-O2', '-o', os.path.join(BUILD, 'edges'), os.path.join(TESTS, 'edges.c'))
    for v in variants:
        print(f'coverage: {v}', flush=True)
        elf = os.path.join(BUILD, v, 'kernel_tests.elf')
        log = os.path.join(BUILD, v, 'in_asm.log')
        run = run_tests(v, '-d in_asm', '-D', log)
        print(run.stdout, end='')
        if run.returncode:
            sys.exit(f'{v}: tests failed')

        addrs, branches, jumps = disassemble(elf)
        ran = executed(log)
        for addr, path, num in locate(elf, addrs, True):
            lines[path, num] |= addr in ran

        # For each block that ran, the first conditional branch at or after its
        # start ends it, unless some other jump comes first
        starts, seen = sorted(branches), collections.defaultdict(set)
        for block, after in edges(v, elf):
            i = bisect.bisect_left(starts, block)
            if i == len(starts):
                continue
            branch = starts[i]
            j = bisect.bisect_left(jumps, block)
            if j < len(jumps) and jumps[j] < branch:
                continue
            if after in branches[branch]:
                seen[branch].add(after)

        count = collections.Counter()
        for addr, path, num in sorted(locate(elf, starts, False)):
            key = (path, num, count[path, num])
            count[path, num] += 1
            for side, destination in enumerate(branches[addr]):
                outcomes[key][side] |= destination in seen[addr]
    if not lines or not outcomes:
        sys.exit(f'nothing of {AREA} found: are the ELF files built with debug information?')
    return lines, outcomes


def read_baseline():
    allowed = {}
    if os.path.exists(BASELINE):
        with open(BASELINE) as f:
            for line in f:
                if line.strip() and not line.startswith('#'):
                    path, missed_lines, missed_outcomes = line.split()
                    allowed[path] = (int(missed_lines), int(missed_outcomes))
    return allowed


def main(args):
    update = args[:1] == ['--update']
    lines, outcomes = measure(args[update:])

    # Per file: lines run, lines, outcomes taken, outcomes
    files = collections.defaultdict(lambda: [0, 0, 0, 0])
    for (path, _), hit in lines.items():
        files[path][0] += hit
        files[path][1] += 1
    for (path, _, _), sides in outcomes.items():
        files[path][2] += sum(sides)
        files[path][3] += 2

    total = [sum(column) for column in zip(*files.values())]
    width = max(map(len, files))

    def row(name, n):
        branch = f'{100 * n[2] / n[3]:6.2f}%' if n[3] else '      -'
        print(f'{name:{width}}  {n[0]:5} of {n[1]:5}  {100 * n[0] / n[1]:6.2f}%'
              f'  {n[2]:5} of {n[3]:5}  {branch}')

    print(f'{"":{width}}  {"lines":>23}  {"branch outcomes":>23}')
    for path, n in sorted(files.items()):
        row(path, n)
    row('total', total)

    missed = collections.defaultdict(list)
    for (path, num), hit in lines.items():
        if not hit:
            missed[path].append((num, 'not run'))
    for (path, num, _), (taken, fell) in outcomes.items():
        if not (taken and fell):
            what = 'branch never reached' if not (taken or fell) else \
                'branch always taken' if taken else 'branch never taken'
            missed[path].append((num, what))
    with open(MISSED, 'w') as f:
        for path in sorted(missed):
            f.writelines(f'{path}:{num}: {what}\n' for num, what in sorted(missed[path]))
    print(f'missed: {os.path.relpath(MISSED, ROOT)}')

    now = {path: (n[1] - n[0], n[3] - n[2]) for path, n in files.items()}
    if update:
        with open(BASELINE, 'w') as f:
            f.write('# What coverage may miss: file, lines not run, branch outcomes not taken.\n'
                    '# Written by "make -C tests coverage-baseline".\n')
            f.writelines(f'{path} {a} {b}\n' for path, (a, b) in sorted(now.items()))
        print(f'wrote {os.path.relpath(BASELINE, ROOT)}')
        return 0

    allowed = read_baseline()
    if not allowed:
        sys.exit(f'{BASELINE} is missing or empty')
    worse = [p for p, n in sorted(now.items())
             if any(a > b for a, b in zip(n, allowed.get(p, (0, 0))))]
    for path in worse:
        before = allowed.get(path, (0, 0))
        print(f'WORSE {path}: lines not run {before[0]} -> {now[path][0]}, '
              f'outcomes not taken {before[1]} -> {now[path][1]}')
        for num, what in sorted(missed[path]):
            print(f'    {path}:{num}: {what}')
    if worse:
        print('Coverage got worse. Add tests, or if this is intended run '
              '"make -C tests coverage-baseline" and commit the result.')
        return 1
    if any(now.get(p) != n for p, n in allowed.items()):
        print('Coverage is better than the baseline; "make -C tests coverage-baseline" keeps the gain.')
    print('coverage: no regressions')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
