# ARA 1643 — Laboratório de Medidas e Unidades

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1643 logo">

**Todo número merece sua unidade.**

## O que faz

Um agente local, privado e sem dependências para SI units, prefixes and dimensional analysis lab. Roda só na sua máquina, explica seus números e nunca envia dados para lugar nenhum. Unidades SI, prefixos e análise dimensional com fatores de conversão exatos.

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Demonstração determinística

Entrada de exemplo (`exemplo/exemplo.json`):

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

Saída da demonstração (real, capturada do CLI):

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

## Como rodar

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

## Testes

```sh
make check
```

Tests cover the core logic, the three interface languages (same dictionary keys in EN/PT/ES, selector, saved preference) and that the three READMEs exist and link to each other. `make check` also diffs `assets/grafico.svg` against a fresh chart from the code.

## Privacidade

Binds only to `127.0.0.1:16430`. No external network, no CDN, no telemetry, no accounts. Your input stays in memory for the request.

## Limites honestos

Auxílio de conversão apenas: confira medições críticas em referências oficiais de metrologia. Scores are transparent heuristics documented in the code, not certified measurements. Demo data is fictional and fixed (reference date 2026-12-18).

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
