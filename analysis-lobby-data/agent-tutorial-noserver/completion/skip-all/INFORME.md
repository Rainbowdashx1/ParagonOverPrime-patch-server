# Política local `skip-all`: todos los tutoriales completados

## Resultado

El valor exacto para el máximo índice válido de esta instalación es:

```json
"user_options":{"tutorial_state":4}
```

`DT_TutorialPage` contiene cuatro tutoriales por plataforma. En PC, filas `101–104`, `TutorialNum=1,2,3,4` y `TutorialNumEnableTrigger=0,1,2,3`. PlayStation repite esos valores en las filas `201–204`. El valor `4` hace cierta la condición de completado para las cuatro filas; `3` sólo completaría los tres primeros y habilitaría el cuarto.

Para una cuenta nueva bajo la política local `skip-all`, el `lobby_response` mínimo recomendado es:

```json
{"Protocol":"lobby_response","lobby_response":0,"user_options":{"tutorial_state":4}}
```

No hace falta fabricar `user_checkpoint` para marcar los cuatro tutoriales completados. La tabla de checkpoints sólo contiene una acción `CompleteTutorial`, para el tutorial 1, dentro del onboarding del grupo 1. No existen entradas equivalentes para los tutoriales 2–4.

Para una cuenta con progreso previo válido:

```text
tutorial_state_a_entregar = max(tutorial_state_previo,4)
checkpoints_a_entregar   = mapa completo ya existente, sin borrarlo ni inventar grupos
```

Con el progreso previo conocido de esta cuenta (`user_checkpoint {"1":1}`), el ejemplo concreto es:

```json
{"Protocol":"lobby_response","lobby_response":0,"user_options":{"tutorial_state":4},"user_checkpoint":{"1":1}}
```

Los dos JSON están en `lobby-skip-all-new.json` y `lobby-skip-all-existing-example.json`. Deben combinarse con los demás campos no relacionados que ya necesite `lobby_response`.

El estado `4` evita el autoarranque nativo de primer tutorial en `FUN_1419cfea0`, cuya condición exige `tutorial_state == -1`. También conserva la posibilidad nativa de replay: las filas siguen presentes, todas tienen `TutorialEnable=true`, `TutorialLock=false`, y `FUN_141853e50` permite seleccionar una etapa sin exigir que esté incompleta. No se ejecutó la UI para confirmar su comportamiento visual.

Queda una limitación acotada: el grupo 1 de `DT_User_CheckPoint` puede ejecutar un flujo de onboarding independiente que incluye `Play_Tutorial`. No se obtuvo un valor oficial de `user_checkpoint` que signifique “todo el onboarding completado”. Por ello no se recomienda `{"1":3}`, `{"1":4}` ni otro sentinel inventado. Si ese flujo reimpone una pantalla aun con `tutorial_state:4`, los siguientes callers concretos están identificados en `direct-callers.tsv`: funciones que contienen `0x141527779`, `0x141527b24`, `0x141527dc7`, `0x141527f41`, `0x141a225ea/0x141a22603` y `0x141c04add/0x141c04d51`, junto con `CheckToStartUserCheckPointWhenLogin` y `UMainLobbyComponent::HandleUserCheckPointResponseReceived`.

## 1. Tabla correcta y activos descartados

Se extrajeron del pak local, mediante el `DecryptPakIndex.java` ya existente y con hash SHA-1 de índice verificado:

- `Overprime/Content/table/DT_TutorialPage.{uasset,uexp}`.
- `Overprime/Content/table/DT_User_CheckPoint.{uasset,uexp}`.
- `Overprime/Content/table/DT_TutorialScene.{uasset,uexp}` y variante PS.
- `Overprime/Content/table/DT_HighLight_Tutorial.{uasset,uexp}`.

`DT_TutorialScene` contiene `TutorialSceneRow`, condiciones y comportamientos dentro de una partida; no es la tabla de tarjetas del selector. `DT_TutorialPage` contiene `TutorialPageTableRow`, `TutorialNum`, `TutorialNumEnableTrigger`, imágenes de las cuatro páginas y las claves `UI.TutorialPage_Step_001` a `004`. Es el activo que corresponde a `FUN_141992b20/FUN_1419ee1a0`.

