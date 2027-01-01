//! Opt-in bilingual hints. Never execute the requested action or infer approval.
const HINTS: &[(&str, &str)] = &[
    ("/pitch","game brief|resumen de juego|resumen del juego|smart discovery|smart defaults|genre guidance|quiero crear un videojuego|quiero hacer mi primer videojuego|quiero un videojuego|i want to build a game|create my first video game|quiero un juego|quiero hacer uno de|i want a game|make my first game|build my first game|create my first game|my first videogame|hacer mi primer juego|crear mi primer juego|mi primer videojuego|build my very first game|empezar un juego|game idea|brainstorm|idea de juego|idea para un juego|crear un juego|hacer un videojuego|hacer un juego|make a game|create a game"),
    ("/plan","qué puedo terminar|what can i finish|qué puedo construir en|what can i build in|recorta el alcance|reduce el alcance|cut scope|scope down|plan a prototype|plan the prototype|planifica el prototipo|planifica un prototipo|qué falta para terminar|what s left to finish|what is left to finish|roadmap|milestones|choose an engine|hoja de ruta|hitos|motor elegir"),
    ("/art","creative direction|dirección creativa|art direction|looks flat|looks plastic|dirección artística|se ve plano|parece de plástico"),
    ("/arch","architecture|state machine|arquitectura|máquina de estados"),
    ("/juice","game feel|sensación de juego|salto se siente flotante|jump feels floaty|controles se sienten pesados|controls feel sluggish|hit feedback|hit stop|impacto de los golpes|sensación de los golpes"),
    ("/narrative","dialogue|story arc|diálogos|arco narrativo"),
    ("/ui","hud|menu layout|menús|interfaz"),
    ("/qa","regression tests|test plan|pruebas de regresión|plan de pruebas"),
    ("/security","security review|secret leaks|revisión de seguridad|filtración de secretos"),
    ("/start","initialize gda|set up gda|inicializa gda|configura gda"),
    ("/resume","cómo seguimos|what should i do next|where we left off|resume work|donde quedamos|retoma el trabajo"),
    ("/doctor","game doctor|diagnose my game|diagnostica mi juego|qué falla en mi juego|what s wrong with my game|what is wrong with my game|existing project|diagnose my project|proyecto existente|diagnostica mi proyecto"),
    ("/review","revisa mi hud|review my hud|visual review|revisión visual|review my screenshots|revisa mis capturas|revisa el aspecto visual|code review|review my code|revisión de código|revisa mi código"),
    ("/prototype","first playable build|primera versión jugable|prototype|greybox|prototipo|caja gris"),
    ("/level","add another level|add a level|agregar un nivel|añadir un nivel|quiero otro nivel|level design|design a level|diseño de niveles|diseña un nivel"),
    ("/balance","difficulty curve|balance the economy|curva de dificultad|equilibra la economía"),
    ("/optimize","fps|stuttering|frame pacing|tirones|rendimiento|va lento|runs slowly"),
    ("/debug","crashes|through walls|debug|se cierra|atraviesa las paredes|depura|atraviesa el suelo|se cae por el suelo|falls through the floor|falls through the ground|se duplica el daño al reiniciar|damage doubles after restart|se queda pegado a la pared|gets stuck on walls|reinicio gano el doble de puntos|score doubles when i restart|se me borró la partida|progress disappears"),
    ("/playtest","me pierdo después de|i get lost after|playtest|test my first game|prueba mi primer juego|test my game|try my game|prueba mi juego|probar mi juego|prueba mi videojuego|win and restart|ganar y reiniciar|player feedback|prueba con jugadores|opiniones de jugadores"),
    ("/refactor","refactor|split this script|refactoriza|divide este script"),
    ("/save","save game|save system|save files|partida guardada|sistema de guardado"),
    ("/export","export|build for android|exportar|exporta|compilar para android"),
    ("/release","ya se puede publicar|ready to publish|release checklist|publish on steam|launch checklist|publicar en steam|lista de lanzamiento"),
    ("/review-loop","review loop|independent reviews|ciclo de revisión|revisiones independientes"),
    ("/drift","design drift|compare docs|desvíos de diseño|compara la documentación"),
    ("/resolve","resolve findings|triage findings|resolver hallazgos|prioriza los hallazgos"),
    ("/audit","audit the build|build audit|audita la compilación|auditoría de la build"),
    ("/bootstrap","document this game|bootstrap docs|documenta este juego|genera la documentación"),
    ("/lite","cambiar el color del personaje|change the character color|safe iteration|iteración segura|cambio reversible|reversible change|tiny fix|small patch|arreglo mínimo|parche pequeño"),
];

