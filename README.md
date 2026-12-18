# ARA 1747 — Adventure Race Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1747 logo">

> Trek, bike, paddle — one team, one clock, no surprises at the cutoff.

## What it does

Plans an adventure race from its three classic legs: trek, bike and paddle distances, team size, transition time and the cutoff clock. It estimates each leg at mixed-terrain speeds, grows transitions slightly with team size, and reports total time, average speed, buffer before the cutoff, checkpoints, water and calories per person, plus a readiness score and a plain-language recommendation. The web page draws the multi-leg route map with transition areas and includes a team gear checklist.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1747 demo
leg trek     24.0 km  4:22
leg bike     62.0 km  3:27
leg paddle   18.0 km  2:34
total 104.0 km in 10:49 | avg 9.6 km/h | transitions 26 min | buffer 1:11 before cutoff
team 4 | checkpoints 11 | water 6.0 L/person | est. 4034 kcal/person | readiness 64/100 | recommendation: steady
```

## Run it

```console
./bin/ara1747 serve        # http://127.0.0.1:17470
./bin/ara1747 plan exemplo/corrida.json
./bin/ara1747 grafico assets/grafico.svg
make check
```

Local only: the server binds to `127.0.0.1:17470`. No network calls, no telemetry, no dependencies — Rust standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1747","porta":17470}` · `GET /api/demo` · `POST /api/plan` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

Deterministic demo data is fictional. Speeds are fixed mixed-terrain references (trek 5.5, bike 18, paddle 7 km/h); real pace depends on terrain, weather, navigation and the team. Calorie and water figures are rough per-person estimates, not nutrition plans.

⚠️ This is a planning aid, not a substitute for the organiser's official course, cutoffs, mandatory gear list or safety briefing. Check conditions, carry the required equipment, and never race beyond your team's ability.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
