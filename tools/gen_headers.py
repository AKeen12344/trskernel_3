#!/usr/bin/env python3
"""Write the generated C headers, or check that they are up to date.

    python3 tools/gen_headers.py            writes the headers
    python3 tools/gen_headers.py --check    fails if one differs

cbindgen reads the Rust sources. It has no way to say some things the C API
needs, so this script puts those back, and the text that has no Rust
counterpart is in tools/headers/<header>.in.
"""
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
TEMPLATES = ROOT / 'tools/headers'
VERSION = '0.29.4'

ERRNO = ROOT / 'rust/types/src/errno.rs'
PRIMITIVE = ROOT / 'rust/types/src/primitive.rs'
SYSCALL = ROOT / 'rust/types/src/syscall.rs'
KERNEL = ROOT / 'rust/kernel/src/lib.rs'

# Constants of these Rust types are unsigned in C, and written in hexadecimal
UNSIGNED = {'UB', 'UH', 'UW', 'UD', 'UINT', 'ATR', 'RELTIM'}

# What cbindgen calls the fixed-width types, and C without <stdint.h>
PLAIN = {'int8_t': 'signed char', 'int16_t': 'signed short',
         'int32_t': 'signed long', 'int64_t': 'signed long long',
         'uint8_t': 'unsigned char', 'uint16_t': 'unsigned short',
         'uint32_t': 'unsigned long', 'uint64_t': 'unsigned long long'}
# `int` whether or not <stdint.h> is used
NATIVE = {'INT': 'signed int', 'UINT': 'unsigned int'}

# System calls that are declared only in some configurations
GUARDS = {'TK_SUPPORT_REGOPS': ('tk_get_reg', 'tk_set_reg'),
          'NUM_COPROCESSOR > 0': ('tk_get_cpr', 'tk_set_cpr')}


def cbindgen(source, include=(), options=''):
    """What cbindgen makes of one Rust file and the modules in it."""
    config = (f'language = "C"\nno_includes = true\n{options}\n'
              f'[defines]\n"use_object_name" = "USE_OBJECT_NAME"\n'
              f'[export]\ninclude = {list(include)}\n')
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / 'cbindgen.toml'
        path.write_text(config)
        return subprocess.run(
            ['cbindgen', '--config', str(path), str(source)],
            cwd=ROOT, check=True, capture_output=True, text=True).stdout


def trailing_comments(lines):
    """Move each `//` or `///` comment to the end of the line it describes."""
    out, comment = [], []
    for line in lines:
        text = line.strip()
        if text.startswith('//'):
            comment.append(text.lstrip('/').strip())
        elif comment and text and not text.startswith('#'):
            line += '\t'
            while len(line.expandtabs()) < 40:
                line += '\t'
            out.append(f'{line}/* {" ".join(comment)} */')
            comment = []
        else:
            out.append(line)
    return out


def constants(source):
    """The constants of one Rust file as (name, #define line)."""
    types = dict(re.findall(r'^pub const (\w+): (\w+)', source.read_text(), re.M))
    comment, found = '', []
    for line in cbindgen(source, options='documentation_style = "c99"').splitlines():
        define = re.fullmatch(r'#define (\w+) (-?\d+)', line)
        if line.startswith('//'):
            comment = f'{comment} {line[2:].strip()}'.strip()
            continue
        if define:
            name, value = define[1], int(define[2])
            if types[name] in UNSIGNED:
                value = f'0x{value:08x}U'
            text = f'#define {name}{chr(9) * (2 if len(name) < 8 else 1)}({value})'
            found.append((name, text + (f'\t/* {comment} */' if comment else '')))
        comment = ''
    if sorted(name for name, _ in found) != sorted(types):
        sys.exit(f'gen_headers.py: cbindgen left out constants of {source.name}')
    return found


def lines_of(found, skip=lambda name: False):
    return '\n'.join(text for name, text in found if not skip(name))


def declarations(source):
    """The type aliases and structs of one Rust file, in C."""
    names = [name for name in
             re.findall(r'^pub (?:type|struct) (\w+)', source.read_text(), re.M)
             if name != 'TDEvtTyp']           # an enum in C, written from TDE_*
    text = cbindgen(source, names, 'documentation_style = "c99"')
    # The constants are written separately
    text = re.sub(r'(^//.*\n)*^#define .*\n', '', text, flags=re.M)
    return names, text


def structs(text):
    """The structs in `text`, with the tags and members C code expects."""
    blocks = re.findall(r'((?:^//[^\n]*\n)*)^typedef struct (\w+) \{\n(.*?)^\} \2;\n',
                        text, flags=re.M | re.S)
    out = []
    for doc, name, body in blocks:
        # A member under #if is followed by a lone `;`
        body = re.sub(r'(\w+\[\w+\])\n#endif\n +;', r'\1;\n#endif', body)
        body = body.replace('#if defined(USE_OBJECT_NAME)', '#if USE_OBJECT_NAME')
        lines = [re.sub(r'^  (?!//)(.*?) (\**)(\w+(?:\[\w+\])?;)', r'\t\1\t\2\3', line)
                 for line in body.splitlines()]
        lines = trailing_comments(lines)
        body = '\n'.join(lines) + '\n'
        body = re.sub(r'^  //', '//', body, flags=re.M)
        body = re.sub(r'struct (T_\w+)', lambda m: f'struct {m[1].lower()}', body)
        if name == 'T_CTSK':
            body = re.sub(r'(\tSZ\tstksz;.*\n)',
                          r'\1#ifdef CTSK_SYSDEPEND_INFO\n\tCTSK_SYSDEPEND_INFO\n#endif\n', body)
        if name == 'T_DEVREQ':
            body = re.sub(r'\tUINT\tcmd_abort;.*\n',
                          '\tINT\tcmd:4;\t\t/* I:Request command */\n'
                          '\tBOOL\tabort:1;\t/* I:When executing abort request, TRUE */\n', body)
        head = ''.join(f' * {line[2:].strip()}\n' for line in doc.splitlines())
        head = f'/*\n{head} */\n' if head else ''
        out.append(f'{head}typedef struct {name.lower()} {{\n{body}}} {name};\n')
    return '\n'.join(out)


