import html
import json
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

from params import BUSINESS_TYPES, GOODS
from world import World

COLORS = {"grain": "#c9a227", "flour": "#8d6e63", "bread": "#e07b39", "logs": "#4e7d3a", "timber": "#2e8b57", "furniture": "#5b5ea6"}


def series(w: World, key: str) -> np.ndarray:
    return np.asarray(w.history[key], float)


def plot(w: World, path: Path, title: str):
    days = series(w, "day")
    fig, axes = plt.subplots(2, 4, figsize=(22, 9))
    fig.suptitle(title, fontsize=15, x=0.01, ha="left")

    ax = axes[0, 0]
    for key, style in [("population", "-"), ("employed", "--"), ("jobs", ":"), ("homes", "-.")]:
        ax.plot(days, series(w, key), style, label=key)
    ax.plot(days, series(w, "cumulative leavers"), color="#999", label="left (total)")
    ax.set_title("People, jobs, homes")
    ax.legend(fontsize=8)

    ax = axes[0, 1]
    for g, name in enumerate(GOODS):
        prices = series(w, f"price {name}")
        if np.all(np.isnan(prices)):
            continue
        ax.plot(days, prices / w.p.reference_price[g], color=COLORS[name], label=name)
    ax.axhline(w.p.merchant_sell, color="#c33", ls="--", lw=1, label="merchant sells")
    ax.axhline(w.p.merchant_buy, color="#33c", ls="--", lw=1, label="merchant buys")
    ax.axhline(1, color="#888", lw=0.8)
    ax.set_yscale("log")
    ax.set_title("Local price ÷ reference price")
    ax.legend(fontsize=8, ncol=2)

    ax = axes[0, 2]
    for f in w.families:
        ax.plot(days, series(w, f"treasury {f['name']}"), label=f"family {f['name']}")
    ax.plot(days, series(w, "money people"), label="all people")
    ax.plot(days, series(w, "money total"), "k", lw=2, label="total in city")
    ax.axhline(0, color="#888", lw=0.8)
    ax.set_title("Money")
    ax.legend(fontsize=8)

    ax = axes[0, 3]
    for key in ["imports", "exports", "land tax", "construction"]:
        ax.plot(days, series(w, f"cumulative {key}"), label=key)
    ax.set_title("Money flows in and out of the city (cumulative)")
    ax.legend(fontsize=8)

    ax = axes[1, 0]
    ax.plot(days, series(w, "nourishment avg"), label="average")
    ax.plot(days, series(w, "nourishment min"), label="lowest person")
    ax.axhline(w.p.hungry_below, color="#c33", ls="--", lw=1, label="hungry")
    ax.set_ylim(0, 1.05)
    ax.set_title("Nourishment")
    ax.legend(fontsize=8)

    ax = axes[1, 1]
    ax.plot(days, series(w, "made bread"), color=COLORS["bread"], label="bread made")
    ax.plot(days, series(w, "population"), "k:", label="bread needed (1 each)")
    ax.plot(days, series(w, "made flour") * 4, color=COLORS["flour"], alpha=0.6, label="flour made × 4")
    ax.set_title("Bread chain each day")
    ax.legend(fontsize=8)

    ax = axes[1, 2]
    ax.plot(days, series(w, "made furniture"), color=COLORS["furniture"], label="furniture made")
    ax.plot(days[1:], np.diff(series(w, "cumulative furniture bought")), color=COLORS["furniture"], alpha=0.4, label="furniture bought by people")
    ax.plot(days, series(w, "made timber") / 3, color=COLORS["timber"], alpha=0.6, label="timber made ÷ 3")
    ax.set_title("Wood chain each day")
    ax.legend(fontsize=8)

    ax = axes[1, 3]
    ax.plot(days, series(w, "wage avg"), label="average wage")
    ax.plot(days, series(w, "rent avg"), label="average rent")
    ax.set_title("Wages and rents (coins each day), occupancy")
    ax.legend(fontsize=8, loc="upper left")
    occupancy = ax.twinx()
    occupancy.plot(days, series(w, "occupancy"), color="#999", ls=":", label="home occupancy")
    occupancy.set_ylim(0, 1.05)
    occupancy.legend(fontsize=8, loc="upper right")

    for ax in axes.flat:
        ax.grid(alpha=0.25)
        ax.set_xlabel("day")
    fig.tight_layout()
    fig.savefig(path, dpi=80)
    plt.close(fig)


