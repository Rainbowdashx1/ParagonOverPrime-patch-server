# Corrección del hook de selección local común

## Resultado

- El cliente de Steam y `client-patched/ParagonClient-Win64-Shipping-guid-ui.exe` contienen exactamente la variante auditada: SHA-256 `64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641`, hook antiguo `0x141934f4f` y stub de 85 bytes en `0x140575d31`.
- **La causa concreta es la ubicación y el orden de la secuencia antigua, no un error en sus relativos.** El hook antiguo puede omitirse cuando pending `+0x28` es distinto de cero; sale sin emitir `+0x378` cuando selected `+0x30` es distinto de cero aunque el widget siga en cero; y, cuando entra en autoselección, escribe pending `+0x28=0` antes de buscar un héroe y nunca lo corrige.
- Además, la apertura completa `FUN_141938f80` no es un setter de selección aislado: tiene otro guard (`settings+0x50`) y llama a `FUN_1414f7720`, que borra `InventoryClientData+0x30` y reemplaza `+0x38`.
- Se entrega un candidato que adelanta el hook al getter original `0x141934f25`, usa un stub de **218 bytes** en la misma cueva y completa, antes del refresco de pestaña, la secuencia `pending -> delegate +0x378 -> selected`. No contiene ningún HeroID fijo.
- Ghidra validó hook, restauración del call antiguo, cueva, desensamblado, seis destinos y epílogo con `OverprimeParallel -noanalysis -readOnly`. No se ejecutó Paragon/UI y el efecto visual queda pendiente de la prueba del usuario.

## 1. Estado aplicado y captura

Archivos comprobados mediante lectura, sin escribirlos:

```text
E:\SteamLibrary\steamapps\common\Overprime\Overprime\Binaries\Win64\ParagonClient-Win64-Shipping.exe
client-patched\ParagonClient-Win64-Shipping-guid-ui.exe
SHA-256 ambos: 64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641
```

La conversión PE raw→VA comprobada es:

```text
raw 0x1934525 -> VA 0x141934f25  (nuevo sitio, todavía original)
raw 0x193454f -> VA 0x141934f4f  (hook aplicado actualmente)
raw 0x575331  -> VA 0x140575d31  (cueva/stub)
```

En `captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl:21,34` hay dos solicitudes `hero_mastery_detail_info` con `hero_id:0`. En `:22-23,35-36` el servidor contesta con `1002`. Esto explica que Maestría se vea mientras el valor local usado para construir la solicitud sigue siendo cero.

Maestría toma ese valor directamente de `Collection_Hero+0x284`: `0x141934fef` ejecuta `LEA RCX,[RDI+0x284]`. El receptor original de selección `0x141935780` escribe ese campo en `0x1419357a9` con `MOV [RDI+0x284],RBX` al recibir `+0x378`.

## 2. Causa estática del fallo del parche actual

### 2.1 El hook puede no ejecutarse

La secuencia original es:

```text
0x141934f3f  CMP qword ptr [RAX],0     ; pending +0x28
0x141934f43  JNZ 0x141934f54
0x141934f45  MOV RDX,[RDI+0x284]
0x141934f4c  MOV RCX,RBX
0x141934f4f  CALL <stub actual>
```

Si pending es distinto de cero, el salto de `0x141934f43` omite por completo el hook. Un pending dirigido que todavía no fue copiado al widget conserva entonces `Collection_Hero+0x284=0`.

### 2.2 El guard de selected suprime el broadcast necesario

El stub instalado empieza así:

```text
0x140575d35  CALL 0x141501e00
0x140575d3a  CMP qword ptr [RBX+0x30],0
0x140575d3f  JNE 0x140575d81
0x140575d45  CMP qword ptr [RDI+0x284],0
0x140575d4d  JNE 0x140575d81
```

`InventoryClientData+0x30` y `Collection_Hero+0x284` son campos independientes. Si el primero conserva un héroe y el segundo está en cero, el stub retorna sin emitir `+0x378`; por tanto, no ejecuta el receptor que podría reponer el widget.

