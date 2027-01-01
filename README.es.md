<div align="center">

<img src="assets/atlas/companions.webp" width="142" alt="Brasa + Lumen">
<h1>2D GameDev Architect (GDA)</h1>
<strong>De una idea a un nivel jugable con tu asistente de IA</strong>

[English](README.md) · [Español](README.es.md) · [Qué hace GDA](#workflow) · [Instalación](#install) · [Juegos reales](#showcase) · [Benchmarks](docs/evaluation.md) · [29 Rutas](docs/commands.md) · [Guías de motores e IA](https://sebakine.github.io/2d-gamedev-architect-skill/es.html#guides) · [Web](https://sebakine.github.io/2d-gamedev-architect-skill/es.html)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![macOS](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml) [![Security Audit](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml) [![Claude Directory](https://img.shields.io/badge/Claude_Directory-Official-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-51d9be)](LICENSE) [![v1.5.0](https://img.shields.io/badge/descargar-v1.5.0-7568df)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.5.0/gda-skills-standalone.zip)

<a href="https://ko-fi.com/sebakinedev"><img src="assets/branding/kofi.svg" width="185" height="28" alt="Apoya GDA en Ko-fi"></a>

</div>

![Brasa y Lumen observan las estrellas desde su taller sobre el puerto](assets/atlas/roof.webp)

**2D GameDev Architect (GDA)** es una skill de IA de código abierto creada por [sebakine](https://github.com/sebakine) para desarrollar videojuegos 2D y 2.5D en **Godot 4, Unity, Phaser, KAPLAY y Bevy (Rust)**. Crea tu [primer prototipo jugable](docs/getting-started.md) con Claude Code, Codex, Antigravity, Cursor o Windsurf. ¿Ya tienes un juego? Usa la [CLI local en Rust](docs/cli.md) para revisar dependencias, transparencias de sprites y saturación de audio.

```bash
npx skills add sebakine/2d-gamedev-architect-skill --skill 2d-gamedev-architect-skill
```

**¿Tu primer juego?** Prueba «Ayúdame a crear un juego de una habitación donde una luz revele una salida oculta. Propón un control, una forma de ganar y cómo reiniciar. Pregunta solo lo que cambie el juego». [Comprueba la primera partida](https://sebakine.github.io/2d-gamedev-architect-skill/es/first-play/) · [Compara resultados con y sin GDA](https://sebakine.github.io/2d-gamedev-architect-skill/es/benchmarks/)

## Tres mundos para diseñar

Estas ilustraciones generadas con IA tienen interfaces diseñadas para cada escena. Los motores son destinos sugeridos. [Ver capturas de juegos reales](#showcase).

| [Bellfall](assets/atlas/spire.webp) · Godot 4 | [Alpine Relay](assets/atlas/alpine.webp) · Unity | [Below the Tide](assets/atlas/abyss.webp) · Phaser |
|---|---|---|
| ![Un golpe causa 48 puntos de daño a la polilla mecánica](assets/atlas/spire2.webp) | ![Segundo puesto a 108 km/h en los Alpes](assets/atlas/alpine2.webp) | ![Sonar a 124,6 metros con 80 % de oxígeno](assets/atlas/abyss2.webp) |
| Haz visible el daño de cada golpe. | Muestra al rival y la próxima curva. | Mantén a la vista oxígeno y profundidad. |

Selecciona el título para ver la composición panorámica o la imagen para ver la versión móvil.

### Prueba una decisión de diseño en tu juego

> Usa GDA. Tengo cuatro horas para crear un prototipo de buceo. Quiero encontrar una ruina con el sonar antes de agotar el oxígeno. Planifica la versión jugable más pequeña. Sin programar todavía.

En `main`, empieza con un **resumen de juego** en el chat. Pide un **hito jugable** con tiempo disponible y recortes concretos. Cuando apruebes la implementación, prueba un caso límite. ¿Abrir el mapa detiene el consumo de oxígeno? Pide una **prueba de juego** para comprobarlo y una **revisión visual** para verificar si la alerta se lee en el móvil.

<a id="workflow"></a>
## Cómo trabaja GDA

GDA elige una de [29 rutas](docs/commands.md) para la tarea actual. Puedes hablarle en español, sin memorizar comandos. Los [12 perfiles de trabajo](skills/2d-gamedev-architect-skill/agents) aportan criterios de diseño, arte, sonido, programación y pruebas cuando hacen falta.

| Si te pasa esto | Prueba a pedirle |
|---|---|
| Tienes una idea y poco tiempo | «Elige una mecánica y dime qué dejar fuera para terminar el sábado». |
| El salto se siente pesado | «Mantén la altura. Cambia solo la caída y dime cómo comparar ambas versiones». |
| El jugador pierde de vista al enemigo | «Revisa esta captura a tamaño de móvil. ¿Qué elemento compite con el enemigo?» |
| Tras reiniciar se duplica el daño | «Reproduce el fallo dos veces, identifica quién escucha el evento y propón un cambio reversible». |

La [CLI de Rust](docs/cli.md) permite comprobar dependencias, sprites, audio y tiempos de fotograma sin conexión. La memoria del proyecto es opcional. Si no se pudo ejecutar el juego, la prueba queda pendiente. Para saber si una mecánica se entiende o divierte, observa a alguien jugar. [Ver evaluaciones y límites](docs/evaluation.md).

<a id="install"></a>

[Crea tu primer juego con Gemini CLI](https://sebakine.github.io/2d-gamedev-architect-skill/es/gemini-cli/) · [Corrige un salto en Godot](https://sebakine.github.io/2d-gamedev-architect-skill/es/godot/) · [Prueba una regla en Bevy](https://sebakine.github.io/2d-gamedev-architect-skill/es/bevy/)

## Instalación

Elige **un solo método** por proyecto y abre una sesión nueva de tu asistente de IA en la raíz de tu juego:

| Método | Ideal para | Cómo empezar |
|---|---|---|
| **CLI `skills.sh`** | Instalación rápida multi-agente en terminal *(copia una sola carpeta autocontenida; conserva `--skill`, el repo también guarda la copia del plugin de Claude)* | `npx skills add sebakine/2d-gamedev-architect-skill --skill 2d-gamedev-architect-skill` |
| **[ZIP compacto](https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip)** | Skill principal de `main` con roles integrados, sin archivos extra del repositorio | [Instalar con la CLI](docs/installation.md#compact-zip) · [SHA-256](https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip.sha256) |
| **[Directorio Oficial de Claude](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)** | Claude Code, Cowork y Claude apps | Instalación oficial en 1 clic (ciclo de revisión independiente) |
| **[ZIP independiente (v1.5.0)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.5.0/gda-skills-standalone.zip)** | Cero dependencias (sin Rust, Python ni Node) | Extrae las 13 carpetas (`gda` + 12 `gda-*`) directamente en la carpeta de skills de tu asistente |
| **[CLI Rust (v1.5.0)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.5.0)** | Auditorías estáticas locales, MCP y actualizaciones | `gda install --host cursor --root .` |
| **[GitHub Action (v1.5.0)](https://github.com/marketplace/actions/gda-2d-gamedev-architect-check)** | Revisa arquitectura, PNG y WAV en integración continua. [Ejemplo de uso](docs/action.md) | `uses: sebakine/2d-gamedev-architect-skill@v1.5.0` |

**Para una instalación ligera**, extrae el ZIP compacto en la carpeta de skills indicada abajo. Comprueba que exista `2d-gamedev-architect-skill/SKILL.md`. Este ZIP excluye la galería y los proyectos de muestra con licencia propia. El comando de GitHub puede copiar ambos. Elige un solo método por proyecto.

| Asistente de IA | Carpeta destino para el ZIP independiente | Archivo esperado del router | Primera petición |
|---|---|---|---|
| Claude Code | `.claude/skills/` | `.claude/skills/gda/SKILL.md` | `/gda /pitch` |
| Codex | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `$gda /doctor` |
| Antigravity | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `Usa GDA /plan` |
| Cursor | `.cursor/skills/` | `.cursor/skills/gda/SKILL.md` | `Usa GDA /debug` |
| Windsurf | `.windsurf/skills/` | `.windsurf/skills/gda/SKILL.md` | `Usa GDA /resume` |
| Gemini CLI | `.gemini/skills/` | `.gemini/skills/gda/SKILL.md` | `Usa GDA /pitch` |

Codex y Antigravity comparten `.agents/skills/` (y `skills.sh` también instala Cursor en `.agents/skills/`). Las rutas con barra como `/pitch` son guías internas; también puedes escribir en lenguaje natural en español o inglés. Consulta la [guía completa de instalación](docs/installation.md), [paquetes de plugins](docs/plugins.md), [economía de tokens](docs/token-economy.md) y [primera sesión](docs/getting-started.md).

## Elige por dónde empezar

Prueba estos mensajes con la skill de este repositorio. La CLI local sugiere una ruta. El asistente realiza la sesión con las herramientas que tenga disponibles.

| Objetivo | Mensaje para tu asistente |
|---|---|
| **Primer juego** · `/pitch` | «Quiero crear mi primer juego sobre atrapar estrellas. Propón una pantalla y un botón. Espera mi aprobación, hazlo jugable sin conexión y enséñame a reiniciar». |
| **Prueba de juego** · `/playtest` | «Prueba mi juego desde cero. Gana, pierde y reinicia dos veces. Dime qué falló y qué quedó sin probar. Deja el código intacto». |
| **Diagnóstico del proyecto** · `/doctor` | «Revisa mi juego sin modificarlo. Identifica el motor, comprueba cómo se reinicia la partida y dime qué riesgo investigar primero». |
| **Revisión visual** · `/review` | «Revisa mis capturas a tamaño de móvil. ¿Qué señal cuesta más ver, dónde y por qué? Propón una corrección». |
| **Sensación de juego** · `/juice` | «El salto se siente flotante. Compara el mismo salto antes y después de un cambio. Conserva la altura máxima». |
| **Cambio reversible** · `/lite` | «Haz un cambio reversible para agrandar el texto. Comprueba que cabe la etiqueta más larga y dime cómo deshacerlo». |

## Tu primera revisión

Pega este mensaje en tu asistente de IA dentro de cualquier juego existente:

> Usa GDA /doctor en modo de solo lectura. Identifica el motor y las pruebas de su versión. Sigue lo que ocurre al reiniciar dos veces. Señala un riesgo, el archivo que revisarías y cómo reproducirlo. Indica qué quedó sin verificar.

Por ejemplo, si al reiniciar cada moneda suma dos puntos, suele quedar un evento registrado en la escena anterior. Pide una prueba que cuente una sola respuesta por moneda antes y después de reiniciar dos veces.

<details><summary><b>¿Empiezas un juego desde cero? Copia este prompt de /pitch</b></summary>

> Usa GDA /pitch. Tengo seis horas para crear un juego de plataformas en Godot donde una linterna revela caminos ocultos. Compara dos formas de enseñar la mecánica, recomienda motor y dirección visual con evidencia, define cómo se gana y se pierde y espera mi aprobación antes de programar.

</details>

### De una idea a un resumen jugable

> Usa GDA /pitch. Quiero un juego de pesca relajante para el móvil. Elige tú los detalles. Muéstrame los primeros diez segundos y una forma de probar la idea. Sin programar todavía.

Si falta una decisión importante, GDA pregunta de una en una. Si delegas, recibes una propuesta breve en el chat. Por ejemplo, toca la pantalla cuando se hunda el flotador. Si te adelantas, el pez escapa. Las ondas avisan de la picada incluso sin sonido. Prueba primero un estanque y deja la tienda para después. La programación se aprueba por separado.

[Explorar las 13 guías de género](skills/2d-gamedev-architect-skill/genres/) · [Definir la dirección creativa](skills/2d-gamedev-architect-skill/modules/03-art-audio-spec.md)

### Del resumen al prototipo jugable

> Usa GDA /plan. Tengo cuatro horas y una escena de estanque que ya funciona. Planifica una ronda de pesca que se entienda sin sonido. ¿Qué dejarías para después? Sin programar todavía.

Conserva un estanque y deja la tienda para después. Dedica tres horas a la interacción y una a integrar y probar. Tras aprobar el alcance y confirmar qué parte del juego lleva la cuenta de capturas, prueba esto en una sesión nueva.

> Usa GDA /prototype. Construye la ronda aprobada. Muéstrame cómo jugar. Prueba un toque anticipado, un doble toque durante la picada y dos reintentos. Dime qué comprobaste realmente.

## ¿Qué puedo pedirle?

| En tus palabras | Ruta | Qué obtienes |
|---|---|---|
| Tengo una idea de juego, ¿por dónde empiezo? | [`/pitch`](skills/2d-gamedev-architect-skill/modules/01-discovery-gdd.md) | Una decisión importante o un resumen con opciones ajustables |
| ¿Qué puedo terminar este fin de semana? | [`/plan`](skills/2d-gamedev-architect-skill/modules/02-agile-roadmap.md) | Un hito jugable con recortes explícitos y criterios de aceptación |
| ¿Dónde quedamos? | [`/resume`](skills/2d-gamedev-architect-skill/modules/11-resume.md) | Decisiones guardadas o revisión del juego en modo de solo lectura y un próximo paso |
| Mi personaje atraviesa las paredes | [`/debug`](skills/2d-gamedev-architect-skill/modules/18-debug.md) | Reproducción de causa raíz, revisión de colisiones, arreglo mínimo y test |
| Mis sprites se ven planos o tienen bordes blancos | [`/art`](skills/2d-gamedev-architect-skill/modules/03-art-audio-spec.md) | Traductor visual a ajustes reales: alfa/halos, filtrado e iluminación |
| Los golpes no tienen fuerza | [`/juice`](skills/2d-gamedev-architect-skill/modules/05-game-feel-juice.md) | Hitstop, anticipación, cámara, sonido y respuesta de impacto |
| El juego da tirones en el móvil | [`/optimize`](skills/2d-gamedev-architect-skill/modules/17-optimize.md) | Prueba en dispositivo, draw calls/memoria y presupuesto `p95`/`p99` |
| ¿Podemos lanzar esta versión en Steam / itch.io? | [`/release`](skills/2d-gamedev-architect-skill/modules/23-release.md) | Bloqueos, checklists de SteamPipe/butler, evidencia y plan de rollback |

Explora las [29 rutas](docs/commands.md), [5 guías de motores](skills/2d-gamedev-architect-skill/engines) y [13 guías de géneros](skills/2d-gamedev-architect-skill/genres).

<a id="showcase"></a>
## Proyectos de referencia (2D Godot 4 + 2.5D Bevy Rust)

### 1. Aether Sanctum · Acción-Plataformas 2D (Godot 4.7.2)

![Aether Sanctum en Godot 4. Un caballero salta entre plataformas iluminadas por antorchas en un santuario en ruinas.](assets/showcase/aether-sanctum.png)

<p><img src="assets/showcase/entrance.png" width="49%" alt="Primera sala y cristal"> <img src="assets/showcase/portal.png" width="49%" alt="Centinela protegiendo el portal"></p>

Abre [project.godot](showcase/godot-aether-sanctum/project.godot) en Godot 4.7.2 para inspeccionar un vertical slice 2D completo (paralaje con iluminación, mapas normales, feedback de combate, rig de audio a 48 kHz y fronteras limpias de dominio/adaptadores). Las [cinco pruebas sin ventana](showcase/godot-aether-sanctum/tests/run_tests.gd) pasan limpias sin fugas al cerrar, y todas las compuertas estrictas de `gda` terminan con cero hallazgos.

### 2. Solaris Breach · Shooter 2.5D estilo DOOM (Bevy 0.17 · Rust)

<p><img src="assets/showcase/solaris-breach.png" width="49%" alt="Combate 2.5D en pasillos de Solaris Breach contra el Centinela Demoníaco con el Cañón Solar"> <img src="assets/showcase/solaris-portal.png" width="49%" alt="Portal de Extracción desbloqueado en Solaris Breach"></p>

Ejecuta `cargo run --locked` dentro de [showcase/bevy-solaris-breach](showcase/bevy-solaris-breach/README.md) para jugar un shooter 2.5D en primera persona hecho en Rust con HDR Bloom, iluminación dinámica de pasillos, sprites *billboard* 2D sin halos y audio a 48 kHz. Pasa las 5 pruebas deterministas de dominio y ECS (`MinimalPlugins` con `cargo test --locked`), `cargo clippy -- -D warnings` y todas las compuertas estrictas de `gda` (`validate`, `analyze`, `slop`, `assets`, `audio`) con cero hallazgos.

## CLI local en Rust y servidor MCP

El [CLI opcional en Rust](docs/cli.md) funciona sin conexión y sin dependencias externas en ejecución (`#![forbid(unsafe_code)]`, `0` llamadas a shell). Su servidor MCP local confinado al workspace expone **9 herramientas, 70 recursos y 29 prompts** (`v1.5.0`, con binarios para Windows x64, Linux x64, macOS Intel y macOS Apple Silicon).

```sh
gda doctor . --full           # Diagnóstico unificado de motor, estado, código, slop, PNG y WAV (--rescue añade orden seguro)
gda analyze . --strict        # Ciclos de dependencia, God Objects, HTML/escenas y señales
gda slop . --strict           # 12 anti-patrones por motor (Godot, Unity, Web/Canvas, Bevy)
gda assets . --heuristics     # Integridad PNG, presupuestos RGBA8, transparencia falsa y halos alfa
gda audio . --strict          # Cabeceras WAV, clipping, silencio y frecuencia de muestreo
gda graph . --mermaid         # Exporta el grafo de scripts (Mermaid, DOT o JSON)
```

También incluido en `v1.5.0` (o compilando con `cargo install --path . --locked`): `gda init --engine <godot|unity|web|bevy> [--layered]` crea una estructura mínima de juego sin Python; `gda mcp` confina las rutas al workspace por defecto (`--workspace` / `--allow-any-root`, más `gda mcp config --host windsurf`); y `gda next --intent "el juego se cierra"` mapea frases en español o inglés a la ruta respetando el estado.

[Pruebas por motor](skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md) · [Benchmarks](docs/evaluation.md) · [GitHub Actions](docs/action.md) · [Fluidez FPS](docs/performance.md) · [CLI y MCP](docs/cli.md) · [Solución de problemas](docs/troubleshooting.md) · [FAQ](docs/faq.md) · [Compatibilidad](docs/compatibility.md) · [Hoja de ruta](ROADMAP.md)

## Contribuir y seguridad

[Abre un issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) con la versión del motor y los pasos para reproducir, reporta vulnerabilidades de forma privada según [SECURITY.md](SECURITY.md) o [envía una pull request](CONTRIBUTING.md) con un cambio acotado y una [prueba](TESTING.md).

[Apache-2.0 (Core)](LICENSE) · [Licencia Showcases](showcase/LICENSE-SHOWCASE.md) · [NOTICE](NOTICE) · [sebakine](https://github.com/sebakine)
