# Medición de rendimiento en PS Vita

Después de ejecutar una prueba con el juego, copia el `dhd.log` sin modificarlo y ejecuta:

    python port/vita/perf_report.py dhd.log

Para comparar una versión optimizada contra una captura base:

    python port/vita/perf_report.py optimizado.log --compare base.log

El resultado usa siempre **medido menos base**:

- FPS positivo: mejora.
- Milisegundos positivos: empeora.
- Memoria positiva: consume más memoria.

También existe salida para automatización:

    python port/vita/perf_report.py optimizado.log --compare base.log --json

No se necesita copiar la ISO ni ningún archivo del juego al repositorio. El analizador solo lee las líneas de telemetría que el propio port escribe en `dhd.log`.
