"""Build the public site from an explicit allowlist."""
import hashlib
import zipfile
import shutil
import json
import re
from pathlib import Path

from site_guides import directory, write_guides

base = Path(__file__).resolve().parents[1]
out = base / 'dist/public'
# Never follow a redirected output directory when pruning generated files.
if out.resolve() != base / 'dist/public':
    raise ValueError('Unexpected site output path')
if out.exists():
    shutil.rmtree(out)
out.mkdir(parents=True)
# One installable skill from main, independent of the tagged specialist bundle.
skill = '2d-gamedev-architect-skill'
home = base / 'skills' / skill
archive = out / f'{skill}.zip'
with zipfile.ZipFile(archive, 'w') as bundle:
    for entry in (base / 'runtime-files.txt').read_text(encoding='utf8').splitlines():
        source = home / entry
        if source.resolve().relative_to(home).as_posix() != entry:
            raise ValueError(f'Invalid runtime path: {entry}')
        info = zipfile.ZipInfo(f'{skill}/{entry}')
        info.create_system = 3
        info.external_attr = 0o100644 << 16
        bundle.writestr(info, source.read_bytes().replace(b'\r\n', b'\n'), compress_type=zipfile.ZIP_DEFLATED)
digest = hashlib.sha256(archive.read_bytes()).hexdigest()
archive.with_suffix('.zip.sha256').write_bytes(f'{digest}  {archive.name}\n'.encode('ascii'))

for name in ('style.css', 'site.js', 'night.js', 'sky.js'):
    shutil.copy2(base / 'site' / name, out / name)
for item in (
    'assets/branding/gda.svg',
    *(f'assets/atlas/{art}.webp' for art in ('roofbg', 'roof2bg', 'rig', 'nap')),
    *(f'assets/atlas/{art}{suffix}.webp' for art in ('roof', 'spire', 'alpine', 'abyss') for suffix in ('', '2')),
    'assets/showcase/aether-sanctum.png',
    'assets/showcase/entrance.png',
    'assets/showcase/solaris-breach.png',
):
    (out / item).parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(base / item, out / item)
shutil.copy2(home / 'routes.json', out / 'routes.json')
url = 'https://sebakine.github.io/2d-gamedev-architect-skill/'
repo = 'https://github.com/sebakine/2d-gamedev-architect-skill'
version = re.search(r'^version = "([^"]+)"', (base / 'Cargo.toml').read_text(encoding='utf8'), re.M)[1]
routes = json.loads((home / 'routes.json').read_text(encoding='utf8'))
template = (base / 'site/index.html').read_text(encoding='utf8')
labels = {
    'en': 'Explore an idea|Plan a milestone|Art and sound|Architecture|Game feel|Narrative|Interface|Regression tests|Security|Set up a game|Resume work|Project diagnosis|Code review|Prototype|Level design|Balance|Performance|Debugging|Playtest|Refactor code|Save system|Export a build|Release checklist|Independent reviews|Compare design and code|Resolve findings|Build audit|Document an existing game|Small changes',
    'es': 'Explorar una idea|Planificar un hito|Arte y sonido|Arquitectura|Sensación de juego|Narrativa|Interfaz|Pruebas de regresión|Seguridad|Configurar un juego|Reanudar|Diagnóstico|Revisión de código|Prototipo|Diseño de niveles|Equilibrio|Rendimiento|Depuración|Prueba con jugadores|Refactorización|Guardado|Exportación|Lanzamiento|Revisiones independientes|Comparar diseño y código|Resolver hallazgos|Auditoría|Documentar un juego|Cambios pequeños',
}
order = '/pitch /plan /art /arch /juice /narrative /ui /qa /security /start /resume /doctor /review /prototype /level /balance /optimize /debug /playtest /refactor /save /export /release /review-loop /drift /resolve /audit /bootstrap /lite'.split()
download = f'{repo}/releases/download/v{version}/gda-skills-standalone.zip'
image = url + 'assets/atlas/roof.webp'


