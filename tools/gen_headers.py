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
DBGSPT = ROOT / 'rust/types/src/dbgspt.rs'
SYSLIB = ROOT / 'rust/types/src/syslib.rs'
ARCH = ROOT / 'rust/types/src/arch.rs'
KERNEL = ROOT / 'rust/kernel/src/lib.rs'
LIBRARY = ROOT / 'rust/syslib/src/lib.rs'
MONITOR = ROOT / 'rust/monitor/src/lib.rs'
DRIVERS = ROOT / 'rust/drivers/src/lib.rs'
DEV_SER = ROOT / 'rust/drivers/src/api/ser.rs'
DEV_I2C = ROOT / 'rust/drivers/src/api/i2c.rs'
SER_MODE = ROOT / 'rust/drivers/src/api/ser_mode_stm32l4.rs'

# The system library calls, in the order of syslib.h
LOCKS = ('CreateLock', 'DeleteLock', 'Lock', 'Unlock')
MULTI_LOCKS = ('CreateMLock', 'DeleteMLock', 'MLockTmo', 'MLock', 'MUnlock')
MEMORY = ('Kmalloc', 'Kcalloc', 'Krealloc', 'Kfree')
MONITOR_CALLS = ('libtm_init', 'tm_getchar', 'tm_putchar', 'tm_getline',
                 'tm_putstring', 'tm_printf', 'tm_sprintf')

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
GUARDS_TD = ('td_get_reg', 'td_set_reg')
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


def defines(source):
    """Each constant of one Rust file as its own #define line, by name.

    A name that appears again, under another #[cfg], gets `_ELSE` after it so
    that a template can put each in its own branch."""
    names, comments, spellings, lines = [], {}, {}, []
    comment = []
    for line in (ROOT / source).read_text().splitlines():
        const = re.fullmatch(r'pub const (\w+)(: \w+ = (.*);)', line)
        if line.startswith('///'):
            comment.append(line[3:].strip())
        if not const:
            if not line.startswith(('///', '#[', 'use ')):
                comment = []
            continue
        name, rest, value = const.groups()
        key = name + '_ELSE' if name in names else name
        names.append(key)
        comments[key], comment = ' '.join(comment), []
        spellings[key] = {int(h, 16): h for h in re.findall(r'\b0x[0-9A-Fa-f]+', value)}
        lines.append(f'pub const {key}{rest}')
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / 'constants.rs'
        path.write_text('\n'.join(lines) + '\n')
        text = cbindgen(path)
    found = {}
    for key, value in re.findall(r'^#define (\w+) (.*)$', text, re.M):
        name = re.sub(r'_ELSE$', '', key)
        value = re.sub(r'\b\d+\b', lambda m: spellings[key].get(int(m[0]), m[0]), value)
        value = {'true': 'TRUE', 'false': 'FALSE'}.get(value, value)
        if not (value.startswith('(') and value.endswith(')')):
            value = f'({value})'
        line = f'#define {name}{chr(9) * (2 if len(name) < 8 else 1)}{value}'
        if name.startswith('USE_FUNC_'):
            line = f'#define {name}' if value == '(TRUE)' else f'/* #define {name} */'
        if comments[key]:
            line += f'\t/* {comments[key]} */'
        found[key] = line
    if set(found) != set(names):
        sys.exit(f'gen_headers.py: cbindgen left out {set(names) - set(found)} of {source}')
    return found


def declared_in_macros(source, names):
    """Prototypes of functions that a Rust file defines, also inside a macro,
    where cbindgen does not look. The signatures are read from the source."""
    text = (ROOT / source).read_text()
    stubs = []
    for name in names:
        found = re.search(r'extern "C" fn %s\((.*?)\)( -> \w+)?\s*\{' % name, text)
        if not found:
            sys.exit(f'gen_headers.py: no function {name} in {source}')
        stubs.append(f'#[no_mangle]\npub extern "C" fn {name}({found[1]})'
                     f'{found[2] or ""} {{}}\n')
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / 'stubs.rs'
        path.write_text(''.join(stubs))
        calls = prototypes(path)
    return {name: text.replace('uint32_t', 'UW') for name, text in calls.items()}


def syslib_cpu(cpu, calls=()):
    """The parts of one processor's syslib.h."""
    parts = defines(f'rust/types/src/target/{cpu}/syslib.rs')
    found = {}
    for source, names in calls:
        found.update(declared_in_macros(source, names))
    parts['PROTOTYPES'] = '\n'.join(found.values())
    return parts


