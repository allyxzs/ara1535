<p align="center"><img src="assets/demo.gif" alt="ARA 1535 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1535 logo" width="120"></p>

# ARA 1535 — Controle de Pontos da CNH

**Um medidor de pontos da carteira: pontos ativos, previsão de expiração e margem até o limite — privado e offline.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1535/actions/workflows/ci.yml/badge.svg)

## O que faz

Um medidor de pontos da carteira: pontos ativos, previsão de expiração e margem até o limite — privado e offline.

- Pontos ativos as the hero number, key metrics, detail rows and next steps
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interface

![ARA 1535](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1535 demo
./bin/ara1535 analyze exemplo/input.json
./bin/ara1535 grafico assets/grafico.svg
./bin/ara1535 serve   # http://127.0.0.1:15350
make check
```

## Demo determinística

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

## Exemplo de entrada

Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Veja [`exemplo/`](exemplo/).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1535","porta":15350}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/analyze` | Analisa o JSON de entrada (mesmo formato de `exemplo/input.json`) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Limites honestos: organizador local a partir das infrações que você informa e de uma janela de validade configurável. Não consulta o Detran nem qualquer registro oficial, não substitui advogado de trânsito, e a contagem oficial de pontos, limites de suspensão e prazos são só os do órgão competente.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
