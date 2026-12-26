#!/usr/bin/env python3
"""Compile an agent's Handlers.lean without trusting it: elaborating a Lean file can run any code.

`run` starts a command that reads the system, the Lean toolchain and the paths it is given, writes
only where it is told, has no network and none of the caller's environment: `sandbox-exec` on macOS,
bubblewrap (`bwrap`) on Linux. `S2L_SANDBOX=off` runs it unconfined, where neither exists.

`build` compiles a workspace's program: what the handlers can reach is their own build directory, and
one file comes out, the `.so`. The original program and its history are not readable in there.
"""
import os, platform, shutil, stat, subprocess, tempfile

SYSTEM = {"Darwin": ["/usr/lib", "/usr/bin", "/bin", "/usr/share", "/System", "/Library/Apple", "/private/var/db/dyld",
                     "/private/var/select", "/Library/Developer/CommandLineTools"],
          "Linux": ["/usr", "/bin", "/lib", "/lib64", "/etc/alternatives", "/etc/ld.so.cache"]}


def kind():
    """`sandbox-exec`, `bwrap`, or `none` when the caller asked for it."""
    if os.environ.get("S2L_SANDBOX") == "off":
        return "none"
    tool = {"Darwin": "sandbox-exec", "Linux": "bwrap"}.get(platform.system())
    if not tool or not shutil.which(tool):
        raise SystemExit("no sandbox to compile the handlers in: install bubblewrap (Linux), or set S2L_SANDBOX=off "
                        "to compile them with your own rights, for handlers you have read")
    return tool


def toolchain(project):
    """The toolchain's own directory: elan's proxies would read and write `~/.elan`."""
    env = dict(os.environ, PATH=os.path.expanduser("~/.elan/bin") + ":" + os.environ["PATH"])
    r = subprocess.run(["lean", "--print-prefix"], cwd=project, env=env, capture_output=True, text=True, check=True)
    return os.path.realpath(r.stdout.strip())


def profile(read, write):
    """A `sandbox-exec` profile. File metadata stays readable: the loader and Lake walk the parents."""
    paths = lambda ps: " ".join(f'(subpath "{p}")' for p in ps)
    return "\n".join([
        "(version 1)", "(deny default)", "(allow process-fork process-exec sysctl-read file-read-metadata)",
        "(allow signal (target same-sandbox))", '(allow mach-lookup (global-name "com.apple.system.opendirectoryd.libinfo"))',
        f'(allow file-read* (literal "/") (literal "/dev/null") (literal "/dev/urandom") (literal "/dev/random") {paths(read + write)})',
        f'(allow file-write* (literal "/dev/null") {paths(write)})'])


