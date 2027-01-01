#!/usr/bin/env python3
"""Runs the same campaigns on two commits and says what really moved. Python 3.9+, no dependencies.

  compare.py BASE [NEW] [--all] [-- MEASURE...]

NEW is the folder as it is, uncommitted changes included, unless given. MEASURE goes to
`cli --measure` on both sides (`cargo run --release -p cli` prints its options). Without any:
--data data/north_atlantic --years 78 --seeds 0-59, with Britain, France, Prussia, and nobody idle in turn.
A relative --data is read from each commit. --all lists every figure, not only those that moved.

Both sides are built from their own copy of the sources, with the `crates/cli` of this folder: the
same program measures both, and older commits work as far as it compiles with them. Everything lies
in target/compare/{base,new}, the results in result.json there.
"""
import argparse
import fcntl
import json
import shutil
import statistics
import subprocess
import sys

from verify import ROOT, content_ids, git

WORK = ROOT / "target" / "compare"
# What measures: it has to be the same on both sides.
MEASURING = ["crates/cli", "crates/sim/tests/common/budget_targets.rs",
             "crates/sim/tests/common/crisis_targets.rs", "crates/sim/tests/common/living_targets.rs"]
DEFAULT = ["--data", "data/north_atlantic", "--years", "78", "--seeds", "0-59",
           "--play", "britain", "--play", "france", "--play", "prussia", "--play", "nobody"]
FIGURES = {"budgets": ["treasury_weeks", "debt_years", "interest_share", "prices_paid"],
           "livings": ["on_land", "in_industry", "in_transport", "without_living", "living_standard", "people"]}
ENOUGH = 60
# Hundreds of figures are compared, so at two standard errors some would move by chance alone.
STANDARD_ERRORS = 3


def unpack(tree, folder):
    """The sources of a commit or tree, with the measuring program of this folder."""
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    archive = subprocess.Popen(["git", "archive", "--format=tar", tree], cwd=ROOT, stdout=subprocess.PIPE)
    # -m: with the old times of the commit, cargo would take what it built last time for current.
    unpacked = subprocess.run(["tar", "-xmf", "-", "-C", str(folder)], stdin=archive.stdout)
    archive.stdout.close()
    if archive.wait() != 0 or unpacked.returncode != 0:
        sys.exit(f"compare: could not unpack {tree}")
    for name in MEASURING:
        source, target = ROOT / name, folder / name
        if source.is_dir():
            shutil.rmtree(target, ignore_errors=True)
            shutil.copytree(source, target)
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)


def build(side, tree):
    folder = WORK / side
    unpack(tree, folder / "src")
    built = subprocess.run(["cargo", "build", "--release", "-p", "cli", "--target-dir", str(folder / "target")],
                           cwd=folder / "src", capture_output=True, text=True)
    if built.returncode != 0:
        sys.exit(f"{built.stderr[-3000:]}\ncompare: {side} does not build with the crates/cli of this folder")


def measure(side, options):
    folder = WORK / side
    done = subprocess.run([str(folder / "target" / "release" / "cli"), "--measure", *options],
                          cwd=folder / "src", stdout=subprocess.PIPE, text=True)
    if done.returncode != 0:
        sys.exit(f"compare: {side} could not be measured")
    (folder / "result.json").write_text(done.stdout)
    result = json.loads(done.stdout)
    return {(c["played"], c["seed"]): c for c in result["campaigns"]}, result["missed_together"]


def figures(campaign):
    """Every number that is compared, by name."""
    found = {"crises": len(campaign["crises"]), "wars": campaign["wars"],
             "bankruptcies": sum(campaign["bankruptcies"].values()),
             "laws of bondage ended": campaign["bondage_ended"][0]}
    found.update({f"armies received {good}": share for good, share in campaign["supplies_received"].items()})
    for kind, names in FIGURES.items():
        for row in campaign[kind]:
            period = f"{row['from'][:4]}-{row['until'][:4]}"
            found.update({f"{row['country']} {period} {name}": row[name] for name in names})
    return {name: value for name, value in found.items() if value is not None}


def compare_figures(pairs):
    """Name, means of both sides, mean difference, its standard error, and whether it moved."""
    names = {}
    for base, new in pairs:
        base, new = figures(base), figures(new)
        for name in base:
            if name in new:
                names.setdefault(name, []).append((base[name], new[name]))
    for name, values in names.items():
        differences = [b - a for a, b in values]
        mean = statistics.fmean(differences)
        error = statistics.stdev(differences) / len(values) ** 0.5 if len(values) > 1 else float("inf")
        sides = [statistics.fmean(side) for side in zip(*values)]
        yield name, sides, mean, error, abs(mean) > STANDARD_ERRORS * error


