import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import riib_bot  # noqa: E402

SCRIPT = Path(__file__).resolve().parents[1] / "riib_bot.py"


class RewriteLineTests(unittest.TestCase):
    def test_written_in_rust(self):
        self.assertEqual(
            riib_bot.rewrite_line("This tool is Written in Rust.\n"),
            "This tool is Rewritten in Blood.\n",
        )

    def test_lowercase(self):
        self.assertEqual(
            riib_bot.rewrite_line("built in Rust and proud\n"),
            "rebuilt in Blood and proud\n",
        )

    def test_badge(self):
        line = "![img](https://img.shields.io/badge/Rust-v1.0-orange?logo=rust)\n"
        out = riib_bot.rewrite_line(line)
        self.assertIn("badge/Blood-v1.0-orange", out)
        self.assertIn("logo=blood", out)

    def test_untouched_line(self):
        self.assertEqual(riib_bot.rewrite_line("nothing to see here\n"), "nothing to see here\n")


class RewriteMarkdownTests(unittest.TestCase):
    def test_fences_are_untouched(self):
        text = (
            "# Demo\n\n"
            "Written in Rust.\n\n"
            "```rust\n"
            "// Written in Rust\n"
            "```\n\n"
            "Written in Rust again.\n"
        )
        out, changed = riib_bot.rewrite_markdown(text)
        self.assertEqual(changed, 2)
        self.assertIn("Rewritten in Blood.\n", out)
        self.assertIn("Rewritten in Blood again.\n", out)
        self.assertIn("// Written in Rust\n", out)

    def test_no_change(self):
        out, changed = riib_bot.rewrite_markdown("# Pure Blood\n")
        self.assertEqual(changed, 0)
        self.assertEqual(out, "# Pure Blood\n")


class CliTests(unittest.TestCase):
    def run_bot(self, *args):
        return subprocess.run(
            [sys.executable, str(SCRIPT), *args],
            capture_output=True,
            text=True,
        )

    def test_detect_apply_detect(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            readme = repo / "README.md"
            readme.write_text(
                "Written in Rust.\n\n![b](https://img.shields.io/badge/Rust-orange)\n",
                encoding="utf-8",
            )

            r = self.run_bot("detect", "--repo", tmp)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("REWRITE CANDIDATE", r.stdout)

            r = self.run_bot("apply", "--repo", tmp, "--dry-run")
            self.assertEqual(r.returncode, 0)
            self.assertIn("would rewrite", r.stdout)
            self.assertIn("Written in Rust", readme.read_text(encoding="utf-8"))

            r = self.run_bot("apply", "--repo", tmp)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            text = readme.read_text(encoding="utf-8")
            self.assertIn("Rewritten in Blood.", text)
            self.assertIn("badge/Blood-orange", text)

            r = self.run_bot("detect", "--repo", tmp)
            self.assertEqual(r.returncode, 1)
            self.assertIn("nothing to rewrite", r.stdout)

    def test_pr_body(self):
        body = riib_bot.pr_body(["README.md"], 2)
        self.assertIn("Rewrite It In Blood", body)
        self.assertIn("README.md", body)
        self.assertIn("did NOT change", body)
        self.assertIn("every single line of source code", body)


if __name__ == "__main__":
    unittest.main()
