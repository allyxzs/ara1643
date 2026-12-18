# ARA 1643 — Laboratorio de Medidas y Unidades

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1643 logo">

**Cada número merece su unidad.**

## Qué hace

Un agente local, privado y sin dependencias para SI units, prefixes and dimensional analysis lab. Funciona solo en tu máquina, explica sus números y nunca envía datos a ningún lugar. Unidades SI, prefijos y análisis dimensional con factores de conversión exactos.

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Demostración determinista

Entrada de ejemplo (`exemplo/exemplo.json`):

```json
{
  "conversions": [
    {
      "value": 2.5,
      "from": "km",
      "to": "m"
    },
    {
      "value": 500,
      "from": "mg",
      "to": "g"
    },
    {
      "value": 90,
      "from": "min",
      "to": "s"
    },
    {
      "value": 1.2,
      "from": "L",
      "to": "mL"
    },
    {
      "value": 3,
      "from": "m",
      "to": "kg"
    },
    {
      "value": 0.75,
      "from": "kWh",
      "to": "J"
    }
  ]
}
```

Salida de la demostración (real, capturada de la CLI):

```text
ARA 1643 Measurement and Units Lab — score 83/100 (ok)
  converted: 5
  rejected: 1
  dimensions: 5
  prefixSteps: 4
  2.5 km = 2500 m  [length]
  500 mg = 0.5 g  [mass]
  90 min = 5400 s  [time]
  1.2 L = 1200 mL  [volume]
  REJECTED 3 m -> kg: dimension mismatch: m is length, kg is mass
  0.75 kWh = 2700000 J  [energy]
```

## Cómo ejecutarlo

```sh
./bin/ara1643 demo
./bin/ara1643 convert exemplo/exemplo.json
./bin/ara1643 grafico assets/grafico.svg
./bin/ara1643 serve   # http://127.0.0.1:16430
```

The web interface is complete in English, Portuguese and Spanish (EN/PT/ES selector, saved preference, English by default). Rust standard library only.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1643","porta":16430}`
- `GET /api/demo` → demo input + result
- `POST /api/convert` → JSON input, JSON result (score, verdict, metrics)

## Pruebas

```sh
make check
```

Tests cover the core logic, the three interface languages (same dictionary keys in EN/PT/ES, selector, saved preference) and that the three READMEs exist and link to each other. `make check` also diffs `assets/grafico.svg` against a fresh chart from the code.

## Privacidad

Binds only to `127.0.0.1:16430`. No external network, no CDN, no telemetry, no accounts. Your input stays in memory for the request.

## Límites honestos

Solo una ayuda de conversión: verifica mediciones críticas en referencias oficiales de metrología. Scores are transparent heuristics documented in the code, not certified measurements. Demo data is fictional and fixed (reference date 2026-12-18).

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
