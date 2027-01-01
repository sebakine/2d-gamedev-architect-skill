"""Validate game memory without interpreting its values."""
import json
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
MAX_STATE_BYTES = 65_536


def validate(root: Path) -> dict[str, str]:
    root = root.expanduser().resolve()
    docs = root / 'docs'
    state_file = docs / 'STATE.md'
    if docs.is_symlink() or state_file.is_symlink():
        raise ValueError('Refusing symlink at docs/STATE.md')
    if docs.exists() and docs.resolve() != docs:
        raise ValueError('Refusing redirected docs directory')
    if not state_file.is_file():
        raise FileNotFoundError(f'Missing {state_file}')
    resolved = state_file.resolve()
    if resolved != state_file or not resolved.is_relative_to(root):
        raise ValueError('Refusing redirected docs/STATE.md')
    if state_file.stat().st_size > MAX_STATE_BYTES:
        raise ValueError('docs/STATE.md exceeds 64 KiB limit')
    raw = state_file.read_bytes()
    if len(raw) > MAX_STATE_BYTES:
        raise ValueError('docs/STATE.md exceeds 64 KiB limit')
    lines = raw.decode('utf-8-sig').splitlines()
    if not lines or len(lines) > 30:
        raise ValueError('State must have between 1 and 30 lines')
    state: dict[str, str] = {}
    for line in lines:
        if '=' not in line:
            raise ValueError('Missing = in state line')
        key, _, value = line.partition('=')
        if (
            not key.isidentifier()
            or not value.strip()
            or any(ord(ch) < 32 or ord(ch) == 127 for ch in value)
            or key in state
        ):
            raise ValueError(f'Invalid or repeated key: {key}')
        state[key] = value
    keys = (BASE / 'templates/STATE_TEMPLATE.md').read_text(encoding='utf-8').splitlines()
    missing = {line.split('=')[0] for line in keys} - state.keys()
    if missing or state.get('Phase') not in json.loads((BASE / 'routes.json').read_text(encoding='utf-8')):
        raise ValueError(f'Check Phase and missing fields: {sorted(missing)}')
    if state['Engine'] not in {'godot', 'unity', 'web', 'bevy', 'undecided'}:
        raise ValueError('Use godot, unity, web, bevy or undecided and set Framework')
    lock_items = [item.strip() for item in state['Locked'].split(',')]
    if any(not item for item in lock_items) or (len(lock_items) > 1 and 'none' in lock_items):
        raise ValueError(f'Invalid Locked value: {state["Locked"]}')
    for key in lock_items:
        if key != 'none' and key not in state:
            raise ValueError(f'Unknown lock: {key}')
    return state


if __name__ == '__main__':
    print(validate(Path(sys.argv[1]))['Phase'])
