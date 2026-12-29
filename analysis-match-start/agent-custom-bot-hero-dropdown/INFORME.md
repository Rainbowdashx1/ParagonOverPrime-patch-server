# Dropdown de héroe en bots Custom: fuente nativa, count, host y request

**Investigación. Sin parche, despliegue ni validación visual propia.** No se modificó producción, patcher, plantillas, cliente activo ni documentación compartida; no se instaló/reinició nada, no se ejecutó UI y no se descargó contenido.

## Resultado

1. **El dropdown no enumera los 41 héroes de `HeroClientData`.** `SetBot (0x1419ad6b0)` copia la lista availability del equipo, añade el HeroID actual, ordena ese array y crea una opción por elemento. La lista availability procede de los seis candidatos de `0x14145c890`.
2. Con los seis disponibles y todos los bots del equipo usando héroes nativos distintos, un bot existente tiene `7 - número_de_bots_del_equipo` opciones: 6 con un bot, 5 con dos, 4 con tres, 3 con cuatro y 2 con cinco. La captura final espera **3 opciones en Team1 y 2 en Team2**.
3. **El host es interactivo por diseño.** `SetBot` pasa el predicado de host a `InitBotUI_BP`. `InIsReaderUI=true` aplica `Visible(0)` y opacidad 1.0; false aplica `HitTestInvisible(3)` y opacidad 0.4. El nombre del parámetro es engañoso, pero la rama true es la editable. No hay evidencia de un read-only invertido.
4. El callback nativo de cada opción toma `IDs[index]`. Si es distinto de `widget+0x2d0`, escribe el nuevo HeroID y salta a `OnClickAddBot`; si es el mismo, retorna sin request. `OnClickAddBot` vuelve a depurar availability y serializa el HeroID/posición del widget.
5. Product Disabled/Banned puede reducir los **seis** en el original. El cliente actual ya tiene el NOP availability `74 40 -> 90 90`; la captura demuestra altas con los seis IDs. No existe un filtro demostrado que parta de 41 y deje seis.
6. **No se entrega candidato a 41.** El original demuestra seis candidatos nativos más el héroe actual, no un dropdown 41 dañado. Ampliar availability/UI sería una extensión nueva. Los seis nativos tienen `skillBT`; la tabla `OPHeroBTList` no demuestra soporte completo para los 41.
7. Para el problema de cambiar entre los seis disponibles hace falta una prueba discriminante: contar opciones y elegir explícitamente una distinta. La captura actual no contiene ese intento; todos sus requests son altas iniciales antes de gamestart.

## 1. Base, captura y assets

```text
Cliente actual 131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
PE original    6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
Captura        48197dd8c72be8b0778300d3fce44cb8e89869ea4f12ee0f6d2ec3f9c1304528
```

Captura: `captures/front/1798500468260-6-127.0.0.1_58911-packets.jsonl`.

- Requests `slotchangebot`: líneas 20, 23, 26, 29, 32, 35, 38, 41 y 44.
- Los nueve reciben ACK `result:0` y actualizan `gameWaitRoom`.
- IDs usados: exactamente `1002,1005,1006,1009,1010,1019`.
- Última alta: línea 44; gamestart: línea 47. No hay un request posterior de cambio de dropdown.
- Team1 termina con cuatro bots nativos distintos; Team2 con cinco.

Asset extraído con índice primario/directorio PAK SHA-1 válidos:

| Asset | SHA-256 |
|---|---|
| `Slot_Custom_Player.uasset` | `7dda002bfa6fff72934652e1e6d6ff1facb04bcaf90d636dc25dbef62e247c3e` |
| `Slot_Custom_Player.uexp` | `a61d909dee80c42d97140e43d74e5fa2b4bd329ed0508f32ad32984f71f371a8` |

El paquete tiene header 37341, 401 nombres, 128 imports y 177 exports. `Bind_BotHeroDropDown` y `Bind_BotLaneDropDown` son `DropDownListButton_C`. No hay un export Blueprint `OnSelectionChanged`; las opciones reciben callbacks nativos desde `SetBot`.

## 2. Fuente real de opciones

### 2.1 Inicializador availability

`0x14145c890` limpia:

```text
CustomMatchClientData+0x1c8/+0x1d0  Team1, data/count
CustomMatchClientData+0x1d8/+0x1e0  Team2, data/count
```

