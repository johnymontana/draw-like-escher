"""Summarise graphite prototype frame-time runs (spikes/graphite/bench.sh) as Markdown tables.

    python3 spikes/graphite/summarize.py [--judge-ms <ms>] <out-dir> [<out-dir> ...]

dt is the time between the starts of successive frames, as the learner sees the pacing.
cpu is the time from a frame's render start to the end of its last canvas paint: building
ribbons, binning paths into tiles and laying out, on the main thread. GPU time is not
measured. A run is "steady" when, in both the animate and finished phases, the 95th
percentile frame interval is at most 1.25 refresh intervals and at most 1% of frames take
longer than 1.5 refresh intervals (a missed refresh). --judge-ms judges against another
interval instead of the display's
refresh, for a display that GPUI paces below its refresh rate (a ProMotion panel at 60 Hz).
"""
import glob, json, os, sys

def pct(values, p):
    v = sorted(values)
    if not v:
        return float('nan')
    k = max(0, min(len(v) - 1, int(round(p / 100 * len(v) + 0.5)) - 1))
    return v[k]

def stats(frames, refresh):
    dts = [f['dt'] for f in frames]
    cpus = [f['cpu'] for f in frames]
    missed = sum(1 for d in dts if d > 1.5 * refresh)
    return {
        'n': len(frames),
        'dt50': pct(dts, 50), 'dt95': pct(dts, 95), 'dtmax': max(dts) if dts else float('nan'),
        'missed': missed, 'missed_pct': 100 * missed / len(dts) if dts else float('nan'),
        'cpu50': pct(cpus, 50), 'cpu95': pct(cpus, 95), 'cpumax': max(cpus) if cpus else float('nan'),
    }

args = sys.argv[1:]
judge = None
if args[:1] == ['--judge-ms']:
    judge, args = float(args[1]), args[2:]
rows = []
for d in args:
    for path in sorted(glob.glob(os.path.join(d, '*.json'))):
        run = json.load(open(path))
        if 'frames' not in run:
            continue
        refresh = judge or run['refresh_interval_ms'] or 16.667
        frames = run['frames']
        phases = {p: stats([f for f in frames if f['phase'] == p], refresh) for p in ('animate', 'finished')}
        warm = [f for f in frames if f['phase'] == 'warmup']
        steady = all(s['n'] > 0 and s['dt95'] <= 1.25 * refresh and s['missed_pct'] <= 1.0 for s in phases.values())
        rows.append((run, refresh, phases, warm, steady, path))

order = {'Chunks': 0, 'Paths': 1, 'None': 2}
rows.sort(key=lambda r: (r[0]['build'], r[1], order.get(r[0]['cache'], 9), r[0]['strokes']))
print('| build | judged at | cache | strokes | paths | phase | frames | dt median | dt p95 | dt worst | missed | cpu median | cpu p95 | cpu worst | steady |')
print('| --- | --- | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |')
for run, refresh, phases, warm, steady, path in rows:
    hz = 1000 / refresh
    for phase, s in phases.items():
        print(f"| {run['build']} | {hz:.0f} Hz | {run['cache'].lower()} | {run['strokes']} | {run['paths']} | {phase} | {s['n']} | "
              f"{s['dt50']:.2f} | {s['dt95']:.2f} | {s['dtmax']:.2f} | {s['missed']} ({s['missed_pct']:.1f}%) | "
              f"{s['cpu50']:.2f} | {s['cpu95']:.2f} | {s['cpumax']:.2f} | {'yes' if steady else 'no'} |")
print()
print('| build | refresh | cache | strokes | first frame cpu (cold build of every finished path) | viewport | scale | visible | frames with the window active |')
print('| --- | --- | --- | ---: | ---: | --- | --- | --- | ---: |')
for run, refresh, phases, warm, steady, path in rows:
    first = warm[0]['cpu'] if warm else float('nan')
    measured = [f for f in run['frames'] if f['phase'] != 'warmup']
    active = f"{sum(1 for f in measured if f.get('active', True))} of {len(measured)}" if 'active' in run['frames'][0] else 'not recorded'
    vw, vh = run['viewport']
    print(f"| {run['build']} | {1000 / (run['refresh_interval_ms'] or 16.667):.0f} Hz | {run['cache'].lower()} | {run['strokes']} | {first:.1f} ms | {vw:.0f} x {vh:.0f} | {run['scale_factor']} | {run['visible']} | {active} |")
