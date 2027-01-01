"""Generate crawlable field guides from the two translations of each worked example."""
import json
from html import escape
from pathlib import Path

GUIDES = json.loads((Path(__file__).resolve().parents[1] / 'site/guides.json').read_text(encoding='utf8'))


def route(slug, lang):
    return ('es/' if lang == 'es' else '') + slug + '/'


def directory(lang):
    es = lang == 'es'
    columns = []
    for agents, label in [(False, 'Por motor' if es else 'Game engines'),
                          (True, 'Por asistente de IA' if es else 'AI coding agents')]:
        cards = []
        for slug, item in GUIDES.items():
            if item.get('study') or ('destination' in item) != agents:
                continue
            icon = {'gemini-cli': 'gemini', 'claude-code': 'claude'}.get(slug, slug)
            cards.append(f"""<a class="guide-link brand-{icon}" href="{route(slug, lang)}">
<svg aria-hidden="true" class="brand-icon" width="24" height="24"><use href="#logo-{icon}"/></svg>
<span><strong>{escape(item['name'])}</strong>{escape(item[lang]['topic'])}</span><span aria-hidden="true">→</span></a>""")
        columns.append(f'<div><h3>{label}</h3>{"".join(cards)}</div>')
    studies = ''.join(
        f'<a href="{route(slug, lang)}"><strong>{escape(item[lang]["topic"])}</strong>'
        f'<span>{escape(item[lang]["title"])} →</span></a>'
        for slug, item in GUIDES.items() if item.get('study')
    )
    return f'<div class="studies">{studies}</div>' + '<div class="guide-columns">' + ''.join(columns) + '</div>'


def write_guides(out, url, repo, download, image):
    pages = {}
    for slug, item in GUIDES.items():
        for lang in ('en', 'es'):
            path = route(slug, lang)
            folder = out / path
            folder.mkdir(parents=True, exist_ok=True)
            html, title = render(slug, item, lang, url, repo, download, image)
            (folder / 'index.html').write_text(html, encoding='utf8')
            pages[url + path] = title
    return pages