def msdrvif():
    """The parts of msdrvif.h."""
    text = (DRIVERS.parent / 'msdrvif.rs').read_text()
    aliases = dict(re.findall(r'^pub type (\w+Fn) = (.*);$', text, re.M))
    items = re.findall(r'^#\[repr\(C\)\]\n(?:#\[derive.*\]\n)?pub struct \w+ \{\n.*?^\}\n',
                       text, re.M | re.S)
    source = ''.join(items)
    for alias, type_ in aliases.items():
        source = source.replace(f'Option<{alias}>', f'Option<{type_}>')
    # cbindgen cannot size an array by a sum, and leaves the whole type opaque
    source = source.replace('L_DEVNM + 1', 'L_DEVNM_AND_NUL')
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / 'msdrvif.rs'
        path.write_text(source)
        made = cbindgen(path, ('T_DMSDI', 'T_MSDI'), 'documentation = false')
    parts = {}
    for body, name in re.findall(r'^typedef struct \w+ \{\n(.*?)^\} (\w+);', made, re.M | re.S):
        body = re.sub(r'\bstruct (?=T_)', '', body)
        body = body.replace('L_DEVNM_AND_NUL', 'L_DEVNM+1')
        parts[name] = re.sub(r'^  ', '\t', body, flags=re.M).rstrip()
    if set(parts) != {'T_DMSDI', 'T_MSDI'}:
        sys.exit('gen_headers.py: cbindgen left out a type of msdrvif.rs')
    calls = prototypes(DRIVERS)
    declared = declare(calls, ('msdi_def_dev', 'msdi_del_dev'))
    # The types are typedefs without tags
    parts['PROTOTYPES'] = declared.replace('struct ', '')
    return parts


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


def structs(text, pick=lambda name: True):
    """The structs in `text`, with the tags and members C code expects."""
    blocks = re.findall(r'((?:^//[^\n]*\n)*)^typedef struct (\w+) \{\n(.*?)^\} \2;\n',
                        text, flags=re.M | re.S)
    out = []
    for doc, name, body in blocks:
        if not pick(name):
            continue
        # A member under #if is followed by a lone `;`
        body = re.sub(r'(\w+\[\w+\])\n#endif\n +;', r'\1;\n#endif', body)
        body = body.replace('#if defined(USE_OBJECT_NAME)', '#if USE_OBJECT_NAME')
        lines = [re.sub(r'^  (?!//)(.*?) (\**)(\w+(?:\[\w+\])?;)', r'\t\1\t\2\3', line)
                 for line in body.splitlines()]
        lines = trailing_comments(lines)
        body = '\n'.join(lines) + '\n'
        body = re.sub(r'\bconst\b', 'CONST', body)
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


def prototypes(source, const='CONST'):
    """The functions the modules of one crate export, by name."""
    text = cbindgen(source, options='documentation = false')
    text = re.sub(r'^#.*\n', '', text, flags=re.M)
    calls = {}
    for statement in re.sub(r'\s+', ' ', text).split(';'):
        call = re.fullmatch(r' ?(?!extern\b)([A-Za-z_][\w ]*?[ *])(\w+)\((.*)\)', statement)
        if not call:
            continue
        result, name, args = call.groups()
        unused = re.search(r'[ *]_\w', args)
        if name in calls and unused:
            continue            # the version for a configuration that ignores them
        args = re.sub(r'[ *]_(?=\w)', lambda m: m[0][0], args)
        args = re.sub(r'\bconst\b', const, args)
        calls[name] = f'IMPORT {result}{name}({args});'
    return calls


def declare(calls, names):
    return '\n'.join(calls[name] for name in names)


def enumerators(found):
    """Constants as the members of a C enum."""
    members = []
    for name, text in found:
        value = re.search(r'\((-?\w+?)U?\)', text)[1]
        value = int(value, 0)
        value = str(value) if value < 0 else f'0x{value:02x}'
        comment = re.search(r'/\*.*\*/', text)
        comma = '' if name == found[-1][0] else ','
        members.append(f'\t{name}\t= {value}{comma}' + (f'\t{comment[0]}' if comment else ''))
    return '\n'.join(members)


def syscalls():
    """The parts of syscall.h."""
    found = constants(SYSCALL)
    events = [(name, text) for name, text in found if name.startswith('TDE_')]
    calls = {name: text for name, text in prototypes(KERNEL).items()
             if name.startswith('tk_')}
    guarded = []
    for condition, names in GUARDS.items():
        lines = '\n'.join(calls.pop(name) for name in names)
        guarded.append(f'#if {condition}\n{lines}\n#endif')
    return {
        'CONSTANTS': lines_of(found, lambda name: name.startswith('TDE_')),
        'EVENTS': enumerators(events),
        'STRUCTS': structs(declarations(SYSCALL)[1]),
        'PROTOTYPES': '\n'.join(calls.values()),
        'GUARDED': '\n\n'.join(guarded),
    }