Materializa siete enteros pero ejecuta `iStack_68 - 1 = 6` iteraciones:

| Orden | HeroID | Nombre del catálogo |
|---:|---:|---|
| 0 | 1009 | Sparrow |
| 1 | 1010 | Sevarog |
| 2 | 1019 | Belica |
| 3 | 1006 | Grux |
| 4 | 1002 | Twinblast |
| 5 | 1005 | Kallari |

El séptimo valor es Countess 1027 y queda fuera del bucle. Esto es un límite del generador nativo, separado del hecho de que Countess tenga assets o BehaviorTree.

Cada candidato pasa por `0x1414edeb0 -> 0x14153f0f0 IsHeroDisabledOrBanned`. Sólo se inserta en los arrays si el resultado es cero. No se recorre `InventoryClientData.hero_info` ni `HeroClientData+0x28`.

### 2.2 `SetBot` construye el menú desde ese array

El decompilado completo `0x1419ad6b0..0x1419ae1ed` hace, en orden:

```text
0x1419abfe0()                         refresca availability y solapes
copiar array availability del equipo
append(param_4 = HeroID actual)
sort ascendente
... escribir widget+0x2d0 = HeroID actual
limpiar dropdown de héroe
para cada entero del array ordenado:
    convertir ID -> FName -> texto de héroe/bot
    añadir opción mediante virtual +0x4a8
    capturar array + índice para callback 0x14198b130
    si ID == widget+0x2d0: establecer índice seleccionado (+0x4b0)
...
InitBotUI_BP(is_local_room_leader)
```

Por tanto el dropdown no tiene una fuente CDO de 41 ni una lista independiente de random. Random y dropdown comparten los seis candidatos, pero el menú añade el HeroID actual para poder representarlo.

Un HeroID actual proporcionado externamente puede aparecer como opción aunque no pertenezca a los seis. Esto demuestra capacidad de mostrar/conservar ese valor, no una enumeración nativa de 41 alternativas.

### 2.3 Count original y con availability desplegada

`0x1419abfe0` elimina de los arrays los HeroID ya presentes en `RoomPlayer` del equipo. Después `SetBot` añade el actual. Para `b` bots del equipo con héroes nativos distintos:

```text
available = 6 - b
options   = available + 1 = 7 - b
```

| Bots en el equipo | Availability | Opciones del dropdown |
|---:|---:|---:|
| 1 | 5 | 6 |
| 2 | 4 | 5 |
| 3 | 3 | 4 |
| 4 | 2 | 3 |
| 5 | 1 | 2 |

En el original sin claves Product Activated, availability puede quedar vacío y `SetBot` puede mostrar únicamente el héroe actual. Eso es una reducción de seis por Product, no una reducción de 41.

En el cliente actual, el NOP availability permite entrar a los seis aunque Product esté Disabled/Banned en este callsite. La eliminación por héroes ya usados sigue activa.

## 3. Host frente a read-only

`SetBot` obtiene:

```c
is_leader = FUN_14144bff0(CustomMatchClientData); // own ID == HostUser.UserLoginID
...
FUN_141b1fa90(widget, is_leader);                 // wrapper InitBotUI_BP
```

`0x14144bff0` compara el identificador local en `own+0x30` con `HostUser.UserLoginID`; devuelve true en coincidencia.

El wrapper del asset guarda `InIsReaderUI` y entra al Ubergraph logical 1152. La decodificación completa consumió 48/48 stored y 36/36 logical en el wrapper, y 2141/2141 stored + 1789/1789 logical en el Ubergraph.

Rama exacta:

| `InIsReaderUI` | Visibilidad de ambos dropdowns | Opacidad | Interpretación |
|---|---|---:|---|
| true | `Visible`, byte 0 | 1.0 | Host editable |
| false | `HitTestInvisible`, byte 3 | 0.4 | Lectura/no interactivo |

`InitBotUI_BP` no escribe HeroID/posición, no llama `SetBot` y no cambia enabled. Su nombre `ReaderUI` no describe correctamente la rama true; los bytes de visibilidad sí son concluyentes.

**Conclusión:** el host debe poder interactuar según el diseño nativo. No se ha encontrado una inversión read-only que justifique un parche. Si el host ve opacidad 0.4, el dato que falta es el booleano runtime recibido por `InitBotUI_BP`.

## 4. Cambio de opción y request

### 4.1 Callback de héroe

