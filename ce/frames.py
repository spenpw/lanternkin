"""frames.py FILE.s LIMIT: lists the largest stack frames in a build, and fails if one is over the limit. The calculator
has 4 KB of stack for everything, and going past that restarts it."""
import re, sys
name, before, frames = None, '', []
for line in open(sys.argv[1]):
    code = line.partition(';')[0].strip()
    if not code: continue
    if code.startswith('_') and code.endswith(':'): name = code[:-1]
    size = re.fullmatch(r'ld\s+hl,\s*-(\d+)', before)
    if size and re.fullmatch(r'call\s+__frameset', code): frames.append((int(size[1]), re.sub(r'17h[0-9a-f]{16}E?$', '', name)))
    before = code
frames.sort(reverse=True)
print('Largest stack frames:', *(f'{n:>6} {f}' for n, f in frames[:8]), sep='\n')
if frames[0][0] > int(sys.argv[2]): sys.exit('That is too much stack.')
