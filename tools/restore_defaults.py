#!/usr/bin/env python3
"""Restore GDScript default-argument semantics in generated Rust.

The mechanical converter filled omitted arguments with type-zero guesses
(nil / Vector3.ZERO / 0 ...), losing the declared defaults. For every
function parameter with a default in main.gd, insert a prologue guard:
if the argument's Variant type does not match the default's type family,
replace it with the declared default. Legitimate GDScript calls always
pass the declared type, so this only fires on converter-filled omissions.
"""
import re, glob, sys

gd = open('main.gd').read()

# collect function signatures (possibly multi-line)
funcs = {}
for m in re.finditer(r'^func (\w+)\((.*?)\)(?:\s*->\s*[\w\[\]]+)?:', gd, re.M | re.S):
    name, params = m.group(1), m.group(2)
    defaults = []
    # split params at top-level commas
    parts, depth, cur = [], 0, ''
    for ch in params:
        if ch in '([': depth += 1
        if ch in ')]': depth -= 1
        if ch == ',' and depth == 0:
            parts.append(cur); cur = ''
        else:
            cur += ch
    if cur.strip(): parts.append(cur)
    for p in parts:
        p = ' '.join(p.split())
        mm = re.match(r'(\w+)(?:\s*:\s*[\w\[\]]+)?\s*:?=\s*(.+)$', p)
        if mm and '=' in p:
            defaults.append((mm.group(1), mm.group(2).strip()))
    if defaults:
        funcs[name] = defaults

RENAME={'loop':'loop_','type':'type_','match':'match_','ref':'ref_','move':'move_'}
def guard(param, default):
    param=RENAME.get(param,param)
    d = default
    if d == 'null':
        return None  # nil is the correct omission value
    if d in ('true', 'false'):
        cond = f'{param}.0.get_type() != VariantType::BOOL'
        val = f'V::from({d})'
    elif re.fullmatch(r'-?\d+', d):
        cond = f'!matches!({param}.0.get_type(), VariantType::INT | VariantType::FLOAT)'
        val = f'V::from({d}i64)'
    elif re.fullmatch(r'-?\d+\.\d*|-?\.\d+', d):
        cond = f'!matches!({param}.0.get_type(), VariantType::INT | VariantType::FLOAT)'
        val = f'V::from({d}f64)'
    elif d.startswith('"'):
        cond = f'{param}.0.get_type() != VariantType::STRING'
        val = f'V::from({d})'
    elif d == 'Vector3.ZERO':
        cond = f'{param}.0.get_type() != VariantType::VECTOR3'
        val = 'V::from(Vector3::ZERO)'
    elif d == 'Vector3.ONE':
        cond = f'{param}.0.get_type() != VariantType::VECTOR3'
        val = 'V::from(Vector3::ONE)'
    elif d == 'Vector2.ZERO':
        cond = f'{param}.0.get_type() != VariantType::VECTOR2'
        val = 'V::from(Vector2::ZERO)'
    elif d == 'Color.WHITE':
        cond = f'{param}.0.get_type() != VariantType::COLOR'
        val = 'V::from(Color::WHITE)'
    elif d.startswith('Color('):
        args = d[6:-1]
        cond = f'{param}.0.get_type() != VariantType::COLOR'
        val = f'V::from(Color::from_rgba({", ".join(a.strip()+"f32" for a in args.split(","))}))' if args.count(',') == 3 else \
              f'V::from(Color::from_rgb({", ".join(a.strip()+"f32" for a in args.split(","))}))'
    elif d == '[]':
        cond = f'{param}.0.get_type() != VariantType::ARRAY'
        val = 'V::array(vec![])'
    elif re.fullmatch(r'[A-Z][A-Z0-9_]*', d):
        cond = f'!matches!({param}.0.get_type(), VariantType::INT | VariantType::FLOAT)'
        val = f'{d}()'
    else:
        print(f'skip {param} = {d}', file=sys.stderr)
        return None
    return f'\tif {cond} {{ {param} = {val}; }} // gd-default\n'

patched = 0
for path in sorted(glob.glob('rust/src/methods_*.rs')):
    src = open(path).read()
    out = []
    lines = src.split('\n')
    i = 0
    while i < len(lines):
        line = lines[i]
        out.append(line)
        m = re.match(r'\s*pub fn (\w+)\(', line)
        if m and m.group(1) in funcs:
            # copy until __sp line
            i += 1
            while i < len(lines):
                out.append(lines[i])
                if 'let __sp' in lines[i]:
                    break
                i += 1
            for param, default in funcs[m.group(1)]:
                g = guard(param, default)
                if g:
                    out.append(g.rstrip('\n'))
                    patched += 1
        i += 1
    open(path, 'w').write('\n'.join(out))
print(f'guards inserted: {patched}, functions with defaults: {len(funcs)}')
