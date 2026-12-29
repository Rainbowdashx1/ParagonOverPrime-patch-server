# Despliegue `population-probe`

- Base: `52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4`.
- Instalado: `cdfc9acd05cc326d07a716fc36723d39272228882d19870622af92d380a533dc`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-population-probe.exe`, SHA `52adeea1…`.
- Candidato/manifiesto: `server/target/agent-population-probe-integration/`.
- Servidor/servicios: sin cambios.

## Evidencia previa

La sonda anterior registró 22 eventos: hooks de selección/lifecycle y guards directos ejecutándose, `settings+0x50=0`, delegates presentes, pending/selected/widget en cero y `FUN_14194ef00(list)=0`. Aspectos/Gesto llegaron a sus guards con pending y HeroID de widget cero. El problema quedó acotado a población/validez de slots.

## Esta sonda

Añade `.oplist` y conserva `.oplog`, `.oprev`, stubs y 13 eventos anteriores. En `lifecycle_pre` registra:

- counts de catálogo, overview, filas de héroe, estados y aliases;
- filtro de roles;
- candidatos y primer fallo/fail_mask por héroe;
- disabled/banned/unit/gate+0x30;
- child_count, child0, clase y HeroID del primer hijo;
- list+0x288 y clase esperada.

No añade selección ni mutaciones de juego. Ghidra validó 62 relocaciones y 18 referencias externas; PE/checksum/certificado/diff y Cargo pasaron. Es diagnóstico, no corrección visual.

## Prueba

La traza anterior se conservó como `probe-v2-52adeea1.bin`. Abrir manualmente Colección → Vista → Aspectos → Gesto → Maestría y cerrar. El nuevo archivo será:

`analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin`

Decodificador Rust:

`analysis-lobby-data/agent-selection-runtime-probe/population/decode_population_probe.rs`

La matriz de interpretación está en `analysis-lobby-data/agent-selection-runtime-probe/population/INFORME.md`.

## Rollback

Cerrar el cliente y restaurar `client-patched/ParagonClient-Win64-Shipping-before-population-probe.exe` sobre el shipping de Steam.

## Incidente posterior y rollback

El usuario reportó dos cierres abruptos al entrar en Héroes con `cdfc9acd…`. Se restauró `52adeea1…` en Steam y `client-patched`; el hash instalado fue verificado después de copiar.

La traza previa al crash se conservó en `analysis-lobby-data/agent-selection-runtime-probe/population/probe-crash-cdfc9acd.bin`. La auditoría corrigió el formato del decoder (`0x20` es `catalog_index` en tipo21) y detectó que la sonda omitía la validación de UObject que el constructor nativo realiza antes de HeroFName. El registro no basta para confirmar la instrucción del crash ni para atribuirlo al filtro disabled.

`cdfc9acd…` queda retirado y no debe reinstalarse como reparado. Detalle: `analysis-lobby-data/agent-selection-runtime-probe/population/crash-analysis/INFORME.md`.
