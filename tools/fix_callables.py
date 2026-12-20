#!/usr/bin/env python3
"""Callable closures must not bind_mut(): signals emitted synchronously
inside _process (autotest pressed.emit()) fail with 'already bound'.
Use the raw Main pointer instead, like the rest of the generated code."""
import glob
n=0
for p in sorted(glob.glob('rust/src/methods_*.rs')):
    s=open(p).read()
    s2=s.replace('let mut __self = (unsafe { &mut *__sp }).to_gd();','let __self_ptr = __sp as usize;')
    s2=s2.replace('let mut __self = self.to_gd();','let __self_ptr = self as *mut Self as usize;')
    s2=s2.replace('let mut __main = __self.bind_mut();','let __main = unsafe { &mut *(__self_ptr as *mut Main) };')
    if s2!=s:
        n+=s.count('bind_mut'); open(p,'w').write(s2)
print('callables fixed:',n)