El callback leaf `0x14198b130`, sin `.pdata`, se verificó con desensamblado lineal sin seguimiento de flujo:

```asm
0x14198b130  MOVSXD RDX,dword ptr [RCX+0x18] ; índice capturado
0x14198b134  MOV RAX,qword ptr [RCX+0x8]      ; array de IDs
0x14198b138  MOV RCX,qword ptr [RCX]          ; widget
0x14198b13b  MOV R8D,dword ptr [RAX+RDX*4]    ; IDs[index]
0x14198b13f  CMP dword ptr [RCX+0x2d0],R8D
0x14198b146  JZ  0x14198b154                  ; mismo héroe: sin request
0x14198b148  MOV dword ptr [RCX+0x2d0],R8D
0x14198b14f  JMP 0x14199fbf0                  ; OnClickAddBot
0x14198b154  RET
```

No hay un guard Product adicional en este callback. Los callbacks de carril escriben 1,2,3,4,5 en `widget+0x2d4` y también saltan a `OnClickAddBot`.

### 4.2 Guard y constructor

`OnClickAddBot (0x14199fbf0)` no llama `IsChangedBotInfo`. Su flujo es:

```text
0x1419abfe0
  -> 0x14145c890
  -> eliminar héroes usados por RoomPlayer del equipo
  -> false sólo si availability final count < 1
si true:
    0x141450770(team=widget+0x278,
                slot=widget+0x279,
                hero=widget+0x2d0,
                position=widget+0x2d4)
si false:
    ERR.EC_31_Custom
```

Con el roster de la captura quedan dos IDs disponibles en Team1 y uno en Team2 antes de volver a añadir el actual. Por tanto un cambio a una opción distinta ofrecida por ese mismo menú debe superar este guard y generar un request con el nuevo HeroID.

La ausencia de requests posteriores no demuestra un rechazo del servidor: no llegó ninguno. Tampoco distingue entre selección del mismo ID, menú que no abre o callback no ejecutado.

## 5. Comparación original/cliente actual

La sonda `std` verificó directamente:

```text
PASS availability original=74 40; current=90 90; resto de la ventana intacto
PASS overlap guard 0x1419abfe0 idéntico original/actual
PASS hero option callback 0x14198b130 idéntico original/actual
PASS SetBot sólo difiere en los dos hooks defaults conocidos; 12 posiciones
PASS construcción del dropdown conservada
```

El parche defaults cambia inicialización/random de bots vacíos; no cambia la fuente del dropdown ni el callback de selección. La evidencia de seis no es una consecuencia accidental de ese parche: el generador original ya tiene seis iteraciones.

`hero_info`/41, Collection y `HasHero` no alimentan este array. El servidor puede aceptar otros IDs del catálogo, pero eso no crea opciones nuevas en el widget original.

## 6. Catálogo y soporte AI/BT

`HeroClientData` se carga desde `DT_HeroList`: 41 filas `bEnabled=1`, `bDisableOnDraftMenu=0`. Este catálogo no aparece en la construcción del dropdown Custom.

`OPHeroBTList`, usado por `OPAIControllerMobaBP.ReceivePossess` para instalar `skillBT`, contiene 31 filas:

- Los seis nativos `1002,1005,1006,1009,1010,1019` tienen fila con el mismo ID.
- Hay 28 coincidencias exactas de ID con el catálogo de 41.
- Los índices extra `1050,1051,1052` corresponden por nombre a `GrimEXE`, `Boris` y `Greystone`; el catálogo usa `1021,1024,1029`. No se afirma un alias numérico sin evidencia adicional.
- No existe ID exacto para 13 héroes del catálogo. Además de los tres anteriores, los diez sin fila homónima son:

```text
1032 Drongo
1034 Riktor
1035 Morigesh
1036 Wukong
1037 Iggy
1038 Yin
1040 Crunch
1041 Terra
1042 Maco
1043 Marty
```

El árbol Linner/Jungler genérico existe, pero sin una fila resuelta no queda demostrada la instalación del subárbol de habilidades del héroe. Countess tiene `BTFight_Countess` y aun así queda fuera del bucle availability: soporte BT no equivale a soporte del dropdown.

## 7. Decisión: nativo frente a extensión

### Nativo demostrado

