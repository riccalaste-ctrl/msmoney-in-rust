# -*- coding: utf-8 -*-
import io, re, sys

seen = {}
for line in io.open('f32err.txt', encoding='utf-8', errors='replace'):
    m = re.match(r'(src[^:]+):(\d+):(\d+):', line)
    if m:
        p = m.group(1).replace(chr(92), '/')
        seen.setdefault(p, []).append((int(m.group(2)), int(m.group(3))))

for p, items in seen.items():
    lines = io.open(p, encoding='utf-8', errors='replace').read().split('\n')
    for l, c in sorted(set(items)):
        s = lines[l - 1].strip()
        print('%s:%d:%d | %s' % (p, l, c, s))
