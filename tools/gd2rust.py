#!/usr/bin/env python3
"""GDScript -> Rust (godot-rust/gdext) mechanical converter, v2.

Joins multi-line statements, converts match arms, ternary expressions,
Dictionary literals (crate::gd_dict), lambdas, and/or/not, is/as, await,
$Node paths, range() loops and Godot value constructors. Remaining
statements are emitted as expression statements and counted as fallback.
"""
import re, sys, pathlib, json

TYPE_MAP = {'float':'f64','int':'i64','bool':'bool','String':'GString','void':'()',
 'Vector2':'Vector2','Vector3':'Vector3','Color':'Color','Node':'Gd<Node>',
 'Node3D':'Gd<Node3D>','PackedScene':'Gd<PackedScene>'}
KEYWORDS = {'type','match','loop','move','ref','box','async','await','where','in',
 'for','self','super','crate','mod','use','fn','let','mut','pub','impl','trait',
 'struct','enum','const','static','dyn','unsafe','extern','break','continue',
 'return','if','else','while','true','false','new'}
def rtype(t): return TYPE_MAP.get((t or '').strip(), 'Variant')
def ident(n):
    n=n.strip(); return n+'_' if n in KEYWORDS else n

def split_strings(s):
    out=[]; i=0; start=0
    while i < len(s):
        if s.startswith('\"\"\"',i) or s.startswith("'''",i):
            q=s[i:i+3]; j=s.find(q,i+3)
            j=len(s) if j<0 else j+3
            if start<i: out.append((False,s[start:i]))
            out.append((True,s[i:j])); i=j; start=i; continue
        if s[i] in '"\'':
            q=s[i]; j=i+1
            while j < len(s):
                if s[j]=='\\': j+=2; continue
                if s[j]==q: break
                j+=1
            if start<i: out.append((False,s[start:i]))
            out.append((True,s[i:j+1])); i=j+1; start=i
        else: i+=1
    if start<len(s): out.append((False,s[start:]))
    return out

def map_code(s,fn):
    return ''.join(c if is_str else fn(c) for is_str,c in split_strings(s))

def bracket_depth(s):
    d=0
    for is_str,c in split_strings(s):
        if is_str: continue
        c=re.sub(r'#.*$','',c)
        d+=c.count('(')+c.count('[')+c.count('{')-c.count(')')-c.count(']')-c.count('}')
    return d

def split_top(s,sep=','):
    parts=[]; depth=0; cur=''
    for is_str,c in split_strings(s):
        if is_str: cur+=c; continue
        for ch in c:
            if ch in '([{': depth+=1
            elif ch in ')]}': depth-=1
            if ch==sep and depth==0: parts.append(cur); cur=''
            else: cur+=ch
    if cur.strip()!='' or parts: parts.append(cur)
    return parts

def find_top(s,needle):
    depth=0; pos=0
    for is_str,c in split_strings(s):
        if is_str: pos+=len(c); continue
        i=0
        while i < len(c):
            ch=c[i]
            if ch in '([{': depth+=1
            elif ch in ')]}': depth-=1
            elif depth==0 and c.startswith(needle,i): return pos+i
            i+=1
        pos+=len(c)
    return -1

def matching(e,i):
    pairs={'{':'}','(' :')','[':']'}; depth=0; j=i
    while j < len(e):
        if e[j] in '"\'':
            q=e[j]; j+=1
            while j < len(e) and e[j]!=q:
                if e[j]=='\\': j+=1
                j+=1
        elif e[j] in '([{': depth+=1
        elif e[j] in ')]}':
            depth-=1
            if depth==0: return j
        j+=1
    return len(e)-1

def convert_dicts(e):
    out=''; i=0
    while i < len(e):
        if e[i] in '"\'':
            q=e[i]; j=i+1
            while j < len(e) and e[j]!=q:
                if e[j]=='\\': j+=1
                j+=1
            out+=e[i:j+1]; i=j+1; continue
        if e[i]=='{':
            j=matching(e,i); inner=e[i+1:j]
            if inner.strip()=='':
                out+='gd_dict(vec![])'; i=j+1; continue
            parts=split_top(inner)
            if all(find_top(p,':')>=0 for p in parts if p.strip()):
                items=[]
                for p in parts:
                    if not p.strip(): continue
                    k=find_top(p,':'); key=p[:k].strip(); val=expr(p[k+1:])
                    if not key.startswith(('"',"'")): key=expr(key)
                    items.append(f'(({key}).to_variant(), ({val}).to_variant())')
                out+='gd_dict(vec!['+', '.join(items)+'])'; i=j+1; continue
        out+=e[i]; i+=1
    return out

