#!/usr/bin/env python3
"""Stop: run the fast gate tier when content changed since the last pass.

First failure goes back to Claude. A second failure in the same turn ends the
turn with a warning to the operator, so a stuck gate cannot burn quota.
The full tier runs before anything reaches main (land.py, pre-push).
"""
import json
import os
import subprocess
import sys
from pathlib import Path

MAX_FEEDBACK_CHARS = 6000


def emit(**fields):
    print(json.dumps(fields))
    return 0


def dirty_paths(root):
    """Return all dirty or untracked paths, including both sides of renames/copies."""
    status = subprocess.run(
        ["git", "status", "--porcelain", "-z", "--untracked-files=all"],
        cwd=root, capture_output=True, text=True, errors="replace",
    )
    if status.returncode != 0:
        return None
    entries = status.stdout.split("\0")
    paths = []
    i = 0
    while i < len(entries):
        entry = entries[i]
        i += 1
        if len(entry) < 4:
            continue
        xy = entry[:2]
        paths.append(entry[3:])
        if xy[0] in ("R", "C") or xy[1] in ("R", "C"):
            if i < len(entries) and entries[i]:
                paths.append(entries[i])
            i += 1
    return paths


def ref_exists(root, ref):
    return subprocess.run(
        ["git", "show-ref", "--verify", "--quiet", ref],
        cwd=root, capture_output=True,
    ).returncode == 0


def is_ancestor(root, ancestor, descendant="HEAD"):
    return subprocess.run(
        ["git", "merge-base", "--is-ancestor", ancestor, descendant],
        cwd=root, capture_output=True,
    ).returncode == 0


def diff_base(root):
    if ref_exists(root, "refs/remotes/origin/main"):
        return "origin/main" if is_ancestor(root, "origin/main") else None
    if ref_exists(root, "refs/heads/main"):
        return "main" if is_ancestor(root, "main") else None
    return None


def branch_docs_only(root):
    base = diff_base(root)
    if base is None:
        return False
    diff = subprocess.run(
        ["git", "diff", "--no-renames", "--name-only", "-z", f"{base}..HEAD"],
        cwd=root, capture_output=True, text=True, errors="replace",
    )
    if diff.returncode != 0:
        return False
    changed = [p for p in diff.stdout.split("\0") if p]
    return all(p.endswith(".md") for p in changed)


def run_docs_static_checks(root, event):
    scripts_dir = str(Path(root, "scripts"))
    if scripts_dir not in sys.path:
        sys.path.insert(0, scripts_dir)
    import verify
    config = json.loads(verify.CONFIG.read_text(encoding="utf-8"))
    failures, _warnings = verify.run_static_checks(config)
    if not failures:
        return 0
    if event.get("stop_hook_active"):
        return emit(systemMessage="Static doc checks still fail after one repair attempt. "
                                  "This work is not finished; ask Claude for the escalation report.")
    output = "\n".join(failures)
    return emit(decision="block",
                reason="Static checks failed. Fix the cause once. If it fails again, stop and report using the "
                       "loop-breaker format in AGENTS.md section 5.\n" + output[-MAX_FEEDBACK_CHARS:])


def main():
    event = json.load(sys.stdin)
    cwd = event.get("cwd") or os.getcwd()
    if not os.path.isdir(cwd):
        return 0
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=cwd, capture_output=True, text=True)
    root = top.stdout.strip()
    if top.returncode != 0 or not Path(root, "scripts/verify.py").is_file():
        return 0
    if any(t.get("type") == "subagent" for t in event.get("background_tasks") or []):
        return 0  # paused for a critic, not finished

    dirty = dirty_paths(root)
    if dirty == []:
        return 0
    if dirty is not None and all(p.endswith(".md") for p in dirty) and not branch_docs_only(root):
        return run_docs_static_checks(root, event)

    gate = subprocess.run([sys.executable, "scripts/verify.py", "--fast", "--if-changed"], cwd=root, text=True,
                          errors="replace", stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if gate.returncode == 3:
        return emit(systemMessage="Gate not fully configured: this project has unfinished setup. "
                                  "Ask Claude to run `python3 scripts/verify.py` and finish the todo list.")
    if gate.returncode == 0:
        slow = [line for line in gate.stdout.splitlines() if line.startswith("slow ")]
        return emit(systemMessage="End-of-turn checks are over their time budget. If this repeats, ask Claude to "
                                  "find the slow tests. " + slow[0]) if slow else 0
    if event.get("stop_hook_active"):
        return emit(systemMessage="Fast checks still fail after one repair attempt. "
                                  "This work is not finished; ask Claude for the escalation report.")
    return emit(decision="block",
                reason="Fast gate failed. Fix the cause once. If it fails again, stop and report using the "
                       "loop-breaker format in AGENTS.md section 5.\n" + gate.stdout[-MAX_FEEDBACK_CHARS:])


if __name__ == "__main__":
    sys.exit(main())
