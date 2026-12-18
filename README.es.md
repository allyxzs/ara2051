<p align="center"><img src="assets/demo.gif" alt="ARA 2051 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2051 logo" width="120"></p>

# ARA 2051 — Constructor de Gemelo Digital

**Un panel espejo para una habitación, una máquina o un proceso, con la desviación incluida.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2051/actions/workflows/ci.yml/badge.svg)

## Qué hace

Construye un gemelo digital simple desde componentes que describes: desviación, cobertura de sensores y latencia se convierten en una nota de salud del gemelo por componente.

- Dark premium dashboard with its own visual metaphor (mirror), accent #fb923c
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 2051](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara2051 demo
./bin/ara2051 build exemplo/items.json
./bin/ara2051 grafico assets/grafico.svg
./bin/ara2051 serve   # http://127.0.0.1:20510
make check
```

## Demo determinística

```text
ARA 2051 — Constructor de Gemelo Digital (demo, 2026-12-18)
- Server rack             93.3  high
- Water pump              83.2  high
- Cold room               78.3  high
- Greenhouse bay          70.8  moderate
- Elevator car            61.3  moderate
- Hydraulic press         44.4  watch
average 71.9 · top Server rack · 6 items
```

## Ejemplo de entrada

See [`exemplo/items.json`](exemplo/items.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada elemento tiene nombre y tres campos numéricos: `drift_pct` (Desviación de la base %), `sensor_coverage_pct` (Cobertura de sensores %), `latency_ms` (Latencia de actualización ms).

## API local

| Method | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2051","porta":20510}` (comprobación de salud) |
| GET | `/api/demo` | resumen de la demo determinística |
| POST | `/api/build` | analiza elementos y devuelve el resumen clasificado `{"items":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Una nota sobre números escritos no es un gemelo calibrado. Los gemelos reales exigen modelos validados, sincronía y calibración; trátalo como boceto de planificación.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