def debugger():
    """The parts of dbgspt.h."""
    calls = {name: text for name, text in prototypes(KERNEL).items()
             if name.startswith('td_')}
    registers = declare(calls, GUARDS_TD)
    for name in GUARDS_TD:
        del calls[name]

    def group(name):
        return ('td_lst_', 'td_ref_', '').index(
            next(p for p in ('td_lst_', 'td_ref_', '') if name.startswith(p))
        ) + 2 * name.endswith('_que')

    return {
        'CONSTANTS': lines_of(constants(DBGSPT)),
        'STRUCTS': structs(declarations(DBGSPT)[1]),
        'PROTOTYPES': declare(calls, sorted(calls, key=group)),
        'REGISTERS': registers,
    }


def library():
    """The parts of syslib.h."""
    text = declarations(SYSLIB)[1]
    calls = prototypes(LIBRARY)
    # C gives sizes as size_t, which is SZ unless <stddef.h> is used
    memory = declare(calls, MEMORY).replace('SZ ', 'size_t ')
    return {
        'LOCK': structs(text, lambda n: n == 'FastLock'),
        'LOCK_CALLS': declare(calls, LOCKS),
        'MLOCK': structs(text, lambda n: n == 'FastMLock'),
        'MLOCK_CALLS': declare(calls, MULTI_LOCKS),
        'MEMORY_CALLS': memory,
        'TIMER_CONSTANTS': lines_of(constants(SYSLIB)),
        'TIMER': structs(text, lambda n: n.endswith('PTMR')),
    }


def registers(arch):
    """The register packets of one processor."""
    blocks = [block for block in ARCH.read_text().split('\n\n')
              if f'target_arch = "{arch}"' in block or 'target_arch' not in block]
    with tempfile.TemporaryDirectory() as tmp:
        source = pathlib.Path(tmp) / 'arch.rs'
        source.write_text('\n\n'.join(blocks))
        text = declarations(source)[1]
    return {
        'STRUCTS': structs(text, lambda n: n != 'T_COPREGS'),
        'COPROCESSOR': structs(text, lambda n: n == 'T_COPREGS'),
    }


def monitor():
    """The parts of tmonitor.h."""
    return {'PROTOTYPES': declare(prototypes(MONITOR, 'const'), MONITOR_CALLS)}


def device(unit, source=None):
    """The parts of a driver's header."""
    calls = prototypes(DRIVERS)
    parts = {'INIT': calls[f'dev_init_{unit}']}
    if unit == 'i2c':
        parts['CALLS'] = declare(calls, ('i2c_read_reg', 'i2c_write_reg'))
    if source:
        found = constants(source)
        parts['NUMBERS'] = enumerators([f for f in found if f[0].startswith('TDN_')])
        parts['CONSTANTS'] = lines_of(found, lambda name: name.startswith('TDN_'))
        parts['STRUCTS'] = structs(declarations(source)[1])
    return parts