def basic_types():
    """The parts of typedef.h."""
    names, text = declarations(PRIMITIVE)
    aliases = dict((name, c) for c, name in
                   re.findall(r'^typedef (\w+) (\w+);', text, re.M))
    functions = {name: f'typedef {result}\t(*{name})();' for result, name in
                 re.findall(r'^typedef (\w+) \(\*(\w+)\)\(void\);', text, re.M)}
    missing = set(names) - set(aliases) - set(functions) - {'SYSTIM'}
    if missing:
        sys.exit(f'gen_headers.py: cbindgen left out {", ".join(sorted(missing))}')

    def typedefs(pick, spell=lambda c: c):
        return '\n'.join(f'typedef {spell(aliases[n])}\t{n};' for n in names
                         if n in aliases and pick(n))

    def fixed(name):
        return name not in NATIVE and aliases[name] in PLAIN

    found = constants(PRIMITIVE)
    return {
        'STDINT': typedefs(fixed),
        'PLAIN': typedefs(fixed, PLAIN.get),
        'NATIVE': '\n'.join(f'typedef {NATIVE[n]}\t{n};' for n in NATIVE),
        'ALIASES': '\n'.join(filter(None, [
            typedefs(lambda n: not fixed(n) and n not in NATIVE and n != 'SYSTIM_U'),
            '\n'.join(functions[n] for n in names if n in functions)])),
        'SYSTIM': structs(text) + '\n' + typedefs(lambda n: n == 'SYSTIM_U'),
        'CONSTANTS': lines_of(found),
    }


def prototypes():
    """The system calls the kernel exports, by name."""
    text = cbindgen(KERNEL, options='documentation = false')
    text = re.sub(r'^#.*\n', '', text, flags=re.M)
    calls = {}
    for statement in re.sub(r'\s+', ' ', text).split(';'):
        call = re.fullmatch(r' ?(?!extern\b)([A-Za-z_][\w ]*?[ *])(tk_\w+)\((.*)\)', statement)
        if not call:
            continue
        result, name, args = call.groups()
        if name in calls and args.split()[-1].lstrip('*').startswith('_'):
            continue            # the version for a processor that ignores them
        args = re.sub(r'\bconst\b', 'CONST', args)
        calls[name] = f'IMPORT {result}{name}({args});'
    return calls


def syscalls():
    """The parts of syscall.h."""
    found = constants(SYSCALL)
    events = [(name, text) for name, text in found if name.startswith('TDE_')]
    members = []
    for name, text in events:
        value = int(re.search(r'\((?:0x)?(\w+?)U?\)', text)[1], 16 if '0x' in text else 10)
        comment = re.search(r'/\*.*\*/', text)
        members.append(f'\t{name}\t= 0x{value:02x},' + (f'\t{comment[0]}' if comment else ''))
    members[-1] = members[-1].replace(',', '', 1)

    calls = prototypes()
    guarded = []
    for condition, names in GUARDS.items():
        lines = '\n'.join(calls.pop(name) for name in names)
        guarded.append(f'#if {condition}\n{lines}\n#endif')
    return {
        'CONSTANTS': lines_of(found, lambda name: name.startswith('TDE_')),
        'EVENTS': '\n'.join(members),
        'STRUCTS': structs(declarations(SYSCALL)[1]),
        'PROTOTYPES': '\n'.join(calls.values()),
        'GUARDED': '\n\n'.join(guarded),
    }


HEADERS = {
    'include/tk/errno.h': lambda: {'CONSTANTS': lines_of(constants(ERRNO))},
    'include/tk/typedef.h': basic_types,
    'include/tk/syscall.h': syscalls,
}


def generate(header):
    parts = HEADERS[header]()
    template = (TEMPLATES / f'{pathlib.Path(header).name}.in').read_text()
    return re.sub(r'@([A-Z]+)@', lambda m: parts[m[1]], template)


def main():
    check = sys.argv[1:] == ['--check']
    version = subprocess.run(['cbindgen', '--version'], check=True,
                             capture_output=True, text=True).stdout.split()[-1]
    if version != VERSION:
        sys.exit(f'gen_headers.py: needs cbindgen {VERSION}, found {version}')
    stale = []
    for header in HEADERS:
        text = generate(header)
        path = ROOT / header
        if not check:
            path.write_text(text, newline='\n')
        elif path.read_text() != text:
            stale.append(header)
    if stale:
        print('Not up to date, run python3 tools/gen_headers.py:', *stale, sep='\n  ')
    return 1 if stale else 0


if __name__ == '__main__':
    sys.exit(main())
