# Custom draft access: grid, activación de bots y selección humana

**Fuente + artefacto de prueba aislado. Sin despliegue ni validación visual.** Se añadió el modo selectivo `--unlock-custom-draft-heroes` sobre la base exacta `87f4b44d…`. El candidato conserva AddBot availability/defaults/cave y los bytes Karma existentes. No se modificaron Steam/`client-patched`, rooms/Overprime, plantillas, estado, documentación compartida ni servicios; no se ejecutó UI y no hubo reinicios.

## Resultado

1. Nuevo modo en `server/src/bin/patch_client.rs` con base SHA-256 `87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3`, ventanas exactas, validación PE y diff restringido.
2. Grid: seis NOP en `VA 0x14189ccdb`, raw `0x189c2db`, omitiendo únicamente el descarte directo `IsHeroDisabled` antes del append de `UpdateHeroList`.
3. Bots: `75 0b -> eb 0b` en `VA 0x1416168ff`, raw `0x1615eff`. El `JMP` conserva el mismo destino `0x14161690c`; el wrapper deja de sustituir por cero el HeroFName recibido cuando `IsHeroActivated` devuelve false. La función global `IsHeroActivated` y `SetSelectedHero` permanecen intactas.
4. Selección humana: se cerró la cadena `HexagonButtons -> OnHeroSelectedFromHexList -> SelectHero -> SetSelectedHero`. No hay otra puerta Product en esa ruta normal, por lo que no se añadió un tercer parche. La preselección y el lock siguen dependiendo de HeroFName no cero y de los guards nativos.
5. Candidato: `server/target/agent-custom-draft-access/ParagonClient-Win64-Shipping-custom-draft-access.exe`, SHA-256 **`980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf`**, mismo tamaño que la base y exactamente siete posiciones efectivas modificadas.
6. Manifiesto: `server/target/agent-custom-draft-access/manifest.txt`. Determinismo, idempotencia, base incorrecta, flags, diff, PE, regiones protegidas, modelos y desensamblado del candidato pasaron. Cargo fmt/test/build offline pasaron.
7. El lote está preparado para probar grid, selección humana y bots. La aparición de Aspecto/Karma, el refresco de JoinBattle, spawn e IA requieren validaciones separadas.

## 1. Alcance y archivos

Fuente modificada:

- `server/src/bin/patch_client.rs`: hash inicial `967f39018f8dbb250916b3a0f668f967962e8c2a624d0ab51af06f6fbb7746f1`; hash final `da69ee998edba44d214cfaaf4726b8835ad3f12a08a487c6c29db75f5aaa0e21`.

Artefactos conservados:

- `server/target/agent-custom-draft-access/ParagonClient-Win64-Shipping-custom-draft-access.exe`;
- `server/target/agent-custom-draft-access/manifest.txt`;
- `analysis-match-start/agent-custom-draft-access/INFORME.md`.

Puntos principales del código:

- constantes/base: `server/src/bin/patch_client.rs:315`;
- configuración/dispatch/CLI: `:382`, `:405`, `:671`, `:731`;
- validación de flags: `:2474`;
- construcción de ventanas: `:2505`;
- precondiciones: `:2530`;
- generación/verificación/escritura: `:2585`.

## 2. Grid `UpdateHeroList`

Se exige la ventana completa de 64 bytes en `VA 0x14189ccc4`, raw `0x189c2c4`:

```text
48 8b cb e8 64 fa c3 ff 48 8b c8 48 8b 54 24 40
e8 87 11 c5 ff 84 c0 0f 85 96 00 00 00 49 63 de
44 8d 73 01 44 89 74 24 78 45 3b f4 7e 20 8b d3
48 8d 4c 24 70 e8 f2 66 f7 fe 44 8b 64 24 7c 44
```

Cambio:

```text
VA  0x14189ccdb
RVA 0x189ccdb
Raw 0x189c2db
0f 85 96 00 00 00 -> 90 90 90 90 90 90
JNZ original -> 0x14189cd77
```

Desensamblado del candidato importado en Ghidra:

```asm
0x14189ccd4  CALL 0x1414ede60   ; IsHeroDisabled, conservado
0x14189ccd9  TEST AL,AL
0x14189ccdb  NOP
0x14189ccdc  NOP
0x14189ccdd  NOP
0x14189ccde  NOP
0x14189ccdf  NOP
0x14189cce0  NOP
0x14189cce1  MOVSXD RBX,R14D    ; continúa append nativo
```