def run(cmd, cwd, read=(), write=(), timeout=1800, **env):
    """`cmd` in `cwd`, confined to these directories. Everything it started ends with it."""
    k = kind()
    real = lambda ps: [os.path.realpath(p) for p in ps]
    tc = toolchain(cwd)
    read, write, cwd = real(read) + [tc], real(write), os.path.realpath(cwd)
    with tempfile.TemporaryDirectory(prefix="s2l-home-") as home:
        home = os.path.realpath(home)
        env = {**env, "PATH": f"{tc}/bin:/usr/bin:/bin", "HOME": home, "TMPDIR": home, "LANG": "C.UTF-8",
               **{v: os.environ[v] for v in ("LEAN_NUM_THREADS",) if v in os.environ}}
        system = [p for p in SYSTEM.get(platform.system(), []) if os.path.exists(p)]
        if k == "sandbox-exec":
            cmd = ["/usr/bin/sandbox-exec", "-p", profile(system + read, write + [home]), *cmd]
        elif k == "bwrap":
            binds = [x for p in system for x in (("--symlink", os.readlink(p), p) if os.path.islink(p) else ("--ro-bind", p, p))]
            binds += ["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]
            # the writable directories last: they may be inside a readable one
            binds += [x for p in read for x in ("--ro-bind", p, p)] + [x for p in write + [home] for x in ("--bind", p, p)]
            cmd = ["bwrap", "--unshare-all", "--die-with-parent", "--new-session", *binds, "--chdir", cwd, "--", *cmd]
        p = subprocess.Popen(cmd, cwd=cwd, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             text=True, errors="replace", start_new_session=True)
        try:
            out, _ = p.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            out = f"stopped after {timeout} s"
            p.returncode = -9
        finally:
            try:
                os.killpg(p.pid, 9)
            except (ProcessLookupError, PermissionError):
                pass
    return subprocess.CompletedProcess(cmd, p.returncode, out)


def build(ws, lean_svm, mod, elf):
    """The program of the workspace `ws` (ports/Gen/<mod>, its Handlers.lean the agent's) as `elf`.
    Returns why there is none, or None.

    The library and the generated modules are ours: they are compiled first, with the caller's rights.
    The handlers, and the program that imports them, are compiled in a copy; only the files of these
    two modules come back from it, and the link, which runs nothing of theirs, reads them here."""
    ports = os.path.join(ws, "ports")
    env = dict(os.environ, PATH=toolchain(ports) + "/bin:" + os.environ["PATH"])
    ours = [f"Gen.{mod}.{m}" for m in ("Validate", "Holes", "Idl") if os.path.exists(os.path.join(ports, "Gen", mod, m + ".lean"))]
    r = subprocess.run(["lake", "build", *ours, "lean-svm/lean-svm"], cwd=ports, env=env, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"the generated modules do not build:\n{(r.stdout + r.stderr)[-3000:]}")
    with tempfile.TemporaryDirectory(prefix="confined-", dir=ws) as copy:
        os.makedirs(os.path.join(copy, "vendor"))
        os.symlink(os.path.realpath(lean_svm), os.path.join(copy, "vendor", "lean-svm"))
        there = os.path.join(copy, "ports")
        shutil.copytree(ports, there, symlinks=True)
        # (all of `copy`: Lake goes through its link to lean-svm, and under bwrap only these paths exist)
        r = run(["lake", "build", f"Gen.{mod}.Program"], there, read=[copy, lean_svm], write=[os.path.join(there, ".lake")])
        if r.returncode:
            return "the handlers do not compile:\n" + errors(r.stdout)
        for d in ("lib/lean", "ir"):
            d = os.path.join(".lake", "build", d, "Gen", mod)
            for f in sorted(os.listdir(os.path.join(there, d))):
                if f.startswith(("Handlers.", "Program.")):
                    take(os.path.join(there, d, f), os.path.join(ports, d, f))
    lib = [os.path.join(x, ".lake", "build", "lib", "lean") for x in (ports, os.path.realpath(lean_svm))]
    with tempfile.TemporaryDirectory(prefix="elf-", dir=ws) as out:
        so = os.path.join(out, "program.so")
        r = run([os.path.join(os.path.realpath(lean_svm), ".lake", "build", "bin", "lean-svm"), "build", f"Gen.{mod}.Program",
                 f"Gen.{mod}.Program.entrypoint", "-o", so], ports, read=[ports, lean_svm], write=[out], LEAN_PATH=":".join(lib))
        if r.returncode or not os.path.lexists(so):
            return "lean-svm refuses the program:\n" + r.stdout[-3000:]
        take(so, elf)
    return None


def take(a, b):
    """Copy a file out of a directory the handlers wrote: a file, never what a link points to."""
    fd = os.open(a, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as f:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise SystemExit(f"{a} is not a file")
        if os.path.lexists(b):
            os.remove(b)
        with open(b, "wb") as g:
            shutil.copyfileobj(f, g)


def errors(out):
    """Lean's errors with their indented lines, not the warnings Lake prints again."""
    keep, lines = False, []
    for l in out.splitlines():
        keep = "error" in l or (keep and l.startswith("  "))
        if keep:
            lines.append(l)
    return "\n".join(lines[:80]) or out[-3000:]
