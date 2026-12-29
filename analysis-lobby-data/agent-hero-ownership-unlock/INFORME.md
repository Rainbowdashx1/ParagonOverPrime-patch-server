# Posesión local de héroes: guard `HasHero`, botón Comprar/Equipamiento y candidato binario

**Fuente (scripts de candidato/validación) + artefacto de prueba. Sin despliegue ni validación visual propia.** La premisa visual aportada por el usuario es que el cliente `8c82db7b…` ya muestra héroes en Colección, pero los presenta como compra. Esta tarea no ejecutó cliente/UI, no tocó servicios ni modificó producción, `patch_client` o documentación compartida.

## Resultado

1. `hero_info` sí escribe los 41 IDs en `InventoryClientData+0x40`, pero **`HasHero` consulta primero `IsHeroDisabled`**. Si ProductClientData no contiene una entrada activada, retorna false antes de recorrer `hero_info`. Ésta es la razón exacta por la que la posesión de red no basta.
2. El slot de héroe recibe ese resultado en `slot+0x261`. Sus estados nativos son Enabled=0, Disabled=1 y Selected=3; no poseído fuerza Disabled cuando el slot no está seleccionado.
3. En Overview, `FUN_1419368a0` asigna `UI.Collection_Hero_Detail_Btn_Equipment` al botón y llama `FUN_141937880`. Allí `HasHero==false` habilita los dos botones de precio y registra sus callbacks de compra; `HasHero==true` toma la rama del botón de equipamiento. Los precios/saldos pertenecen a compra de producto y no se modifican.
4. Se entrega un candidato de **un byte** dentro de `HasHero`: `JZ` -> `JMP` para omitir únicamente su retorno falso por `IsHeroDisabled`. La búsqueda del HeroID en `InventoryClientData` y la rotación opcional siguen decidiendo el resultado. No se devuelve true incondicionalmente.
5. Candidato SHA-256 **`0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e`**, mismo tamaño que la base y una sola posición modificada. No necesita cueva ni extensión de `.oprev`.
6. El alcance son **todos los llamadores de `HasHero`**, no sólo Colección. `IsHeroDisabled`, `IsHeroActivated` y ProductClientData fuera de ese helper permanecen sin cambios. Es una política local de posesión basada en inventario existente, no un grant oficial de producto.

## 1. Base verificada y alcance de archivos

Base exigida:

```text
SHA-256 8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154
Tamaño  107014536 bytes
ImageBase 0x140000000
```

Se comprobó el mismo hash en:

- `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe`;
- `client-patched/ParagonClient-Win64-Shipping.exe`;
- `server/target/agent-collection-unlock/ParagonClient-Win64-Shipping-collection-unlocked.exe`.

El candidato se construyó desde la tercera ruta, sin escribir en las dos instaladas. La base contiene los seis NOP de collection-unlock en raw `0x197f19b`, `.oprev` y `.oplog`; no contiene `.oplist`.

Archivos de esta entrega:

- Investigación/validación: `analysis-lobby-data/agent-hero-ownership-unlock/`.
- Artefacto aislado: `server/target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe`.
- No se editó ninguna otra fuente o artefacto activo.

## 2. Cadena exacta de posesión

### 2.1 `hero_info` llega a InventoryClientData

El parser `FUN_141513ec0 -> FUN_1414d37e0`, ya cerrado en `agent-hero-catalog/agent-inventory`, almacena tripletes de 12 bytes:

```text
InventoryClientData+0x40  pointer a tripletes
InventoryClientData+0x48  count
triplete+0x0              HeroID i32
triplete+0x4/+0x8         enteros de cuenta conservados
```

La política actual del servidor genera esos 41 tripletes para cada cuenta. El cliente también recibe 227 skins y 58 gestos, pero esos catálogos no forman parte de este parche.

### 2.2 `HasHero` tiene una puerta previa de ProductClientData

`FUN_1414ec750` tiene ABI Windows x64:

```text
RCX  InventoryClientData*
RDX  HeroID FName
R8B  incluir rotación
AL   resultado booleano
```

Secuencia demostrada en `hashero-disassembly.tsv` y `../agent-hero-catalog/decompiled-ownership-and-ids/1414ec750.c`:

1. Canoniza HeroID mediante `FUN_141535380` e ItemOutgameTableMap.
2. Obtiene ProductClientData y ejecuta `FUN_14153f010(IsDisabled)`.
3. Si disabled es true, retorna `AL=0` en `0x1414ec7a6..0x1414ec7b4`.
4. Sólo si no disabled, convierte el FName original a entero y recorre `InventoryClientData+0x40`.
5. Compara cada `*RCX` con el HeroID en `0x1414ec803`; un match llega a `0x1414ec812` y `SETNZ R8B`.
6. Si el tercer argumento es true, puede aceptar también la lista de rotación `+0x150/+0x158`.

