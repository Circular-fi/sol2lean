#!/usr/bin/env python3
"""The command line (`python3 -I tools/test_cli.py`): what is not understood stops, with the reason
in one line, before anything is written, fetched or built."""
import os, subprocess, sys, unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PID = "4dgQ3H3XPWFh56h1AdZCzYt1WNfnD5R94d2pgTFx1jA6"  # bootstrap-bond's
SOURCE = ["--repo", "https://github.com/x/y", "--commit", "0" * 40]


def sol2lean(*a):
    return subprocess.run([sys.executable, os.path.join(ROOT, "sol2lean"), *a], capture_output=True, text=True, timeout=60)


class Refused(unittest.TestCase):
    def test_refused(self):
        for why, *a in (
            ("not a program id (base58)", "port", "l" * 43),
            ("not a program id (32 bytes", "port", "x"),
            ("expected one argument", "port", PID, "--repo"),
            ("--repo and --commit go together", "port", PID, *SOURCE[:2]),
            ("not a commit", "port", PID, *SOURCE[:3], "main"),
            ("not a name", "port", PID, *SOURCE, "--name", "../x"),
            ("is already program " + PID, "port", PID, *SOURCE, "--name", "bootstrap-bond"),
            ("is already program " + PID, "port", "1" * 32, *SOURCE, "--name", "bootstrap-bond"),
            ("not a number of at least 1", "port", PID, *SOURCE, "--agents", "0"),
            ("unrecognized arguments: --agent 2", "port", PID, *SOURCE, "--agent", "2"),
            ("go with --backend circular", "port", PID, *SOURCE, "--recent", "5"),
            ("no program called 'nope'", "check", "nope"),
            ("no program called 'nope'", "evaluate", "nope"),
            ("unrecognized arguments: --onlin", "verify", "--onlin"),
            ("invalid choice: 'prot'", "prot", PID),
        ):
            with self.subTest(a):
                r = sol2lean(*a)
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(why, r.stderr.strip().splitlines()[-1])
                self.assertNotIn("Traceback", r.stderr)

    def test_help(self):
        for a in ((), ("--help",), ("help",)):
            r = sol2lean(*a)
            self.assertEqual((r.returncode, "sol2lean port <program_id>" in r.stdout), (0, True), a)


if __name__ == "__main__":
    unittest.main()