// Only recommend a guide on a single clear match. A theme alone is not a genre.
const GENRES: &[(&str, &str)] = &[
    (
        "boomer-shooter-25d",
        "boomer shooter|retro fps|shooter 2 5d",
    ),
    ("bullet-hell", "bullet hell|danmaku|infierno de balas"),
    ("card-game", "card game|juego de cartas|juego de naipes"),
    (
        "endless-runner",
        "endless runner|corredor infinito|carrera infinita",
    ),
    (
        "farming-sim",
        "farming sim|farming simulator|farming game|juego de granja|simulador de granja",
    ),
    ("metroidvania", "metroidvania"),
    (
        "platformer",
        "platformer|juego de plataformas|videojuego de plataformas",
    ),
    ("puzzle", "puzzle|puzzles|rompecabezas|acertijos"),
    ("roguelike", "roguelike|roguelite"),
    ("survival", "survival|supervivencia"),
    (
        "top-down-rpg",
        "top down rpg|rpg cenital|rpg con vista cenital",
    ),
    (
        "tower-defense",
        "tower defense|tower defence|defensa de torres",
    ),
    ("visual-novel", "visual novel|novela visual"),
];

pub fn genre(text: &str) -> Option<&'static str> {
    let normalized = fold_diacritics(text);
    let tokens: Vec<_> = normalized
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    let mut found = GENRES
        .iter()
        .filter(|(slug, patterns)| normalized == *slug || matches_phrase(&tokens, patterns));
    let (slug, _) = found.next()?;
    found.next().is_none().then_some(*slug)
}

fn matches_phrase(words: &[&str], patterns: &str) -> bool {
    patterns.split('|').any(|pattern| {
        let folded = fold_diacritics(pattern);
        let tokens: Vec<_> = folded.split_whitespace().collect();
        !tokens.is_empty()
            && words
                .windows(tokens.len())
                .any(|window| window == tokens.as_slice())
    })
}

fn fold_diacritics(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

// Only remove complete, bounded editing restrictions. Other negations stay intact.
fn read_only_clause<'a>(words: &[&'a str]) -> (Vec<&'a str>, bool) {
    // Input has already been folded to lowercase without accents.
    for clause in [
        "sin programar todavia",
        "sin programar",
        "without coding yet",
        "sin escribir codigo",
        "without writing code",
        "no code yet",
        "en modo de solo lectura",
        "solo lectura",
        "read only",
        "sin editar archivos",
        "sin modificar nada",
        "sin cambiar nada",
        "sin tocar archivos",
        "sin editar",
        "sin modificar archivos",
        "sin cambiar archivos",
        "sin tocar nada",
        "sin hacer cambios",
        "without editing files",
        "without making changes",
        "without changing anything",
        "without editing",
        "without changes",
        "without edits",
        "without modifying files",
        "without changing files",
    ] {
        let tokens: Vec<_> = clause.split_whitespace().collect();
        if let Some(pos) = words
            .windows(tokens.len())
            .position(|window| window == tokens.as_slice())
        {
            let mut stripped = Vec::with_capacity(words.len() - tokens.len());
            stripped.extend_from_slice(&words[..pos]);
            stripped.extend_from_slice(&words[pos + tokens.len()..]);
            return (stripped, true);
        }
    }
    (words.to_vec(), false)
}

pub fn parse(text: &str) -> Result<(&'static str, bool), String> {
    let error = || "No unambiguous suggestion. Choose an explicit /phase".to_string();
    if text.len() > 4096 {
        return Err(error());
    }
    let normalized = fold_diacritics(text);
    let words: Vec<_> = normalized
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    let (words_vec, read_only) = read_only_clause(&words);
    let words = words_vec.as_slice();
    // Keep negations conservative except for explicit beginner or symptom phrases.
    let words = match words {
        [task @ .., "pero", "no", "se", "por", "donde", "empezar"]
        | [task @ .., "but", "i", "don", "t", "know", "where", "to", "start"] => task,
        ["nunca", "he", "hecho", "videojuegos", "quiero", ..]
        | ["no", "se", "programar", "y", "quiero", ..]
        | ["nunca", "he", "programado", "y", "quiero", ..] => &words[4..],
        ["i", "can", "t", "code", "and", "want", "to", rest @ ..]
        | ["i", "cannot", "code", "and", "want", "to", rest @ ..] => rest,
        ["first", "game"] | ["my", "first", "game"] | ["mi", "primer", "juego"] => {
            return Ok(("/pitch", read_only))
        }
        ["mi", "personaje", "no", "salta"]
        | ["my", "character", "cannot", "jump"]
        | ["my", "character", "can", "t", "jump"]
        | ["my", "character", "cant", "jump"] => return Ok(("/debug", read_only)),
        other => other,
    };
    if words.windows(2).any(|w| w == ["can", "t"])
        || words.iter().any(|s| {
            matches!(
                *s,
                "no" | "never"
                    | "evitar"
                    | "cannot"
                    | "cant"
                    | "not"
                    | "don"
                    | "dont"
                    | "without"
                    | "nunca"
                    | "sin"
                    | "evita"
                    | "avoid"
            )
        })
    {
        return Err(error());
    }
    // A previously approved brief is context, never permission to build.
    let words = match words {
        [rest @ .., "from", "the", "approved", "game", "brief"]
        | [rest @ .., "con", "el", "game", "brief", "aprobado"]
        | [rest @ .., "con", "el", "resumen", "del", "juego", "aprobado"] => rest,
        _ => words,
    };
    let matches: Vec<_> = HINTS
        .iter()
        .filter(|(_, patterns)| matches_phrase(words, patterns))
        .map(|(route, _)| *route)
        .collect();
    // A HUD can be the subject of a task. Never decide between separate actions.
    let route = match matches.as_slice() {
        ["/optimize"]
            if matches_phrase(words, "retro fps")
                && matches_phrase(words, "quiero un|quiero una|i want a|i want an")
                && !matches_phrase(
                    words,
                    "frame pacing|stuttering|rendimiento|tirones|va lento|runs slowly",
                ) =>
        {
            "/pitch"
        }
        [only] => *only,
        [] if matches_phrase(words, "quiero un|quiero una|i want a|i want an")
            && genre(text).is_some() =>
        {
            "/pitch"
        }
        ["/plan", "/prototype"]
            if matches_phrase(
                words,
                "plan a prototype|plan the prototype|planifica el prototipo|planifica un prototipo",
            ) && !words
                .iter()
                .any(|w| matches!(*w, "and" | "or" | "then" | "y" | "o" | "luego")) =>
        {
            "/plan"
        }
        ["/pitch", "/art"]
            if matches_phrase(words, "game brief|resumen del juego|resumen de juego") =>
        {
            "/pitch"
        }
        ["/pitch", "/optimize"]
            if matches_phrase(words, "retro fps")
                && !matches_phrase(
                    words,
                    "frame pacing|stuttering|rendimiento|tirones|va lento|runs slowly",
                ) =>
        {
            "/pitch"
        }
        ["/ui", action] | [action, "/ui"]
            if matches!(*action, "/pitch" | "/review" | "/lite")
                && words.contains(&"hud")
                && !words
                    .iter()
                    .any(|w| matches!(*w, "and" | "or" | "then" | "y" | "o" | "luego")) =>
        {
            *action
        }
        _ => return Err(error()),
    };
    Ok((route, read_only))
}

