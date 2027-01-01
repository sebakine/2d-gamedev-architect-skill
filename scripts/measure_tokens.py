from pathlib import Path
import tiktoken

base = Path(__file__).resolve().parents[1] / 'skills/2d-gamedev-architect-skill'
encoder = tiktoken.get_encoding('o200k_base')
for pattern, limit in [('SKILL.md', 1000), ('templates/STATE_TEMPLATE.md', 350),
                       ('modules/*.md', 1500), ('engines/*/*.md', 1000),
                       ('genres/*/*.md', 800)]:
    for path in base.glob(pattern):
        count = len(encoder.encode(path.read_text(encoding='utf8')))
        print(path.name, count)
        if count > limit:
            raise SystemExit(f'{path} exceeds {limit}')
