"""Offline consistency checks for the English and Spanish distribution pages."""
import hashlib
import zipfile
import json
import re
import unittest
from pathlib import Path
from xml.etree import ElementTree

from scripts.indexnow import BASE, changed, local_file

ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / "skills/2d-gamedev-architect-skill"
WEB = ROOT / "dist/public"
REPO = "https://github.com/sebakine/2d-gamedev-architect-skill"


class DistributionPages(unittest.TestCase):
    def test_compact_skill(self):
        name = "2d-gamedev-architect-skill"
        archive = WEB / f"{name}.zip"
        entries = (ROOT / "runtime-files.txt").read_text(encoding="utf8").splitlines()
        self.assertTrue({"SKILL.md", "LICENSE", "NOTICE"}.issubset(entries))
        self.assertEqual([e for e in entries if Path(e).name == "SKILL.md"], ["SKILL.md"])
        with zipfile.ZipFile(archive) as bundle:
            self.assertEqual(bundle.namelist(), [f"{name}/{e}" for e in entries])
            for entry in entries:
                self.assertEqual(bundle.read(f"{name}/{entry}"), (SKILL / entry).read_bytes().replace(b"\r\n", b"\n"), entry)
            self.assertLess(sum(i.file_size for i in bundle.infolist()), 25 * 1024**2)
        self.assertLess(archive.stat().st_size, 10 * 1024**2)
        checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
        self.assertEqual(archive.with_suffix(".zip.sha256").read_text().strip(), f"{checksum}  {archive.name}")
        for page in ("index.html", "es.html"):
            text = (WEB / page).read_text(encoding="utf8")
            self.assertIn(f"{name}/SKILL.md", text)
            self.assertNotIn("@version", text)
            self.assertNotIn("`", text)
            for suffix in ("", ".sha256"):
                self.assertIn(f'href="{archive.name}{suffix}"', text)
            self.assertIn(f"npx skills add sebakine/{name}", text)

    def test_skill_folder_is_self_contained(self):
        """skills.sh copies the whole folder holding SKILL.md, so a root one ships the repository."""
        self.assertFalse((ROOT / "SKILL.md").exists())
        files = {p.relative_to(SKILL).as_posix() for p in SKILL.rglob("*")
                 if p.is_file() and "__pycache__" not in p.parts}
        self.assertEqual(files, set((ROOT / "runtime-files.txt").read_text(encoding="utf8").splitlines()))
        for name in ("LICENSE", "NOTICE"):
            self.assertEqual((SKILL / name).read_text(encoding="utf8"), (ROOT / name).read_text(encoding="utf8"))

    def test_readme_parity(self):
        pages = [(ROOT / name).read_text(encoding="utf8") for name in ("README.md", "README.es.md")]
        def targets(text):
            return set(re.findall(r'\]\(([^)]+)\)|src="([^"]+)"', text))
        def local(text):
            return {path for path in targets(text) if not path[0].startswith("https://")}
        self.assertEqual(local(pages[0]), local(pages[1]))
        for text in pages:
            self.assertIn('href="https://ko-fi.com/sebakinedev"', text)
            for name in ("Claude Code", "Codex", "Antigravity", "Cursor", "gda-skills-standalone.zip"):
                self.assertIn(name, text)
            for href, src in targets(text):
                if src:
                    self.assertTrue((ROOT / src).is_file(), src)
                if href.startswith("#"):
                    self.assertIn(f'id="{href[1:]}"', text)

    def test_search_metadata(self):
        base = "https://sebakine.github.io/2d-gamedev-architect-skill/"
        for lang, path in (("en", ""), ("es", "es.html")):
            page = (WEB / (path or "index.html")).read_text(encoding="utf8")
            head = page.split("</head>")[0]
            self.assertEqual(page.count("<h1>"), 1)
            self.assertIn("<h1>2D GameDev Architect", page)
            self.assertIn("<title>2D GameDev Architect (GDA)", head)
            self.assertNotIn("noindex", head.lower())
            self.assertIn(f'rel="canonical" href="{base}{path}"', head)
            for code, suffix in (("en", ""), ("es", "es.html"), ("x-default", "")):
                self.assertIn(f'hreflang="{code}" href="{base}{suffix}"', head)
            data = json.loads(re.search(r'application/ld\+json">(.*?)</script>', head)[1])
            self.assertEqual(data["inLanguage"], lang)
            self.assertEqual(data["url"], base + path)
            self.assertEqual(data["codeRepository"], REPO)
            self.assertIn(f'name="description" content="{data["description"]}"', head)
            if lang == "en":
                for key in ("google-site-verification", "msvalidate.01"):
                    self.assertRegex(head, rf'name="{re.escape(key)}" content="[\w-]+"')

    def test_indexnow_changes(self):
        before = {BASE: "same", BASE + "old/": "removed", BASE + "es.html": "changed"}
        after = {BASE: "same", BASE + "new/": "added", BASE + "es.html": "new"}
        self.assertEqual(changed(before, after), [BASE + p for p in ("es.html", "new/", "old/")])
        self.assertEqual(changed(after, after), [])
        for bad in ("../", "https://example.org/", "%2e%2e/", "es.html?x=1"):
            with self.assertRaises(ValueError):
                changed({}, {BASE + bad: "changed"})
        with self.assertRaises(ValueError):
            local_file("https://sebakine.github.io/another-project/")

    def test_static_discovery(self):
        routes = json.loads((SKILL / "routes.json").read_text())
        links = (WEB / "llms.txt").read_text(encoding="utf8")
        urls = {item.text for item in ElementTree.parse(WEB / "sitemap.xml").iterfind(".//{*}loc")}
        base = "https://sebakine.github.io/2d-gamedev-architect-skill/"
        slugs = "godot unity phaser kaplay bevy gemini-cli claude-code codex antigravity cursor windsurf".split()
        slugs.extend(["first-play", "beginners", "frame-pacing", "benchmarks"])
        plain = (WEB / "sitemap.txt").read_text(encoding="utf8").splitlines()
        self.assertEqual(sorted(plain), sorted(urls))
        for loc in plain:
            self.assertTrue((WEB / local_file(loc)).is_file())
        paths = {prefix + slug + "/" for prefix in ("", "es/") for slug in slugs}
        self.assertEqual(urls, {base + p for p in paths | {"", "es.html"}})
        titles = set()
        for path in paths:
            slug = path.split("/")[-2]
            es = path.startswith("es/")
            lang = "es" if es else "en"
            home = (WEB / ("es.html" if es else "index.html")).read_text(encoding="utf8")
            self.assertIn(f'href="{path}"', home)
            self.assertIn('href="https://ko-fi.com/sebakinedev"', home)
            page = (WEB / path / "index.html").read_text(encoding="utf8")
            self.assertNotIn("noindex", page.lower())
            self.assertNotIn("\\n", re.sub(r"<script[^>]*>.*?</script>", "", page, flags=re.S))
            self.assertIn(base + path, links)
            self.assertIn('href="https://ko-fi.com/sebakinedev"', page)
            self.assertIn(f'rel="canonical" href="{base}{path}"', page)
            self.assertEqual(page.count("<h1>"), 1)
            titles.add(re.search(r"<title>(.*?)</title>", page)[1])
            for code, prefix in (("en", ""), ("es", "es/"), ("x-default", "")):
                self.assertIn(f'hreflang="{code}" href="{base}{prefix}{slug}/"', page)
            meta = json.loads(re.search(r'application/ld\+json">(.*?)</script>', page)[1])
            self.assertEqual(meta["url"], base + path)
            self.assertEqual(meta["inLanguage"], lang)
            self.assertEqual(meta["@type"], "TechArticle")
            for href in re.findall(r'(?:src|href)="([^"]+)"', page):
                if href.startswith(REPO + "/blob/main/"):
                    self.assertTrue((ROOT / href.split("/blob/main/")[1]).is_file(), href)
                if not href.startswith("https://"):
                    local = (WEB / path / href.split("#")[0]).resolve()
                    self.assertTrue(local.is_relative_to(WEB.resolve()), href)
                    self.assertTrue((local / "index.html" if local.is_dir() else local).is_file(), href)
        self.assertEqual(len(titles), len(paths))
        for filename in ("index.html", "es.html"):
            page = (WEB / filename).read_text(encoding="utf8")
            self.assertNotRegex(page, r"@zip|@repo|\{\{")
            canonical = re.search(r'rel="canonical" href="([^"]+)"', page)[1]
            self.assertIn(canonical, urls)
            self.assertIn(canonical, links)
            for route, module in routes.items():
                self.assertIn(f'{REPO}/blob/main/skills/2d-gamedev-architect-skill/{module}">{route}<span>', page)
            for path in re.findall(r'(?:src|href)="([^"]+)"', page):
                if path.startswith(REPO + "/blob/main/"):
                    self.assertTrue((ROOT / path.split("/blob/main/")[1]).is_file(), path)
                elif not path.startswith(("https://", "#", "./")):
                    target = WEB / path
                    self.assertTrue((target / "index.html" if target.is_dir() else target).is_file(), path)