def convert_ternary(e):
    idx=find_top(e,' if ')
    if idx<0:
        # ternary inside brackets: convert per top-level comma segment
        out=''; i=0
        while i < len(e):
            if e[i] in '([':
                j=matching(e,i); inner=e[i+1:j]
                if ' if ' in inner and ' else ' in inner:
                    inner=', '.join(convert_ternary(p) for p in split_top(inner))
                out+=e[i]+inner+e[j]; i=j+1; continue
            if e[i] in '"\'':
                q=e[i]; j=i+1
                while j < len(e) and e[j]!=q:
                    if e[j]=='\\': j+=1
                    j+=1
                out+=e[i:j+1]; i=j+1; continue
            out+=e[i]; i+=1
        return out
    rest=e[idx+4:]; eidx=find_top(rest,' else ')
    if eidx<0: return e
    a=e[:idx].strip(); cond=rest[:eidx].strip(); b=rest[eidx+6:].strip()
    prefix=''
    for sep in ('return ','='):
        p=a.rfind(sep)
        if p>=0:
            prefix=a[:p+len(sep)]; a=a[p+len(sep):].strip(); break
    return f"{prefix}(if {expr(cond)} {{ {expr(a)} }} else {{ {expr(b)} }})"

def expr(e):
    e=e.strip()
    e=e.replace('std::f64::consts::PI','PI').replace('std::f64::consts::TAU','TAU')
    e=re.sub(r'\b(Vector2i|Vector3i|Vector4i|Vector2|Vector3|Vector4|Color|Basis|Transform3D|Transform2D|Rect2|Rect2i|Quaternion|Plane|AABB|Projection)::new\(',r'\1(',e)
    if e.count('\"\"\"')==1:
        # shader source was lost by the v1 converter (multi-line string
        # ended the function body); keep an empty raw string placeholder
        e=e.replace('\"\"\"','r##""##')
    if e.endswith('\\'): e=e[:-1].strip()
    if '{' in e and 'func' in e:
        e=convert_dicts(e)
    m=re.match(r'^(.*?)func\s*\(([^)]*)\)\s*(?:->\s*[\w\[\]]+)?\s*:\s*(.+)$',e,re.S)
    if m and (m.group(1).strip() in ('','return') or m.group(1).rstrip().endswith(('(',',','='))):
        args=', '.join(f"{ident(a.split(':')[0].split('=')[0])}: Variant"
                       for a in split_top(m.group(2)) if a.strip())
        body=m.group(3).strip()
        # lambda as a call argument: body is first top-level segment,
        # the rest are the outer call's remaining arguments
        segs=split_top(body)
        rest=''
        if len(segs)>1 and m.group(1).rstrip().endswith(('(',',','=')):
            body=segs[0].strip(); rest=', '+', '.join(expr(x) for x in segs[1:])
        elif m.group(1).rstrip().endswith('(') and body.rstrip().endswith(')'):
            body=body.rstrip()[:-1].strip(); rest=')'
        if not body.startswith('return'): body='return '+body
        return f"{expr(m.group(1))}|{args}| {{ {expr(body)}; }}{rest}"
    e=re.sub(r'\"\"\"(.*?)\"\"\"',lambda m:'r##"'+m.group(1)+'"##',e,flags=re.S)
    e=convert_ternary(convert_dicts(e))
    def code(c):
        c=re.sub(r'\bawait\s+','',c)
        c=re.sub(r'\bnull\b','Variant::nil()',c)
        c=c.replace(':=','=')
        c=re.sub(r'(?<!::)\bPI\b','std::f64::consts::PI',c)
        c=re.sub(r'(?<!::)\bTAU\b','std::f64::consts::TAU',c)
        c=re.sub(r'\bINF\b','f64::INFINITY',c)
        c=re.sub(r'\bNAN\b','f64::NAN',c)
        c=re.sub(r'([\w\.\]\)"]+)\s+is\s+not\s+(\w+)',r'!is_type(&\1, "\2")',c)
        c=re.sub(r'([\w\.\]\)"]+)\s+is\s+(\w+)',r'is_type(&\1, "\2")',c)
        c=re.sub(r'\s+as\s+\w+','',c)
        c=re.sub(r'([\w\.\]\)"]+)\s+not\s+in\s+(\[[^\]]*\]|[\w\.]+)',r'!\2.contains(&\1)',c)
        c=re.sub(r'(?<![\w\."])([\w\.\]\)"]+)\s+in\s+(\[[^\]]*\])',r'\2.contains(&\1)',c)
        c=re.sub(r'\band\b','&&',c); c=re.sub(r'\bor\b','||',c)
        c=re.sub(r'\bnot\s+','!',c)
        c=re.sub(r'\bsuper\.','self.base_mut().',c)
        c=re.sub(r'\$\s*"([^"]+)"',r'self.base().get_node_as::<Node>("\1")',c)
        c=re.sub(r'\$(\w+)',r'self.base().get_node_as::<Node>("\1")',c)
        c=re.sub(r'%(\w+)',r'self.base().get_node_as::<Node>("\1")',c)
        c=re.sub(r'[&^](?=")','',c)
        for t in ('Vector2i','Vector3i','Vector4i','Vector2','Vector3','Vector4',
                  'Color','Basis','Transform3D','Transform2D','Rect2','Rect2i',
                  'Quaternion','Plane','AABB','Projection'):
            c=re.sub(rf'\b{t}\s*\(',f'{t}::new(',c)
        c=re.sub(r'\b([A-Z]\w*)\.new\(\)',r'\1::new_alloc()',c)
        for k in KEYWORDS:
            c=re.sub(rf'\.{k}\b',f'.{k}_',c)
        return c.replace('~','!')
    return map_code(e,code)

