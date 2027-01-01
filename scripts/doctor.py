"""Read-only checks for a game directory."""
import shutil
import sys
from pathlib import Path
from validate_state import validate

root = Path(sys.argv[1]).expanduser().resolve()
checks = {
    'godot': ('project.godot', 'godot'),
    'unity': ('ProjectSettings/ProjectVersion.txt', 'Unity'),
    'web': ('package.json', 'node'),
    'bevy': ('Cargo.toml', 'cargo'),
}
try:
    state = validate(root)
    print('Current phase:', state['Phase'], 'Next:', state['Next'])
    engine = state['Engine']
except FileNotFoundError:
    print('Current phase: uninitialized (missing docs/STATE.md)')
    engine = 'undecided'

if engine in checks:
    marker, command = checks[engine]
    print(marker, 'present' if (root / marker).exists() else 'not detected')
    print(command, shutil.which(command) or 'not on PATH')
else:
    for eng, (marker, command) in checks.items():
        if (root / marker).exists():
            print(f'{eng}: {marker} present ({command}: {shutil.which(command) or "not on PATH"})')
for name in ('GDD', 'ROADMAP', 'ARCHITECTURE'):
    print(name, 'found' if (root / f'docs/{name}.md').is_file() else 'pending')
