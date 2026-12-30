#!/usr/bin/env python3
"""Project gate. Configured only by scripts/gate.json. Python 3.9+, no dependencies.

  verify.py               full tier: static checks and every stage
  verify.py --fast        static checks and stages with "tier": "fast" (Stop hook)
  --if-changed            skip when this exact content already passed this tier or the full tier;
                          if only Markdown changed since, skip the stages but not the static checks
  --tree TREE             the same for the tree of a commit (pre-commit hook); fails if other content is here

Without these two, every stage runs. No stage reads Markdown: boundary `code-reads-no-docs`.
Every run turns on .githooks in this clone, because git never does so by itself.

Exit codes: 0 pass, 1 fail, 3 checks pass but the project is not fully configured.
Waive one line for one boundary: gate-allow: <boundary-id> <reason>
"""
import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG = ROOT / "scripts" / "gate.json"
PLACEHOLDER = re.compile(r"\[[A-Z0-9]+(?:_[A-Z0-9]+)+\]")
PLACEHOLDER_DOCS = [
    "AGENTS.md", "ARCHITECTURE.md", "docs/STATE.md",
    "docs/ROADMAP.md", "docs/DESIGN_INTENT.md", ".claude/rules/*.md",
]
TAIL_LINES = 60
STAGE_TIMEOUT_S = {"fast": 90, "full": 540}


def git(*args, env=None):
    done = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, env=env)
    return done.stdout.strip() if done.returncode == 0 else None


def content_ids():
    """Hashes of all non-ignored content and of all but Markdown; unchanged by committing."""
    with tempfile.TemporaryDirectory() as tmp:
        index = Path(tmp) / "index"
        current = ROOT / git("rev-parse", "--git-path", "index")
        if current.is_file():
            shutil.copy(current, index)
        env = {**os.environ, "GIT_INDEX_FILE": str(index)}
        if git("add", "-A", env=env) is None:
            return None, None
        content = git("write-tree", env=env)
        removed = git("rm", "-r", "-q", "--cached", "--ignore-unmatch", "--", ":(top,glob)**/*.md", env=env)
        return content, git("write-tree", env=env) if removed is not None else None


def enable_hooks():
    """The hooks that guard commits and main; a fresh clone has them off."""
    current = git("config", "--get", "core.hooksPath")
    if not current:
        git("config", "core.hooksPath", ".githooks")
    elif current != ".githooks":
        print(f"warn core.hooksPath is {current}; commits and pushes to main skip the gate. "
              "Run `git config core.hooksPath .githooks`")


def stamp(kind, tier):
    """File with the hash that last passed: kind `pass` of all content, `stages` of all but Markdown."""
    return ROOT / git("rev-parse", "--git-path", f"gate-{kind}-{tier}")


def already_passed(kind, tier, content):
    return bool(content) and any(
        stamp(kind, t).is_file() and stamp(kind, t).read_text() == content for t in {tier, "full"})


def expand_braces(pattern):
    match = re.search(r"\{([^{}]*)\}", pattern)
    if not match:
        return [pattern]
    head, tail = pattern[:match.start()], pattern[match.end():]
    return [p for option in match.group(1).split(",") for p in expand_braces(head + option + tail)]


def glob_regex(pattern):
    out, i = "", 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out, i = out + "(?:.*/)?", i + 3
        elif pattern.startswith("**", i):
            out, i = out + ".*", i + 2
        elif pattern[i] == "*":
            out, i = out + "[^/]*", i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.compile(out + r"\Z")


def select(files, include, exclude=()):
    inc = [glob_regex(p) for g in include for p in expand_braces(g)]
    exc = [glob_regex(p) for g in exclude for p in expand_braces(g)]
    return [f for f in files
            if any(r.match(f) for r in inc) and not any(r.match(f) for r in exc)]


def project_files():
    listed = git("ls-files", "-z", "--cached", "--others", "--exclude-standard") or ""
    return sorted({f for f in listed.split("\0") if f and (ROOT / f).is_file()})


def read_lines(name):
    return (ROOT / name).read_text(encoding="utf-8", errors="replace").splitlines()


def check_limits(files, cfg, failures, warnings):
    for name in select(files, cfg["include"], cfg.get("exclude", [])):
        count = len(read_lines(name))
        if count > cfg["max"]:
            failures.append(f"file-limit {name}: {count} > {cfg['max']}; {cfg['why']}")
        elif count > cfg["warn"]:
            warnings.append(f"file-limit {name}: {count}, limit {cfg['max']}")


def check_boundaries(files, rules, failures):
    for rule in rules:
        if PLACEHOLDER.search(json.dumps(rule)):
            continue
        forbid = re.compile(rule["forbid"])
        waiver = re.compile(r"gate-allow:\s*" + re.escape(rule["id"]) + r"\s+\S+")
        for name in select(files, rule["files"], rule.get("exclude", [])):
            for number, line in enumerate(read_lines(name), 1):
                hit = forbid.search(line)
                if hit and not waiver.search(line):
                    failures.append(f"{rule['id']} {name}:{number}: `{hit.group(0)}`; {rule['why']}")


def check_doc_budgets(budgets, failures):
    for budget in budgets:
        total = sum(len(read_lines(f)) for f in budget["files"] if (ROOT / f).is_file())
        if total > budget["max"]:
            failures.append(f"doc-budget {'+'.join(budget['files'])}: {total} > {budget['max']} lines; "
                            "delete or move detail to a scoped rule or skill")


