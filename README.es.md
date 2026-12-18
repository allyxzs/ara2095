# ARA 2095 — Laboratorio de Materiales Autorreparables

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo">

**Mira cómo una grieta se cierra sola — y mide cuánto sanó de verdad.**

## Qué hace

Un cuaderno de laboratorio local para hormigón, polímeros, revestimientos y asfalto autorreparables. Para cada espécimen modela la eficiencia de curación desde la tasa base del material, ancho de grieta, dosis del agente curativo, óptimo de humedad/temperatura y fatiga por ciclos; informa ancho curado y restante, recuperación de permeabilidad, nota y recomendaciones concretas. La demo compara cuatro especímenes fijos.

## Demo determinista (datos ficticios fijos, fecha de referencia 2026-12-18)

```sh
./bin/ara2095 demo
./bin/ara2095 evaluate exemplo/especimes.json
./bin/ara2095 grafico assets/grafico.svg   # TypeScript: ./bin/ara2095 grafico > assets/grafico.svg
./bin/ara2095 --version
```

Ejemplo input (`exemplo/especimes.json` is a JSON array; a single object also works on the API):

```json
{"material":"concrete","crackMm":0.3,"dosePct":3,"humidityPct":78,"tempC":22,"cycles":1}
```

## Captura

![print](assets/print.png)

## Gráfico (generado por el propio código)

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
make check     # tests + deterministic chart diff + demo + example
make serve     # http://127.0.0.1:20950
```

Interface: dark premium dashboard, **crack healing veins**, accent `#34d399`. Full UI in English / Português / Español with a visible selector, saved preference (localStorage), English by default.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2095","porta":20950}`
- `GET /api/demo` → deterministic demo JSON
- `POST /api/evaluate` → JSON body like the example above; returns the computed result with score, grade and recommendation codes.

## Pruebas

```sh
make test
```

Tests cover the core math, edge cases, the HTTP API, and the three languages (same i18n keys in EN/PT/ES, selector + localStorage, the three READMEs linked).

## Privacidad

Local primero: escucha solo en `127.0.0.1:20950`, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias. Tus entradas nunca salen de esta máquina.

## Límites honestos

Límite honesto: es un modelo educativo de cribado con coeficientes fijos, no una certificación de materiales. La curación real depende de la química, el curado y el historial de cargas — valida con ensayos de laboratorio y normas aplicables antes de cualquier decisión estructural.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
