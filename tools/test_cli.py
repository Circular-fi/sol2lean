#!/usr/bin/env python3
"""The command line (`python3 -I tools/test_cli.py`): what is not understood stops, with the reason
in one line, before anything is written, fetched or built."""
import importlib.machinery, importlib.util, os, subprocess, sys, tempfile, unittest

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

    def test_the_crate_of_a_program(self):
        sys.dont_write_bytecode = True  # nothing next to the script
        loader = importlib.machinery.SourceFileLoader("cli", os.path.join(ROOT, "sol2lean"))
        cli = importlib.util.module_from_spec(importlib.util.spec_from_loader("cli", loader))
        loader.exec_module(cli)
        with tempfile.TemporaryDirectory() as src:
            def crate(name, text):
                os.makedirs(os.path.join(src, name, "src"))
                for f, t in (("Cargo.toml", ""), ("src/lib.rs", text)):
                    with open(os.path.join(src, name, f), "w") as out:
                        out.write(t)
            crate("caller", f'declare_id!("{"1" * 32}"); const OTHER: Pubkey = pubkey!("{PID}");')
            self.assertEqual(cli.find_crate(src, PID), "caller")  # the only one that has it
            crate("program", f'declare_id!("{PID}");')
            self.assertEqual(cli.find_crate(src, PID), "program")  # the one that declares it
            crate("copy", f'declare_id! ( "{PID}" );')
            with self.assertRaises(SystemExit) as e:
                cli.find_crate(src, PID)
            self.assertIn("(copy, program): pass --crate", str(e.exception))

    def test_help(self):
        for a in ((), ("--help",), ("help",)):
            r = sol2lean(*a)
            self.assertEqual((r.returncode, "sol2lean port <program_id>" in r.stdout), (0, True), a)


if __name__ == "__main__":
    unittest.main()
