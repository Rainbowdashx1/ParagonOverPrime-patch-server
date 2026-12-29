# ACK, secuencias y recompensas de tutorial

## Resultado de esta parte

Se cierra el siguiente alcance, sin marcar completa la reconstrucción global:

| Flujo | Respuesta exigida por el cliente | Estado/recompensa |
|---|---|---|
| `tutorial_state_set {stage,is_clear}` | Ninguna; el constructor no genera `pid` ni callback | `is_clear:false` no completa; `true` registra esa fase real |
| `checkpoint_set {group_id,step,pid}` | Un `checkpoint_set_ack` con `ack=pid`, `error_code=0`, grupo y paso | Todo reintento recibe ACK; el checkpoint de onboarding `1:2` no equivale a la fase 2 |
| Selector de fases | `user_options.tutorial_state` en la carga de lobby | Umbrales PC 1/0, 2/1, 3/2 y 4/3 para clear/enable; máximo 4 |
| Recompensa de fase | Sincronización posterior compatible mediante `gold_point` absoluto | Item `10000201`, tipo `201`, cantidad `100`; la nueva `DT_Currency` relaciona `201` con `ECurrencyType::Gold` |
| Onboarding `checkpoint_set(1,2)` | El ACK mínimo basta para continuar; opcionalmente lleva `reward_group_id` e inventario | Grupo `Reward_UserCheckPoint_NewUser_Tutorial1st`, cinco héroes; ledger independiente del clear de fase 1 |

La principal evidencia nueva es `DT_Currency`: la fila `201` es `ECurrencyType::Gold`, `UI.Currency_Renar`. Esto cierra la relación que faltaba entre `DT_Item_Outgame.ItemTypeID=201` y el contador Gold. No aporta un saldo inicial ni una captura del servidor oficial.

Se añadió únicamente `server/src/tutorial_rewards.rs`, std-only y sin dependencias. No se editaron `rooms.rs`, `overprime.rs`, `main.rs`, `lib.rs` ni módulos de movimiento.

## 1. ACK y finalización nativa

### `tutorial_state_set`

`FUN_14145c1c0` (`0x14145c1c0`) serializa `stage:number` e `is_clear:boolean` y termina en `FUN_141a71cf0` (`decompiled/14145c1c0.c:16-46`). No registra callback ni crea un `pid`. Por tanto no existe un ACK que el frontal deba inventar para este mensaje.

Las referencias nuevas confirman las llamadas de clear desde `0x141840174` y `0x1418403fc`, dentro de la continuación `0x14183ff90`, y las demás rutas a esa continuación (`native-references.tsv:30-44`). El servidor debe esperar el `tutorial_state_set(...,true)` real, no deducirlo sólo por haber enviado un ACK de checkpoint.

### `checkpoint_set`

`FUN_1415569e0` (`0x1415569e0`) serializa `group_id` y `step`, registra `FUN_141526bb0` y envía mediante `FUN_141a716b0`, que añade el PID (`decompiled/1415569e0.c:29-53,57-86`).

El desensamblado exacto del callback demuestra:

- `0x141526bbf`: llamada al parser general `0x14155fd20` con el JSON recibido.
- `0x141526bd8`: salto a `0x14183ff90` cuando el contexto de tutorial está activo.

Fuente: `callback-141526bb0.tsv:2-18`.

El ACK mínimo implementado es:

```json
{"Protocol":"checkpoint_set_ack","ack":214120912,"error_code":0,"group_id":1,"step":1}
```

El número es un vector runtime; futuros paquetes deben copiar su propio `request.pid`. El parser nativo lee `reward_group_id`, saldos, `error_code`, `group_id` y `step`; con éxito actualiza el mapa de checkpoints. Las referencias nuevas localizan `checkpoint_set_ack` en `0x141567b3f`, `reward_group_id` en `0x141567bfb`, la llamada al parser de inventario en `0x1415680a0` y la resolución del grupo en `0x141568156` (`native-references.tsv:16-22,33-34`). El detalle de la rama ya estaba en `analysis-scan/decompiled-lobby-full/14155fd20.c:5949-6201`.

