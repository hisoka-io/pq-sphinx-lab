"""Summarise bench runs: python3 -I scripts/summarize.py LOG [LOG ...]
Reads the JSON lines the bench prints and reports, per scheme and path length, the header size and the range
(min to max over runs) of the per-run p50 for sender build, per-hop processing and decapsulation, plus the range
of the per-hop p50 ratio against the classical row of the same run."""
import json
import sys

runs = []
for path in sys.argv[1:]:
    rows = [json.loads(line) for line in open(path) if line.startswith("{")]
    if rows:
        runs.append(rows)
if not runs:
    sys.exit("no bench rows found")

order = []
for r in runs[0]:
    key = (r["scheme"], r["hops"])
    if key not in order:
        order.append(key)


def rng(vals, fmt="{:.1f}"):
    lo, hi = min(vals), max(vals)
    return fmt.format(lo) if lo == hi else (fmt + " to " + fmt).format(lo, hi)


print(f"runs: {len(runs)}; iterations per run: {sorted({r['iterations'] for run in runs for r in run})}")
print()
print("| scheme | hops | ct B | header B | sender build us p50 | per-hop us p50 | per-hop p50 vs classical | decap or DH us p50 |")
print("|---|---:|---:|---:|---:|---:|---:|---:|")
for scheme, hops in order:
    sel = []
    ratios = []
    for run in runs:
        row = next(r for r in run if (r["scheme"], r["hops"]) == (scheme, hops))
        base = next(r for r in run if r["hops"] == hops and r["ct_bytes"] == 0)
        sel.append(row)
        ratios.append(row["hop_us_p10_p50_p90"][1] / base["hop_us_p10_p50_p90"][1])
    sizes = {r["header_bytes"] for r in sel}
    assert len(sizes) == 1, f"header size differs across runs for {scheme} {hops}"
    print(
        f"| {scheme} | {hops} | {sel[0]['ct_bytes']} | {sizes.pop()} | "
        f"{rng([r['build_us_p10_p50_p90'][1] for r in sel])} | {rng([r['hop_us_p10_p50_p90'][1] for r in sel])} | "
        f"{rng(ratios, '{:.2f}x')} | {rng([r['decap_us_p10_p50_p90'][1] for r in sel])} |"
    )

print()
print("Per run (DERIVED from per-run p50s): X-Wing caching saving = 1 - cached/shipped per-hop; cached X-Wing / ML-KEM-768 per-hop.")
saves, vs_ml = [], []
for run in runs:
    for hops in sorted({r["hops"] for r in run}):
        hop = {r["scheme"]: r["hop_us_p10_p50_p90"][1] for r in run if r["hops"] == hops}
        shipped = next(v for k, v in hop.items() if k.startswith("X-Wing (seed"))
        cached = next(v for k, v in hop.items() if k.startswith("X-Wing (expanded"))
        saves.append(1 - cached / shipped)
        vs_ml.append(cached / hop["ML-KEM-768"])
print(f"caching saving: {min(saves) * 100:.1f}% to {max(saves) * 100:.1f}% over {len(saves)} run-and-path-length cells")
print(f"cached X-Wing vs ML-KEM-768: {min(vs_ml):.2f}x to {max(vs_ml):.2f}x")

print()
print("Per run (DERIVED from per-run p50s): per-hop growth from the shortest to the longest path length, per scheme.")
lens = sorted({r["hops"] for r in runs[0]})
if len(lens) >= 2:
    lo_h, hi_h = lens[0], lens[-1]
    for scheme in [s for s, h in order if h == lo_h]:
        d_us, d_pct = [], []
        for run in runs:
            a = next(r for r in run if (r["scheme"], r["hops"]) == (scheme, lo_h))["hop_us_p10_p50_p90"][1]
            b = next(r for r in run if (r["scheme"], r["hops"]) == (scheme, hi_h))["hop_us_p10_p50_p90"][1]
            d_us.append(b - a)
            d_pct.append((b / a - 1) * 100)
        up = sum(1 for d in d_us if d > 0)
        print(
            f"{scheme}: {lo_h} to {hi_h} hops {min(d_us):+.1f} to {max(d_us):+.1f} us "
            f"({min(d_pct):+.1f}% to {max(d_pct):+.1f}%), longer path slower in {up} of {len(d_us)} runs"
        )
