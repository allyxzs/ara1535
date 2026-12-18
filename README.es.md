<p align="center"><img src="assets/demo.gif" alt="ARA 1535 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1535 logo" width="120"></p>

# ARA 1535 — Control de Puntos del Carnet

**Un medidor de puntos del carnet: puntos activos, previsión de vencimiento y margen hasta el límite — privado y sin conexión.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1535/actions/workflows/ci.yml/badge.svg)

## Qué hace

Un medidor de puntos del carnet: puntos activos, previsión de vencimiento y margen hasta el límite — privado y sin conexión.

- Puntos activos as the hero number, key metrics, detail rows and next steps
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interfaz

![ARA 1535](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1535 demo
./bin/ara1535 analyze exemplo/input.json
./bin/ara1535 grafico assets/grafico.svg
./bin/ara1535 serve   # http://127.0.0.1:15350
make check
```

## Demo determinista

```text
ARA 1535 — Driver Points Tracker (demo, 2026-12-18)
headline 19 pts · status watch
- Active points: 19
- Limit: 20
- Headroom: 1
- Expired points: 5
- Next expiry: 2027-03-10
- Below limit on: already below
- Zero points on: 2027-11-30
  * Seat belt — 5 pts · 2025-11-20 · expires 2026-11-20 [expired]
  * Speeding 20-50% — 5 pts · 2026-03-10 · expires 2027-03-10 [active]
  * Phone while driving — 7 pts · 2026-08-02 · expires 2027-08-02 [active]
  * Red light — 7 pts · 2026-11-30 · expires 2027-11-30 [active]
actions: check_official, drive_carefully, contest_deadline, consider_course
```

## Ejemplo de entrada

Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Mira [`exemplo/`](exemplo/).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1535","porta":15350}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/analyze` | Analiza el JSON de entrada (mismo formato que `exemplo/input.json`) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Límites honestos: organizador local a partir de las infracciones que introduces y de una ventana de validez configurable. No consulta ningún registro oficial, no sustituye a un abogado de tráfico, y el conteo oficial de puntos, límites de suspensión y plazos son solo los de la autoridad competente.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
