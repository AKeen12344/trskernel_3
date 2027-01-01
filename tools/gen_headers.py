#!/usr/bin/env python3
"""Write C headers from the Rust code, with cbindgen.

    python3 tools/gen_headers.py            write the headers
    python3 tools/gen_headers.py --check    fail if any is not up to date

Each header is tools/headers/<name>.in with @GENERATED@ replaced by what
cbindgen makes of one Rust file.
"""
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The version matters: its output is compared with what is committed
VERSION = '0.29.4'
HEADERS = {'include/tk/errno.h': 'rust/types/src/errno.rs'}


def find_cbindgen():
    tool = shutil.which('cbindgen') or os.path.expanduser('~/.cargo/bin/cbindgen')
    if os.path.exists(tool):
        found = subprocess.run([tool, '--version'], capture_output=True, text=True).stdout.split()
        if found[1:] == [VERSION]:
            return tool
    sys.exit(f'needs cbindgen {VERSION}: cargo install cbindgen --version {VERSION} --locked')


def constants(source):
    """The constants of a Rust file, as lines of C."""
    run = subprocess.run(
        [find_cbindgen(), '--config', os.path.join(ROOT, 'tools/headers/cbindgen.toml'), source],
        capture_output=True, text=True, cwd=ROOT)
    if run.returncode:
        sys.exit(run.stderr)
    lines, comment = [], []
    for line in run.stdout.splitlines():
        if line.startswith('//'):
            comment.append(line.lstrip('/ '))
        elif line.startswith('#define '):
            _, name, value = line.split(maxsplit=2)
            if re.match(r'-?\w+$', value) is None:
                sys.exit(f'{source}: cannot write the value of {name}: {value}')
            text = f'#define {name}\t{"" if len(name) >= 8 else chr(9)}({value})'
            if comment:
                text += f'\t/* {" ".join(comment)} */'
            lines.append(text)
            comment = []
        elif line:
            sys.exit(f'{source}: cbindgen wrote something unexpected: {line}')
    if not lines:
        sys.exit(f'{source}: nothing generated')
    return '\n'.join(lines)


def main(args):
    stale = []
    for header, source in HEADERS.items():
        template = os.path.join(ROOT, 'tools/headers', os.path.basename(header) + '.in')
        with open(template) as f:
            text = f.read().replace('@GENERATED@', constants(source))
        path = os.path.join(ROOT, header)
        if args == ['--check']:
            with open(path, newline='') as f:
                if f.read() != text:
                    stale.append(header)
        else:
            with open(path, 'w', newline='\n') as f:
                f.write(text)
    if stale:
        print('Out of date, or edited by hand:', *stale)
        print('Run "python3 tools/gen_headers.py" and commit the result.')
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