El punto decisivo es:

```asm
0x1414ec79d  E8 6E 28 05 00  CALL 0x14153f010 ; IsDisabled
0x1414ec7a2  84 C0           TEST AL,AL
0x1414ec7a4  74 0F           JZ 0x1414ec7b5   ; sólo !disabled consulta inventario
0x1414ec7a6  32 C0           XOR AL,AL        ; retorno false por disabled
...
0x1414ec7b5  ...                                ; conversión HeroID y búsqueda real
```

**Con ProductClientData vacío, la ejecución nunca llega a comparar los 41 IDs recibidos.** La afirmación anterior “la presencia basta para HasHero” sólo era cierta después de superar esta puerta; este informe la corrige explícitamente.

### 2.3 HeroIconSlot

Durante población, `FUN_14197f830` ejecuta:

```text
HasHero(InventoryClientData, HeroID, includeRotation=true)
slot+0x261 = AL
```

Evidencia: `../agent-selection-runtime-probe/decompiled/14197f830.c:494-499`.

`EHeroAndSkinIconSlotState` declara Enabled, Disabled, Hover, Selected. Los consumidores nativos fijan:

- `FUN_14194cfc0`: Selected=3 si el slot corresponde al HeroID actual; si no, `slot+0x261==0` (o el otro estado `+0x262`) produce Disabled=1; en caso contrario Enabled=0 (`../agent-hero-selection/runtime-default/decompiled-selection/14194cfc0.c:14-25`).
- `FUN_14196eec0`: actualiza propiedades visuales con `slot+0x261` y vuelve a elegir Disabled=1/Enabled=0 según posesión (`../agent-hero-selection/runtime-default/decompiled-selection/14196eec0.c:306-316`).

El NOP de collection-unlock permite crear/mostrar el slot, pero no cambia esta escritura de posesión. Por eso verse el héroe y aparecer como no poseído son estados compatibles.

## 3. Compra de producto frente a equipamiento de colección

### 3.1 Botón Equipment y rama Overview

`UI.Collection_Hero_Detail_Btn_Equipment` está en `0x144be0c00`; su única referencia de código es `0x141936961` (`equipment-string-references.tsv`).

`FUN_1419368a0`:

- escribe esa clave en el botón `param_1+0x340` (`decompiled-equipment/1419368a0.c:28-58`);
- para la pestaña tipo1 llama `FUN_141937880` (`:79-83`).

`FUN_141937880` obtiene `owned=HasHero(..., includeRotation=false)` (`../agent-hero-selection/runtime-default/decompiled-selection/141937880.c:63-76`):

- `owned==false`: `bVar16=true`, habilita los botones `+0x310/+0x318` y registra los callbacks `0x141919000/0x141919100` asociados a las dos monedas (`:74-158`);
- `owned==true`: registra el callback `0x141919020` en el botón `+0x340`, ya etiquetado Equipment por el llamador (`:159-241`);
- después, el camino no poseído/no baneado consulta el producto Hero tipo2; el camino poseído conserva el botón de equipamiento (`:242-259`).

Los textos `UI.Giftbox_Result_Duplicate` y `UI.Collection_Hero_Skin_Default` también aparecen en rutas de aviso/estado (`ownership-ui-strings.tsv`); no se usaron para nombrar el callback. La identificación Equipment procede de su clave específica y del llamador.

### 3.2 Precio y saldo son otra capa

`FUN_14193f460` lee de la fila ProductDataMap:

```text
row+0x1c  Price_Gold
row+0x20  Price_Diamond
```

Los publica en los controles de precio y consulta saldos mediante `FUN_1414dc2f0/FUN_1414e89b0` (`../agent-hero-selection/runtime-default/decompiled-open/14193f460.c:37-73`). Esto es UI de compra de producto. El candidato:

- no altera precios ni saldos;
- no crea `lobby_inven_buy` ni una transacción;
- no publica recompensas;
- no escribe ProductClientData;
- evita que un héroe presente en `hero_info` se clasifique como no poseído únicamente por disabled.

### 3.3 IsHeroActivated permanece separado

`FUN_1414edd90` comprueba `IsHeroItem(type==2)` y después `IsActivated(activation==1)` directamente (`../agent-hero-list-population/decompiled/1414edd90.c:12-23`). No forma parte del guard `HasHero -> FUN_141937880` descrito arriba. El candidato no lo modifica; cualquier otra función que lo consulte directamente conserva su comportamiento.