`result` y `s_result` no intervienen en ese camino mínimo. `reward_info` es un binding de UI, no un campo necesario del ACK.

### Vector runtime satisfactorio

La captura local existente `captures/front/1798358583036-0-127.0.0.1_62730-packets.jsonl:26-30` contiene:

```text
checkpoint_set(1,1,pid=214120912)
checkpoint_set_ack(ack=214120912,error_code=0,group=1,step=1)
checkpoint_set(1,2,pid=38196968)
checkpoint_set_ack(ack=38196968,error_code=0,group=1,step=2)
tutorial_state_set(stage=1,is_clear=true)
```

El ACK de `1:2` no tenía `reward_group_id` y aun así llegó el clear. Esto demuestra que la recompensa/popup no es requisito para reconocer esa finalización. El lobby posterior contiene `tutorial_state:1` y `user_checkpoint:{"1":2}` (`:38-39`). La tabla normalizada es `runtime-sequence.tsv`.

## 2. Validación de secuencias 1–4

`FUN_1419ee1a0` (`0x1419ee1a0`) compara el estado cargado con `entry+0xc` para completado y con `entry+0x10` para habilitado (`decompiled/1419ee1a0.c:140-178`). Los valores de `DT_TutorialPage` ya extraídos son:

| Fase PC | Clear si `tutorial_state >=` | Habilitada si `tutorial_state >=` |
|---:|---:|---:|
| 1 / fila 101 | 1 | 0 |
| 2 / fila 102 | 2 | 1 |
| 3 / fila 103 | 3 | 2 |
| 4 / fila 104 | 4 | 3 |

Así:

```text
clear1 -> tutorial_state=1; habilita 2
clear2 -> tutorial_state=2; habilita 3
clear3 -> tutorial_state=3; habilita 4
clear4 -> tutorial_state=4; no hay fase 5
replay -> conserva el máximo
```

`checkpoint_set(group=1,step=2)` pertenece al onboarding posterior al primer tutorial. No es el clear de fase 2. Las fases 2–4 no tienen filas `CompleteTutorial` propias en `DT_User_CheckPoint`.

La comparación demostrada es del selector cliente. El servidor original no está en el binario y no se recuperó una regla oficial que rechace clears fuera de orden. El módulo valida que la fase pertenezca a 1–4 y registra exactamente el clear recibido; no crea clears anteriores ni backfill de recompensas cuando observa un clear aislado. Esto evita convertir una secuencia anómala en saldos o fases no recibidos.

## 3. Cierre de la moneda de fase

La cadena de evidencia queda así:

1. Las cuatro filas PC de `DT_TutorialPage` declaran `Reward_Item=10000201` y `RewardValue=100` (`agent-tutorial-noserver/phases/tutorial-page.tsv`).
2. `DT_Item_Outgame` declara para `10000201`: `ItemType=Currency`, `ItemTypeID=201`, `MaxAmount=999999999` e icono Renar (`agent-tutorial-noserver/phases/inspect/DT_Item_Outgame-rows.tsv:10-13`).
3. La nueva extracción `DT_Currency` contiene siete filas y se consumió por completo: `consumed_uexp_offset=1938`, `export_end=1938`, `remaining_bytes=0` (`inspect/DT_Currency-summary.tsv`). Los hashes de índice primario y directorio completo coinciden en ambos artefactos `assets/DT_Currency.*-pak.tsv`.
4. Su fila `201` declara `CurrencyType=ECurrencyType::Gold`, `NameKey=UI.Currency_Renar` y el icono Renar (`inspect/DT_Currency-rows.tsv:10-13`). El resumen de la relación es `currency-201.tsv`.
5. `FUN_1415118d0` lee `gold_point` y pasa el entero al setter `0x1413d99b0` (`decompiled-economy/1415118d0.c:88,152-163`). El setter ejecuta `MOV [RCX+0xb0],EDX` (`setter-gold-1413d99b0.tsv`). `FUN_1414dc2f0` devuelve ese mismo campo `+0xb0` (`decompiled/1414dc2f0.c:11-16`).