El exportador `ExportDataTableRows.java` leyó las etiquetas Unreal directamente. Resultados de integridad:

| Tabla | Filas | Bytes consumidos | Resto |
|---|---:|---:|---|
| `DT_TutorialPage` | 8 | 3176 | 4 bytes, magic `c1832a9e` |
| `DT_User_CheckPoint` | 19 | 6318 | 4 bytes, magic `c1832a9e` |
| `DT_HighLight_Tutorial` | 10 | 2782 | 4 bytes, magic `c1832a9e` |

El inspector genérico anterior no pudo elegir un stride único porque estos paquetes tienen una sola exportación. Ese fallo no afecta a las tablas finales: el parser dirigido consumió todas las filas y dejó únicamente el magic final.

## 2. Valores de todas las filas

Archivo completo: `inspect/DT_TutorialPage-rows.tsv`. Resumen: `tutorial-thresholds.tsv`.

| Plataforma | Fila | `TutorialNum` / umbral de clear `entry+0xc` | `N_enable` `entry+0x10` | Enable | Lock |
|---|---|---:|---:|---|---|
| PC | 101 | 1 | 0 | true | false |
| PC | 102 | 2 | 1 | true | false |
| PC | 103 | 3 | 2 | true | false |
| PC | 104 | 4 | 3 | true | false |
| PlayStation | 201 | 1 | 0 | true | false |
| PlayStation | 202 | 2 | 1 | true | false |
| PlayStation | 203 | 3 | 2 | true | false |
| PlayStation | 204 | 4 | 3 | true | false |

`FUN_1419ee1a0` toma el estado cargado desde `menu+0x2f0` y:

- entra en la rama de completado cuando `estado >= entry+0xc`;
- para una entrada no completada, usa `entry+0x10` para decidir si queda habilitada.

Por tanto:

- `0`: ningún tutorial completado; el primero habilitado.
- `1`: tutorial 1 completado; 2 habilitado.
- `2`: 1–2 completados; 3 habilitado.
- `3`: 1–3 completados; 4 habilitado.
- `4`: 1–4 completados; no queda un quinto en la tabla.

Un número mayor también pasaría las comparaciones, pero no es el máximo índice de la tabla y no se recomienda. El valor `4` no se deduce de contar tarjetas: coincide con los cuatro valores explícitos `TutorialNum` y con el umbral de clear de la fila 104/204.

## 3. Requisito de tutorial antes de lobby/Héroes

`FUN_141465e60` carga `user_options.tutorial_state` en `player+0x930`. `FUN_141992b20` lo copia al selector y normaliza `-1` a `0` para esa vista. No se encontró otro campo de `user_options` relacionado con tutorial en ese parser.

El autoarranque `FUN_1419cfea0` (`0x1419cfea0`) exige conjuntamente (`ghidra/decompiled/1419cfea0.c:16-28`):

```text
player != null
player+0x930 == -1
player+0x820 != 0
```

Sólo entonces fija el modo 6, selecciona etapa 1 y viaja a `LV_Agolith_P`. Con `tutorial_state:4`, la comparación con `-1` es falsa aunque `player+0x820` siga activo. Éste es el valor mínimo demostrado para omitir ese requisito nativo: cualquier valor distinto de `-1` evita esa función, pero `4` es el valor que además marca todos los tutoriales completados.

### Flujo independiente de checkpoints

`DT_User_CheckPoint` demuestra que el grupo 1, paso 1, secuencia 2 ejecuta `ELobbyScene("Play_Tutorial")`; la secuencia 4 ejecuta `CompleteTutorial("1")`. Sus pasos posteriores son:

- Paso 2: recompensa de primer tutorial y popup.
- Paso 3: `Home`, guiado de banner, `Play_Normal` y guiado de primera partida.

Los grupos 2–6 cubren primera victoria, primera derrota, rango, battle pass y colección. Ninguno contiene más acciones `CompleteTutorial`.

Esto separa dos conceptos:

1. `tutorial_state:4` marca los cuatro tutoriales completados y evita el autoarranque por `tutorial_state:-1`.
2. El onboarding de checkpoints tiene escenas y recompensas propias; no existe en los activos un mapa que represente “los cuatro tutoriales completados”.

