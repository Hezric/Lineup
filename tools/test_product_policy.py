from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main

import product_policy as policy


class CommitPolicy(TestCase):
    def test_message_rules(self):
        policy.message("feat(manifest): plan startup entries")
        for text in ("feat: missing scope", "feat(app): " + "x" * 80,
                     "Feat(app): capitalized"):
            with self.subTest(text=text), self.assertRaises(SystemExit):
                policy.message(text)
        with self.assertRaises(SystemExit):
            policy.message("fix(app): repair", True)
        policy.message("fix(app): repair\n\nRetry the plan after a partial apply.", True)

    def test_dependabot_commit_format(self):
        with TemporaryDirectory() as folder:
            path = Path(folder) / "dependabot.yml"
            valid = """version: 2
updates:
  - package-ecosystem: "cargo"
    directory: /
    schedule:
      interval: weekly
    commit-message:
      prefix: chore
      include: scope
"""
            path.write_text(valid, encoding="utf8")
            policy.dependabot(path)
            for bad in (valid.replace("include: scope", "include: none"),
                        valid.replace("prefix: chore", "prefix: fix"),
                        valid.replace('  - package-ecosystem', '  # - package-ecosystem')):
                path.write_text(bad, encoding="utf8")
                with self.subTest(bad=bad), self.assertRaises(SystemExit):
                    policy.dependabot(path)

    def test_local_state_gitignore_fast_path(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            (root / ".gitignore").write_text("/.local-state/\n", encoding="utf8")
            self.assertTrue(policy._local_state_ignored_in_gitignore(root))
            (root / ".gitignore").write_text(
                "/.local-state/\n!/.local-state/probe\n", encoding="utf8"
            )
            self.assertFalse(policy._local_state_ignored_in_gitignore(root))


if __name__ == "__main__":
    main()
