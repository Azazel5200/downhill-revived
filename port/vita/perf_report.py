#!/usr/bin/env python3
"""Summarise the PS Vita timing lines written by dhd.log.

Usage:
    python port/vita/perf_report.py ux0:data/downhill/dhd.log
    python port/vita/perf_report.py dhd.log --json

The report is deliberately based only on lines emitted by the game; it does not
need the ISO and never changes the log.
"""
from __future__ import annotations

import argparse
import json
import re
import statistics
from pathlib import Path

TIME = re.compile(
    r"vita time: (?P<fps>[0-9.]+) fps, ms a picture: whole (?P<whole>[0-9.]+), "
    r"game (?P<game>[0-9.]+), vu (?P<vu>[0-9.]+), gs (?P<gs>[0-9.]+), "
    r"gl draw (?P<gl>[0-9.]+) \(gather (?P<gather>[0-9.]+), vertices (?P<vertices>[0-9.]+), GL (?P<gl_cpu>[0-9.]+)\), "
    r"present (?P<present>[0-9.]+), swap (?P<swap>[0-9.]+); draws (?P<draws>[0-9]+); "
    r"MiB in use: heap (?P<heap>[0-9]+), GL (?P<gl_used>[0-9]+) of (?P<gl_total>[0-9]+); "
    r"MHz (?P<arm>[0-9]+) (?P<bus>[0-9]+) (?P<gpu>[0-9]+) (?P<xbar>[0-9]+)"
)
CPU = re.compile(
    r"vita cpu: ms a picture: game (?P<game>[0-9.]+) \(c(?P<game_core>-?[0-9]+)\), "
    r"vu (?P<vu>[0-9.]+) \(c(?P<vu_core>-?[0-9]+)\), "
    r"gs (?P<gs>[0-9.]+) \(c(?P<gs_core>-?[0-9]+)\), "
    r"native (?P<native>[0-9.]+) \(c(?P<native_core>-?[0-9]+)\), "
    r"sound (?P<sound>[0-9.]+) \(c(?P<sound_core>-?[0-9]+)\)"
)


def read_samples(path: Path) -> tuple[list[dict[str, float]], list[dict[str, float]]]:
    times: list[dict[str, float]] = []
    cpus: list[dict[str, float]] = []
    pending_cpu: dict[str, float] | None = None
    for line in path.read_text(errors="replace").splitlines():
        match = TIME.search(line)
        if match:
            row = {key: float(value) for key, value in match.groupdict().items()}
            row["draws"] = int(row["draws"])
            times.append(row)
            pending_cpu = None
            continue
        match = CPU.search(line)
        if match and times:
            row = {key: float(value) for key, value in match.groupdict().items()}
            cpus.append(row)
            pending_cpu = row
    return times, cpus


def summary(times: list[dict[str, float]], cpus: list[dict[str, float]]) -> dict[str, object]:
    if not times:
        raise ValueError("no se encontraron líneas 'vita time' en el log")
    fps = [row["fps"] for row in times]
    stages = {key: [row[key] for row in times] for key in ("game", "vu", "gs", "gl", "present", "swap")}
    stage_avg = {key: statistics.fmean(values) for key, values in stages.items()}
    gl_memory = [row["gl_used"] for row in times]
    gl_total = max(row["gl_total"] for row in times)
    result: dict[str, object] = {
        "muestras": len(times),
        "fps": {"min": min(fps), "mediana": statistics.median(fps), "max": max(fps), "promedio": statistics.fmean(fps)},
        "ms_por_etapa_promedio": stage_avg,
        "cuello_de_botella": max(stage_avg, key=stage_avg.get),
        "por_debajo_de_30": sum(value < 30 for value in fps),
        "por_debajo_de_60": sum(value < 60 for value in fps),
        "memoria_gl_mib": {"max_usada": max(gl_memory), "total_max": gl_total},
        "cpu_muestras": len(cpus),
    }
    if cpus:
        result["cpu_ms_promedio"] = {
            key: statistics.fmean(row[key] for row in cpus)
            for key in ("game", "vu", "gs", "native", "sound")
        }
    return result


def print_report(result: dict[str, object]) -> None:
    fps = result["fps"]
    print(f"Muestras: {result['muestras']}")
    print(f"FPS: {fps['min']:.1f} mínimo | {fps['mediana']:.1f} mediana | {fps['promedio']:.1f} promedio | {fps['max']:.1f} máximo")
    print(f"Cuello de botella promedio: {result['cuello_de_botella']}")
    print(f"Por debajo de 30 FPS: {result['por_debajo_de_30']} | por debajo de 60 FPS: {result['por_debajo_de_60']}")
    memory = result["memoria_gl_mib"]
    print(f"Memoria GL máxima: {memory['max_usada']} MiB de {memory['total_max']} MiB")
    if result.get("cpu_ms_promedio"):
        print("CPU por hilo (ms/picture):")
        for name, value in result["cpu_ms_promedio"].items():
            print(f"  {name}: {value:.1f}")
    print("Siguiente acción: optimizar primero el cuello de botella medido y repetir la misma prueba.")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("log", type=Path)
    parser.add_argument("--json", action="store_true", dest="as_json")
    args = parser.parse_args()
    result = summary(*read_samples(args.log))
    if args.as_json:
        print(json.dumps(result, indent=2, ensure_ascii=False))
    else:
        print_report(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
