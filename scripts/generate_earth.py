#!/usr/bin/env python3
"""Generate the full 1836-1914 Earth dataset into data/*.ron."""

from __future__ import annotations

import pathlib
import sys
from collections import Counter

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO_ROOT))

from scripts.earth.budgets import weekly_budgets
from scripts.earth.countries import COUNTRIES, COUNTRY_BY_KEY
from scripts.earth.debts import starting_debts
from scripts.earth.economy_defs import (
    GOODS,
    render_buildings_ron,
    render_economy_ron,
    render_goods_ron,
    render_methods_ron,
    render_professions_ron,
    validate_economy_defs,
)
from scripts.earth.economy_seed import seed_economy
from scripts.earth.forces import render_forces_ron
from scripts.earth.geography import build_nodes
from scripts.earth.network import build_links

COORD_SCALE = 5.0


def render_scenario_ron() -> tuple[str, dict]:
    nodes = build_nodes()
    links = build_links(nodes, target_links=6000)
    seeded = seed_economy(nodes, links)
    debts = starting_debts()
    budgets = weekly_budgets()

    lines: list[str] = [
        "// Full 1836-1914 Earth — 2,500 nodes, ~6,000 links, 56 countries, 50 goods.",
        "// Generated deterministically by scripts/generate_earth.py (sources in docs/DECISIONS.md).",
        "(",
        "    start: (1836, 1, 1),",
        '    player: "britain",',
        "    countries: [",
    ]
    for c in COUNTRIES:
        ckey = c["key"]
        techs = ", ".join(f'"{t}"' for t in c["techs"])
        laws = ", ".join(f'"{l}"' for l in c["laws"])
        rates = ", ".join(f"({r}, {v})" for r, v in c["rates"])
        treasury = seeded.treasuries[ckey]
        lines.append("        (")
        lines.append(f'            key: "{ckey}",')
        lines.append(f'            name: "{c["name"]}",')
        lines.append(f'            capital: "{c["capital"]}",')
        lines.append(f"            treasury: {treasury:.1f},")
        lines.append(f"            techs: [{techs}],")
        if c["laws"]:
            lines.append(f"            laws: [{laws}],")
        if c["rates"]:
            lines.append(f"            rates: [{rates}],")
        if ckey in debts:
            owed = ", ".join(f'("{lender}", {pounds:.1f})' for lender, pounds in debts[ckey])
            lines.append(f"            debts: [{owed}],")
        revenue, spending = budgets[ckey]
        lines.append(f"            weekly: (revenue: {revenue:.1f}, regular_spending: {spending:.1f}),")
        lines.append("        ),")
    lines.append("    ],")

    lines.append("    nodes: [")
    for n in nodes:
        x = round(n.lon * COORD_SCALE, 2)
        y = round(-n.lat * COORD_SCALE, 2)
        ctrl = f'Country("{n.owner}")' if n.owner is not None else "Frontier"
        pl = seeded.plots[n.key]
        lines.append(
            f'        (key: "{n.key}", name: "{n.name}", position: ({x}, {y}), control: {ctrl}, plots: {pl}),'
        )
    lines.append("    ],")

    lines.append("    links: [")
    for l in links:
        lines.append(
            f'        (from: "{l.from_key}", to: "{l.to_key}", mode: "{l.mode}", distance_km: {l.distance_km:.1f}, level: {l.level}),'
        )
    lines.append("    ],")

    lines.append("    buildings: [")
    for nk, bk, mk, lvl in seeded.buildings:
        lines.append(
            f'        (node: "{nk}", building: "{bk}", method: "{mk}", level: {lvl}),'
        )
    lines.append("    ],")

    lines.append("    pops: [")
    for nk, pk, sz, ens in seeded.pops:
        if ens:
            lines.append(
                f'        (node: "{nk}", profession: "{pk}", size: {sz}, enslaved: true),'
            )
        else:
            lines.append(
                f'        (node: "{nk}", profession: "{pk}", size: {sz}),'
            )
    lines.append("    ],")
    lines += render_forces_ron({n.key: n.owner for n in nodes})
    lines.append(")")

    # Summary stats
    tot_pop = sum(sz for _, _, sz, _ in seeded.pops)
    ens_pop = sum(sz for _, _, sz, ens in seeded.pops if ens)
    serf_countries = {c["key"] for c in COUNTRIES if "serfdom" in c["laws"]}
    serf_plots = sum(seeded.plots[n.key] for n in nodes if n.owner in serf_countries)
    stats = {
        "countries": len(COUNTRIES),
        "nodes": len(nodes),
        "frontiers": sum(1 for n in nodes if n.owner is None),
        "links": len(links),
        "link_modes": dict(Counter(l.mode for l in links)),
        "buildings": len(seeded.buildings),
        "pops": len(seeded.pops),
        "sim_population": tot_pop,
        "enslaved_sim_pop": ens_pop,
        "serf_plots": serf_plots,
    }
    return "\n".join(lines) + "\n", stats


def main() -> None:
    validate_economy_defs()
    data_dir = REPO_ROOT / "data"
    (data_dir / "goods.ron").write_text(render_goods_ron(), encoding="utf-8")
    (data_dir / "buildings.ron").write_text(render_buildings_ron(), encoding="utf-8")
    (data_dir / "methods.ron").write_text(render_methods_ron(), encoding="utf-8")
    (data_dir / "professions.ron").write_text(render_professions_ron(), encoding="utf-8")
    (data_dir / "economy.ron").write_text(render_economy_ron(), encoding="utf-8")
    scenario_text, stats = render_scenario_ron()
    (data_dir / "scenario.ron").write_text(scenario_text, encoding="utf-8")
    print(f"Generated full Earth dataset in {data_dir}:")
    print(f"  goods: {len(GOODS)}")
    for k, v in stats.items():
        print(f"  {k}: {v}")


if __name__ == "__main__":
    main()