def plot_map(w: World, path: Path, title: str):
    fig, ax = plt.subplots(figsize=(6, 6))
    markers = {"mill": "s", "bakery": "o", "sawmill": "^", "workshop": "D"}
    family_colors = ["#2b6cb0", "#c05621", "#6b46c1", "#2f855a"]
    for b in w.businesses():
        ax.scatter(*w.pos[b], marker=markers[w.btype[b]], s=120, color=family_colors[w.owner[b] % 4], edgecolor="k")
    for h in w.houses:
        ax.scatter(*h.pos, marker="h", s=90, color=family_colors[h.owner % 4], alpha=0.5, edgecolor="k")
    ax.scatter(*w.pos[w.merchant], marker="*", s=250, color="gold", edgecolor="k")
    handles = [plt.Line2D([], [], marker=m, ls="", color="#aaa", markeredgecolor="k", label=k) for k, m in markers.items()]
    handles += [plt.Line2D([], [], marker="h", ls="", color="#aaa", label="house"), plt.Line2D([], [], marker="*", ls="", color="gold", label="merchant")]
    handles += [plt.Line2D([], [], marker="o", ls="", color=family_colors[i], label=f"family {f['name']}") for i, f in enumerate(w.families)]
    ax.legend(handles=handles, fontsize=7, loc="upper right")
    ax.set_title(title)
    ax.set_aspect("equal")
    ax.grid(alpha=0.25)
    ax.set_xlabel("km")
    fig.tight_layout()
    fig.savefig(path, dpi=80)
    plt.close(fig)


def metrics(w: World) -> list[tuple[str, str]]:
    last = slice(-60, None)
    rows = [
        ("Population at the end", f"{series(w, 'population')[-1]:.0f} (jobs {series(w, 'jobs')[-1]:.0f}, homes {series(w, 'homes')[-1]:.0f})"),
        (
            "People who left: hungry / jobless / low wage",
            " / ".join(f"{series(w, f'cumulative left {r}')[-1]:.0f}" for r in ["hungry", "jobless", "low wage"]),
        ),
        ("Lowest nourishment, last 60 days", f"{np.nanmin(series(w, 'nourishment min')[last]):.2f}"),
        ("Average wage, last 60 days", f"{np.nanmean(series(w, 'wage avg')[last]):.2f}"),
    ]
    for g, name in enumerate(GOODS):
        prices = series(w, f"price {name}")[last] / w.p.reference_price[g]
        if np.all(np.isnan(prices)):
            continue
        rows.append((f"Price of {name} ÷ reference, last 60 days", f"mean {np.nanmean(prices):.2f}, swing ±{100 * np.nanstd(prices) / np.nanmean(prices):.0f}%"))
    for f in w.families:
        t = series(w, f"treasury {f['name']}")
        rows.append((f"Treasury of family {f['name']}", f"{t[0]:.0f} → {t[-1]:.0f}"))
    total = series(w, "money total")
    rows.append(("Money in the city", f"{total[0]:.0f} → {total[-1]:.0f}"))
    flows = {k: series(w, f"cumulative {k}")[-1] for k in ["imports", "exports", "land tax", "construction"]}
    rows.append(("Imports / exports / land tax / construction (total)", " / ".join(f"{v:.0f}" for v in flows.values())))
    counts = ", ".join(f"{k} {series(w, f'count {k}')[-1]:.0f}" for k in list(BUSINESS_TYPES) + ["house"])
    rows.append(("Buildings at the end", counts))
    closed = ", ".join(f"{k} {series(w, f'cumulative closed {k}')[-1]:.0f}" for k in BUSINESS_TYPES)
    rows.append((f"Businesses closed after {w.p.close_after_loss_weeks} weeks of negative family value", closed))
    return rows


def params_table(params: dict) -> str:
    rows = [f"<tr><td>{html.escape(k)}</td><td>{html.escape(v)}</td></tr>" for k, v in params.items()]
    types = "".join(
        f"<tr><td>{t.name}</td><td>{', '.join(f'{u} {GOODS[g]}' for g, u in t.inputs.items())} → "
        f"{', '.join(f'{u} {GOODS[g]}' for g, u in t.outputs.items())}</td><td>{t.cycles_per_worker}</td><td>{t.jobs}</td><td>{t.land_tax}</td></tr>"
        for t in BUSINESS_TYPES.values()
    )
    return (
        "<h3>Business types</h3><table><tr><th>type</th><th>one cycle</th><th>cycles for each worker each day</th><th>jobs</th><th>land tax each day</th></tr>"
        + types
        + "</table><h3>Parameters</h3><table><tr><th>name</th><th>value</th></tr>"
        + "".join(rows)
        + "</table>"
    )