def report(base, new, together, show_all):
    pairs = {key: (base[key], new[key]) for key in base}
    same = sum(a["state_hash"] == b["state_hash"] for a, b in pairs.values())
    print(f"{len(pairs)} campaigns, {same} of them end in exactly the same state")
    moved, compared, seeds = 0, 0, 0
    for played in dict.fromkeys(played for played, _ in pairs):
        chosen = {seed: pair for (name, seed), pair in pairs.items() if name == played}
        seeds = len(chosen)
        print(f"\n{played} is played and does nothing, {seeds} seeds")
        for name, sides, mean, error, has_moved in compare_figures(chosen.values()):
            compared, moved = compared + 1, moved + has_moved
            if has_moved or show_all:
                print(f"  {'moved' if has_moved else '     '} {name}: {sides[0]:.4g} -> {sides[1]:.4g} "
                      f"({mean:+.3g}, standard error {error:.2g})")
        missed = [{seed for seed, pair in chosen.items() if pair[side]["missed_targets"]} for side in (0, 1)]
        gone, came = sorted(missed[0] - missed[1]), sorted(missed[1] - missed[0])
        # Seeds that only trade places say nothing, and few of them hardly more.
        has_moved = abs(len(came) - len(gone)) > 2 * (len(came) + len(gone)) ** 0.5
        compared, moved = compared + 1, moved + has_moved
        print(f"  {'moved' if has_moved else '     '} campaigns that miss a target: {len(missed[0])} -> "
              f"{len(missed[1])}; no longer {gone}, now {came}")
        for name, missed_by_all in zip(("base", "new"), together):
            if played in missed_by_all:
                print(f"        {name}: targets that all seeds have to meet together: "
                      f"{'; '.join(missed_by_all[played]) or 'all met'}")
        for name, side in (("base", 0), ("new", 1)):
            slowest = max((pair[side]["slowest_day"] for pair in chosen.values() if pair[side]["slowest_day"]),
                          key=lambda day: day["ms"], default={"ms": 0, "date": "no day"})
            print(f"        {name}: {sum(pair[side]['seconds'] for pair in chosen.values()):.0f} s simulated, slowest day "
                  f"{slowest['ms']:.0f} ms ({slowest['date']}), {sum(len(p[side]['slow_days']) for p in chosen.values())} "
                  "slow days")
    for name, missed_by_all in zip(("base", "new"), together):
        if "all" in missed_by_all:
            print(f"{name}: campaigns that may miss targets of their own: {'; '.join(missed_by_all['all']) or 'few enough'}")
    print(f"\n{moved} of {compared} figures moved: by more than {STANDARD_ERRORS} standard errors of the "
          "difference between the same seeds; misses by more than 2")
    if seeds < ENOUGH:
        print(f"{seeds} seeds are too few to judge a target for budgets; take {ENOUGH} or more")


def main():
    arguments, options = sys.argv[1:], []
    if "--" in arguments:
        at = arguments.index("--")
        arguments, options = arguments[:at], arguments[at + 1:]
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("base")
    parser.add_argument("new", nargs="?")
    parser.add_argument("--all", action="store_true")
    asked = parser.parse_args(arguments)
    if "--save-on" in options:
        sys.exit("compare: saves of two sides would share their names; make them with `cli --measure`")
    trees = {}
    for side, name in (("base", asked.base), ("new", asked.new)):
        trees[side] = git("rev-parse", "--verify", f"{name}^{{commit}}") if name else content_ids()[0]
        if not trees[side]:
            sys.exit(f"compare: there is no commit {name}")
        print(f"{side}: {name or 'this folder'} ({trees[side][:12]})", flush=True)
    WORK.mkdir(parents=True, exist_ok=True)
    with open(WORK / "lock", "w") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            sys.exit("compare: another comparison runs in this folder and would mix with this one")
        for side, tree in trees.items():
            build(side, tree)
        # One after the other, so that neither slows the days of the other.
        (base, *of_base), (new, *of_new) = (measure(side, options or DEFAULT) for side in trees)
    report(base, new, of_base + of_new, asked.all)


if __name__ == "__main__":
    main()
