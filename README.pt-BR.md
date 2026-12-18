# ARA 2095 — Laboratório de Materiais Autorreparáveis

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo">

**Veja uma fissura se fechar sozinha — e meça o quanto ela realmente cicatrizou.**

## O que faz

Um caderno de laboratório local para concreto, polímeros, revestimentos e asfalto autorreparáveis. Para cada espécime, modela a eficiência de cicatrização a partir da taxa base do material, largura da fissura, dose do agente cicatrizante, ótimo de umidade/temperatura e fadiga por ciclos; informa largura cicatrizada e restante, recuperação de permeabilidade, nota e recomendações concretas. A demo compara quatro espécimes fixos.

## Demo determinística (dados fictícios fixos, data de referência 2026-12-18)

```sh
./bin/ara2095 demo
./bin/ara2095 evaluate exemplo/especimes.json
./bin/ara2095 grafico assets/grafico.svg   # TypeScript: ./bin/ara2095 grafico > assets/grafico.svg
./bin/ara2095 --version
```

Exemplo input (`exemplo/especimes.json` is a JSON array; a single object also works on the API):

```json
{"material":"concrete","crackMm":0.3,"dosePct":3,"humidityPct":78,"tempC":22,"cycles":1}
```

## Print

![print](assets/print.png)

## Gráfico (gerado pelo próprio código)

![grafico](assets/grafico.svg)

## Como rodar

```sh
make check     # tests + deterministic chart diff + demo + example
make serve     # http://127.0.0.1:20950
```

Interface: dark premium dashboard, **crack healing veins**, accent `#34d399`. Full UI in English / Português / Español with a visible selector, saved preference (localStorage), English by default.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2095","porta":20950}`
- `GET /api/demo` → deterministic demo JSON
- `POST /api/evaluate` → JSON body like the example above; returns the computed result with score, grade and recommendation codes.

## Testes

```sh
make test
```

Tests cover the core math, edge cases, the HTTP API, and the three languages (same i18n keys in EN/PT/ES, selector + localStorage, the three READMEs linked).

## Privacidade

Local primeiro: escuta só em `127.0.0.1:20950`, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão, zero dependências. Suas entradas nunca saem desta máquina.

## Limites honestos

Limite honesto: é um modelo educacional de triagem com coeficientes fixos, não uma certificação de materiais. A cicatrização real depende de química, cura e histórico de cargas — valide com ensaios de laboratório e normas aplicáveis antes de qualquer decisão estrutural.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