## 4. Elección del punto mínimo

Se descartaron tres alternativas por alcance:

- Forzar `HasHero=true` siempre: aceptaría IDs ausentes del inventario.
- Activar globalmente `IsHeroActivated/IsHeroDisabled`: cambiaría disponibilidad de producto fuera de la posesión de cuenta.
- Escribir sólo `slot+0x261=1` durante población: la vista Overview vuelve a llamar `HasHero` y seguiría mostrando compra.

El cambio elegido conserva la decisión de posesión real:

```text
HeroID presente en InventoryClientData+0x40
  O (si el llamador lo permite) HeroID presente en rotación
=> HasHero true

HeroID ausente de ambas listas
=> HasHero false
```

No fabrica IDs. Los 41 IDs proceden del catálogo ya desplegado y los héroes mostrados ya superan los filtros de población existentes. El servidor conserva su whitelist de 41 (`server/src/unlocked_catalog.rs:54-301`) y `hero(id)` usa búsqueda binaria sobre ella (`:2527-2532`); validaciones como `validate_skin` rechazan UnknownHero (`:2564-2574`). Nada de ese código se modifica.

Alcance deliberado: todos los consumidores nativos de `HasHero` verán la misma política. Esto incluye Colección y otros guards de selección/equipamiento que usen ese helper. Es más amplio que un flag visual de un único slot, pero sigue limitado por pertenencia real y no concede Activated global.

## 5. Candidato binario

### 5.1 Diff

Mapping calculado desde cabeceras PE de la base, sección `.text`:

```text
VA         0x1414ec7a4
RVA        0x14ec7a4
Raw        0x14ebda4
```

Cambio completo:

```asm
; base
0x1414ec7a4  74 0F  JZ  0x1414ec7b5

; candidato
0x1414ec7a4  EB 0F  JMP 0x1414ec7b5
```

Sólo cambia el opcode `0x74 -> 0xEB`; el desplazamiento `0x0F`, la longitud de dos bytes y el destino se conservan.

| Raw | Antes | Después |
|---:|---:|---:|
| `0x14ebda4` | `74` | `eb` |

Una posición, un rango, tamaño sin cambios. `cmp -l` usa posición one-based **21937573** y valores octales **164 -> 353**.

### 5.2 ABI y control de flujo

- CALL IsDisabled y TEST AL,AL se conservan.
- JMP no tiene fallthrough al `XOR AL,AL` del retorno falso.
- El destino `0x1414ec7b5` conserva la conversión de HeroID.
- `CMP [RCX],EBX`, `JZ match`, `SETNZ R8B` y `TEST BPL,BPL` para rotación están intactos.
- No se añaden calls, registros, stack, relocaciones ni dependencias.
- No se requiere cueva; `.oprev` no se extiende. `.oprev`, `.oplog`, los seis NOP anteriores y todos los demás bytes se conservan.

### 5.3 Artefacto y manifiesto

```text
Binario:
server/target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe
SHA-256 0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e
Tamaño 107014536

Manifiesto:
analysis-lobby-data/agent-hero-ownership-unlock/candidate-ownership-manifest.json
Diff:
analysis-lobby-data/agent-hero-ownership-unlock/candidate-diff.tsv
```

El generador `scripts/BuildOwnershipCandidate.js` exige hash/tamaño base, PE32+, secciones, seis NOP anteriores, RVA/raw y 22 bytes alrededor de la rama. Rechaza `input==output`, otra base o bytes inesperados. Después vuelve a leer el candidato y exige exactamente una diferencia.

## 6. Validación ejecutada

### 6.1 Generación y diff independiente

```bash
node analysis-lobby-data/agent-hero-ownership-unlock/scripts/BuildOwnershipCandidate.js \
  server/target/agent-collection-unlock/ParagonClient-Win64-Shipping-collection-unlocked.exe \
  server/target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe \
  analysis-lobby-data/agent-hero-ownership-unlock/candidate-ownership-manifest.json
```

Resultado: candidato `0d278cba…`, una posición, tamaño 107014536.

Controles independientes:

```text
cmp -l base candidato | wc -l  => 1
cmp -l                        => 21937573 164 353
sha256sum candidato           => 0d278cba…
wc -c base/candidato          => 107014536 / 107014536
```

La prueba negativa usó la base `52adeea1…`: el generador rechazó `base hash 52adeea1…` y no creó `rejected-base.exe/json`.

### 6.2 Ghidra del candidato real

1. Importación temporal con `-noanalysis` del EXE candidato.
2. `-process ... -noanalysis -readOnly -postScript ValidateHeroOwnership.java`.
3. Resultado `ghidra-ownership-summary.tsv`: **status=ok**.

