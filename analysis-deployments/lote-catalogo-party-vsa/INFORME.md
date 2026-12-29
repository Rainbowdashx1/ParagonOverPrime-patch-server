# Despliegue `lote-catalogo-party-vsa`

**Corte instalado: 2026-12-27 17:12:19 -0300.**

Etiquetas: **Desplegado** para binarios/configuración instalados y servicios reiniciados; **Protocolo** para la sonda posterior; **Fuente** para módulos no integrados; **Visual** únicamente para feedback manual histórico. No hay validación Visual de este lote al momento del informe.

## 1. Objetivo y alcance

Instalar de forma compatible:

- Servidor con catálogo completo, equipamiento/notificaciones y party inicial para la ruta VS_AI.
- Plantilla de inventario cuyos placeholders sean sustituidos por ese mismo servidor.
- Cliente triple con selección común, lifecycle deduplicado y guard de onboarding.
- UDP con equipo humano explícito, semilla/regla de spawn y cero bots autocompletados.
- Validación de protocolo contra el frontal desplegado y handoff para una prueba visual manual.

Este informe documenta un despliegue realizado por coordinación. La tarea de consolidación actual sólo modifica `docs/*.md`, `REVISION_ACTUAL.md` y este `INFORME.md`; no edita producción, manifiestos de Cargo, `AGENTS.md`, código, plantillas ni binarios, y no ejecuta cliente, servicios o Cargo.

## 2. Incidente previo y causa confirmada

### Síntoma Visual histórico

El cliente quedaba en **“Haz click”** y volvía sin permitir seleccionar servidor.

### Causa

El agente84 modificó en vivo `server/responses-auto-join/lobby_inven_info.json` añadiendo placeholders para `hero_info`, `skin_info` y `emotion_info`. El frontal viejo no los sustituía. Como esas plantillas se leen en cada petición, el fallo fue inmediato sin necesidad de otro despliegue.

El log frontal antiguo `bash-kz99303o` mostró, según el registro de coordinación:

```text
invalid response template ... expected object key at byte 140/141
```

Se comprobaron directamente las tres capturas reales:

- `captures/front/1798401583629-1-127.0.0.1_49724-packets.jsonl`.
- `captures/front/1798401730507-2-127.0.0.1_49756-packets.jsonl`.
- `captures/front/1798401777742-3-127.0.0.1_49771-packets.jsonl`.

Las tres contienen `enter_server`, `enter_server_response`, `login_load_ok` y el request `lobby_inven_info`, y terminan ahí, sin respuesta de inventario.

Durante el incidente:

- Steam conservaba SHA-256 `64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641`.
- El CDN respondía la configuración local correcta.
- El parche triple todavía no estaba instalado.

Por tanto, no fue una regresión causada por el triple. El incidente motivó las reglas actuales de `AGENTS.md`: ownership, informe por agente, no edición aislada de artefactos activos y despliegues transaccionales con binario/plantillas compatibles.

## 3. Artefactos, respaldos y hashes

Los siguientes hashes se calcularon directamente con `sha256sum` durante esta consolidación.

### Servidor

| Artefacto | SHA-256 |
|---|---|
| `server/target/debug/overprime-local-server.exe` — activo | `4e54578e7b93e5c5e8f9e5c00d3355431eba7a9e51e31c4703eb9dfb470d874a` |
| `server/target/release/overprime-local-server.exe` | `f81482eea5f1dbebe11317e3c1f97e0ea42e725dceb8b28efe03df675527faac` |
| `server/backups/overprime-local-server-before-4e54578e.exe` | `cbbc7342749c333fbf8280fa713e5e82ee8cc8ef96cc77958e27e0b265354c53` |

El hash del respaldo coincide con el ejecutable viejo citado por la investigación VS_AI anterior, lo que proporciona continuidad de procedencia.

### Cliente