def logical_lines(body):
    out=[]; cur=None
    for indent,text in body:
        t=text.strip()
        if t.startswith('#'):
            if cur is None: out.append((indent,t))
            continue
        if cur is None or cur[1].count('\"\"\"')%2==0:
            # strip trailing # comment outside strings
            parts=split_strings(t); nt=''
            for is_str,c in parts:
                if is_str: nt+=c
                elif '#' in c: nt+=c[:c.index('#')]; break
                else: nt+=c
            t=nt.strip()
            if t=='': continue
        if cur is None: cur=[indent,t]
        else: cur[1]+='\n'+t if cur[1].count('\"\"\"')%2==1 else ' '+t
        j=cur[1]
        cont=(j.count('\"\"\"')%2==1 or j.endswith('\\') or bracket_depth(j)>0 or
              re.search(r'(,|\+|-|\*|/|%|\band\b|\bor\b|=|==|!=|<=|>=|<|>)$',j.rstrip('\\').strip()))
        if cont:
            cur[1]=j.rstrip('\\').strip() if j.endswith('\\') else j
            continue
        out.append(tuple(cur)); cur=None
    if cur: out.append(tuple(cur))
    merged=[]
    for indent,text in out:
        if merged and re.match(r'^(and|or|else|\+|\*|/)\b',text) and text!='else:':
            merged[-1]=(merged[-1][0],merged[-1][1]+' '+text)
        else: merged.append((indent,text))
    return merged