def run_command(command, timeout):
    """Exit code, or None when the time ran out, and output. Leaves none of its programs running."""
    with tempfile.TemporaryFile() as log:
        # A group of its own, so that what the shell started can be ended with it.
        shell = subprocess.Popen(command, shell=True, cwd=ROOT, stdin=subprocess.DEVNULL,
                                 stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            code = shell.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            code = None
        finally:  # also when the gate itself is interrupted
            try:
                os.killpg(shell.pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass  # all of them have ended; macOS answers with the second error
            shell.wait()
        log.seek(0)
        return code, log.read().decode("utf-8", errors="replace")


def run_stage(stage, tier):
    started = time.time()
    timeout = stage.get("timeout", STAGE_TIMEOUT_S[tier])
    code, output = run_command(stage["run"], timeout)
    print(f"{'pass' if code == 0 else 'fail'} stage {stage['name']} ({time.time() - started:.1f}s)")
    if code == 0:
        return True
    lines = output.splitlines()
    if len(lines) > TAIL_LINES:
        print(f"... {len(lines) - TAIL_LINES} earlier lines cut; run `{stage['run']}` for all")
    print("\n".join(lines[-TAIL_LINES:]))
    if code is None:
        print(f"out of time: stage {stage['name']} was ended after its limit of {timeout}s; above is what it had "
              "printed. That is no failed test: look for other programs that keep the machine busy and run the "
              "gate again. If it runs out of time on an idle machine, something became slow or hangs.")
    return False


def unconfigured(config):
    gaps = []
    if not config["stages"]:
        gaps.append("scripts/gate.json: no stages (type check, tests, build)")
    left = sorted(set(PLACEHOLDER.findall(CONFIG.read_text(encoding="utf-8"))))
    if left:
        gaps.append(f"scripts/gate.json: {' '.join(left)}")
    for pattern in PLACEHOLDER_DOCS:
        for path in sorted(ROOT.glob(pattern)):
            left = sorted(set(PLACEHOLDER.findall(path.read_text(encoding="utf-8"))))
            if left:
                gaps.append(f"{path.relative_to(ROOT)}: {' '.join(left)}")
    return gaps


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--fast", action="store_true")
    parser.add_argument("--if-changed", action="store_true")
    parser.add_argument("--tree")
    options = parser.parse_args()
    tier = "fast" if options.fast else "full"
    config = json.loads(CONFIG.read_text(encoding="utf-8"))
    bad_tiers = [s["name"] for s in config["stages"] if s.get("tier") not in ("fast", "full")]
    if bad_tiers:
        print(f"fail gate.json: set \"tier\" to \"fast\" or \"full\" on {', '.join(bad_tiers)}\ngate: fail")
        return 1
    if git("rev-parse", "--git-dir") is None:
        sys.exit("gate: not a git repository; run `git init` first")
    for number in (signal.SIGTERM, signal.SIGHUP):  # so that a stage ends with the gate
        signal.signal(number, lambda got, _: sys.exit(128 + got))
    enable_hooks()
    content, code_content = content_ids()
    wanted = options.tree or content
    reuse = options.if_changed or options.tree
    if reuse and already_passed("pass", tier, wanted):
        print(f"gate: pass ({tier} tier, unchanged since last pass)")
        return 0
    if wanted != content:
        others = (git("diff", "--name-only", wanted, content) or "").splitlines()
        print(f"fail the gate can only test what is in the folder, and these files differ from the commit: "
              f"{', '.join(others[:10])}{', ...' if len(others) > 10 else ''}\n"
              "Stage them too, or put them away with `git stash push --keep-index --include-untracked`")
        print(f"gate: fail ({tier} tier)")
        return 1
    files, failures, warnings = project_files(), [], []
    check_limits(files, config["file_limits"], failures, warnings)
    check_boundaries(files, config["boundaries"], failures)
    check_doc_budgets(config["doc_budgets"], failures)
    for line in warnings:
        print(f"warn {line}")
    for line in failures:
        print(f"fail {line}")
    ok = not failures
    started = time.time()
    stages = [s for s in config["stages"] if tier == "full" or s["tier"] == "fast"]
    if reuse and already_passed("stages", tier, code_content):
        print(f"keep the pass of {', '.join(s['name'] for s in stages)}: only Markdown changed since")
        stages = []
    for stage in stages:
        if not run_stage(stage, tier):
            ok = False
            break
    if not ok:
        print(f"gate: fail ({tier} tier)")
        return 1
    elapsed, budget = time.time() - started, config["fast_budget_seconds"]
    if tier == "fast" and elapsed > budget:
        print(f"slow fast tier took {elapsed:.0f}s, budget {budget}s. "
              "If the machine was idle and little had to be compiled, find the slow tests (.claude/rules/tests.md)")
    gaps = unconfigured(config)
    if gaps:
        print("gate: static checks pass, project not fully configured")
        print("\n".join(f"todo {g}" for g in gaps))
        return 3
    # Only what is still here was tested: a stage may have rewritten files, or someone edited them.
    for kind, before, now in zip(("pass", "stages"), (content, code_content), content_ids()):
        if before and before == now:
            stamp(kind, tier).write_text(before)
    print(f"gate: pass ({tier} tier)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