| Artefacto | SHA-256 |
|---|---|
| Original `.exe.original` | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| `client-patched/ParagonClient-Win64-Shipping-before-1082d843.exe` | `64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641` |
| `client-patched/ParagonClient-Win64-Shipping.exe` — actual | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` |
| Steam `.../Binaries/Win64/ParagonClient-Win64-Shipping.exe` — actual | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` |
| `server/target/agent-selection-integration/ParagonClient-Win64-Shipping-selection-lifecycle-onboarding.exe` | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` |

El candidato y los dos destinos instalados son idénticos. El GUID persistente se conserva: `E8DFB0A34B4447428B6D8FF59B4F9147`.

### Manifiesto y configuración

| Archivo | SHA-256 |
|---|---|
| `server/target/agent-selection-integration/candidate-selection-lifecycle-onboarding.json` | `460b3eab9e04acf8f0c5348d35390116db03fd73d9b182e9480ec5e3bbfb174f` |
| `responses-auto-join/lobby_inven_info.json` | `83922040868248d2eb3d799c2b627ffc4f87ca60c818cd25f3d4e4e954ee0f2e` |
| `responses-auto-join/lobby_request.json` | `726c7f9125bcd140c085e8cce5075599a1d0874afa8438b9bd1ca881302b6e0b` |
| `responses-auto-join/lobby_inven_change_equip.json` | `2c636db20e58acc09b60662604dc533359436109b9130197dd5ce674e48fb377` |
| `responses-auto-join/hero_mastery_detail_info.json` | `fd459be67562a4613f474f452f59b93004d457af4911b030ebae72ff16e85f8b` |
| `responses-auto-join/ff_request_list.json` | `eb1a35e38b0fc60cc729af14d20079fe684101d677558d468e6f87a0c531d487` |
| `state/front-19001/round-teams.json` | `ecd208b14bfa1dd4fd8acf909ed058f86f7b40fb053c536f4fb94d8c5c171f0e` |

## 4. Composición del cliente triple

Base selectiva: cliente `64f976…`, tamaño 107000712 bytes. Resultado: `1082d843…`, mismo tamaño.

| Pieza | Hook/stub final |
|---|---|
| Selección común | Hook `0x141934f25`, raw `0x1934525`; stub218 en `0x140575d31`, raw `0x575331`. Restaura el call antiguo `0x141934f4f`. |
| Lifecycle | Hook `0x141980290`, raw `0x197f890`; stub **188** `dedupe_native_state_188` en `0x140557008`, raw `0x556608`. Cueva248, colaCC60 preservada. |
| Onboarding | Hook `0x141527730`; stub81 reubicado a `0x140575e10`, raw `0x575410`. La ubicación antigua `0x575390` es incompatible con selección218. |

El manifiesto registra:

- 487 posiciones cambiadas.
- 14 rangos raw half-open.
- `matches_composition_diff_exactly=true`.
- `outside_composition_differences=0`.
- `all_other_bytes_preserved=true`.
- Lifecycle171 descartado por carecer de dedupe de estado nativo.
- Validación de relativos, retornos, cuevas, no solape y tests negativos CLI.

CLI selectiva documentada:

```text
patch_client --input CURRENT.exe --output PATCHED.exe --update-collection-auto-select --collection-lifecycle-select --skip-onboarding
```

Sólo acepta la base previa exacta y las opciones compatibles. Rechaza reaplicar el triple silenciosamente. El control `from_original_triple` del manifiesto produce `37d3e1d0…`; no reproduce por sí solo el cliente instalado con todas las opciones anteriores y GUID.

Evidencias de investigación/composición:

- `analysis-lobby-data/agent-selection-hook-fix/INFORME.md`.
- `analysis-lobby-data/agent-selection-widget-lifecycle/INFORME.md`.
- `analysis-lobby-data/agent-selection-widget-lifecycle/composition/`.
- `analysis-lobby-data/agent-onboarding-skip/INFORME.md`.

Esos informes contienen candidatos históricos; el manifiesto anterior fija los bytes finales desplegados.

## 5. Validaciones previas al despliegue

Coordinación registró como superados:

```text
cargo fmt --check                         PASS
cargo test --offline                      PASS
build debug aislado                       PASS
build release aislado                     PASS
build debug estándar                      PASS
build release estándar                    PASS
rustfmt/check/test/build patch_client     PASS según manifiesto
```

La validación del cliente incluyó reconstrucción desde original, igualdad de regiones selectivas, relativos/retornos, control selection-only y rechazos CLI. La composición no ejecutó cliente ni servicios durante su validación estática.

Estos comandos pertenecen al registro del lote. La consolidación documental actual no los reejecutó por instrucción expresa.

## 6. Frontal desplegado

### Catálogo y equipamiento

- 41 héroes, 227 skins y 58 gestos.
- 227 = 41 bases + 186 no base; `emblem_info=[]`.
- Timestamp local de transporte `253402300799`, no fecha oficial de cuenta.
- El binario actual sustituye `{hero_info}`, `{skin_info}` y `{emotion_info}` antes de parsear la plantilla.
- `lobby_inven_info`: ACK con catálogo y después `user_equip_not` sin ACK.
- `lobby_inven_change_equip`: valida héroe/skin, admite no base, conserva durable y envía ACK + `user_equip_not`.
- `emotion_change_equip`: valida IDs/relaciones y devuelve `user_equip_not/emotion_equip_info`.

Referencias: `analysis-lobby-data/agent-unlocked-catalog/INFORME.md` y `agent-selection-network-audit/INFORME.md`.

### Party

Después del primer `lobby_response` de una conexión, si no existe party autoritativa en el outcome:

```json
{"Protocol":"oneway","party_info":[],"party_guid":-1,"party_region":"Local"}
```

Se emite exactamente una vez por conexión. Si ya existe `party_info`, se conserva y no se superpone el vacío. El siguiente lobby no duplica el push.

El candidato y guards nativos/UMG están en `analysis-match-start/agent-vs-ai-button/INFORME.md`. Su propósito es habilitar/refrescar el botón VS_AI, pero el lote no tiene confirmación Visual del botón ni del click.

### Tutorial

Se mantienen simultáneamente:

- Overlay de servidor `tutorial_state:4` y `user_checkpoint[1]>=3`, sin mutar el paso sintético durable.
- Guard nativo `--skip-onboarding` del cliente triple, condicionado a estado4 y con replay manual preservado.

Retirar una capa o cambiar esta política requiere primero la prueba Visual de acceso con GUID nuevo y replay.

## 7. UDP desplegado

`state/front-19001/round-teams.json` contiene:

```json
{
  "version": 1,
  "teams": [
    {"machine_id": "E8DFB0A34B4447428B6D8FF59B4F9147", "team": 1}
  ]
}
```

Argumentos añadidos al comando UDP anterior:

```text
--round-teams-file ./state/front-19001/round-teams.json --spawn-random-seed 0 --spawn-random-skip 0 --spawn-selection-rule 0
```

Log de arranque registrado:

```text
UDP round teams configured=1 zero_bots=true
```

Esto configura un humano/equipo1, seed0, skip0, TeamFiltered0 y cero bots. No prueba que se haya producido un spawn ni una partida.

## 8. Validación postdeploy: Protocolo, no Visual

Una sonda TCP cifrada se conectó directamente al frontal activo `127.0.0.1:19001`, usando un GUID sintético indicado como `A...A1`.

Flujo superado:

1. `enter_server`.
2. Inventario ACK 41/227/58 → `user_equip_not` sin ACK.
3. Lobby `tutorial_state:4`, mapa `LV_Agolith_P`, match3 → party vacío único.
4. Segundo lobby → sin party duplicado.

Resultado exacto:

```text
PASS deployed frontal: inventory ACK 41/227/58 -> user_equip_not; lobby tutorial4/map3 -> one empty party_info; no duplicate
```

La fuente de la sonda, EXE y PDB fueron eliminados. No quedó un proceso temporal de esta prueba.

La sonda demuestra compatibilidad del binario/plantilla desplegados, framing/cifrado, conteos y secuencia lógica. No demuestra login gráfico, renderizado de colección, selección manual, botón VS_AI, `mm_request` real, travel ni gameplay.

## 9. Servicios activos registrados

| Servicio | Tarea | PID | Endpoint |
|---|---|---:|---|
| CDN | `bash-x9wojl90` | 11788 | `127.0.0.1:18080` |
| Login | `bash-ns6p1hje` | 20252 | `127.0.0.1:19000` |
| Frontal | `bash-5ddslpks` | 6900 | `127.0.0.1:19001` |
| UDP | `bash-7yoyomco` | 18424 | `127.0.0.1:7777` |
| Ping | `bash-8ay6i21b` | 20208 | `127.0.0.1:27760` |

Los comandos son los del corte local anterior salvo los cuatro argumentos UDP añadidos y documentados arriba. Esta tarea de documentación no consultó, detuvo ni reinició esos procesos; conserva el registro suministrado por coordinación.

## 10. Fuente no integrada y alcances en curso

### Perfil — Fuente

`server/src/profile_responses.rs` de agente90 no está registrado en `lib.rs` ni conectado al dispatcher. Sus respuestas vacías son válidas condicionalmente para una cuenta local conocida sin estadísticas/historial. No debe responderse así a objetivos desconocidos ni se inventan victorias, XP, rangos o partidas.

Informe: `analysis-lobby-data/agent-profile-responses/INFORME.md`.

### Skins derivadas — Fuente

`server/src/hero_skin_runtime.rs` de agente89 resuelve las 186 clases derivadas y sus planes estáticos, pero no está registrado ni conectado a `game.rs`. El catálogo y equipamiento de lobby desplegados no demuestran esas skins en una partida.

Informe: `analysis-lobby-data/agent-derived-skin-runtime/INFORME.md`.

### Inventario — Compilado/desplegado, sin runtime instalado

`game_inventory_runtime` está en `lib.rs` y `game.rs`. La ruta puede procesar RPC si se instala un handler y existe InventoryManager exportado. En la sesión actual `inventory_rpc_handler` comienza en `None`; no se instala `InventoryRuntime` por faltar balance, allocator de instancias y contexto.

No se afirman compras, venta, combine, swap ni undo funcionales. Informe base: `analysis-gameplay-rpc/agent-game-inventory/INFORME.md`.

### Bots — En curso

El trabajo de bots explícitos agente88 seguía en curso al documentar. El servicio activo mantiene cero bots y no se conoce la composición oficial VS_AI.

## 11. Rollback

Debe ejecutarlo el orquestador como otra transacción, con servicios detenidos y verificación posterior. Este informe no lo ejecutó.

### Rollback selectivo de cliente

Respaldo:

```text
client-patched/ParagonClient-Win64-Shipping-before-1082d843.exe
SHA-256 64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641
```

Restaurar coordinadamente los destinos que se quieran revertir y comprobar el hash. Esto elimina selección218/lifecycle188/onboarding81 y devuelve el comportamiento del cliente anterior. No es equivalente a `restore-original.cmd`, que restauraría `6b1abb…` y eliminaría todos los parches.

### Rollback de servidor

Respaldo:

```text
server/backups/overprime-local-server-before-4e54578e.exe
SHA-256 cbbc7342749c333fbf8280fa713e5e82ee8cc8ef96cc77958e27e0b265354c53
```

Debe restaurarse junto con plantillas compatibles y los argumentos de esa generación. **Restaurar sólo este binario conservando la plantilla actual con placeholders reproduciría el incidente “Haz click”.**

### Respaldo de plantilla completado posteriormente

En el momento del despliegue no se localizaba una copia versionada de la plantilla anterior. Después se conservó fuera de las rutas activas `server/backups/pre-catalogo-party-vsa/responses-auto-join/lobby_inven_info.json`, SHA-256 `9af1633f4057ab6e7e007f368e67f7ddcd144fd30297f6dffeb19a2c621188fb`.

El par compatible quedó documentado en `server/backups/pre-catalogo-party-vsa/MANIFEST.md`: servidor `cbbc7342…`, plantilla anterior y cliente opcional `64f976…`. La forma de plantilla coincide con la que produjo el inventario válido histórico; no se ejecutó un rollback ni se modificó el frontal activo.

## 12. Límites y siguiente handoff

- No hay Visual posterior al lote. Login/lobby/Maestría anteriores y Vista/Aspectos/Gesto/VS_AI fallidos son historia, no resultados del nuevo cliente.
- No hay request VS_AI real posterior, matchmaking iniciado por usuario, travel, draft, spawn o partida validados visualmente.
- Cero bots activos; agente88 en curso.
- Skins derivadas no integradas en Pawn runtime.
- Perfil no integrado; inventario sin handler; compras no funcionales.
- Movimiento/combate/física completa y trazas Agolith conservan sus bloqueos.
- No hay partida compartida local/LAN/Internet validada visualmente.

Prueba siguiente, a realizar por el usuario:

1. Abrir manualmente el cliente `1082d843…`; el orquestador no lo lanza.
2. Verificar selección de servidor, login y lobby; reportar si reaparece “Haz click”.
3. Revisar Vista, Aspectos, Gesto y Maestría por separado.
4. Cambiar héroe/skin/gesto manualmente, cambiar pestañas y reconectar para probar persistencia.
5. Observar el botón VS_AI y, si está habilitado, pulsarlo; reportar si alcanza request, aceptación, travel/loading, draft, spawn o partida.
6. Conservar hora, capturas de pantalla y JSONL para actualizar la matriz a Visual positivo o negativo.

## 13. Archivos y limpieza de esta consolidación

Documentación creada/actualizada por esta tarea:

- `docs/PROJECT_STATE.md`.
- `docs/ARCHITECTURE.md`.
- `docs/VALIDATION_MATRIX.md`.
- `docs/FEEDBACK_LOG.md`.
- `docs/AGENT_HANDOFF.md`.
- `REVISION_ACTUAL.md`.
- `analysis-deployments/lote-catalogo-party-vsa/INFORME.md`.

No se crearon sondas, procesos, capturas, targets ni archivos temporales. Los temporales de la sonda postdeploy ya habían sido eliminados por el ejecutor del lote. No hay procesos que detener ni artefactos adicionales que limpiar.