La sonda independiente comprobó que la ventana original virgen y la base `87f4` son idénticas. El modelo con tokens abstractos `FName=0/no-cero` demuestra que el cambio permite publicar un FName no cero con disabled verdadero o falso, manteniendo el rechazo de FName cero. No introduce IDs ni modifica bans, equipo, duplicados, estados de iconos o inventario.

## 3. Wrapper Custom de bots

Ventana original/base, 16 bytes en `VA 0x1416168f8`, raw `0x1615ef8`:

```text
e8 93 74 ed ff 84 c0 75 0b 48 89 5d c8 48 8b c3
```

Ventana candidata:

```text
e8 93 74 ed ff 84 c0 eb 0b 48 89 5d c8 48 8b c3
```

Mapeo y destino:

```text
VA  0x1416168ff
RVA 0x16168ff
Raw 0x1615eff
75 0b -> eb 0b
JNZ/JMP destino 0x14161690c
destino bytes 48 8d 45 d8
```

Desensamblado del candidato:

```asm
0x1416168f8  CALL 0x1414edd90  ; IsHeroActivated, conservado
0x1416168fd  TEST AL,AL
0x1416168ff  JMP 0x14161690c
0x141616901  MOV [RBP-0x38],RBX ; queda fuera del camino
0x141616905  MOV RAX,RBX
0x141616908  MOV [RBP-0x38],RBX ; escritura cero omitida
0x14161690c  LEA RAX,[RBP-0x28]
```

También se comprobó `0x1416169cd CALL 0x1416162f0`, por lo que AIController, PlayerState, equipo y carril siguen en el creador nativo. El cambio no toca el cuerpo global `0x1414edd90`, el setter `0x1417aa070`, el receptor `0x1417aa360` ni los datos de roster.

El modelo exhaustivo sobre las combinaciones booleanas activated true/false y FName cero/no-cero verificó:

- wrapper original: activated false sustituye no-cero por cero;
- wrapper candidato: conserva el valor recibido en ambos casos;
- entrada cero permanece cero;
- `SetSelectedHero` sigue rechazando cero;
- no se fabrica un HeroFName ni se añade una llamada de lock.

## 4. Selección humana cerrada antes de generar

### 4.1 Click del hexágono

`DraftHexIcon_C` deriva de `OPHeroHexagonButton`. El componente de lista recorre `HexagonButtons` en `0x1418833f0`, asigna el backlink `icon+0x2c8` y conecta el delegate `icon+0x298` con `OnHeroSelectedFromHexList`. No hay una consulta Product en ese binding.

Cadena nativa:

```text
0x141afff50  thunk OnHeroSelectedFromHexList
0x141afffc0  CALL 0x14188c510
0x14188c510  cuerpo con funclets hasta 0x14188c700
```

El cuerpo valida el PlayerController y selecciona por modo:

- `Picking50`: `SelectHero(PC,HeroFName,false)` en `0x14188c6c4`;
- `Drafting60`: conserva la comprobación de turno/pending antes de `SelectHero(...,false)` en `0x14188c699`;
- `Pickbaning40`: usa `0x141766d70`.

No llama a `IsHeroActivated`, `IsHeroDisabled` ni `HasHero` en esta ruta.

### 4.2 Todo listo / lock

El helper `0x141873fe0` obtiene el PC y exige que el HeroFName preseleccionado en `component+0x360` sea no cero. Entonces llama:

```c
SelectHero(PC, preselected_fname, true);  // 0x141ae14d0
FUN_14188da00(component, preselected_fname);
```

El parche no invoca este helper ni cambia su condición. Conserva la imposibilidad de lockear FName cero.

### 4.3 Handler y SetSelectedHero

`SelectHero157 -> 0x141771fe0 -> 0x1417aa070` conserva:

- GameState/RoundHandler y PlayerState válidos;
- no espectador y lock previo ausente;
- HeroID no nulo;
- `ServerBannedHeroList` y duplicados por equipo/modo.

