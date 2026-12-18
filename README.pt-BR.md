# ARA 1747 — Planejador de Corrida de Aventura

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1747 logo">

> Trekking, bike, remo — uma equipe, um relógio, sem surpresa no corte.

## O que faz

Planeja uma corrida de aventura a partir dos três trechos clássicos: distâncias de trekking, bike e remo, tamanho da equipe, tempo de transição e horário de corte. Estima cada trecho em velocidades de terreno misto, aumenta um pouco as transições conforme a equipe e mostra tempo total, velocidade média, margem até o corte, PCs, água e calorias por pessoa, além de índice de prontidão e recomendação em linguagem simples. A página desenha o mapa da rota em trechos com áreas de transição e traz checklist de equipamentos da equipe.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

```console
$ ./bin/ara1747 demo
leg trek     24.0 km  4:22
leg bike     62.0 km  3:27
leg paddle   18.0 km  2:34
total 104.0 km in 10:49 | avg 9.6 km/h | transitions 26 min | buffer 1:11 before cutoff
team 4 | checkpoints 11 | water 6.0 L/person | est. 4034 kcal/person | readiness 64/100 | recommendation: steady
```

## Como rodar

```console
./bin/ara1747 serve        # http://127.0.0.1:17470
./bin/ara1747 plan exemplo/corrida.json
./bin/ara1747 grafico assets/grafico.svg
make check
```

Só local: o servidor escuta em `127.0.0.1:17470`. Sem rede, sem telemetria, sem dependências — só a biblioteca padrão do Rust. A interface é trilíngue completa (seletor EN/PT/ES, preferência salva no navegador, inglês padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1747","porta":17470}` · `GET /api/demo` · `POST /api/plan` com o JSON de exemplo.

## Testes

`make check` roda a suíte de testes (incluindo cobertura trilíngue de UI/READMEs), regenera o gráfico e compara byte a byte, e executa a demo e o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

Os dados da demo são fictícios e determinísticos. As velocidades são referências fixas de terreno misto (trekking 5,5, bike 18, remo 7 km/h); o ritmo real depende de terreno, clima, navegação e equipe. Calorias e água são estimativas grosseiras por pessoa, não planos de nutrição.

⚠️ Isto é um apoio de planejamento, não substitui percurso oficial, cortes, lista de equipamentos obrigatórios nem briefing de segurança da organização. Confira as condições, leve o equipamento exigido e nunca corra além da capacidade da equipe.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
