import json
import re
from pathlib import Path
import yaml

def require(ok, message):
    if not ok:
        raise ValueError(message)


base = Path(__file__).resolve().parents[1]
home = base / 'skills/2d-gamedev-architect-skill'
skill = (home / 'SKILL.md').read_text(encoding='utf8')
meta = yaml.safe_load(skill.split('---')[1])
require(meta['name'] == '2d-gamedev-architect-skill' and meta['description'], 'Invalid SKILL.md frontmatter')
routes = json.loads((home / 'routes.json').read_text(encoding='utf8'))
require(len(routes) == len(set(routes.values())) == 29, 'Unexpected route count or duplicate target')
for route, path in routes.items():
    require(route in skill and route in (home / path).read_text(encoding='utf8').splitlines()[0], f'Route mismatch: {route}')
for path in base.rglob('*.md'):
    parts = path.relative_to(base).parts
    if {'dist', 'target', 'node_modules'}.intersection(parts) or any(p.startswith('.') for p in parts):
        continue
    for link in re.findall(r'\]\(([^)]+)\)', path.read_text(encoding='utf8')):
        if '://' not in link:
            require((path.parent / link.split('#')[0]).exists(), f'Broken local link in {path}: {link}')
print('Routes, metadata and local links passed')
