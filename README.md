# ARA 1543 — School Rights Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> At the school gate, know what to ask for.

**student and parent school rights planner** · Rust · local-first · `127.0.0.1:15430`

![print](assets/print.png)

## What it does

It scores a local notebook of rights/incident items (status, weight, waiting days, evidence, severity), surfaces priorities in order, computes evidence coverage and category averages, and emits honest next-step notes. Everything runs offline on your machine; no account, no cloud, no telemetry.

## Deterministic demo

```bash
./bin/ara1543 demo
./bin/ara1543 plan exemplo/notebook.json
```

The fixed fictional demo (reference date 2026-12-18) scores **54/100** and lists its priorities and notes. Example input: [`exemplo/notebook.json`](exemplo/notebook.json).

![chart](assets/grafico.svg)

## Run

```bash
make serve        # or: ./bin/ara1543 serve
make demo
make grafico
make check
```

Open the printed local URL. The interface is complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector and saved preference.

## API

JSON in/out. POST body is the notebook object shown in the example file.

- `GET /api/health` → `{"ok":true,"agente":"ara1543","porta":15430}`
- `GET /api/demo` → demo input + result
- `POST /api/plan` → scored result (also `POST /api/analyze`)

## Tests

```bash
make test
make check
```

Tests cover scoring, validation, special notes, the trilingual dictionaries (same keys in EN/PT/ES), README links, health/demo endpoints and deterministic chart output.

## Privacy

Binds only to 127.0.0.1. Your notebook never leaves the machine. Keep sensitive records encrypted and backed up outside this tool.

## Honest limits

⚠️ Educational organizer only — not legal advice and not a substitute for a lawyer, public defender, school, union or official body.

Rules, deadlines and channels vary by city, school, employer and country, and they change. This tool organizes information; it does not decide rights, diagnose harm, or replace professional/official help. In danger, contact local emergency services first.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
