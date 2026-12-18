# ARA 1747 — Planificador de Carreras de Aventura

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1747 logo">

> Trekking, bici, remo — un equipo, un reloj, sin sorpresas en el corte.

## Qué hace

Planifica una carrera de aventura desde sus tres tramos clásicos: distancias de trekking, bici y remo, tamaño del equipo, tiempo de transición y hora de corte. Estima cada tramo a velocidades de terreno mixto, alarga un poco las transiciones según el equipo y muestra tiempo total, velocidad media, margen hasta el corte, PCs, agua y calorías por persona, además de índice de preparación y recomendación en lenguaje simple. La página dibuja el mapa de ruta por tramos con áreas de transición e incluye lista de equipo.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinista)

```console
$ ./bin/ara1747 demo
leg trek     24.0 km  4:22
leg bike     62.0 km  3:27
leg paddle   18.0 km  2:34
total 104.0 km in 10:49 | avg 9.6 km/h | transitions 26 min | buffer 1:11 before cutoff
team 4 | checkpoints 11 | water 6.0 L/person | est. 4034 kcal/person | readiness 64/100 | recommendation: steady
```

## Cómo ejecutarlo

```console
./bin/ara1747 serve        # http://127.0.0.1:17470
./bin/ara1747 plan exemplo/corrida.json
./bin/ara1747 grafico assets/grafico.svg
make check
```

Solo local: el servidor escucha en `127.0.0.1:17470`. Sin red, sin telemetría, sin dependencias — solo la biblioteca estándar de Rust. La interfaz es trilingüe completa (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1747","porta":17470}` · `GET /api/demo` · `POST /api/plan` con el JSON de ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la cobertura trilingüe de UI/README), regenera el gráfico y lo compara byte a byte, y corre la demo y el comando principal con el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Los datos de la demo son ficticios y deterministas. Las velocidades son referencias fijas de terreno mixto (trekking 5,5, bici 18, remo 7 km/h); el ritmo real depende del terreno, el clima, la navegación y el equipo. Calorías y agua son estimaciones aproximadas por persona, no planes de nutrición.

⚠️ Esto es una ayuda de planificación, no sustituye el recorrido oficial, los cortes, la lista de equipo obligatorio ni el briefing de seguridad de la organización. Revisa las condiciones, lleva el equipo exigido y nunca corras más allá de la capacidad del equipo.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