El handler no comprueba posesión, activación o catálogo Product. `0x1417aa070` mantiene su guard `param_2 != 0`; el receptor `0x1417aa360` escribe HeroID/lock y calcula skin por la ruta nativa.

`HasHero` conserva `EB 0F` en raw `0x14ebda4` y la búsqueda de inventario/rotación. El modelo verificó que activación/disabled no convierte IDs ausentes en poseídos.

### 4.4 Otra llamada a activación encontrada

El barrido localizó `0x1418948cd CALL IsHeroActivated` en `0x1418947b0`. Esa función recorre `InventoryClientData+0x40`, construye una lista de activados y la entrega mediante `0x141af18e0`. Su llamador `0x14189004f` está en el dispatcher de RoundStatus, no en `HexagonButtons -> OnHeroSelectedFromHexList`.

Por tanto no se añadió un cambio en `0x1418948d4`: no hay evidencia de que sea una puerta del click normal. Esta delimitación evita convertir una lista auxiliar/recomendación en un desbloqueo global innecesario.

**Conclusión humana:** la ruta estática normal no contiene otra puerta Product que deba parchearse. La selección y “Todo listo” siguen pendientes de V; el lote no fuerza ninguna de las dos acciones.

## 5. Precondiciones y diff permitido

El modo rechaza cualquier otra opción de parche. Exige antes de escribir:

- SHA-256 base `87f4b44d…`, tamaño `107014536` y layout PE32+ esperado;
- ventana grid64, ventana bot16 y destino bot4 exactos;
- availability con sus dos NOP y ventana38 parcheada;
- hooks/stubs AddBot defaults verificados por `custom_bot_defaults_has_patch` y `verify_custom_bot_defaults_stub_branches`;
- `.oplog.VirtualSize=0xa00`, blob original y cave `0x660bef0..0x660c000` conservados;
- Collection NOPs, `HasHero EB 0F` y Karma PC159/draft/collection existentes;
- correspondencia VA/RVA/raw y destino `branch+2+0x0b=0x14161690c`.

Diff completo base→candidato:

| Raw | VA | Antes | Después |
|---:|---:|---:|---:|
| `0x1615eff` | `0x1416168ff` | `75` | `eb` |
| `0x189c2db` | `0x14189ccdb` | `0f` | `90` |
| `0x189c2dc` | `0x14189ccdc` | `85` | `90` |
| `0x189c2dd` | `0x14189ccdd` | `96` | `90` |
| `0x189c2de` | `0x14189ccde` | `00` | `90` |
| `0x189c2df` | `0x14189ccdf` | `00` | `90` |
| `0x189c2e0` | `0x14189cce0` | `00` | `90` |

`verify_changes_within` limita las escrituras a las dos ramas; una comprobación adicional exige exactamente siete diferencias. Todos los demás bytes, incluidos Karma y cave, son iguales.

## 6. Generación y pruebas selectivas

Comando desde `server/`:

```bash
CARGO_TARGET_DIR=target/agent-custom-draft-access/cargo-target \
cargo build --offline --bin patch_client

target/agent-custom-draft-access/cargo-target/debug/patch_client.exe \
  --input ../client-patched/ParagonClient-Win64-Shipping.exe \
  --output target/agent-custom-draft-access/ParagonClient-Win64-Shipping-custom-draft-access.exe \
  --unlock-custom-draft-heroes
```

Resultado: código 0, `patched_sha256=980f29f0…`, `changed_positions=7`.

Segunda generación independiente:

```text
mismo hash 980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
cmp -s candidato deterministic.exe: PASS
```

Pruebas negativas, todas con status 1 y sin archivo de salida:

- candidato como input: `custom draft heroes are already unlocked; refusing idempotent update`;
- PE virgen `6b1abb…`: hash inesperado, exige `87f4…`;
- combinación con `--unlock-karma`: rechazada;
- combinación con `--init-custom-bot-defaults`: rechazada;
- combinación con `--cdn-url`: rechazada.

El binario de validación del patcher tuvo SHA-256 `fc55386136ab3c9645f10ddb2d1e6515eb1d554b1bcc617ab12fbaef4642445b`; se elimina con el target temporal.

## 7. Sonda independiente y modelos

Una sonda Rust `std` leyó PE virgen, base y candidato, parseó DOS/PE32+/secciones y calculó los mappings. No escribió ningún PE.