# Each header, its template and what goes into it
HEADERS = {
    'include/tk/errno.h': ('errno.h', lambda: {'CONSTANTS': lines_of(constants(ERRNO))}),
    'include/tk/typedef.h': ('typedef.h', basic_types),
    'include/tk/syscall.h': ('syscall.h', syscalls),
    'include/tk/dbgspt.h': ('dbgspt.h', debugger),
    'include/tk/syslib.h': ('syslib.h', library),
    'include/tk/sysdepend/cpu/core/armv7m/cpudef.h':
        ('cpudef_armv7m.h', lambda: registers('arm')),
    'include/tk/sysdepend/cpu/core/riscv/cpudef.h':
        ('cpudef_riscv.h', lambda: registers('riscv32')),
    'include/tm/tmonitor.h': ('tmonitor.h', monitor),
    'device/include/dev_adc.h': ('dev_adc.h', lambda: device('adc')),
    'device/include/dev_i2c.h': ('dev_i2c.h', lambda: device('i2c', DEV_I2C)),
    'device/include/dev_ser.h': ('dev_ser.h', lambda: device('ser', DEV_SER)),
    'device/ser/sysdepend/stm32l4/ser_mode_sysdep.h':
        ('ser_mode_stm32l4.h', lambda: {'CONSTANTS': lines_of(constants(SER_MODE))}),
    'config/config.h':
        ('config.h', lambda: defines('config/config.rs')),
    'config/config_func.h':
        ('config_func.h', lambda: defines('config/config_func.rs')),
    'config/config_tm.h':
        ('config_tm.h', lambda: defines('config/config_tm.rs')),
    'config/config_device.h':
        ('config_device.h', lambda: defines('config/config_device.rs')),
    'include/sys/profile.h':
        ('sys_profile.h', lambda: defines('rust/types/src/target/profile.rs')),
    'include/sys/sysdepend/cpu/core/armv7m/machine.h':
        ('machine_armv7m.h', lambda: defines('rust/types/src/target/armv7m/machine.rs')),
    'include/sys/sysdepend/cpu/core/armv7m/sysdef.h':
        ('sysdef_armv7m.h', lambda: defines('rust/types/src/target/armv7m/sysdef.rs')),
    'include/sys/sysdepend/cpu/core/armv7m/profile.h':
        ('profile_armv7m.h', lambda: defines('rust/types/src/target/armv7m/profile.rs')),
    'include/sys/sysdepend/cpu/core/riscv/machine.h':
        ('machine_riscv.h', lambda: defines('rust/types/src/target/riscv/machine.rs')),
    'include/sys/sysdepend/cpu/core/riscv/sysdef.h':
        ('sysdef_riscv.h', lambda: defines('rust/types/src/target/riscv/sysdef.rs')),
    'include/sys/sysdepend/cpu/core/riscv/profile.h':
        ('profile_riscv.h', lambda: defines('rust/types/src/target/riscv/profile.rs')),
    'include/sys/sysdepend/cpu/stm32l4/sysdef.h':
        ('sysdef_stm32l4.h', lambda: defines('rust/types/src/target/stm32l4/sysdef.rs')),
    'include/sys/sysdepend/cpu/stm32l4/profile.h':
        ('profile_stm32l4.h', lambda: defines('rust/types/src/target/stm32l4/profile.rs')),
    'include/sys/sysdepend/cpu/esp32c6/sysdef.h':
        ('sysdef_esp32c6.h', lambda: defines('rust/types/src/target/esp32c6/sysdef.rs')),
    'include/sys/sysdepend/cpu/esp32c6/profile.h':
        ('profile_esp32c6.h', lambda: defines('rust/types/src/target/esp32c6/profile.rs')),
    'include/sys/sysdepend/iote_stm32l4/machine.h':
        ('machine_iote_stm32l4.h', lambda: defines('rust/types/src/target/iote_stm32l4/machine.rs')),
    'include/sys/sysdepend/iote_stm32l4/sysdef.h':
        ('sysdef_iote_stm32l4.h', lambda: defines('rust/types/src/target/iote_stm32l4/sysdef.rs')),
    'include/sys/sysdepend/iote_stm32l4/profile.h':
        ('profile_iote_stm32l4.h', lambda: defines('rust/types/src/target/iote_stm32l4/profile.rs')),
    'include/sys/sysdepend/iote_esp32c6/machine.h':
        ('machine_iote_esp32c6.h', lambda: defines('rust/types/src/target/iote_esp32c6/machine.rs')),
    'include/sys/sysdepend/iote_esp32c6/sysdef.h':
        ('sysdef_iote_esp32c6.h', lambda: defines('rust/types/src/target/iote_esp32c6/sysdef.rs')),
    'include/sys/sysdepend/iote_esp32c6/profile.h':
        ('profile_iote_esp32c6.h', lambda: defines('rust/types/src/target/iote_esp32c6/profile.rs')),
    'include/tk/sysdepend/cpu/core/armv7m/syslib.h':
        ('syslib_armv7m.h', lambda: syslib_cpu('armv7m', (('rust/arch-armv7m/src/intmask.rs', ('set_basepri', 'get_basepri')),
                                    ('rust/arch-armv7m/src/lib.rs', ('disint',))))),
    'include/tk/sysdepend/cpu/core/riscv/syslib.h':
        ('syslib_riscv.h', lambda: syslib_cpu('riscv', (('rust/arch-riscv/src/trap.rs', ('disint', 'knl_rv_getint', 'knl_rv_restore')),))),
    'include/tk/sysdepend/cpu/stm32l4/syslib.h':
        ('syslib_stm32l4.h', lambda: syslib_cpu('stm32l4')),
    'include/tk/sysdepend/cpu/esp32c6/syslib.h':
        ('syslib_esp32c6.h', lambda: syslib_cpu('esp32c6')),
    'device/common/drvif/msdrvif.h': ('msdrvif.h', msdrvif),
}


def generate(header):
    template, parts = HEADERS[header]
    parts = parts()
    text = (TEMPLATES / f'{template}.in').read_text()
    return re.sub(r'@(\w+)@', lambda m: parts[m[1]], text)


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