No se cerró el comportamiento del gestor cuando el mapa está vacío. Por ello el JSON nuevo no inventa un grupo y el JSON de cuenta previa conserva el mapa conocido. Si se requiere suprimir también todo el onboarding de lobby, hace falta completar el análisis de los callers indicados, no inferir que `{"1":3}` sea un estado final.

## 4. Replay frente a skip del requisito

Skip-all no elimina las entradas ni cambia sus datos:

- Las ocho filas conservan `TutorialEnable=true` y `TutorialLock=false`.
- La rama `estado >= TutorialNum` de `FUN_1419ee1a0` representa completado; no destruye el slot.
- `FUN_141853e50` recibe la etapa seleccionada, escribe `player+0x934` y ejecuta el viaje sin comprobar que la etapa esté incompleta.
- La actualización de progreso usa máximo: repetir el tutorial 1 con estado 4 no debe reducirlo a 1 en el servidor.

Por tanto, la política debe cambiar sólo el estado cargado y preservar checkpoints existentes. No debe enviar `tutorial_state_set` ni modificar tablas para impedir el replay. La posibilidad de interacción concreta de la UI no se ejecutó.

## 5. Implementación mínima por tipo de cuenta

### Cuenta nueva

```text
on lobby_request:
    merge into normal lobby_response:
        user_options.tutorial_state = 4
    do not add synthetic checkpoint groups
```

### Cuenta previa

```text
on lobby_request:
    cleared = max(stored_tutorial_state_or_default,4)
    merge into normal lobby_response:
        user_options.tutorial_state = cleared
        user_checkpoint = full stored checkpoint map, if one exists
```

Para valores válidos previos 0–4, el resultado siempre es 4. Si existiera un valor anómalo mayor, `max` evita regresarlo; no se recomienda fabricar ese valor en una cuenta nueva.

Las notificaciones posteriores `tutorial_state_set is_clear:false` no deben reducir el estado. Un replay con `is_clear:true` actualiza `max(estado,stage)` y conserva 4.

## 6. Límites y siguiente trabajo concreto

1. No se ejecutaron cliente/UI ni descargas; no se afirma aceptación visual.
2. El máximo de tutoriales y todos los umbrales están cerrados mediante `DT_TutorialPage`.
3. `tutorial_state:4` evita el autoarranque nativo `0x1419cfea0` y completa todas las filas.
4. No hay un mapa de checkpoints obligatorio para completar los tutoriales 2–4; la única acción de clear en checkpoints es para tutorial 1.
5. No se demostró un estado oficial “todo el onboarding de checkpoints completado”. Tampoco se afirma que el mapa vacío suprima todas sus escenas.
6. Las decompilaciones adicionales de los callers de cola quedaron bloqueadas por uso concurrente de `OverprimeParallel` y `OverprimeQuick`; `ghidra/checkpoint-flow.log` conserva el último `LockException`. Las funciones objetivo y llamadas directas quedan en `direct-callers.tsv`.
7. El siguiente activo/función para cerrar ese único extremo es `CheckToStartUserCheckPointWhenLogin` / `HandleUserCheckPointResponseReceived`, empezando por los callers `0x141a225ea/0x141a22603` y `0x141c04add/0x141c04d51`.
8. No se editó Rust, plantillas, producción ni el INFORME principal. No se crearon sondas runtime.

## 7. Reproducción y artefactos

Se usó `pakchunk0-WindowsClient.pak` de la instalación local. Los `assets/*-pak.tsv` conservan offset, tamaño, compresión y hash de cada extracción. `assets/` incluye los `.uasset/.uexp`, sus metadatos y logs.

`inspect/` contiene nombres, imports, propiedades, filas y resúmenes de las tablas. `ghidra/decompiled/` contiene `0x141506ac0`, `0x14153e550`, `0x1419cfea0`, `0x141992b20` y `0x1419ee1a0`, todos `ok`. Las funciones `.pdata` fueron creadas sólo en memoria y descartadas por `-readOnly`.

`ExportDataTableRows.java` queda como herramienta estática reproducible. Los directorios temporales de índices creados durante las extracciones fueron eliminados. No hay sondas target que limpiar.
