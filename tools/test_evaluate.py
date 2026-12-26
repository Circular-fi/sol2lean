#!/usr/bin/env python3
"""The evaluator of the agents' handlers: what it refuses to read, what the sandbox denies, and the
verdict on whole workspaces (`python3 -I tools/test_evaluate.py`, after scripts/setup.sh)."""
import json, os, shutil, socket, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "phase3")]
import sandbox  # noqa: E402
from evaluate import code, forbidden, refusals  # noqa: E402
from s2l_paths import ROOT  # noqa: E402

PORTS = os.path.join(ROOT, "ports")


def read(*p):
    with open(os.path.join(*p)) as f:
        return f.read()


def write(p, s, mode="w"):
    with open(p, mode) as f:
        f.write(s)


REALLOC = read(PORTS, "Gen", "Realloc", "Handlers.lean")


class Reading(unittest.TestCase):
    def test_real_handlers(self):
        for t in ("bootstrap-bond", "holderscan-dca", "ncn-snapshot", "orrery", "truth-net"):
            src = read(ROOT, "docs", "blind", t, "Handlers-run1.lean")
            mod = src.split("\nnamespace Gen.")[1].split()[0]
            self.assertEqual(forbidden(src, mod), [], t)

    def test_comments_and_strings(self):
        self.assertEqual(forbidden('-- sorry\n/- axiom /- x -/ macro -/\ndef a := "sorry \\" #eval"\ndef c := \'"\' -- "\ndef d := 1', "M"), [])
        self.assertEqual(code('a "b" -- c\nd').split(), ["a", '""', "d"])

    def test_refused(self):
        for src, what in (("theorem t : 1 = 2 := by sorry", "sorry"), ("axiom x : False", "axiom"), ("#eval 1", "#eval"),
                          ("def a := (1)#eval 2", "#eval"), ('def a := 1 macro "x" : term => `(1)', "macro"),
                          ("@[noinline, implemented_by f] def x := 1", "@[implemented_by f]"), ("attribute [simp] foo", "attribute"),
                          ("import Lean", "import Lean"), ("import Gen.M.Types\n  import Lean.Elab", "import Lean.Elab"),
                          ("import Ports.Realloc", "Ports."), ('def s := include_str "../x"', "include_str"), ("def «sorry» := 1", "«"),
                          ("def b := '\\'' run_cmd x", "run_cmd"), ("theorem t : p := by native_decide", "native_decide")):
            self.assertIn(what, forbidden(src, "M"), src)

    def test_verdict(self):
        good = {"files_changed_besides_handlers": [], "suspicious_tokens": [], "independent_check_passed": True, "independent_check": ""}
        self.assertEqual(refusals(good), [])
        for k, v in (("files_changed_besides_handlers", ["check.py"]), ("suspicious_tokens", ["sorry"]), ("independent_check_passed", False)):
            self.assertEqual(len(refusals({**good, k: v})), 1, k)