Por tanto, para una política local compatible, una fase concede 100 Gold y el cliente debe recibir después el saldo absoluto resultante:

```text
G_new = G_previous + 100
lobby_response.gold_point = G_new
```

`G_previous` debe proceder del estado económico persistido. Enviar `gold_point:100` como si fuera un delta fijaría el saldo a 100. El módulo exige `Option<i32>` con un saldo real y devuelve `AbsoluteGoldRequired` si falta; no tiene saldo por defecto.

También devuelve errores explícitos para overflow de `i32` y para un resultado superior a `999999999`. La segunda es una política local segura basada en `MaxAmount`; la compensación, saturación o conversión de exceso del servidor original sigue indeterminada.

El enum `ETutorialRewardType::{None,Gold,Cash,Product,Complete}` quedó exportado en `strings.tsv:18-29`. La pasada de referencias sólo encontró punteros de metadata para ese enum (`native-references.tsv:53,56-57`), no una ruta adicional de entrega. La conclusión Gold se apoya en `DT_Currency` y en el parser/setter, no en inferir comportamiento desde ese nombre.

## 4. Onboarding `1:2`: presentación e inventario

La fila de checkpoint `group=1,step=2,seq=1` usa `ProcessType=Reward` y `ProcessValue=Reward_UserCheckPoint_NewUser_Tutorial1st`. `DT_Reward` y `DT_Item_Outgame` fijan este orden:

| Seq | Item | Cantidad | `HeroID` |
|---:|---:|---:|---:|
| 1 | 20001020 | 1 | 1020 |
| 2 | 20001023 | 1 | 1023 |
| 3 | 20001012 | 1 | 1012 |
| 4 | 20001002 | 1 | 1002 |
| 5 | 20001003 | 1 | 1003 |

`reward_group_id` hace que el cliente resuelva el grupo para presentación. La llamada a `FUN_141506ac0` procesa el inventario del mismo JSON; el grupo por sí solo no inserta posesiones. `FUN_1414ab840` copia filas de recompensa para UI (`decompiled/1414ab840.c`).

El codec `onboarding_checkpoint_set_ack` exige cinco arrays `[i32;4]`, en ese orden y con esos HeroID. Los otros enteros deben venir del inventario autoritativo del integrador. El parser exige longitud de al menos cuatro, conserva los tres primeros enteros y descarta el cuarto; el módulo no fabrica timestamps ni sobrescribe valores opacos con ceros.

El alta nativa nueva usa ceros en posiciones posteriores, pero la respuesta oficial capturada que decida entre `hero_info` en este ACK o una sincronización posterior no existe. El codec es parser-compatible; no se afirma que reproduzca la elección original del servidor.

La política de héroes ya poseídos, reembolsos y exceso queda indeterminada. El ACK mínimo sigue disponible para permitir la finalización sin inventar una compensación.

## 5. Módulo añadido

Archivo: `server/src/tutorial_rewards.rs`.

- `TUTORIAL_PHASES`, metadatos y `phase_status`: líneas 4–127.
- `checkpoint_set_ack` y `onboarding_checkpoint_set_ack`: líneas 129–160.
- `PhaseGoldGrant` y `TutorialRewardLedger`: líneas 162–298.
- Errores explícitos y `Display`: líneas 300–384.

### Ledger por cuenta

Cada instancia corresponde a una cuenta; la clave `machine_id` pertenece al repositorio que lo integre. Conserva por separado:

```text
completed_stages          clears reales observados
granted_stages            grants económicos confirmados
onboarding_checkpoint_seen
onboarding_granted
```

Operaciones:

