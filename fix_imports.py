import sys

F = 'mobile/compose-app/src/commonMain/kotlin/io/parchment/ai/ui/AxiomCodingScreen.kt'
lines = open(F).readlines()

# Find import section
start = None
for i, line in enumerate(lines):
    if line.startswith('import '):
        start = i
        break

end = start
for i in range(start, len(lines)):
    if not lines[i].startswith('import '):
        end = i
        break

import_lines = [l for l in lines[start:end] if l.startswith('import ')]
other_lines = [l for l in lines[start:end] if not l.startswith('import ')]

# Sort import lines lexicographically
import_lines.sort()

new_lines = lines[:start] + import_lines + other_lines + lines[end:]
open(F, 'w').writelines(new_lines)

print('Fixed! First 20 import lines:')
for l in import_lines[:20]:
    print(l, end='')
