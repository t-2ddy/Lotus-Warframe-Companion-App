"""Builds src-tauri/data/resource_farms.json: the recommended places to farm each resource, shown
in the Foundry item popup instead of the raw drop list.

The list is hand-picked (researched 2026-11-30 from the community resource farming guide at
cw-warframe-guides.github.io, the Warframe wiki's Resources page and resource data, and common
farming guides): the top 3-4 places for each resource, best first. Star chart nodes are named
only; their planet and mission type come from src-tauri/data/nodes.json, so a typo fails here.
Other places (vendors, Railjack, Nightwave, invasions) are written out in full.

Run: python scripts/gen_resource_farms.py
"""

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
NODES = ROOT / "src-tauri" / "data" / "nodes.json"
OUT = ROOT / "src-tauri" / "data" / "resource_farms.json"


def other(kind, place, detail):
    """A place that isn't a star chart node. kind: "activity" or "vendor"."""
    return {"kind": kind, "place": place, "detail": detail}


RAILJACK_GRINEER = other("activity", "Railjack", "Earth, Saturn and Veil Proximas")
RAILJACK_CORPUS = other("activity", "Railjack", "Venus, Neptune and Pluto Proximas")
INVASIONS = other("activity", "Invasions", "Reward from any invasion offering it")

FARMS = {
    # Common
    "Alloy Plate": ["Gabii", "Draco", "Malva", "Elara"],
    "Ferrite": ["Apollodorus", "Tikal", "Mot", "Coba"],
    "Nano Spores": ["Piscinas", "Hyf", "Terrorem", "Akkad"],
    "Polymer Bundle": ["Ophelia", "Assur", "Apollodorus", "Malva"],
    "Salvage": ["Elara", "Cameria", "Wahiba", "Taveuni"],
    # Uncommon
    "Circuits": ["Draco", "Gabii", "Malva", "Taveuni"],
    "Cryotic": ["Hieracon", "Tikal", "Despina", "Kiliken"],
    "Hexenon": ["Elara", "Cameria", "Io"],
    "Oxium": ["Io", "Elara", "Galatea", "Apollo"],
    "Plastids": ["Ophelia", "Zeugma", "Piscinas", "Zabala"],
    "Rubedo": ["Zeugma", "Mot", "Tycho", "Ani"],
    # Rare
    "Argon Crystal": ["Mot", "Hepit", "Ani", "Ukko"],
    "Control Module": ["Mot", "Ani", "Naamah", "Psamathe"],
    "Gallium": ["Ophelia", "Assur", "Wahiba"],
    "Morphics": ["Wahiba", "Kadesh", "Hellas", "Iliad"],
    "Neural Sensors": ["Taveuni", "Themisto", "Cameria", "Io"],
    "Neurodes": ["Tycho", "Hyf", "Magnacidium", "Tikal"],
    "Orokin Cell": ["Gabii", "Helene", "Piscinas", "Terrorem"],
    "Tellurium": ["Ophelia", "Caelus", "Salacia"],
    # Research
    "Detonite Injector": [INVASIONS, other("activity", "Clan Dojo", "Research in the Chem Lab")],
    "Fieldron": [INVASIONS, other("activity", "Clan Dojo", "Research in the Energy Lab")],
    "Mutagen Mass": [INVASIONS, other("activity", "Clan Dojo", "Research in the Bio Lab")],
    # Special
    "Nitain Extract": [
        other("vendor", "Nightwave", "Cred Offerings"),
        "Stribog",
        "Teshub",
    ],
    "Kuva": [
        other("activity", "Arbitrations", "Arbitration Honors and mission rewards"),
        other("vendor", "Weekly vendors", "Teshin (Steel Path Honors), Iron Wake, Acrithis"),
        other("activity", "Kuva Siphon / Kuva Flood", "Daily Kuva missions on the star chart"),
        "Taveuni",
        "Tamu",
    ],
    "Thrax Plasm": ["Circulus", "Yuvarium", "Everview Arc", "Oro Works"],
    "Voidgel Orb": ["Tuvul Commons", "Halako Perimeter", "Everview Arc", "The Greenway"],
    "Voidplume Quill": [
        "Oro Works",
        other("activity", "Melica caches", "Deliver a Zarium Accolade in any Zariman mission"),
        other("vendor", "Archimedean Yonta", "One every 8 hours (Chrysalith)"),
    ],
    "Entrati Lanthorn": [
        "The Greenway",
        "Halako Perimeter",
        other("activity", "Isolation Vaults", "Albrecht's Laboratories bounties, Deimos"),
    ],
    # Railjack
    "Carbides": ["Seimeni", RAILJACK_GRINEER],
    "Cubic Diodes": ["Larzac", RAILJACK_CORPUS],
    "Gallos Rods": [RAILJACK_GRINEER],
    "Aucrux Capacitors": [RAILJACK_CORPUS],
    "Ticor Plate": [other("activity", "Railjack", "Any Railjack mission")],
}


def main():
    nodes = {n["name"]: n for n in json.loads(NODES.read_text(encoding="utf-8"))["nodes"]}
    out = {}
    for resource, places in FARMS.items():
        entries = []
        for p in places:
            if isinstance(p, dict):
                entries.append(p)
                continue
            node = nodes.get(p)
            if not node or not node.get("planet"):
                raise SystemExit(f"{resource}: unknown node {p!r}")
            entries.append({"kind": "mission", "place": p, "detail": f"{node['planet']} · {node['type']}"})
        out[resource] = entries
    OUT.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{len(out)} resources -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
