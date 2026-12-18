<p align="center"><img src="assets/demo.gif" alt="ARA 2051 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2051 logo" width="120"></p>

# ARA 2051 — Construtor de Gêmeo Digital

**Um painel-espelho para um cômodo, uma máquina ou um processo — com o desvio incluído.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2051/actions/workflows/ci.yml/badge.svg)

## O que faz

Constrói um gêmeo digital simples a partir de componentes descritos por você: desvio da linha de base, cobertura de sensores e latência viram uma nota de saúde do gêmeo por componente.

- Dark premium dashboard with its own visual metaphor (mirror), accent #fb923c
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 2051](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara2051 demo
./bin/ara2051 build exemplo/items.json
./bin/ara2051 grafico assets/grafico.svg
./bin/ara2051 serve   # http://127.0.0.1:20510
make check
```

## Demo determinística

```text
ARA 2051 — Construtor de Gêmeo Digital (demo, 2026-12-18)
- Server rack             93.3  high
- Water pump              83.2  high
- Cold room               78.3  high
- Greenhouse bay          70.8  moderate
- Elevator car            61.3  moderate
- Hydraulic press         44.4  watch
average 71.9 · top Server rack · 6 items
```

## Exemplo de entrada

See [`exemplo/items.json`](exemplo/items.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Cada item tem nome e três campos numéricos: `drift_pct` (Desvio da linha de base %), `sensor_coverage_pct` (Cobertura de sensores %), `latency_ms` (Latência de atualização ms).

## API local

| Method | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2051","porta":20510}` (verificação de saúde) |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/build` | analisa itens e devolve o resumo classificado `{"items":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Uma nota sobre números digitados não é um gêmeo calibrado. Gêmeos reais exigem modelos validados, sincronia de tempo e calibração; trate isto como esboço de planejamento.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