#[cfg(test)]
fn suggest(text: &str) -> Result<&'static str, String> {
    parse(text).map(|(phase, _)| phase)
}

#[test]
fn bilingual_corpus() {
    let rows = include_str!("../tests/evaluations/intents.tsv");
    assert_eq!(rows.lines().count(), 60);
    for row in rows.lines() {
        let mut fields = row.split('\t');
        let expected = fields.next().unwrap();
        for prompt in fields {
            assert_eq!(suggest(prompt).unwrap_or("-"), expected, "{prompt}");
        }
    }
    assert_eq!(suggest("¿Dónde quedamos?").unwrap(), "/resume");
    assert_eq!(suggest("donde quedamos").unwrap(), "/resume");
    assert_eq!(suggest("Mi juego parece de plastico").unwrap(), "/art");
    assert_eq!(suggest("Mi juego parece de plástico").unwrap(), "/art");
    assert_eq!(suggest("revisa mi codigo").unwrap(), "/review");
    assert_eq!(suggest("diseno de niveles").unwrap(), "/level");
}

#[test]
fn player_requests() {
    for row in include_str!("../tests/evaluations/player-intents.tsv").lines() {
        let (route, prompt) = row.split_once('\t').unwrap();
        assert_eq!(suggest(prompt).unwrap_or("-"), route, "{prompt}");
    }
}

#[test]
fn field_requests() {
    for row in include_str!("../tests/evaluations/field-requests.tsv").lines() {
        let (route, prompt) = row.split_once('\t').unwrap();
        assert_eq!(suggest(prompt).unwrap_or("-"), route, "{prompt}");
    }
}

#[test]
fn discovery_restrictions() {
    for prompt in [
        "Quiero un juego de pesca. Elige tú. Sin programar todavía.",
        "Sin escribir codigo, quiero una novela visual",
        "Quiero crear un videojuego sin escribir código",
        "Game brief for a puzzle. No code yet.",
    ] {
        assert_eq!(parse(prompt).unwrap(), ("/pitch", true), "{prompt}");
    }
    assert!(parse("No quiero un juego de pesca sin programar todavía").is_err());
}

#[test]
fn everyday_requests_and_abstentions() {
    for (request, expected) in [
        ("No sé programar y quiero hacer mi primer juego", "/pitch"),
        ("I can't code and want to make my first game", "/pitch"),
        ("Mi personaje no salta", "/debug"),
        ("My character cannot jump", "/debug"),
        ("Mi personaje atraviesa el suelo", "/debug"),
        ("My player falls through the floor", "/debug"),
        ("Se duplica el daño al reiniciar", "/debug"),
        ("Damage doubles after restart", "/debug"),
    ] {
        assert_eq!(suggest(request).unwrap(), expected);
    }
    for request in [
        "No quiero hacer mi primer juego",
        "No sé programar y quiero evitar crear un juego sin ayuda",
        "I can't make my first game",
        "Do not debug",
        "Do not build the prototype from the approved Game Brief",
        "Planifica el prototipo y luego crea la primera versión jugable",
        "Cut scope and build a prototype",
        "Mi personaje no salta y quiero exportar",
        "My player falls through the floor and I want a code review",
    ] {
        assert!(suggest(request).is_err());
    }
}