def convert_body(body,stats):
    out=[]; stack=[]
    def close_to(indent):
        while stack and indent<=stack[-1][0]:
            _,kind=stack.pop()
            out.append('\t'*(len(stack)+1)+('};' if kind=='lambda' else '}'))
    for indent,s in logical_lines(body):
        if s=='': continue
        if stack and stack[-1][1]=='arm' and indent==stack[-1][0] and not (s.endswith(':') or re.match(r'^[^:=]+:\s+\S',s)):
            indent=indent+1  # arm body written at arm indent
        if stack and stack[-1][1] in ('match','arm'):
            mi=stack[-1][0] if stack[-1][1]=='match' else stack[-2][0]
            if indent==mi+1 and not re.match(r'^(if|elif|else|for|while|var|const|return|match)\b',s) and (s.endswith(':') or re.match(r'^[^:=]+:\s+\S',s)):
                if stack[-1][1]=='arm':
                    stack.pop(); out.append('\t'*(len(stack)+1)+'}')
                pad='\t'*(len(stack)+1)
                if s.endswith(':'): pat,inline=s[:-1].strip(),None
                else:
                    pat,inline=s.split(':',1); pat,inline=pat.strip(),inline.strip()
                pat='_' if pat=='_' else expr(re.sub(r'\s*,\s*',' | ',pat))
                out.append(f"{pad}{pat} => {{")
                stack.append((indent,'arm')); stats['converted']+=1
                if inline: out.extend(convert_body([(indent+1,inline)],stats))
                continue
        if (s=='else:' or re.match(r'^elif\s+.+:$',s)) and stack and stack[-1]==(indent,'block'):
            stack.pop(); pad='\t'*(len(stack)+1)
            if s=='else:':
                out.append(pad+'} else {')
            else:
                out.append(f"{pad}}} else if {expr(s[5:-1])} {{")
            stack.append((indent,'block')); stats['converted']+=1; continue
        close_to(indent)
        pad='\t'*(len(stack)+1)
        if s.startswith('#'):
            out.append(pad+'//'+s[1:]); continue
        m=re.match(r'^match\s+(.+):$',s)
        if m:
            out.append(f"{pad}match {expr(m.group(1))} {{")
            stack.append((indent,'match')); stats['converted']+=1; continue
        m=re.match(r'^(if|elif)\s+(.+):$',s)
        if m:
            kw='if' if m.group(1)=='if' else 'else if'
            out.append(f"{pad}{kw} {expr(m.group(2))} {{")
            stack.append((indent,'block')); stats['converted']+=1; continue
        if s=='else:':
            out.append(pad+'else {'); stack.append((indent,'block'))
            stats['converted']+=1; continue
        m=re.match(r'^for\s+(\w+)\s+in\s+(.+):$',s)
        if m:
            it=m.group(2).strip(); rm=re.match(r'^range\((.+)\)$',it)
            if rm:
                p=[expr(x) for x in split_top(rm.group(1))]
                it=f"0..{p[0]}" if len(p)==1 else f"{p[0]}..{p[1]}"
                if len(p)>2: it=f"({p[0]}..{p[1]}).step_by({p[2]} as usize)"
            elif re.match(r'^\d+$',it): it=f"0..{it}"
            else: it=expr(it)
            out.append(f"{pad}for {ident(m.group(1))} in {it} {{")
            stack.append((indent,'block')); stats['converted']+=1; continue
        m=re.match(r'^while\s+(.+):$',s)
        if m:
            out.append(f"{pad}while {expr(m.group(1))} {{")
            stack.append((indent,'block')); stats['converted']+=1; continue
        if s=='pass': stats['converted']+=1; continue
        if s in ('break','continue'):
            out.append(pad+s+';'); stats['converted']+=1; continue
        m=re.match(r'^return(?:\s+(.+))?$',s)
        if m:
            v=expr(m.group(1)) if m.group(1) else ''
            out.append(pad+('return '+v+';' if v else 'return;'))
            stats['converted']+=1; continue
        m=re.match(r'^(?:var|const)\s+(\w+)(?:\s*:\s*[\w\[\], ]+)?\s*:?=\s*func\s*\(([^)]*)\)\s*(?:->\s*[\w\[\]]+)?:$',s)
        if m:
            args=', '.join(f"{ident(a.split(':')[0].split('=')[0])}: Variant"
                           for a in split_top(m.group(2)) if a.strip())
            out.append(f"{pad}let mut {ident(m.group(1))} = |{args}| {{")
            stack.append((indent,'lambda')); stats['converted']+=1; continue
        m=re.match(r'^(?:var|const|static\s+var)\s+(\w+)(?:\s*:\s*[\w\[\], ]+)?(?:\s*:?=\s*(.+))?$',s)
        if m:
            v=expr(m.group(2)) if m.group(2) else 'Variant::nil()'
            out.append(f"{pad}let mut {ident(m.group(1))} = {v};")
            stats['converted']+=1; continue
        if s.startswith('@'):
            out.append(pad+'// '+s); stats['converted']+=1; continue
        out.append(pad+expr(s)+';')
        if re.match(r'^[\w\.\[\]"\']+\s*(\+|-|\*|/|%|&|\||\^|<<|>>)?=[^=]',s) or re.match(r'^[\w\.]+\(.*\)$',s):
            stats['converted']+=1
        else: stats['fallback']+=1
    while stack:
        _,kind=stack.pop()
        out.append('\t'*(len(stack)+1)+('};' if kind=='lambda' else '}'))
    return out

def args_rs(args):
    if not args.strip(): return ''
    out=[]
    for a in split_top(args):
        a=a.strip()
        if not a: continue
        a=a.split('=')[0].strip()
        if ':' in a:
            n,t=a.split(':',1); out.append(f"{ident(n)}: {rtype(t)}")
        else: out.append(f"{ident(a)}: Variant")
    return ', '.join(out)

# Functions with hand-written native replacements in rust/src/native.rs
# (per-sample audio synthesis through the dynamic Variant layer took
# ~10s of startup in release builds). Regeneration must not emit them.
NATIVE_SKIP = {'_midi_hz', '_wav_from_samples', '_synth_tones',
               '_synth_loop_noise', '_synth_song'}

