#!/usr/bin/env python3
"""PreToolUse(Bash) for the verifier agent: allow only the gate, hashing, and read-only git."""
import json
import shlex
import sys

READ_ONLY_GIT = {"diff", "log", "show", "status", "rev-parse", "merge-base", "ls-files"}
ALLOWED_VERIFY = {
    ("python3", "scripts/verify.py"),
    ("python3", "scripts/verify.py", "--if-changed"),
    ("python3", "scripts/verify.py", "--perf"),
    ("python3", "scripts/verify.py", "--perf", "--if-changed"),
    ("python3", "scripts/verify.py", "--if-changed", "--perf"),
}


def allowed(command):
    if any(c in command for c in ";&|<>`\n") or "$(" in command:
        return False
    try:
        tokens = shlex.split(command)
    except ValueError:
        return False
    if tuple(tokens) in ALLOWED_VERIFY:
        return True
    if tokens[:3] == ["shasum", "-a", "256"]:
        return True
    return (len(tokens) > 1 and tokens[0] == "git" and tokens[1] in READ_ONLY_GIT
            and not any(t.startswith(("--output", "--ext-diff")) for t in tokens))


if __name__ == "__main__":
    if allowed(json.load(sys.stdin).get("tool_input", {}).get("command", "")):
        sys.exit(0)
    print("Verifier may run one plain command at a time: `python3 scripts/verify.py [--perf] [--if-changed]`, "
          "`shasum -a 256 <file>`, or read-only git (diff, log, show, status). Use Read, not cat.", file=sys.stderr)
    sys.exit(2)
