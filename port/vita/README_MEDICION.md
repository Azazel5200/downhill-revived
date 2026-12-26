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

El informe también recoge, cuando están presentes, los contadores vita blocks por imagen: bloques enviados completos, palabras de geometría, bloques reconstruidos, cambios, claves erróneas, palabras revisadas sin acierto y palabras que no se revisaron. Esto permite medir la reutilización sin confundir una mejora de FPS con una pérdida de fidelidad.

El modo seguro del port deja DHD_VITA_BLOCKS=0 por defecto. Los modos experimentales 1 y 2 solo se comparan después de validar que el estado de VU1 y los paquetes GS siguen siendo idénticos.
