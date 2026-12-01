"""Where builds and work directories live: the same defaults as scripts/env.sh."""
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WORK = os.environ.get("S2L_WORK") or os.path.join(os.environ.get("XDG_CACHE_HOME") or os.path.expanduser("~/.cache"),
                                                  "sol2lean")
HARNESS = os.environ.get("CARGO_TARGET_DIR") or os.path.join(WORK, "harness-target")
DIFF = os.path.join(HARNESS, "debug", "s2l-diff")
REPLAY = os.environ.get("S2L_REPLAY") or os.path.join(HARNESS, "release", "s2l-replay")
AGENTS = os.path.join(WORK, "agents")  # phase-3 and blind-trial workspaces (`<root>-eval`: re-checks)
MUTANTS = os.path.join(WORK, "mutants")  # check_mutants.py's private copy of the Lake project