### 2.3 El pending queda necesariamente en cero en la rama automática

`0x141501e00` es solamente:

```text
MOV qword ptr [RCX+0x28],RDX
RET
```

Para llegar a la parte automática del stub antiguo, su guard exige `Collection_Hero+0x284=0`. Como `RDX` se cargó desde ese campo antes del call, el primer call replayado escribe necesariamente `InventoryClientData+0x28=0`.

Después, el stub llama al helper y a `FUN_141938f80`, pero no vuelve a llamar a `0x141501e00`. El bloque original `0x14193907c–0x1419390e3` emite `+0x378` y fija `+0x30`; no escribe `+0x28`. Por tanto, incluso una ejecución que alcance el broadcast deja pending en cero durante el refresco inmediato.

Vista demuestra ese consumo en `0x14197f7f6`: llama a `0x140e934f0`, cuyo primer instrucción es `MOV RAX,[RCX+0x28]`, y sale por `0x14197f806` si no obtiene un héroe válido. Aspectos y Gesto usan el mismo estado común en sus rutas ya documentadas.

### 2.4 La apertura completa añade guards y reset

`FUN_141938f80` ejecuta antes de seleccionar:

```text
0x141938fdb  CALL 0x1414f7720
0x141938ff5  CALL 0x1414df2a0
0x141938ffa  CMP byte ptr [RAX+0x50],BL
0x141938ffd  JNE 0x141939111
```

`FUN_1414f7720` ejecuta `MOV [RBX+0x30],0` en `0x1414f7736` y escribe `+0x38` en `0x1414f777f`. El helper previo del stub no garantiza que la apertura completa alcance su bloque de selección. Estas operaciones no son necesarias para restablecer el héroe común.

Las instrucciones y bytes de estas afirmaciones están concentrados en `cause-evidence.tsv`.

## 3. Candidato corregido

### Nuevo punto de enganche

Se sustituye el call original al getter, antes de leer pending:

```text
0x141934f22  MOV RCX,RDI
0x141934f25  CALL 0x1414ddc50
0x141934f2a  MOV RBX,RAX
```

El stub replaya `0x1414ddc50`, conserva su resultado en `RBX` y devuelve `RAX=RBX` en todas las salidas. Retorna a `0x141934f2a`, donde el código original espera exactamente ese resultado.

### Algoritmo

```text
inventory = original_getter(Collection_Hero)       // call replayado
if inventory == 0: return inventory
if Collection_Hero+0x284 != 0: return inventory   // selección manual intacta
list = Collection_Hero+0x2d8
if list == 0: return inventory

hero = pending inventory+0x28                      // apertura dirigida
if hero == 0: hero = list+0x278                    // selección conservada en la lista
if hero == 0: hero = inventory+0x30                // selección almacenada
if hero == 0: hero = FUN_14194ef00(list)           // primer HeroID real
if hero == 0: return inventory

FUN_141501e00(inventory, hero)                     // pending
owner = FUN_1414e1050(Collection_Hero)
FUN_1414d3b90(owner+0x378, hero)                   // receptor actualiza widget/vista
FUN_141500c20(inventory, hero)                     // selected
return inventory
```

El helper `FUN_14194ef00` recupera el `HeroID` del primer slot real (`slot+0x264`) y valida su clase. No se introduce `1002` ni ningún otro identificador constante.

### Conservación de selección manual y replay

- `Collection_Hero+0x284 != 0` produce salida inmediata. La continuación original lee pending y, si estaba vacío, ejecuta el call original `0x141501e00` restaurado en `0x141934f4f`.
- Un pending dirigido tiene prioridad cuando el widget está en cero; se publica mediante el delegate original en vez de quedar omitido por el salto de `0x141934f43`.
- `list+0x278` y después `InventoryClientData+0x30` conservan selecciones previas antes de recurrir al primer slot.
- Tras una autoselección, el getter original de `0x141934f3a` lee el pending ya escrito por el stub. El salto original a `0x141934f54` evita una segunda escritura redundante; el setter ejecutado en el stub es la misma función original.
- El call sobrescrito en el nuevo hook, `0x1414ddc50`, se replaya como primera llamada del stub y su resultado se restaura en `RAX`.