def notes_html(text: str) -> str:
    out, in_list = [], False
    for line in text.strip().splitlines():
        line = line.rstrip()
        if line.startswith("- "):
            if not in_list:
                out.append("<ul>")
                in_list = True
            out.append(f"<li>{html.escape(line[2:])}</li>")
            continue
        if in_list:
            out.append("</ul>")
            in_list = False
        if line:
            out.append(f"<p>{html.escape(line)}</p>")
    if in_list:
        out.append("</ul>")
    return "\n".join(out)


STYLE = """
body { font: 15px/1.55 -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; color: #22252b; max-width: 1500px; margin: 0 auto; padding: 24px; }
h1 { margin-bottom: 4px; } h2 { margin-top: 70px; padding: 8px 12px; background: #1f2937; color: white; border-radius: 8px; }
h3 { margin-top: 36px; border-bottom: 1px solid #e5e7eb; padding-bottom: 4px; }
table { border-collapse: collapse; margin: 10px 0; font-size: 14px; } td, th { border: 1px solid #e5e7eb; padding: 3px 10px; text-align: left; vertical-align: top; }
th { background: #f9fafb; } img { max-width: 100%; border: 1px solid #eee; } .row { display: flex; gap: 24px; align-items: flex-start; flex-wrap: wrap; }
.notes { background: #fffbea; border: 1px solid #f6e05e; padding: 8px 16px; border-radius: 8px; max-width: 900px; }
.muted { color: #6b7280; } details { margin-top: 30px; }
"""


def table_html(rows) -> str:
    return "<table>" + "".join(f"<tr><td>{html.escape(k)}</td><td>{html.escape(v)}</td></tr>" for k, v in rows) + "</table>"


def round_html(folder: Path, anchor: str) -> str:
    meta = json.loads((folder / "meta.json").read_text())
    rel = folder.relative_to(folder.parents[1]) if folder.parent.name == "rounds" else Path(folder.name)
    parts = [f"<h2 id='{anchor}'>{html.escape(meta['title'])}</h2>"]
    if meta.get("intro"):
        parts.append(f"<div class='notes'>{notes_html(meta['intro'])}</div>")
    if meta.get("overrides"):
        parts.append("<p class='muted'>Parameter changes for this run: " + html.escape(", ".join(f"{k} = {v}" for k, v in meta["overrides"].items())) + "</p>")
    for s in meta.get("scenarios", []):
        parts.append(f"<h3>{html.escape(s['name'])}</h3><p>{html.escape(s['description'])} {s['days']} days.</p>")
        if s.get("notes"):
            parts.append(f"<div class='notes'><b>Observations</b>{notes_html(s['notes'])}</div>")
        if not s.get("images"):
            continue
        seeds = f"<div><b>Over {meta['seeds']} seeds</b>{table_html(s['seeds'])}</div>" if s.get("seeds") else ""
        parts.append(f"<div class='row'><div><b>Seed 1 (the charts)</b>{table_html(s['metrics'])}</div>{seeds}<img src='{rel}/{s['name']}-map.png' width='360'></div>")
        parts.append(f"<img src='{rel}/{s['name']}.png'>")
    if meta.get("params"):
        parts.append(f"<details><summary>All parameters of this round</summary>{params_table(meta['params'])}</details>")
    return "\n".join(parts)


def write_report(root: Path):
    """Every saved round in `root/rounds`, oldest first, then the draft."""
    folders = sorted(d for d in (root / "rounds").iterdir() if (d / "meta.json").exists())
    if (root / "draft" / "meta.json").exists():
        folders.append(root / "draft")
    titles = [json.loads((d / "meta.json").read_text())["title"] for d in folders]
    parts = [f"<!doctype html><html><head><meta charset='utf-8'><title>Economy simulation report</title><style>{STYLE}</style></head><body>"]
    parts.append("<h1>Economy simulation report</h1>")
    parts.append("<p class='muted'>Model: docs/tech/simulation-core/economy-math.md. Code: prototypes/econ-sim. Each round is kept; read down to see how the model changed.</p>")
    parts.append("<ol>" + "".join(f"<li><a href='#r{i}'>{html.escape(t)}</a></li>" for i, t in enumerate(titles)) + "</ol>")
    for i, folder in enumerate(folders):
        parts.append(round_html(folder, f"r{i}"))
    parts.append("</body></html>")
    (root / "report.html").write_text("\n".join(parts), encoding="utf-8")