def build_page(lang: str, filename: str) -> None:
    es = lang == 'es'
    translations = dict(zip(order, labels[lang].split('|'), strict=True))
    page = re.sub(r'\{\{([^|{}]+)\|([^{}]+)\}\}', lambda m: m[2 if es else 1], template)
    page = page.replace('@version', version).replace('@repo', repo).replace('@zip', download)
    page = page.replace('@guides', directory(lang))
    if es:
        page = page.replace('lang="en"', 'lang="es"').replace('#readme', '/blob/main/README.es.md')
        page = page.replace('href="es.html">Español', 'href="./">English')
    title = (
        '2D GameDev Architect (GDA) | Skill de IA para videojuegos · sebakine'
        if es else
        '2D GameDev Architect (GDA) | AI game development skill · sebakine'
    )
    description = (
        'Crea tu primer videojuego 2D o 2.5D con IA o revisa un proyecto de Godot 4, Unity, Phaser, KAPLAY o Bevy. Descarga GDA y prueba los ejemplos en GitHub.'
        if es else
        'Build your first 2D or 2.5D game with AI or debug an existing Godot 4, Unity, Phaser, KAPLAY or Bevy project. Download GDA and explore the games on GitHub.'
    )
    canonical = url + (filename if es else '')
    schema = {
        '@context': 'https://schema.org',
        '@type': 'SoftwareSourceCode',
        'name': '2D GameDev Architect',
        'alternateName': ['GDA', 'GameDev Architect'],
        'version': version,
        'runtimePlatform': ['Claude Code', 'Codex', 'Antigravity', 'Cursor', 'Windsurf', 'Gemini CLI'],
        'url': canonical,
        'codeRepository': repo,
        'description': description,
        'image': image,
        'downloadUrl': download,
        'inLanguage': lang,
        'programmingLanguage': ['Rust', 'Python'],
        'license': repo + '/blob/main/LICENSE',
        'author': {'@type': 'Person', 'name': 'sebakine', 'url': 'https://github.com/sebakine'},
    }
    head = f"""<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{canonical}">
<link rel="alternate" hreflang="en" href="{url}">
<link rel="alternate" hreflang="es" href="{url}es.html">
<link rel="alternate" hreflang="x-default" href="{url}">
<meta property="og:type" content="website">
<meta property="og:locale" content="{'es_ES' if es else 'en_US'}">
<meta property="og:image" content="{image}">
<meta property="og:image:width" content="1920">
<meta property="og:image:height" content="1080">
<meta property="og:image:alt" content="{'Brasa y Lumen en el observatorio' if es else 'Brasa and Lumen at the observatory'}">
<meta property="og:site_name" content="2D GameDev Architect (GDA)">
<meta name="twitter:title" content="{title}">
<meta name="twitter:description" content="{description}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:image" content="{image}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{canonical}">
<script type="application/ld+json">{json.dumps(schema, ensure_ascii=False)}</script>"""
    if not es:
        head += """
<meta name="google-site-verification" content="Jpy2JbnmzGuqzbxcwKuL05W6TaSy6dWXVKFt2c_fw1k">
<meta name="msvalidate.01" content="7BE25BE7A0BB864FCF86694BF5BA2E1D">"""
    page = re.sub(r'<title>.*?name="description"[^>]+>', lambda _: head, page, flags=re.S)
    cards = []
    for route, path in routes.items():
        label = translations[route]
        cards.append(f'<a href="{repo}/blob/main/skills/2d-gamedev-architect-skill/{path}">{route}<span>{label}</span></a>')
    page = page.replace('<section id="cards">', '<section id="cards">' + '\n'.join(cards))
    if page.count('<section id="cards">') != 1 or any(page.count(card) != 1 for card in cards) or canonical not in page or '{{' in page:
        raise ValueError(f'Incomplete static guide: {filename}')
    (out / filename).write_text(page, encoding='utf8')


build_page('en', 'index.html')
build_page('es', 'es.html')
guides = write_guides(out, url, repo, download, image)
addresses = (url, url + 'es.html', *guides)
locations = '\n'.join(f'  <url><loc>{loc}</loc></url>' for loc in addresses)
(out / 'sitemap.txt').write_text('\n'.join(addresses) + '\n', encoding='utf8', newline='\n')
guide_links = '\n'.join(f'- [{title}]({loc})' for loc, title in guides.items())
(out / 'sitemap.xml').write_text(f"""<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
{locations}
</urlset>""", encoding='utf8')
(out / 'llms.txt').write_text(f"""# 2D GameDev Architect (GDA) by sebakine

> Apache-2.0-licensed AI coding agent skill for 2D and 2.5D game development with Godot 4, Unity, Phaser, KAPLAY and Bevy (Rust). Built for Claude Code, Codex, Antigravity, Cursor, Windsurf and Gemini CLI.
> Skill open source de inteligencia artificial para diseñar, programar, depurar y probar videojuegos 2D y 2.5D — en desarrollo activo y mejora continua con benchmarks reales A/B.

Choose /pitch for a new game, /doctor for an existing project and /resume for saved decisions. The optional offline Rust CLI (`#![forbid(unsafe_code)]`, 0 shell spawns) and workspace-confined local MCP server expose 9 tools, 70 resources and 29 prompts in v{version}, including unified `gda doctor --full` / `--rescue`, deterministic dependency/cycle analysis, 12 GameDev AI-slop rules, PNG texture/alpha-halo audits, WAV audio clipping/budget checks and p50/p95/p99 frame pacing.

- [Standalone skill ZIP {version}]({download})
- [Skill instructions]({repo}/blob/main/skills/2d-gamedev-architect-skill/SKILL.md)
- [Engine versions and verification limits]({repo}/blob/main/skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md)
- [Aether Sanctum reference game (Godot 4 · 2D)]({repo}/tree/main/showcase/godot-aether-sanctum)
- [Solaris Breach reference game (Bevy 0.17 Rust · 2.5D)]({repo}/tree/main/showcase/bevy-solaris-breach)
- [Rust CLI and MCP]({repo}/blob/main/docs/cli.md)
- [Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)
- [English guide]({url})
- [Guía en español]({url}es.html)
- [Install]({repo}/blob/main/docs/installation.md)
- [Commands]({repo}/blob/main/docs/commands.md)
- [Benchmarks and continuous improvement]({repo}/blob/main/docs/evaluation.md)
- [Quality baseline and limits]({repo}/blob/main/docs/quality.md)
- [Limits]({repo}/blob/main/docs/compatibility.md)
- [Source]({repo})

## Engine and agent guides / Guías por motor y asistente

{guide_links}
""", encoding='utf8')
