# Despliegue de diagnóstico `runtime-probe`

## Estado

- Base: cliente `direct-tabs` SHA `585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee`.
- Instalado: SHA `52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-runtime-probe.exe`, SHA `585d9ccb…`.
- Candidato/manifiesto: `server/target/agent-runtime-probe-integration/`.
- Servidor y servicios: sin cambios.

El usuario confirmó previamente que `direct-tabs` abría y permitía entrar al lobby, pero Vista, Aspectos y Gesto seguían con placeholders/coreano. La captura `captures/front/1798411358290-3-127.0.0.1_50834-packets.jsonl` mantuvo `hero_id:0`.

## Propósito

Esta versión no añade una corrección ni modifica la selección. Conserva los stubs anteriores y añade `.oplog` con observación de selección/lifecycle, hooks directos Vista/Aspectos/Gesto, receivers y guards de Aspectos/Gesto. Registra valores crudos para distinguir `no_call`, `early_guard`, `hero_zero`, `later_widget_guard` o `populated`.

## Validación previa

- Ghidra validó nueve hooks, 52 relocaciones internas y 15 llamadas externas sobre el EXE real.
- `.oplog` RWX, PE, certificado, checksum y diff verificados.
- `.oprev`, Vista256, Aspectos/Gesto y triple permanecen intactos.
- Decodificador probado con 13 registros sintéticos.
- Rechazos de base incorrecta/idempotencia/flags y Cargo offline: correctos.

## Prueba manual solicitada

Abrir manualmente el cliente, entrar en Colección y visitar en este orden:

1. Vista.
2. Aspectos.
3. Gesto.
4. Maestría.

Después cerrar el juego y comunicar el resultado visual. El orquestador leerá:

`analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin`

Decodificación:

```bash
python C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/decode_probe_log.py C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin
```

La ausencia de archivo puede significar ausencia de llamadas o fallo de `CreateFileW`; no identifica por sí sola un guard. El informe técnico está en `analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/INFORME.md`.

## Rollback

Cerrar el cliente y restaurar `client-patched/ParagonClient-Win64-Shipping-before-runtime-probe.exe` sobre el shipping de Steam para volver a `585d9ccb…`.