## 4. Bytes aplicables

| Operación | Raw | VA | Original/actual | Candidato | Continuación |
|---|---:|---:|---|---|---|
| Nuevo hook | `0x1934525` | `0x141934f25` | `E8 26 8D BA FF` | `E8 07 0E C4 FE` | `0x141934f2a` |
| Restaurar hook viejo en actualización in-place | `0x193454f` | `0x141934f4f` | `E8 DD 0D C4 FE` | `E8 AC CE BC FF` | `0x141934f54` |
| Stub | `0x575331` | `0x140575d31` | cueva original `CC`; stub actual de 85 bytes | 218 bytes de `stub.hex` | `RET` a `0x141934f2a` |

Al generar desde el original, `0x141934f4f` ya contiene `E8 AC CE BC FF`; la restauración explícita sólo es necesaria al transformar la variante actualmente instalada.

Los 218 bytes canónicos están en `stub.hex`; `layout.tsv` desglosa cada instrucción con offset y VA. Los calls son:

| Sitio | Bytes | Destino |
|---|---|---:|
| `0x140575d35` | `E8 16 7F F6 00` | `0x1414ddc50` |
| `0x140575dbf` | `E8 3C 91 3D 01` | `0x14194ef00` |
| `0x140575dd8` | `E8 23 C0 F8 00` | `0x141501e00` |
| `0x140575de0` | `E8 6B B2 F6 00` | `0x1414e1050` |
| `0x140575df1` | `E8 9A DD F5 00` | `0x1414d3b90` |
| `0x140575dfe` | `E8 1D AE F8 00` | `0x141500c20` |

Todos los saltos internos resueltos están en `relocations.tsv`. El epílogo es:

```text
0x140575e03  48 8B C3     MOV RAX,RBX
0x140575e06  48 83 C4 28  ADD RSP,0x28
0x140575e0a  C3           RET
```

## 5. ABI Windows x64 y stack

- En el sitio nuevo, `RDI=Collection_Hero` y `RCX=RDI`. El getter replayado no necesita otros argumentos.
- El call del hook entra al stub con `RSP mod 16 = 8`. `SUB RSP,0x28` deja `RSP mod 16 = 0` antes de todos los calls.
- `[RSP+0x00..0x1f]` es shadow space. `[RSP+0x20]` es el local de ocho bytes para el HeroID y está fuera del shadow space.
- `RBX` recibe el resultado del getter, exactamente el valor que el `MOV RBX,RAX` original de `0x141934f2a` espera asignar. Las funciones originales llamadas preservan `RBX`, `RDI` y `RSI` según la ABI.
- `MOV RAX,RBX` en el epílogo restaura el resultado del getter incluso después de los calls del delegate. `ADD RSP,0x28; RET` devuelve el stack intacto a `0x141934f2a`.
- La continuación vuelve a cargar sus argumentos volátiles; no depende de `RCX/RDX/R8/R9` ni de flags anteriores al getter original.

## 6. Cueva

- El ejecutable original contiene **719 bytes `CC` consecutivos** desde raw `0x575331`.
- El cliente actual contiene los 85 bytes antiguos seguidos de **634 bytes `CC`**; el resto de la cueva sigue disponible.
- El candidato usa 218 bytes y deja 501 bytes de margen dentro de la cueva validada.
- La sección que contiene ambos hooks y la cueva tiene `IMAGE_SCN_MEM_EXECUTE`.
- Se conserva la validación previa de cero referencias en `agent-hero-selection/runtime-default/fix/raw-cave-validation/references-575d31.tsv`.

## 7. Verificación realizada