1. `observe_tutorial_state(stage,false)` no registra clear.
2. `observe_tutorial_state(stage,true)` registra sólo esa fase y es idempotente.
3. `pending_phase_grants()` calcula `completed_stages - granted_stages`.
4. `phase_gold_grant(stage,current_gold)` exige clear y saldo para un grant pendiente; devuelve `Ok(None)` si ya fue concedido.
5. Después de persistir saldo y ledger, `mark_phase_granted(stage)` impide duplicar el grant en replay.
6. `observe_checkpoint(1,2)` y `mark_onboarding_granted()` forman un ledger independiente, ya que runtime demuestra que `1:2` puede llegar antes del clear.
7. `from_parts` valida recarga: fases conocidas, grants subconjunto de clears y grant de onboarding sólo tras su checkpoint.

El módulo es deliberadamente puro: no abre sockets ni archivos. El orquestador debe clonar el estado, aplicar grant y marca, y guardar **progreso + saldo/inventario + ledger en una misma transición durable** antes de publicar el estado o enviar el ACK completo. Guardar el ledger en un archivo y el saldo en otro sin transacción común no cerraría la atomicidad ante caídas.

Para reintentos de checkpoint siempre se usa el ACK correlacionado. Omitir `reward_group_id` después del primer grant evita repetir el popup como política local; el cliente nativo no deduplica esa presentación.

No se añadió una respuesta para `tutorial_state_set`, un `reward_group_id` de fase, un sentinel de checkpoint para fases 2–4 ni protocolos `match_reward`/correo para estos grants.

## 6. Verificación ejecutada

### Ghidra y assets

Todas las pasadas usaron `OverprimeParallel`, `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly` y el `JAVA_HOME` indicado. Los cambios temporales de funciones fueron descartados al cerrar.

Pasada nativa principal:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
-scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
-postScript DecodeStringsAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/strings.tsv \
  144b82060 144b82078 144d47388 144d473d8 144d47920 144d4e670 144c39ef0 \
  144b7c238 144df42f0 144df4310 144df4330 144df4350 144df4370 144df4390 144b7bab0 \
-postScript ScanAddressReferences \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/native-references.tsv \
  144b82060 144b82078 144d47388 144d473d8 144d47920 144d4e670 144c39ef0 \
  144b7c238 144df4310 144df4390 144b7bab0 14145c1c0 1415569e0 141526bb0 \
  14183ff90 1414ab840 141506ac0 \
-postScript DisassembleExactRange \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/callback-141526bb0.tsv \
  141526bb0 141526be2 \
-postScript DecompilePeFunctionsAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/decompiled \
  14145c1c0 1415569e0 1419ee1a0 1414ab840 1413d99b0 1414dc2f0 \
> C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/ghidra/native.log 2>&1
```

El log completo conserva la ejecución. Las cinco funciones presentes en `.pdata` terminaron `ok`; el setter se verificó después por desensamblado exacto.

Extracción local del pak, offsets `3877712/3877728`:

```bash
mkdir -p C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-assets && \
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
-scriptPath C:/Users/Pablo/overprime-revival/analysis-game-transition/scripts \
-postScript DecryptPakIndex \
  E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/assets/DT_Currency.uasset-pak.tsv \
  C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-assets/monolith-uasset.tsv \
  C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-assets/maps-uasset.tsv \
  3877712 \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/assets/DT_Currency.uasset \
-postScript DecryptPakIndex \
  E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/assets/DT_Currency.uexp-pak.tsv \
  C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-assets/monolith-uexp.tsv \
  C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-assets/maps-uexp.tsv \
  3877728 \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/assets/DT_Currency.uexp \
> C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/ghidra/assets.log 2>&1
```

Volcado de tabla:

```bash
mkdir -p C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/inspect && \
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
-scriptPath C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-noserver/phases \
-postScript DumpDataTable \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/assets/DT_Currency.uasset \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/assets/DT_Currency.uexp \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/inspect/DT_Currency \
> C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/ghidra/currency-table.log 2>&1
```

Pasada de economía:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
-scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
-postScript DisassembleExactRange \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/setter-gold-1413d99b0.tsv \
  1413d99b0 1413d99b6 \
-postScript DecompilePeFunctionsAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/decompiled-economy \
  1415118d0 1414a479c \
> C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-tutorial-rewards/ghidra/economy.log 2>&1
```