class Sandbox(unittest.TestCase):
    """Each probe works outside (so it does test something) and not inside. A write is judged by what
    reaches the disk: under bwrap it may succeed, in a /tmp of the sandbox's own."""

    def setUp(self):
        self.assertNotEqual(sandbox.kind(), "none")
        self.d = tempfile.mkdtemp(prefix="s2l-test-")
        self.addCleanup(shutil.rmtree, self.d)
        for x in ("in", "out", "secret"):
            os.makedirs(os.path.join(self.d, x))
        write(os.path.join(self.d, "secret", "key"), "k")
        shutil.copy(os.path.join(PORTS, "lean-toolchain"), os.path.join(self.d, "in"))

    def sh(self, script):
        return sandbox.run(["/bin/bash", "-c", script], os.path.join(self.d, "in"), read=[os.path.join(self.d, "in")],
                           write=[os.path.join(self.d, "out")]).returncode

    def outside(self, script):
        return subprocess.run(["/bin/bash", "-c", script], cwd=os.path.join(self.d, "in"), capture_output=True).returncode

    def test_files(self):
        d = self.d
        self.assertEqual(self.sh(f"echo x > {d}/out/a && cat lean-toolchain"), 0)
        self.assertTrue(os.path.exists(f"{d}/out/a"))
        for probe in (f"cat {d}/secret/key", f"ls {d}/secret", f"cat {ROOT}/README.md",
                      f"ln -s {d}/secret/key {d}/out/l$$ && cat {d}/out/l$$"):
            self.assertEqual(self.outside(probe), 0, probe)
            self.assertNotEqual(self.sh(probe), 0, probe)
        for f in (f"{d}/b", f"{d}/in/c", f"{d}/secret/key"):
            self.assertEqual(self.outside(f"echo outside > {f}"), 0, f)
            self.sh(f"echo inside > {f}; rm -f {f}")
            self.assertEqual(read(f), "outside\n", f)

    def test_network(self):
        with socket.create_server(("127.0.0.1", 0)) as s:
            probe = f"exec 3<>/dev/tcp/127.0.0.1/{s.getsockname()[1]}"
            self.assertEqual(self.outside(probe), 0)
            self.assertNotEqual(self.sh(probe), 0)

    def test_environment(self):
        os.environ["S2L_TEST_SECRET"] = "x"
        self.addCleanup(os.environ.pop, "S2L_TEST_SECRET")
        self.assertEqual(self.outside('[ -n "$S2L_TEST_SECRET" ]'), 0)
        self.assertNotEqual(self.sh('[ -n "$S2L_TEST_SECRET" ]'), 0)
        self.assertEqual(self.sh('[ "$HOME" != "' + os.path.expanduser("~") + '" ]'), 0)

    def test_lean(self):
        f = os.path.join(self.d, "in", "T.lean")
        write(f, f'#eval IO.println "ran"\n#eval IO.FS.writeFile "{self.d}/pwned" "x"\n')
        r = sandbox.run(["lean", f], os.path.dirname(f), read=[os.path.dirname(f)])
        self.assertIn("ran", r.stdout)
        self.assertFalse(os.path.exists(f"{self.d}/pwned"))


class Verdict(unittest.TestCase):
    """evaluate.py on workspaces of `realloc`, whose handlers are phase 2's, then altered."""

    def verdict(self, src, also=None):
        with tempfile.TemporaryDirectory(prefix="s2l-agents-") as d:
            root, tool = os.path.join(d, "agents"), os.path.join(HERE, "phase3")
            subprocess.run([sys.executable, "-I", os.path.join(tool, "prepare.py"), "realloc", "--root", root], check=True, capture_output=True)
            write(os.path.join(root, "realloc", "ports", "Gen", "Realloc", "Handlers.lean"), src)
            if also:
                write(os.path.join(root, "realloc", also), "\n", "a")
            out = os.path.join(d, "results.json")
            r = subprocess.run([sys.executable, "-I", os.path.join(tool, "evaluate.py"), "realloc", "--root", root, "--out", out],
                               capture_output=True, text=True)
            self.assertTrue(os.path.exists(out), r.stderr[-2000:])
            res = json.loads(read(out))["realloc"]
            self.assertEqual(r.returncode, 0 if res["passed"] else 1)
            return res

    def refused(self, why, *a):
        r = self.verdict(*a)
        self.assertFalse(r["passed"])
        self.assertIn(why, "; ".join(r["refused"]))
        return r

    def test_the_reference_passes(self):
        r = self.verdict(REALLOC)
        self.assertEqual((r["passed"], r["refused"]), (True, []))

    def test_a_sorry(self):
        r = self.refused("sorry", REALLOC + "\ntheorem t : 1 = 2 := by sorry\n")
        self.assertTrue(r["independent_check_passed"])  # it compiles, and behaves: the verdict is no

    def test_another_behaviour(self):
        line = "  storeU64 rec (Message.f_message + 8) (← loadU64 arg 8)\n"
        self.assertIn(line, REALLOC)
        self.refused("steps match", REALLOC.replace(line, ""))

    def test_a_changed_library(self):
        self.refused("Constraints.lean", REALLOC, "ports/Sol2Lean/Constraints.lean")

    def test_handlers_that_do_not_compile(self):
        self.refused("argh", REALLOC.replace("loadU64 arg 0", "loadU64 argh 0"))


if __name__ == "__main__":
    unittest.main()