- Generador de seis candidatos con filtro Product Disabled/Banned.
- Depuración por héroes usados en el equipo.
- Dropdown = disponibles + HeroID actual.
- Host Visible/opacidad 1; no host HitTestInvisible/opacidad 0.4.
- Cambio a opción distinta escribe HeroID y ejecuta request; mismo ID no envía.
- Seis nativos con `skillBT` identificado.

### Extensión que sería nueva

- Enumerar los 41 de `HeroClientData` en availability/dropdown.
- Cambiar counts, capacidad, solapes y política Product para ese nuevo universo.
- Resolver textos/opciones y soporte `skillBT`/IDs para héroes fuera de los seis.
- Validar spawn e IA de cada extensión sin inferirlos del catálogo.

No se propone cambiar el bucle a siete ni a 41. Countess almacenada fuera del bucle no es una prueba de soporte oficial oculto. **No hay candidato binario en esta entrega.**

## 8. Prueba discriminante para el siguiente corte

La prueba la realiza el usuario sobre una sesión nueva, con captura frontal activa:

1. Crear una sala y añadir **un bot por equipo**. Abrir cada dropdown y registrar número/nombres de opciones. El modelo espera seis en cada uno.
2. Elegir un héroe visible distinto del actual. Debe aparecer un `custom_ls_slotchangebot` con el nuevo `bot_hero_id`, ACK0 y `gameWaitRoom.BotHeroId` actualizado.
3. Seleccionar después la opción ya actual. La ausencia de request en ese caso es el comportamiento nativo.
4. Repetir con el roster completo comparable a la captura: Team1 debe mostrar tres opciones y Team2 dos.
5. Usar el dropdown de carril como control: sus callbacks también saltan a `OnClickAddBot`.

Interpretación:

- **Sólo aparece el héroe actual:** medir availability al entrar en `SetBot`; no corresponde ampliar a 41.
- **Aparecen 6/3/2 según el caso, pero elegir otro no genera request:** revisar ejecución del callback y del guard, conservando los bytes del request.
- **Opacidad 0.4 o no hay hit test en el host:** medir el booleano de `0x14144bff0` y el parámetro de `InitBotUI_BP`.
- **Carril genera request y héroe no:** aislar callback/lista de héroe o selección del mismo ID.
- **Ninguno genera request:** revisar interacción/host antes de tocar HeroID.

Esta prueba separa el límite nativo de seis de un fallo de interacción dentro de esos seis.

## 9. Validación y fallos de herramientas

- Ghidra `OverprimeQuick`, `-noanalysis -readOnly`: decompilados `ok` para `0x14145c890`, `0x1414edeb0`, `0x14144bff0`, `0x14199fbf0`, `0x1419abfe0` y el cuerpo auxiliar consultado.
- Assets PAK: índice/directorio SHA-1 correctos y hashes anteriores.
- Decoder `std` reutilizado: consumo exacto del Ubergraph y wrappers, sin errores.
- `LinearDisassembleAt` con seguimiento de flujo desactivado cerró los callbacks leaf y thunks.
- Sonda final:

```text
PASS capture nine initial requests/ACK0 with exactly native six; no later request
PASS capture model expects 3 Team1 options and 2 Team2 options
PASS catalog=41; BT=31; exact IDs=28; native six all have skillBT
ALL_CUSTOM_BOT_DROPDOWN_PROBES_PASSED
```

Dos intentos con `DisassembleExactRange`, que sigue flujo fuera de la ventana, quedaron bloqueados y no escribieron evidencia utilizada. Se cancelaron y se cerraron selectivamente sus Java hijos PID 12284 y 19528. La sustitución por listado/memoria y `LinearDisassembleAt` terminó correctamente. No se ejecutó Cargo porque no se modificó fuente del crate.

## 10. Archivos y limpieza

Entregable permanente: `analysis-match-start/agent-custom-bot-hero-dropdown/INFORME.md`.

Se eliminó completo `server/target/agent-custom-bot-hero-dropdown/`, incluidos `assets/`, `inspect-slot/`, `native/`, `properties/`, los tres directorios de decompilados, `bytecode`, `parse_properties`, la sonda `probe` con sus EXE/PDB y `probe-results.txt`. `test ! -e server/target/agent-custom-bot-hero-dropdown` terminó con código 0.

`TaskList` quedó con cero tareas activas y WMI no encontró procesos Java con `agent-custom-bot-hero-dropdown` en la línea de comandos. No se generó ningún candidato ni parche; el cliente activo conserva SHA-256 `131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e`.
