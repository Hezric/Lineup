import subprocess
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

    def test_tracked_checkout_state_is_rejected(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "README.md").write_text(
                "# Demo\n\n[\u7b80\u4f53\u4e2d\u6587](README.zh-CN.md)\n", encoding="utf8"
            )
            (root / "README.zh-CN.md").write_text(
                "# \u6f14\u793a\n\n[English](README.md)\n", encoding="utf8"
            )
            (root / ".local-state").mkdir()
            (root / ".local-state/probe").write_text("private\n", encoding="utf8")
            subprocess.run(["git", "-C", str(root), "init", "-q"], check=True)
            subprocess.run(
                ["git", "-C", str(root), "add", "README.md", "README.zh-CN.md", ".local-state/probe"],
                check=True,
            )
            with self.assertRaisesRegex(SystemExit, "readme-hygiene-and-privacy"):
                policy.documents(root, False, False)


if __name__ == "__main__":
    main()