### Bytes del binario y hash

`binary-verification.tsv` registra como `ok`:

- SHA-256 actual exacto.
- Conversiones raw→VA y permisos ejecutables.
- Bytes originales en ambos sitios de hook.
- 719 bytes `CC` originales.
- Hook/stub antiguos instalados y cola `CC` para el caso in-place.
- Capacidad `218 <= 719`.

El SHA-256 de Steam se repitió después del análisis y sigue siendo `64f976…ede1d641`.

### Desensamblado independiente

Se creó temporalmente un objeto COFF con los 218 bytes bajo `server/target`; `dumpbin /disasm` reconoció todas las instrucciones y saltos previstos. El objeto y los generadores temporales se eliminan tras la entrega.

### Ghidra

Comando ejecutado:

```text
analyzeHeadless.bat C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel
  -process ParagonClient-Win64-Shipping.exe
  -noanalysis -readOnly
  -scriptPath C:/Users/Pablo/overprime-revival/server/target/agent-selection-hook-fix-probe
  -postScript ValidateSelectionHookFix
    C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-hook-fix
    C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-hook-fix/stub.hex
```

Resultado: `ghidra-summary.tsv` = `ok`. `ghidra-disassembly.tsv` contiene las 47 líneas de hook/stub. El validador escribió los bytes sólo en la memoria transient del proyecto para desensamblarlos; Ghidra terminó con `Discarding changes to the following read-only file`.

### Hash de la salida candidata in-place

Sin escribir un ejecutable, se sustituyeron los bytes en una copia en memoria de la base actual. Resultado:

```text
Base:      64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641
Candidato: 005b3bac6b147a4ef1088e32ff4d9354e3631900c768164369f92bf0f84ac104
```

Cambian 209 posiciones, todas dentro del nuevo hook, la restauración del hook viejo y el stub. Los rangos exactos están en `candidate-sha256.tsv`. Este hash es aplicable a una actualización de esa base exacta con ningún otro cambio.

## 8. Plan para el orquestador

1. Sustituir la variante de `--collection-auto-select` por el hook `0x1934525` y el stub de `stub.hex`; mantener `0x141934f4f` con sus bytes originales al parchear desde el original.
2. Para una actualización in-place de SHA `64f976…ede1d641`, exigir primero los bytes actuales documentados, restaurar `0x193454f` a `E8 AC CE BC FF`, escribir el nuevo hook y escribir los 218 bytes del stub.
3. Verificar después de escribir: nuevo hook, call antiguo original, stub completo, destino `0x140575d31` y continuación `0x141934f2a`.
4. Si la salida parte de la base actual sin otros cambios, comprobar SHA-256 `005b3bac…ac104`.
5. La prueba del usuario debe cubrir apertura inicial de Vista/Aspectos/Gesto/Maestría, cambio manual a otro héroe, cambio de pestañas y reapertura. Las nuevas solicitudes de Maestría deben usar el héroe local elegido; una selección manual posterior debe permanecer tras cambiar de pestaña.

No se modificó `server/src/bin/patch_client.rs`, ningún ejecutable ni las respuestas del servidor. No se ejecutó Paragon/UI. El candidato está verificado estáticamente; su efecto visual requiere esa prueba.

## 9. Artefactos

- `INFORME.md`: causa, candidato, ABI, integración y verificación.
- `patch.tsv`: operaciones raw/VA y continuaciones.
- `stub.hex`: 218 bytes canónicos.
- `layout.tsv`: instrucciones, offsets y bytes del stub.
- `relocations.tsv`: calls y saltos resueltos.
- `ghidra-disassembly.tsv`, `ghidra-summary.tsv`: validación Ghidra read-only.
- `binary-verification.tsv`: hashes, mappings, cave y bytes instalados.
- `candidate-sha256.tsv`: hash esperado y rangos modificados para la base actual.
- `cause-evidence.tsv`: evidencia estática de cada afirmación causal y líneas de captura.
