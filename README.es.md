<p align="center"><img src="assets/demo.gif" alt="ARA 1131 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1131 logo" width="120"></p>

# ARA 1131 — Guía de Postura

**Una plomada y un nivel de burbuja para tu escritorio: orientación de postura en lenguaje simple, nota de 0 a 100, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1131/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1131 mira tu estación de trabajo — altura y distancia de la pantalla, ángulo de los codos, pies apoyados, apoyo lumbar, muñecas, altura de la silla y de la mesa — puntúa cada punto de 0 a 100 frente a una banda simple de comodidad y lista los ajustes en orden de prioridad, del peor al menor, explicados en lenguaje simple y con severidad (bien / leve / moderado / prioridad alta).

- Burbuja de nivel + plomada como héroe: la burbuja se aleja del centro cuando la estación sale de la zona cómoda
- Ocho puntos con nota y consejo según la dirección (subir o bajar la pantalla, etc.)
- Controles deslizantes para revisar tu escritorio, además de las estaciones de ejemplo
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1131](assets/print.png)

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1131 demo
./bin/ara1131 assess exemplo/estacao.json
./bin/ara1131 grafico assets/grafico.svg
./bin/ara1131 serve   # http://127.0.0.1:11310
make check
```

## Demo determinista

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

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada estación indica: `screen_top_below_eye_cm`, `screen_distance_cm`, `elbow_angle_deg`, `feet_gap_cm`, `lumbar_gap_cm`, `wrist_angle_deg`, `knee_angle_deg`, `desk_above_elbow_cm`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1131","porta":11310}` |
| GET | `/api/demo` | evaluación de la demo determinista |
| POST | `/api/assess` | evalúa `{"stations":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:11310`, sin conexión, sin telemetría, sin CDN y sin nube. Tus medidas nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Esto es orientación general en lenguaje simple — **no es consejo médico** ni **una evaluación ergonómica profesional**. Las bandas de comodidad son reglas prácticas simplificadas, no un diagnóstico. Si el dolor persiste, consulta a un profesional de salud.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