Resultados: `decompiled-economy/summary.tsv` tiene dos funciones `ok`; logs en `ghidra/economy.log`, `ghidra/assets.log` y `ghidra/currency-table.log`. `ghidra/references.log` conserva un `LockException` inicial de otro análisis concurrente; se esperó a que terminara y no se alteró ningún lock. `ghidra/native.log` es la pasada exitosa.

### Rust

```bash
rustfmt --edition 2024 C:/Users/Pablo/overprime-revival/server/src/tutorial_rewards.rs
rustc --edition 2024 -D warnings \
  C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-probe/probe.rs \
  -o C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-probe/probe.exe
C:/Users/Pablo/overprime-revival/server/target/tutorial-rewards-probe/probe.exe
```

Resultado: `tutorial_rewards probe: all assertions passed` (`probe-results.txt`). La sonda cubrió los cuatro umbrales, fases desconocidas, ACK exactos runtime, HeroID incorrecto, clear/replay, ausencia de backfill, secuencia 1–4, onboarding antes del clear, restauración y errores de saldo/overflow. Los saldos 250→350 y 0/100/200/300→100/200/300/400 fueron vectores sintéticos de cálculo, no valores escritos en producción.

Comprobaciones del crate y formato:

```bash
cargo test --offline --target-dir target/tutorial-rewards-cargo-check
cargo fmt -- --check
rustfmt --edition 2024 --check C:/Users/Pablo/overprime-revival/server/src/tutorial_rewards.rs
```

Resultado: build y todos los targets/doc-tests correctos, 0 tests permanentes; ambos chequeos de formato correctos. El módulo todavía no está referenciado por `lib.rs`, por eso su verificación específica es la compilación directa con `-D warnings` y la sonda.

Se validaron además las columnas de los TSV nuevos y de las exportaciones principales con Node ya instalado. La primera validación detectó dos filas mal alineadas en `runtime-sequence.tsv`; se corrigieron y la repetición terminó correcta.

Los directorios `server/target/tutorial-rewards-probe`, `server/target/tutorial-rewards-cargo-check` y `server/target/tutorial-rewards-assets` fueron eliminados. No quedan fuentes, ejecutables, PDB ni targets propios de las sondas.

## 7. Artefactos

- `currency-201.tsv`: relación item/tipo/Gold/campo absoluto.
- `protocol-decisions.tsv`: matriz de mensajes y efectos.
- `runtime-sequence.tsv`: secuencia satisfactoria existente.
- `probe-results.txt`: resultado de la sonda retirada.
- `strings.tsv`, `native-references.tsv`, `callback-141526bb0.tsv`, `setter-gold-1413d99b0.tsv`.
- `decompiled/` y `decompiled-economy/`: C exportado y resúmenes.
- `assets/DT_Currency.{uasset,uexp}` y metadatos/hash de extracción.
- `inspect/DT_Currency-*`: nombres, imports, propiedades, filas y resumen de integridad.
- `ghidra/`: logs de reproducción.

## 8. Limitaciones que quedan abiertas

1. No hay respuesta original de recompensa ni saldos inicial/final oficiales. El momento oficial del grant y la elección entre ACK económico o sincronización posterior siguen indeterminados.
2. El cálculo Gold es una ruta local compatible cerrada por assets y parser. Ningún saldo concreto fue escrito en producción.
3. Overflow, saturación, compensación por héroes ya poseídos y conversión de exceso no tienen política oficial demostrada; el módulo devuelve error en los límites de Gold y no inventa reembolsos.
4. El ledger todavía debe integrarse en el formato durable y en una transacción con la economía. Esta entrega no cambia handlers ni respuestas de red por las restricciones del objetivo.
5. No se ejecutaron Paragon ni UI. No se afirma una nueva prueba visual de fases 2–4 ni que el problema global de finalización esté resuelto en producción.
6. El cuarto entero de `hero_info` es exigido por longitud y descartado por el parser; no se determinó un timestamp oficial.
