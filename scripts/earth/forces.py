"""Fleets and armies of 1836, by where they lay.

Rounded from commonly cited paper strengths of the standing armies and navies of the time, not checked
against a source for each country. At the scale of the population an army of about 1,100 soldiers stands
for 56,000 historical ones, and a frigate for some three ships of the line or large frigates that were
ready for sea. Irregulars and militias are left to the militia of each node.
"""

from __future__ import annotations

ARMY = [("line_infantry", 1), ("field_battery", 1)]
SAIL_FRIGATE = [("wooden_frigate_hull", 1), ("full_sail_rig", 1), ("oak_bulwarks", 1), ("long_32_pounder", 20)]

# Ships that sail together. Each army marches on its own.
SQUADRON = 4

# Country: (armies by node, ships by port). Portsmouth, Plymouth, and Brest have no sea lane on this map,
# so their fleets lie at London, Bristol, and Quimper.
FORCES: dict[str, tuple[dict[str, int], dict[str, int]]] = {
    "britain": (
        {"london": 1, "dublin": 1, "calcutta": 2, "madras": 1, "bombay": 1},
        {"london": 12, "bristol": 8, "bombay": 4},
    ),
    "france": ({"paris": 2, "lille": 1, "strasbourg": 1, "lyon": 1, "algiers": 1}, {"quimper": 5, "toulon": 5}),
    "prussia": ({"berlin": 1, "cologne": 1, "konigsberg": 1}, {}),
    "austria": ({"vienna": 2, "milan": 2, "budapest": 1, "lemberg": 1}, {"trieste": 1}),
    "russia": (
        {"st_petersburg": 2, "warsaw": 3, "moscow": 2, "kiev": 2, "odessa": 1, "tiflis": 2},
        {"st_petersburg": 6, "odessa": 3},
    ),
    "ottoman_empire": ({"constantinople": 2, "baghdad": 1}, {"constantinople": 4}),
    "united_states": ({"washington_dc": 1}, {"new_york": 3}),
    "qing_china": (
        {"beijing": 3, "xian": 2, "nanjing": 1, "canton": 1, "chengdu": 1, "mukden": 1},
        {"canton": 3},
    ),
    "spain": ({"madrid": 1, "barcelona": 1}, {"cadiz": 2}),
    "portugal": ({"lisbon": 1}, {"lisbon": 1}),
    "netherlands": ({"amsterdam": 1, "batavia": 1}, {"amsterdam": 4}),
    "belgium": ({"brussels": 1}, {}),
    "switzerland": ({"bern": 1}, {}),
    "piedmont_sardinia": ({"turin": 1}, {"genoa": 1}),
    "two_sicilies": ({"naples": 1}, {"naples": 1}),
    "bavaria": ({"munich": 1}, {}),
    "denmark": ({"copenhagen": 1}, {"copenhagen": 1}),
    "sweden_norway": ({"stockholm": 1}, {"stockholm": 2}),
    "egypt": ({"cairo": 1, "damascus": 1}, {"alexandria": 3}),
    "persia": ({"tehran": 1}, {}),
    "morocco": ({"fez": 1}, {}),
    "oman": ({}, {"muscat": 1}),
    "afghanistan": ({"kabul": 1}, {}),
    "bukhara": ({"bukhara_city": 1}, {}),
    "sikh_empire": ({"lahore": 2}, {}),
    "burma": ({"ava": 1}, {}),
    "nepal": ({"kathmandu": 1}, {}),
    "korea": ({"hanseong": 1}, {}),
    "japan": ({"edo": 2, "osaka": 1}, {}),
    "siam": ({"bangkok": 1}, {}),
    "dai_nam": ({"hue": 1}, {}),
    "mexico": ({"mexico_city": 1}, {}),
    "brazil": ({"rio_de_janeiro": 1}, {"rio_de_janeiro": 1}),
    "peru_bolivia": ({"lima": 1}, {}),
    "ethiopia": ({"gondar": 1}, {}),
    "sokoto": ({"sokoto_city": 1}, {}),
}


def render_forces_ron(owners: dict[str, str | None]) -> list[str]:
    """The `forces` of the scenario. `owners` maps every node to the country that controls it."""
    lines = ["    forces: ["]
    for country, arms in FORCES.items():
        for (parts, most), places in zip(((ARMY, 1), (SAIL_FRIGATE, SQUADRON)), arms):
            listed = ", ".join(f'("{key}", {count})' for key, count in parts)
            for node, count in places.items():
                if owners.get(node) != country:
                    raise ValueError(f"{node} is not under {country}, but {owners.get(node)}")
                while count > 0:
                    lines.append(f'        (node: "{node}", parts: [{listed}], count: {min(count, most)}),')
                    count -= most
    lines.append("    ],")
    return lines