Comprobó (`ghidra-ownership-disassembly.tsv`):

```text
CALL IsDisabled preservado
TEST AL,AL preservado
EB 0F / JMP 0x1414ec7b5
fallthrough_to_false_return=false
inventory_id_comparison_preserved=true
inventory_membership_result_preserved=true
rotation_guard_preserved=true
collection_unlock_nop_preserved=true
oprev/oplog preservados; oplist ausente
```

`FUN_1419368a0` se decompiló por separado en el proyecto original, `-noanalysis -readOnly`, estado `ok`, para cerrar Equipment/Overview.

### 6.3 Fallos controlados

- Un desensamblado de callbacks sin rango `.pdata` siguió flujo fuera del objetivo y agotó 120 s; se canceló y no produjo evidencia. No era necesario para el guard ya demostrado por los decompilados existentes.
- La primera importación temporal pidió un directorio padre ausente; se creó y la importación terminó correctamente.
- La primera compilación del validador Java detectó una excepción no declarada en `record`; se corrigió la firma y la validación final pasó.
- No se ejecutó Cargo: no se modificó Rust ni `patch_client`.

## 7. Límites y prueba visual requerida

### Límites

- El candidato no está instalado ni validado visualmente.
- ProductClientData puede seguir vacío; su writer Activated oficial permanece sin identificar.
- Direct `IsHeroActivated/IsHeroDisabled` fuera de `HasHero` no cambia. Otro flujo que los consulte directamente puede seguir bloqueado.
- Todos los llamadores de `HasHero` reciben la política, no únicamente la UI de Colección. La pertenencia a inventario/rotación sigue siendo obligatoria.
- El parche no añade una whitelist cliente nueva: depende de los IDs válidos ya servidos y de la validación del servidor. Un ID ausente de `hero_info` y rotación sigue devolviendo false.
- No se demuestra compra, saldo, recompensa, selección manual, persistencia o partida por análisis binario.

### Prueba manual para el orquestador/usuario

1. Respaldar el cliente `8c82db7b…` e instalar coordinadamente el hash exacto `0d278cba…`.
2. Entrar con una cuenta local y repetir con otra GUID/cuenta local que reciba el catálogo común.
3. Abrir Colección y comprobar que los héroes válidos ya mostrados no aparecen como compra: slots Enabled y botón Equipment en Overview.
4. Seleccionar manualmente varios héroes, incluido Khaimera, cambiar Vista/Aspectos/Gesto y volver; comprobar que la selección no queda forzada a un ID fijo.
5. Equipar y reconectar: verificar selección/persistencia y que la acción no abre compra ni cambia saldos. No debe aparecer un grant/recompensa nuevo.
6. Confirmar que ningún héroe desconocido/ausente del catálogo se ha añadido; el candidato no contiene ningún ID en sus bytes.
7. Si falla, registrar si el guard restante es `HasHero`, `IsHeroActivated` directo, selección/equipamiento o respuesta del servidor antes de añadir otro parche.

Rollback: restaurar por coordinación el binario `8c82db7b…`; este candidato sólo difiere en el byte documentado.

## 8. Archivos y limpieza

Conservados en `analysis-lobby-data/agent-hero-ownership-unlock/`:

- `INFORME.md`;
- `hashero-disassembly.tsv`, `equipment-string-references.tsv`, `ownership-ui-strings.tsv`;
- `decompiled-equipment/`;
- `scripts/BuildOwnershipCandidate.js`, `ValidateHeroOwnership.java`;
- `candidate-ownership-manifest.json`, `candidate-diff.tsv`;
- `ghidra-ownership-summary.tsv`, `ghidra-ownership-disassembly.tsv`.

Conservado como artefacto no desplegado:

- `server/target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe`.

Se eliminan el proyecto Ghidra temporal, directorios de callbacks sin salida y rechazos de prueba. No se crearon sondas, EXE/PDB Rust, servicios, targets Cargo ni cambios activos que limpiar.

## 9. Handoff

El orquestador puede integrar el manifiesto o aplicar directamente `raw 0x14ebda4: 74 -> EB` sobre la base SHA `8c82db7b…`, verificando el candidato SHA `0d278cba…`. No hace falta una cueva ni tocar `.oprev`.

No reabrir población, Category/Sell_Type ni el writer ProductClientData para esta corrección. La hipótesis concreta a validar visualmente es únicamente: **al omitir la salida disabled dentro de `HasHero`, los 41 IDs ya presentes en `hero_info` pasan a ser reconocidos como poseídos y Overview usa Equipment en lugar de compra**, conservando selección manual y validación de IDs del servidor.