def parse_source(lines):
    fields=[]; consts=[]; funcs=[]; enums=[]; i=0
    while i < len(lines):
        l=lines[i]
        m=re.match(r'^enum\s+(\w+)\s*\{(.*)\}',l)
        if m:
            enums.append((m.group(1),[x.strip().split('=')[0].strip() for x in m.group(2).split(',') if x.strip()]))
            i+=1; continue
        m=re.match(r'^(?:@onready\s+|@export\s*(?:\([^)]*\))?\s*)?var\s+(\w+)(?:\s*:\s*[\w\[\], ]+)?(?:\s*:?=\s*(.*))?$',l)
        if m and not l.startswith('\t'):
            fields.append(m.group(1)); i+=1; continue
        m=re.match(r'^const\s+(\w+)(?:\s*:\s*\w+)?\s*:?=\s*(.*)$',l)
        if m:
            consts.append((m.group(1),m.group(2))); i+=1; continue
        if re.match(r'^(?:static\s+)?func\s+\w+\s*\(',l):
            sig=l
            while not sig.rstrip().endswith(':') and i+1<len(lines):
                i+=1; sig+=' '+lines[i].strip()
            l=sig
        m=re.match(r'^(?:static\s+)?func\s+(\w+)\s*\((.*)\)\s*(?:->\s*([\w\[\]]+))?\s*:\s*$',l)
        if m:
            name,args,ret=m.group(1),m.group(2),m.group(3); body=[]; i+=1
            in_triple=False
            while i<len(lines) and (in_triple or lines[i].startswith('\t') or lines[i].strip()==''):
                # Shader sources are triple-quoted strings whose lines sit
                # at column 0; without this the body ended at the shader
                # and the rest of the function was silently dropped
                # (_build_grass_blades/_build_path_edges/_build_tree_bases).
                if lines[i].count('\"\"\"')%2==1:
                    in_triple=not in_triple
                if lines[i].strip():
                    body.append((len(lines[i])-len(lines[i].lstrip('\t')),lines[i].strip()))
                i+=1
            if name not in NATIVE_SKIP:
                funcs.append((name,args,ret,body))
            continue
        i+=1
    return fields,consts,funcs,enums

def main():
    src=pathlib.Path(sys.argv[1]); out_dir=pathlib.Path(sys.argv[2])
    fields,consts,funcs,enums=parse_source(src.read_text().split('\n'))
    stats={'converted':0,'fallback':0}
    hdr=("// @generated by tools/gd2rust.py from main.gd -- do not edit by hand.\n"
         "use godot::prelude::*;\nuse crate::main_class::Main;\n"
         "use crate::{gd_dict, gd_pow, gd_slice, is_type};\n\n")
    chunks=6; per=(len(funcs)+chunks-1)//chunks
    out_dir.mkdir(parents=True,exist_ok=True)
    for c in range(chunks):
        txt=[hdr,"#[godot_api]\nimpl Main {"]
        for name,args,ret,body in funcs[c*per:(c+1)*per]:
            r='()' if ret in (None,'void') else 'Variant'; a=args_rs(args)
            txt.append(f"\t#[func]\n\tpub fn {ident(name)}(&mut self{', '+a if a else ''}) -> {r} {{")
            txt.extend(convert_body(body,stats))
            if r=='Variant': txt.append("\t\tVariant::nil()")
            txt.append("\t}")
        txt.append("}")
        (out_dir/f"methods_{c}.rs").write_text('\n'.join(txt)+'\n')
    field_defs='\n'.join(f"\tpub {ident(f)}: Variant," for f in fields)
    field_inits=',\n'.join(f"\t\t\t{ident(f)}: Variant::nil()" for f in fields)
    const_defs='\n'.join(f"// GD const {n} = {v}" for n,v in consts)
    enum_defs='\n'.join(f"pub mod {name.lower()} {{\n"+
        '\n'.join(f"\tpub const {v}: i64 = {i};" for i,v in enumerate(vals))+"\n}"
        for name,vals in enums)
    (out_dir/'main_class.rs').write_text(f'''// @generated by tools/gd2rust.py from main.gd -- do not edit by hand.
use godot::classes::INode3D;
use godot::prelude::*;

{const_defs}

{enum_defs}

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct Main {{
\tbase: Base<Node3D>,
{field_defs}
}}

#[godot_api]
impl INode3D for Main {{
\tfn init(base: Base<Node3D>) -> Self {{
\t\tSelf {{
\t\t\tbase,
{field_inits},
\t\t}}
\t}}
\tfn ready(&mut self) {{ self._ready(); }}
\tfn process(&mut self, delta: f64) {{ self._process(delta); }}
\tfn unhandled_input(&mut self, event: Gd<InputEvent>) {{ self._unhandled_input(event); }}
}}
''')
    print(json.dumps({'fields':len(fields),'consts':len(consts),'funcs':len(funcs),
                      'enums':len(enums),**stats}))

if __name__=='__main__':
    main()
