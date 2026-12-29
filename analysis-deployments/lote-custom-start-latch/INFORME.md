# Despliegue `custom-start-latch`

## Incidente

Con cliente `87f4b44d…`, el usuario añadió nueve bots válidos y la sala mostró ambos equipos completos: V positiva AddBot. Al iniciar, el juego se cerró.

Captura `1798484492587-6-…`: nueve bots/ACK0, cuatro gamestarts con ACK0 y cuatro pushes `UseDediServer:false`. Dos minidumps comparten `PCallStackHash=DAFD0036F867E19E74DC8E51DF0375FBC059899B` y RIP `0x1414e1489`:

```asm
MOV RAX,[RCX]
CALL [RAX+0x160]
```

`RCX` es el PlayerController capturado por la transición; falla antes de ClientTravelInternal/GameMode/spawn/IA. Cada push programa un timer de un segundo sin cancelar el anterior. La repetición permite callbacks tardíos con controlador destruido/reutilizado. El dump no determina si falló el primer timer o uno posterior.

Evidencia conservada en `C:/Users/Pablo/AppData/Local/Overprime/Saved/Crashes/UE4CC-Windows-79CDE6564AAB0051B9B0ACBFDF843204_0000/` y `...290EE9CB4E57C6109F021EB5D3447CF9_0000/`; hashes en `analysis-match-start/agent-custom-start-crash/INFORME.md`.

## Cambio instalado

`rooms.rs` añade `standalone_start_notified` privado por sala. Primer gamestart: ACK0 + push actual. Repeticiones: mismo ACK0, sin push ni segundo timer. Sin nuevos campos JSON ni cambios de bots/estado/timing. Nueva sala reinicia latch; OFF dedicado se conserva.

- Debug anterior/respaldo: `bc4aa069…` (`before-custom-start-latch-debug.exe`).
- Release anterior/respaldo: `ccdf87eb…` (`before-custom-start-latch-release.exe`).
- Debug instalado: `7b3166da5b820ea4c0b901294c8b3817ff1968b05a08446541b4d4b4bb6d2b3c`.
- Release instalado: `073309799a975193d24bf90c9d0dd43ba4f5ac3d5318a03beb70207f4ed0c9c3`.
- Cliente `87f4b44d…`, sin cambios.

`cargo fmt/test/build` debug+release pasaron; 0 tests existentes, 0 fallos.

## Servicios

CDN `bash-f0q012hd`/12432; login `bash-sadaua12`/15808; frontal `bash-zbhh9p4m`/3640 con standalone; UDP `bash-9v4ztvs7`/21612; ping `bash-cx27u0v7`/22280.

## Postdeploy

Contra19001: inventario/lobby/perfil, nueve bots, primer start ACK+un push, segundo/tercero sólo ACK/silencio350ms, sala independiente con primer push, leave/recreate reset y roomlist limpio.

```text
ALL DEPLOYED CUSTOM START LATCH TCP PROBES PASSED
```

Capturas `1798487382728-0-…` y `1798487386364-1-…`. Hashes/estado sin cambios, sin directivas. P no es V de viaje.

## Prueba discriminante

Misma sala completa y **un solo click en Iniciar**, esperando sin repetir. Debe existir una sola notificación. Si carga, continuar draft/spawn/IA. Si aparece el mismo RIP con un único push, investigar el primer timer/vida del PlayerController; el latch no se presenta como prueba de que ese primer callback funciona.

Rollback: restaurar `before-custom-start-latch` debug/release y reiniciar con argumentos previos. No revertir cliente AddBot.