def render(slug, item, lang, url, repo, download, image):
    es = lang == 'es'
    def tr(en, spanish):
        return spanish if es else en

    info = item[lang]
    name = item['name']
    title = f"{name} · {info['topic']} | 2D GameDev Architect"
    path = route(slug, lang)
    root = '../' * path.count('/')
    home = root + ('es.html' if es else '')
    canonical = url + path
    other = route(slug, 'en' if es else 'es')
    related = item['partner']
    target = GUIDES[related]
    source = item['source']
    if not source.startswith('https://'):
        source = repo + '/blob/main/' + source
    schema = {
        '@context': 'https://schema.org', '@type': 'TechArticle',
        'headline': info['title'], 'description': info['answer'],
        'inLanguage': lang, 'mainEntityOfPage': canonical, 'url': canonical,
        'author': {'@type': 'Person', 'name': 'sebakine', 'url': 'https://github.com/sebakine'},
        'about': [name, '2D GameDev Architect'], 'image': image,
        'citation': source, 'isPartOf': {'@type': 'WebSite', 'name': '2D GameDev Architect', 'url': url},
    }
    steps = ''.join(f'<li>{escape(text)}</li>' for text in info['steps'])
    if item.get('study'):
        kind = tr('Field test', 'Prueba práctica')
        detail = f'<pre><code>{escape(item["example"])}</code></pre><p>{escape(info["note"])}</p>'
        reference = tr('Study and limitations', 'Estudio y límites') if slug == 'benchmarks' else tr('Fixture source', 'Código de la prueba')
    elif 'destination' in item:
        kind = tr('AI coding agent', 'Asistente de IA')
        setup = tr('From the standalone ZIP, place all 13 folders side by side in the project directory below. Open a fresh session. Check for this file before asking for changes.',
                   'Copia las 13 carpetas del ZIP independiente al mismo nivel en la ruta del proyecto indicada abajo. Abre una sesión nueva. Comprueba este archivo antes de pedir cambios.')
        detail = f'<p>{setup}</p><code>{escape(item["destination"])}/gda/SKILL.md</code>'
        if slug == 'gemini-cli':
            detail += '<pre><code>gemini skills list</code></pre><p>' + tr(
                'Run this in a terminal at the game root. If you only have Gemini web, try the prompt as a design exercise and paste the resulting brief into Gemini CLI later.',
                'Ejecuta este comando en una terminal desde la raíz del juego. Si solo tienes Gemini web, usa el prompt para diseñar la partida y pasa el resumen a Gemini CLI después.'
            ) + '</p>'
        reference = tr('Setup reference', 'Referencia de instalación')
    else:
        kind = tr('Game engine', 'Motor de juego')
        inline = slug in ('phaser', 'kaplay')
        label = tr('Inside the scene', 'Dentro de la escena') if inline else tr('From the GDA source repository', 'Desde el repositorio de GDA')
        note = {
            'godot': tr('Import the project in Godot 4 before running the headless checks. Replace godot with your executable name.', 'Importa el proyecto en Godot 4 antes de probarlo sin gráficos. Sustituye godot por el nombre de tu ejecutable.'),
            'unity': tr('This static scan needs the GDA CLI. Test input separately in Unity Editor.', 'Este análisis estático requiere la CLI de GDA. Prueba la entrada por separado en el Editor de Unity.'),
            'phaser': tr('Phaser 3.90 lifecycle example. Use the exact handler registered in create.', 'Ejemplo del ciclo de Phaser 3.90. Usa la misma función registrada en create.'),
            'kaplay': tr('KAPLAY 3001.0.19. The linked probe uses a synthetic event to count callbacks.', 'KAPLAY 3001.0.19. La prueba enlazada cuenta las llamadas con un evento sintético.'),
            'bevy': tr('Requires Rust and the native build dependencies of Bevy 0.17.3.', 'Requiere Rust y las dependencias de compilación de Bevy 0.17.3.'),
        }[slug]
        detail = f'<p>{label}</p><pre><code>{escape(item["example"])}</code></pre><p>{note}</p>'
        reference = tr('Inspect the reference project', 'Ver el proyecto de referencia')
    introduction = tr(
        'GDA is a free AI skill for 2D game development. Install it in your game project before using the prompt.',
        'GDA es una skill gratuita de IA para crear videojuegos 2D. Instálala en tu proyecto antes de usar el prompt.'
    )
    return f"""<!doctype html>
<html lang="{lang}"><head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{escape(title)}</title>
<meta name="description" content="{escape(info['answer'])}">
<link rel="canonical" href="{canonical}">
<link rel="alternate" hreflang="en" href="{url}{route(slug, 'en')}">
<link rel="alternate" hreflang="es" href="{url}{route(slug, 'es')}">
<link rel="alternate" hreflang="x-default" href="{url}{route(slug, 'en')}">
<link rel="icon" href="{root}assets/branding/gda.svg">
<link rel="stylesheet" href="{root}style.css">
<meta property="og:type" content="article">
<meta property="og:site_name" content="2D GameDev Architect">
<meta property="og:locale" content="{'es_ES' if es else 'en_US'}">
<meta property="og:title" content="{escape(title)}">
<meta property="og:url" content="{canonical}">
<meta property="og:description" content="{escape(info['answer'])}">
<meta property="og:image" content="{image}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{escape(title)}">
<meta name="twitter:description" content="{escape(info['answer'])}">
<meta name="twitter:image" content="{image}">
<script type="application/ld+json">{json.dumps(schema, ensure_ascii=False).replace('<', '\\u003c')}</script>
</head>
<body class="handbook">
<a class="skip" href="#main">{tr('Skip to guide','Ir a la guía')}</a>
<header class="topbar"><nav class="wrap" aria-label="{tr('Guide navigation','Navegación de la guía')}">
<a class="brand" href="{home}"><img src="{root}assets/branding/gda.svg" width="32" height="32" alt=""><span>2D GameDev Architect</span></a>
<a href="{home}#guides">{tr('All guides','Todas las guías')}</a>
<a id="lang" hreflang="{tr('es','en')}" href="{root}{other}">{tr('Español','English')}</a>
</nav></header>
<main id="main" class="wrap">
<article>
<header class="guide-heading">
<span class="eyebrow">{kind} / {escape(name)}</span>
<h1>{escape(info['title'])}</h1>
<p>{escape(info['answer'])}</p>
</header>
<div class="guide-layout">
<div>
<h2>{tr('How to reproduce the comparison', 'Cómo repetir la comparación') if slug == 'benchmarks' else tr('Step by step', 'Paso a paso')}</h2>
<ol>{steps}</ol>
<div class="guide-prompt">
<h2>{tr('Prompt for both trials','Prompt para ambas pruebas') if slug == 'benchmarks' else tr('Ask GDA','Pídeselo a GDA')}</h2>
<blockquote>{escape(info['prompt'])}</blockquote>
<button type="button" class="ghost" id="copy" hidden>{tr('Copy prompt','Copiar prompt')}</button>
<span role="status"></span>
</div>
<h2>{tr('How to tell it worked','Cómo saber si funcionó')}</h2>
<p>{escape(info['check'])}</p>
</div>
<aside>
<h2>{tr('Project setup','Preparación') if 'destination' in item else tr('Results in seconds and turns','Resultados en segundos y turnos') if slug == 'benchmarks' else tr('Reference example','Ejemplo de referencia')}</h2>
{detail}
<p><a class="link" href="{escape(source)}">{reference} ↗</a></p>
<hr>
<p>{tr('Use the same prompt with and without GDA. Keep the control workspace free of skills.', 'Usa el mismo prompt con y sin GDA. Mantén el proyecto de control libre de skills.') if slug == 'benchmarks' else introduction}</p>
<p><a class="link" href="{root}{route('beginners' if slug == 'benchmarks' else 'benchmarks', lang)}">{tr('Try a PNG and WAV check','Prueba con PNG y WAV') if slug == 'benchmarks' else tr('Compare debugging with and without GDA','Compara la depuración con y sin GDA')}</a></p>
<p><a class="link" href="{home}#install">{tr('Install GDA','Instala GDA')}</a> · <a class="link" href="{download}">{tr('Download ZIP','Descargar ZIP')}</a></p>
<p><a class="link" href="{repo}/blob/main/skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md">{tr('Tested versions and limits','Versiones probadas y límites')}</a></p>
</aside></div>
<a class="guide-next" href="{root}{route(related, lang)}"><span class="eyebrow">{tr('Related guide','Guía relacionada')} / {escape(target['name'])}</span><strong>{escape(target[lang]['title'])} →</strong></a>
</article>
</main>
<footer class="wrap"><a href="{repo}">2D GameDev Architect · sebakine / GitHub ↗</a><a class="coffee" href="https://ko-fi.com/sebakinedev" rel="noopener noreferrer"><span>Ko-fi</span>{tr('Support GDA','Apoya GDA')}</a></footer>
<script>
const button = document.querySelector('#copy');
const quote = document.querySelector('blockquote');
button.hidden = false;
button.onclick = async () => {{
  const status = document.querySelector('[role=status]');
  status.textContent = "";
  try {{
    await navigator.clipboard.writeText(quote.textContent);
    status.textContent = "{tr('Copied','Copiado')}";
  }} catch {{
    window.getSelection().selectAllChildren(quote);
    status.textContent = "{tr('Copy the selected text','Copia el texto seleccionado')}";
  }}
}};
</script></body></html>""", title
