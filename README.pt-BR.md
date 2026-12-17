<p align="center"><img src="assets/demo.gif" alt="ARA 1131 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1131 logo" width="120"></p>

# ARA 1131 — Guia de Postura

**Um prumo e um nível de bolha para a sua mesa: orientação de postura em linguagem simples, nota de 0 a 100, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1131/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1131 olha para a sua estação de trabalho — altura e distância da tela, ângulo dos cotovelos, pés apoiados, apoio lombar, punhos, altura da cadeira e da mesa — dá nota de 0 a 100 para cada item comparando com uma faixa simples de conforto e lista os ajustes em ordem de prioridade, do pior ao menor, explicados em linguagem simples e com severidade (bom / leve / moderado / prioridade alta).

- Bolha de nível + prumo como herói: a bolha foge do centro quando a estação sai da zona confortável
- Oito itens com nota e conselho conforme a direção (levantar ou abaixar a tela, etc.)
- Controles deslizantes para conferir a sua mesa, além das estações de exemplo
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1131](assets/print.png)

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1131 demo
./bin/ara1131 assess exemplo/estacao.json
./bin/ara1131 grafico assets/grafico.svg
./bin/ara1131 serve   # http://127.0.0.1:11310
make check
```

## Demo determinística

```text
ARA 1131 — Posture Guide (demo, 2026-12-17)
- Laptop on kitchen table      overall  64.2 fair
    screen_height     43.3 moderate raise_screen
    lumbar            46.7 moderate add_lumbar_support
    wrists            60.0 moderate straighten_wrists
    adjustments first: raise_screen (43.3, moderate) -> add_lumbar_support (46.7, moderate) -> ...
- Studio desk                  overall  84.0 good
- Home office — Ana            overall 100.0 great
3 stations · mean overall 82.7 · 1 need attention · worst Laptop on kitchen table
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada estação informa: `screen_top_below_eye_cm`, `screen_distance_cm`, `elbow_angle_deg`, `feet_gap_cm`, `lumbar_gap_cm`, `wrist_angle_deg`, `knee_angle_deg`, `desk_above_elbow_cm`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1131","porta":11310}` |
| GET | `/api/demo` | avaliação da demo determinística |
| POST | `/api/assess` | avalia `{"stations":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:11310`, offline, sem telemetria, sem CDN e sem nuvem. Suas medidas nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Isto é orientação geral em linguagem simples — **não é aconselhamento médico** nem **avaliação ergonômica profissional**. As faixas de conforto são regras práticas simplificadas, não um diagnóstico. Se a dor persistir, procure um profissional de saúde.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