Resultado literal:

```text
PASS virgin/base grid64, bot16 and full bot wrapper are identical
PASS full-file diff contains exactly the seven allowed positions
PASS Collection/AddBot/defaults/cave/Karma bytes and .oplog layout are preserved
PASS grid CALL/JNZ, bot CALL/JNZ/JMP destinations and native CreateBot call verified
PASS grid keeps FName-zero rejection; bot wrapper preserves only incoming FName
PASS setter still rejects zero; HasHero still searches inventory/rotation
PASS human pick/ready model has no Product gate
PASS PC/turn/FName-zero/server ban/duplicate/lock guards retained
ALL_INDEPENDENT_DRAFT_ACCESS_CHECKS_PASSED
```

Los modelos usan tokens lógicos cero/no-cero, no HeroIDs nuevos. También compararon como regiones protegidas los cuerpos humanos `0x14188c510..0x14188c700` y `0x141873fe0..0x141874058`.

## 8. Desensamblado del entregable y Cargo

El candidato se importó en un proyecto Ghidra temporal con `-noanalysis -readOnly`. `DisassembleExactRange` produjo los dos rangos; el import fue descartado por `readOnly`. El resultado se reproduce en las secciones 2 y 3.

La primera invocación falló porque faltaba el directorio del proyecto temporal. Tras crearlo, la misma importación terminó con `Import succeeded`. Dos pasadas auxiliares sobre funciones grandes de `SetHeroList` quedaron sin resultados y fueron canceladas; sus Java hijos PID 11804 y 21624 se cerraron selectivamente. La cadena del click se validó con el binding, thunk, cuerpo completo y desensamblados pequeños ya completados, sin usar esas pasadas fallidas.

Desde `server/`, con `CARGO_TARGET_DIR=target/agent-custom-draft-access/cargo-target`:

```bash
cargo fmt --all -- --check
cargo test --offline
cargo build --offline
```

Los tres comandos terminaron con código 0. Lib, main, patch_client y doc-tests reportaron `ok`; el crate conserva 0 tests unitarios y no se añadieron tests permanentes.

## 9. Límites y prueba visual

Estado actual: **Fuente + candidato/manifiesto aislados**. No hay etiqueta Desplegado o Visual.

Después de una instalación coordinada futura, la prueba debe registrar por separado:

1. **Grid:** abrir Custom Agolith con bots, un solo Start y comprobar héroes reales en los marcos.
2. **Humano:** elegir un héroe, comprobar preselección, respuesta de “Todo listo” y lock; confirmar `HeroName != None` sin forzar la acción.
3. **Bots:** comprobar `HeroName != None` para los bots configurados, conservando equipos/carriles y los IDs enviados por la sala.
4. **Ronda:** observar 70/80/90 y distinguir la llegada a 90 de lock/spawn válidos.
5. **Aspecto/Karma:** evaluar después en su propia fase; este lote no añade bytes Karma ni declara reparada esa pantalla.
6. **JoinBattle:** comprobar visibilidad/refresco y spawn después de lock humano; si falla, abrir el siguiente guard sin atribuirlo a población o activación de bots.
7. **Pawn/IA:** validar por separado spawn, posesión y BehaviorTree.

Si el grid aparece pero el humano no puede seleccionar, la V nueva deberá acotar el guard runtime; la investigación estática no afirma una V anticipada. Si los bots conservan `None`, revisar primero el HeroFName efectivo en el wrapper y PlayerState antes de modificar selección o timers.

## 10. Limpieza

Se conservan únicamente el candidato y `manifest.txt` bajo `server/target/agent-custom-draft-access/`, además de la fuente y este informe.

Se eliminaron `assets/`, `native/`, `inspect-icon/`, `decompiled-human-*/`, `ghidra-candidate/`, `cargo-target/`, `deterministic.exe`, `validation.txt` y la sonda Rust con su EXE/PDB. El listado final del target contiene exactamente:

```text
ParagonClient-Win64-Shipping-custom-draft-access.exe
manifest.txt
```

`TaskList` terminó con cero tareas activas y WMI no encontró procesos Java con `agent-custom-draft-access` en su línea de comandos. Los hashes posteriores de Steam y `client-patched` siguen siendo `87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3`; el candidato aislado conserva `980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf`.
