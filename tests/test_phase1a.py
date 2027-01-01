"""Exercise CLI, MCP stdio and the composite action in disposable workspaces."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

BASE = Path(__file__).resolve().parents[1]
BIN = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")


@unittest.skipUnless(BIN.is_file(), "Build the release CLI first")
class PhaseOne(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="gda phase 1 ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.state = self.root / "docs/STATE.md"

    def cli(self, *args, code=0):
        p = subprocess.run([BIN, *args], cwd=self.root, capture_output=True, timeout=15)
        self.assertEqual(p.returncode, code, p.stderr)
        return p.stdout

    def rpc(self, method, **params):
        req = dict(jsonrpc="2.0", method=method, params=params, id=1)
        raw = subprocess.check_output([BIN, "mcp"], input=(json.dumps(req) + "\n").encode(),
                                      cwd=self.root, timeout=15)
        response = json.loads(raw)
        self.assertEqual(response["id"], 1)
        return response

    def tool(self, name, **args):
        return self.rpc("tools/call", name=name, arguments=args)["result"]

    def test_lock_removal_requires_individual_authorization(self):
        self.cli("state", "init")
        self.cli("state", "set", "Engine=godot", "Genre=rpg", "Locked=Engine,Genre")
        before = self.state.read_bytes()
        for key in ("none", "Engine", "Genre", "Task"):
            self.cli("state", "set", "Task=edited", "Locked=" + key, code=2)
            result = self.tool("gda_update_state", updates={"Task": "edited", "Locked": key})
            self.assertTrue(result["isError"])
            self.assertEqual(before, self.state.read_bytes())
        self.cli("state", "set", "Locked=none", "--unlock", "Engine", code=2)
        self.cli("state", "set", "Task=one", "Task=two", code=2)
        self.assertEqual(before, self.state.read_bytes())
        self.cli("state", "set", "Locked=Genre", "--unlock", "Engine")
        self.cli("state", "set", "Engine=web")
        self.cli("state", "set", "Genre=puzzle", code=2)
        self.assertFalse(self.tool("gda_update_state", updates={"Genre": "puzzle"},
                                   unlock=["Genre"])["isError"])
        self.cli("state", "set", "Genre=rpg", code=2)
        self.assertFalse(self.tool("gda_update_state", updates={"Locked": "none"},
                                   unlock=["Genre"])["isError"])
        self.cli("state", "set", "Genre=rpg")

    def test_invalid_updates_and_pending_write_preserve_state(self):
        self.cli("state", "init")
        before = self.state.read_bytes()
        self.cli("state", "init", code=2)
        self.cli("state", "set", "Phase=/unknown", code=2)
        for args in ({"unlock": "Engine"}, {"unlock": [None]}, {"root": False},
                     {"updates": {"Task": "line\nbreak"}}, {"updates": {"Task": 123}}):
            args.setdefault("updates", {"Task": "edited"})
            self.assertTrue(self.tool("gda_update_state", **args)["isError"])
        pending = self.state.with_name(".STATE.md.pending")
        pending.write_bytes(b"another writer")
        self.cli("state", "set", "Task=test", code=2)
        self.assertEqual(before, self.state.read_bytes())
        self.assertEqual(pending.read_bytes(), b"another writer")
        pending.unlink()
        self.cli("state", "set", "Task=recovered")

    def compare_route(self, requested, expected):
        decision = json.loads(self.cli("next", ".", requested))
        self.assertEqual(decision["route"], expected)
        tool = self.tool("gda_next", phase=requested)
        self.assertEqual(json.loads(tool["content"][0]["text"]), decision)
        result = self.rpc("prompts/get", name=requested.lstrip("/"), arguments={"goal": "test goal"})
        message = result["result"]["messages"][0]
        self.assertEqual(message["role"], "user")
        content = message["content"]["text"]
        self.assertIn(f"Execute ONLY GDA phase `{expected}`", content)
        self.assertIn(decision["reason"], content)
        self.assertIn("test goal", content)
        self.assertIn((BASE / "skills/2d-gamedev-architect-skill" / decision["module"]).read_text(encoding="utf8"), content.replace("\r\n", "\n"))
        if requested == "/prototype" and expected != requested:
            self.assertNotIn("Build the smallest graybox", content)

    def test_existing_game_intent_and_recovery(self):
        def check(text, route, read_only=False):
            data = json.loads(self.cli("next", "--intent", text, "--json"))
            self.assertEqual(data["route"], route, text)
            self.assertEqual(data.get("read_only", False), read_only)
            result = self.tool("gda_next", intent=text)
            self.assertEqual(json.loads(result["content"][0]["text"]), data)

        for file, body in [("index.html", "<canvas></canvas><script></script>"),
                           ("project.godot", "[application]")]:
            marker = self.root / file
            marker.write_text(body)
            for phase in ("/resume", "/juice", "/ui", "/level"):
                self.compare_route(phase, phase)
            for phase in ("/save", "/prototype"):
                self.compare_route(phase, "/pitch")
            check("El salto se siente flotante", "/juice")
            check("Retoma el trabajo", "/resume")
            check("Prueba mi juego sin cambiar archivos", "/playtest", True)
            check("Visual review of my HUD without edits", "/review", True)
            check("Sin tocar nada, revisa mis capturas", "/review", True)
            check("Haz un cambio reversible en el HUD", "/lite")
            for text in ("No pruebes mi juego", "Fix my HUD and export", "Never test my game"):
                self.cli("next", "--intent", text, code=2)
                self.assertTrue(self.tool("gda_next", intent=text)["isError"])
            self.assertEqual(list(self.root.iterdir()), [marker])
            self.assertEqual(marker.read_text(), body)
            marker.unlink()

        self.state.parent.mkdir()
        (self.state.parent / "GDD.md").write_text("Goal: escape")
        self.compare_route("/resume", "/resume")
        self.assertFalse(self.state.exists())
        (self.root / "project.godot").touch()
        self.cli("state", "init")
        self.cli("state", "set", "Phase=/qa", "Engine=godot")
        before = self.state.read_bytes()
        check("How do I resume work?", "/qa")
        check("Game feel", "/pitch")
        self.assertEqual(self.state.read_bytes(), before)
        (self.root / "ProjectSettings").mkdir()
        (self.root / "ProjectSettings/ProjectVersion.txt").touch()
        check("Game feel", "/doctor")
        check("Prueba mi juego sin modificar nada", "/doctor", True)
        self.assertEqual(self.state.read_bytes(), before)

    def test_untracked_game_requests(self):
        marker = self.root / "project.godot"
        marker.touch()
        cases = BASE / "tests/evaluations/untracked-game.tsv"
        for line in cases.read_text(encoding="utf8").splitlines():
            expected, text = line.split("\t")
            with self.subTest(text=text):
                output = self.cli("next", "--intent", text, code=2 if expected == "-" else 0)
                if expected != "-":
                    data = json.loads(output)
                    self.assertEqual(data["route"], expected)
                    if any(term in text.lower() for term in ("sin ", "without ", "read only")):
                        self.assertTrue(data["read_only"])
        self.assertEqual(list(self.root.iterdir()), [marker])
        self.assertEqual(marker.read_bytes(), b"")

    def test_routes_use_same_prerequisites(self):
        for phase in ("/prototype", "/refactor", "/lite", "/juice", "/save", "/ui", "/level"):
            self.compare_route(phase, "/pitch")
        self.assertFalse(self.state.exists())
        self.cli("state", "init")
        self.cli("state", "set", "Loop=jump", "Phase=/prototype")
        self.compare_route("/prototype", "/plan")
        self.compare_route("/resume", "/plan")
        self.cli("state", "set", "Slice=room")
        self.compare_route("/prototype", "/arch")
        self.cli("state", "set", "Contracts=confirmed", "Engine=web")
        self.compare_route("/prototype", "/prototype")
        (self.root / "project.godot").touch()
        self.compare_route("/prototype", "/doctor")
        self.state.write_text("invalid", encoding="utf8")
        self.assertIn("error", self.rpc("prompts/get", name="prototype"))
        self.assertIn("error", self.rpc("prompts/get", name="pitch", arguments={"root": 1}))

    def test_brief_to_first_playable(self):
        def check(goal, expected):
            before = self.state.read_bytes() if self.state.exists() else None
            data = json.loads(self.cli("next", "--intent", goal))
            self.assertEqual(data["route"], expected, goal)
            self.assertEqual(json.loads(self.tool("gda_next", intent=goal)["content"][0]["text"]), data)
            self.assertEqual(self.state.read_bytes() if self.state.exists() else None, before)
            return data

        for goal in ("What can I finish this weekend?", "¿Qué puedo terminar este fin de semana?"):
            check(goal, "/plan")
        for goal in ("Plan a prototype from the approved Game Brief. No code yet.",
                     "Planifica el prototipo con el resumen del juego aprobado. Sin programar."):
            self.assertTrue(check(goal, "/plan")["read_only"])
        goal = "Build the prototype from the approved Game Brief"
        check(goal, "/pitch")
        self.cli("state", "init")
        self.cli("state", "set", "Loop=fish")
        check(goal, "/plan")
        self.cli("state", "set", "Slice=pond")
        check(goal, "/arch")
        self.cli("state", "set", "Contracts=confirmed", "Engine=web")
        check(goal, "/prototype")
        check("Crea la primera versión jugable con el Game Brief aprobado", "/prototype")
        self.assertTrue(check("Prototype, read only", "/prototype")["read_only"])
        (self.root / "project.godot").touch()
        check(goal, "/doctor")

    def test_discovery_guides_and_saved_choice(self):
        examples = {
            "platformer": "juego de plataformas", "puzzle": "rompecabezas",
            "top-down-rpg": "RPG cenital", "bullet-hell": "bullet hell",
            "boomer-shooter-25d": "retro FPS", "endless-runner": "endless runner",
            "card-game": "juego de cartas", "roguelike": "roguelike",
            "metroidvania": "metroidvania", "visual-novel": "novela visual",
            "farming-sim": "farming game", "survival": "supervivencia",
            "tower-defense": "tower defense",
        }
        self.assertEqual(set(examples), {p.parent.name for p in (BASE / "skills/2d-gamedev-architect-skill/genres").glob("*/GUIDE.md")})
        for slug, label in examples.items():
            with self.subTest(genre=slug):
                goal = "Game Brief: " + label + ". No code yet."
                data = json.loads(self.cli("next", "--intent", goal))
                self.assertEqual(data["route"], "/pitch")
                self.assertTrue(data["read_only"])
                self.assertEqual(data["genre_guide"], f"genres/{slug}/GUIDE.md")
                self.assertEqual(json.loads(self.tool("gda_next", intent=goal)["content"][0]["text"]), data)
                resource = self.rpc("resources/read", uri=f"gda://genre/{slug}")
                guide = resource["result"]["contents"][0]["text"]
                first, reference = guide.split("## Implementation reference")
                for field in ("Choice", "Default", "Watch for", "Check"):
                    self.assertIn(f"- {field} — ", first)
                self.assertTrue(reference.strip())

        for goal in ("Quiero hacer un videojuego, pero no sé por dónde empezar",
                     "I want to make a game but I don't know where to start",
                     "Quiero un juego de pesca", "Game brief for a puzzle platformer"):
            data = json.loads(self.cli("next", "--intent", goal))
            self.assertEqual(data["route"], "/pitch")
            self.assertNotIn("genre_guide", data)
        self.assertEqual(json.loads(self.cli("next", "--intent", "Dirección creativa"))["route"], "/art")
        self.cli("next", "--intent", "No quiero un juego de plataformas", code=2)
        self.assertEqual(list(self.root.iterdir()), [])
        self.cli("state", "init")
        self.cli("state", "set", "Genre=card-game", "Locked=Genre")
        before = self.state.read_bytes()
        data = json.loads(self.cli("next", "--intent", "Game brief for a platformer"))
        self.assertEqual(data["genre_guide"], "genres/card-game/GUIDE.md")
        self.assertEqual(before, self.state.read_bytes())

    def test_mcp_template_contents(self):
        resources = self.rpc("resources/list")["result"]["resources"]
        uris = {item["uri"] for item in resources}
        self.assertEqual(len(uris), 70)
        self.assertIn("gda://genre/boomer-shooter-25d", uris)
        for path in (BASE / "skills/2d-gamedev-architect-skill/templates").glob("*.md"):
            uri = "gda://template/" + path.name
            self.assertIn(uri, uris)
            content = self.rpc("resources/read", uri=uri)["result"]["contents"][0]
            self.assertEqual(content["text"].replace("\r\n", "\n"), path.read_text(encoding="utf8"))
        self.assertIn("error", self.rpc("resources/read", uri="gda://template/unknown.md"))

    def action(self, code=0, **settings):
        binary = self.root / "gda-target/release" / BIN.name
        if not binary.exists():
            binary.parent.mkdir(parents=True)
            shutil.copy2(BIN, binary)
        out = self.root / "outputs"
        out.write_text("")
        env = dict(os.environ, RUNNER_TEMP=str(self.root), GITHUB_WORKSPACE=str(self.root),
                   GITHUB_OUTPUT=str(out))
        options = dict(ROOT="game folder", VALIDATE="false", STRICT="true", INDEX="false",
                       SLOP="false", REVIEWS="", SARIF="reports/game review.sarif")
        env.update({"GDA_" + k: v for k, v in {**options, **settings}.items()})
        p = subprocess.run([sys.executable, "-I", BASE / "tools/action_checks.py", "check"],
                           cwd=self.root, env=env, capture_output=True, timeout=30)
        self.assertEqual(p.returncode, code, (p.stdout, p.stderr))
        return dict(line.split("=") for line in out.read_text().splitlines())

    def test_strict_failure_keeps_counts_and_sarif(self):
        game = self.root / "game folder"
        game.mkdir()
        (game / "a.ts").write_text("import './b';\n")
        (game / "b.ts").write_text("import './a';\n")
        review = self.root / "my review.json"
        review.write_text(json.dumps(dict(revision="a", reviewer="qa", scope="level",
                                          mode="self-review", findings=[])))
        out = self.action(1, REVIEWS=json.dumps([review.name]), SLOP="true", VALIDATE="true")
        self.assertGreater(int(out["findings"]), 0)
        self.assertIn("slop-findings", out)
        self.assertFalse((game / ".gda-index.json").exists())
        report = self.root / "reports/game review.sarif"
        self.assertEqual(json.loads(report.read_bytes())["version"], "2.1.0")
        self.action(1, REVIEWS=json.dumps([review.name]))
        self.action(STRICT="false", INDEX="true")
        self.assertTrue((game / ".gda-index.json").exists())
        before = report.read_bytes()
        self.action(2, REVIEWS="missing.json")
        self.assertEqual(report.read_bytes(), before)

    def test_action_optional_slop_and_legacy_review_paths(self):
        shutil.copytree(BASE / "examples/godot-battery-room", self.root / "game folder")
        (self.root / "game folder/.gdarc.json").write_text('{"pixel_art": true}')
        for name in ("a", "b"):
            (self.root / (name + ".json")).write_text(json.dumps(dict(
                revision="a", reviewer=name, scope="room", mode="self-review", findings=[])))
        out = self.action(REVIEWS="a.json b.json")
        self.assertEqual(out, {"findings": "0"})
        self.assertEqual(self.action(1, SLOP="true")["slop-findings"], "1")
        self.assertEqual(self.action(0, ASSETS="true")["assets-findings"], "0")
        self.assertEqual(self.action(0, AUDIO="true")["audio-findings"], "0")
        (self.root / "game folder/bad.png").write_bytes(b"not a png")
        self.assertEqual(self.action(1, ASSETS="true", ASSETS_STRICT="true")["assets-findings"], "1")
        (self.root / "game folder/bad.png").unlink()
        (self.root / "game folder/bad.wav").write_bytes(b"not a wav")
        self.assertEqual(self.action(1, AUDIO="true", AUDIO_STRICT="true")["audio-findings"], "1")
        self.action(2, REVIEWS="a.json", SARIF="../outside.sarif")

    def test_report_blocker_produces_valid_sarif(self):
        game = self.root / "game folder"
        game.mkdir()
        review = self.root / "QA findings.json"
        finding = dict(id="QA-1", severity="high", status="open", summary="Cannot reset",
                       location="room.gd:4", evidence="retry", action="repair")
        review.write_text(json.dumps(dict(revision="a", reviewer="qa", scope="level",
                                          mode="self-review", findings=[finding])))
        counts = self.action(1, REVIEWS=review.name)
        self.assertEqual(counts["findings"], "0")
        report = json.loads((self.root / "reports/game review.sarif").read_bytes())
        self.assertEqual(report["runs"][0]["results"][0]["ruleId"], "QA-1")

    def test_action_fingerprint(self):
        out = self.root / "outputs"
        subprocess.run([sys.executable, "-I", BASE / "tools/action_checks.py", "fingerprint"],
                       env=dict(os.environ, GITHUB_OUTPUT=str(out)), cwd=self.root,
                       check=True, timeout=30)
        self.assertRegex(out.read_text().strip(), r"^digest=[a-f0-9]{64}$")

    def test_all_routes_support_legacy_mcp_client(self):
        self.cli("state", "init")
        self.cli("state", "set", "Loop=jump", "Slice=room", "Contracts=confirmed")
        routes = json.loads((BASE / "skills/2d-gamedev-architect-skill/routes.json").read_text(encoding="utf8"))
        requests = [dict(jsonrpc="2.0", id=i, method="prompts/get",
                         params={"name": route, "arguments": {"root": str(self.root)}})
                    for i, route in enumerate(routes)]
        raw = subprocess.check_output([BIN, "mcp"], cwd=self.root, timeout=15,
                                      input="".join(json.dumps(q) + "\n" for q in requests).encode())
        responses = [json.loads(row) for row in raw.splitlines()]
        self.assertEqual(len(responses), len(routes))
        for i, (route, response) in enumerate(zip(routes, responses)):
            self.assertEqual(response["id"], i)
            expected = "/pitch" if route == "/resume" else route
            message, = response["result"]["messages"]
            self.assertEqual(message["content"]["type"], "text")
            self.assertIn(f"Execute ONLY GDA phase `{expected}`", message["content"]["text"])

    def test_python_init_and_doctor_support_bevy(self):
        game = self.root / "bevy-game"
        game.mkdir()
        (game / "Cargo.toml").write_text('[package]\nname="g"\n[dependencies]\nbevy="0.17"\n', encoding="utf8")
        subprocess.run([sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/init_project.py", "--engine", "bevy", "--root", str(game)],
                       check=True, capture_output=True, timeout=15)
        self.assertTrue((game / "src/features/README.md").is_file())
        self.assertFalse((game / "src/features/Movement/Domain").exists())
        self.assertTrue((game / "docs/STATE.md").is_file())
        subprocess.run([sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/init_project.py", "--engine", "bevy", "--root", str(game), "--layered"],
                       check=True, capture_output=True, timeout=15)
        self.assertTrue((game / "src/features/Movement/Domain").is_dir())
        out = subprocess.check_output([sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/doctor.py", str(game)],
                                      text=True, timeout=15)
        self.assertIn("Cargo.toml present", out)
