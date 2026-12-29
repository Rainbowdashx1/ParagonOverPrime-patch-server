# Referencia de `Round Handler` para RPC de ActorChannel

## Conclusión

`Round Handler` se referencia como subobjeto dentro del **mismo ActorChannel de GameState**. No requiere abrir otro canal. Para una instancia default ya creada, la ruta normal es:

1. GameState existe en cliente y su `NetGUID` local está asociado al canal de actor.
2. PackageMap exporta el componente con outer = GameState y nombre relativo `Round Handler` antes de la referencia de contenido.
3. La RPC usa `P=0`, `A=0`, `packed(componentNetGUID)`, `stable=1`, sin referencia de clase, seguida del bloque con handle 17/max27.

No se encontró un requisito de enviar antes un bloque de propiedades de `RoundStatus`. El replicator del subobjeto se crea bajo demanda.

## 1. Canal e inicialización

`0x143773090` recibe el ActorChannel y el target como argumentos separados. En la ruta inmediata llama a `0x143586780`, escribe el contenido y lo envía por ese mismo canal (`rpc-research/decompiled-rpc-entry/143773090.c:224-255`). No hay creación de canal en este camino.

`0x143586780` sólo asegura un replicator para el subobjeto cuando el driver es servidor (`component-research/decompiled-subobjects/143586780.c:12-17`). `0x14357d4f0` busca o crea ese replicator y lo registra en el canal (`component-research/decompiled-subobjects/14357d4f0.c:24-50,84-128`). Estas funciones no escriben un bloque de inicialización al stream.

En recepción, `0x143587c20` resuelve el objeto mediante PackageMap cuando `A=0`; después `0x14357d4f0` obtiene su replicator y `0x1435b4b80` procesa propiedades/RPC. Por tanto la RPC puede ser el primer contenido del subobjeto, pero el actor y la instancia default del componente deben existir y el componente debe poder resolverse. Con `stable=1`, una referencia no resuelta no puede arreglarse pidiendo la clase en esa cabecera.

Secuencia recomendada para el escenario local:

```text
open/mapeo de GameState en canal 2, NetGUID 2
export NetGUID del componente, outer 2
RPC fiable en canal 2
```

## 2. Path, outer y NetGUID

El nombre de instancia es exactamente **`Round Handler`**, con espacio. `RoundHandlerComponent` es el nombre de la propiedad del CDO, no el nombre del objeto exportado.

En NewAgora, la propiedad del CDO apunta al export 10. Ese export es `Round Handler`, clase `OPRoundHandlerComponent`, outer `Default__OP_GameStateBP_NewAgora_C`:

- `analysis-game-transition/OP_GameStateBP_NewAgora-CDO-properties.tsv:4`
- `analysis-game-transition/OP_GameStateBP_NewAgora-exports.tsv:11`
- `analysis-game-transition/OP_GameStateBP_NewAgora-imports.tsv:16,36`

El path del arquetipo es:

```text
/Game/InGame/Core/GameMode/OP_GameStateBP_NewAgora.Default__OP_GameStateBP_NewAgora_C.Round Handler
```

El path completo de una instancia dinámica depende del nombre runtime de GameState y no está fijado por los assets. El protocolo no necesita inventarlo: `0x14376bdb0` escribe recursivamente el `NetGUID` del outer y después un `FString` con el nombre relativo del objeto (`analysis-actor-bootstrap/decompiled-netguid/14376bdb0.c:110-187`). Para el vector local basta `outer NetGUID=2` + `Round Handler`.

### Paridad

`0x143762390` asigna:

```text
NetGUID = (++contador[tipo]) * 2 | tipo
tipo = (target virtual +0x1d0 != 0)
```

Evidencia: `component-research/decompiled-subobjects/143762390.c:24-30`.

El virtual `+0x1d0` comprueba el nombre estable del outer y del propio objeto (`component-research/decompiled-guid-virtuals/141f241e0.c`). Por tanto:

- impar: nombre completo estable;
- par: nombre completo no estable;
- el valor numérico concreto procede de un contador runtime y puede elegirse localmente en una reconstrucción, manteniendo la paridad coherente.

Para el vector se elige explícitamente componente **4**, par y sintético, bajo el supuesto declarado de outer GameState dinámico/no estable. No es un GUID oficial. `0` es nulo y `1` tiene tratamiento especial; se evitan ambos.

## 3. `target+0x1c8` y clase en server→client

`0x143597650` ejecuta, cuando `A=0`:

```text
writeObject(target)
si IsServer():
    si target->virtual_1c8():
        writeBit(1)
    si no:
        writeBit(0)
        writeObject(target->qword_0x10)  // clase
```

Evidencia: `analysis-actor-bootstrap/rpc-research/decompiled-writer/143597650.c:23-36`.

La vtable de `UOPRoundHandlerComponent` y la de `UActorComponent` apuntan a `0x1434d2730` (`round-vtable-1c8.hex.tsv`, `parent-vtable-1c8.hex.tsv`). Esa función devuelve verdadero si `component+0x88 & 8` está activo; en otro caso exige que `UObject` considere estable el nombre y que `component+0x8c != 2` (`component-research/decompiled-name-stability/1434d2730.c:11-17`). La comprobación base de `UObject` está en `component-research/decompiled-uobject-name-stability/141f243a0.c:16-34`.

Para el default subobject no modificado del CDO, la conclusión es **`stable=1` y no se escribe la clase** en esta RPC server→client. Esto se apoya en la condición de default subobject y el constructor del componente, que inicializa `+0x8c=0` (`component-research/decompiled-constructors/143a878b0.c:37-38`). Si runtime cambia esos flags o el método de creación, manda el resultado del virtual.

## 4. `hasExports`, orden y fiabilidad

La referencia inline normal de un `NetGUID>1` escribe sólo `packed(NetGUID)`. Outer, nombre y flags de export se escriben en el stream de exports. `0x14377a690` escribe la referencia y encola el export para objetos con `+0x1c8` verdadero (`analysis-actor-bootstrap/decompiled-serializers/14377a690.c:49-84`).

El stream se procesa antes del contenido: `0x14358b7f0` llama a `0x1437749f0` cuando el bunch tiene exports (`analysis-actor-bootstrap/decompiled-flow/14358b7f0.c:18-36`). Su formato comienza:

```text
1 bit: 0 = exports NetGUID; 1 = exports NetField
si 0:
    u32 count
    count registros de export
```

Evidencia: `component-research/decompiled-exports/1437749f0.c:18-63`. El writer crea el export bunch con bit inicial 0 y reserva el `u32 count` (`analysis-actor-bootstrap/decompiled-netguid/143766c90.c:68-103`).

`0x14358f280` reúne los export bunches antes de añadir el bunch de actor a la lista de envío (`analysis-actor-bootstrap/final-validation/14358f280.c:84-99,166-171`). El envelope escribe `hasExports` desde `bunch+0xf5 & 1` (`analysis-actor-bootstrap/final-validation/143756670.c:40-44`). Por tanto la ruta real es export antes de contenido, no path inline dentro de `ActorContentBlock`.

La función tiene flags `0x44cc1`; contiene `0x80`, así que la RPC inmediata marca el bunch fiable (`rpc-research/decompiled-rpc-entry/143773090.c:133-137`). Al ser fiable no entra en la condición de encolado automático de `:229-247`.

En una ruta encolada explícita, `0x143587bf0` copia sólo los bits del bloque interno a la cola. La fiabilidad del envío posterior pertenece al bunch exterior que los replicará; no se guarda como flag dentro del payload RPC. El constructor del export bunch no marca fiable y `0x143766c90` activa `hasExports`; PackageMap gestiona su reexportación hasta confirmación.

## 5. Vectores sintéticos

Archivos:

- `synthetic-rpc-vectors.tsv`
- `synthetic-vector-validation.tsv`
- generador/verificador: `scripts/BuildSyntheticComponentVectors.java`

Supuestos explícitos: GameState=2, componente=4, outer dinámico/no estable, checksum de exports desactivado, contenido RepLayout, sin envelope de paquete. `Phase=0` y `Phase=1` son valores sintéticos para cubrir omisión y presencia del parámetro.

### Export, 209 bits

```text
bit 0                         // NetGUID exports
u32 1                         // un export de nivel superior
packed(4)                     // componente
u8 0x03                       // path presente + flag de GUID par
packed(2)                     // outer GameState
u8 0x02                       // sin path, GUID par; usa mapping existente
FString("Round Handler")     // int32 14 + 13 bytes ASCII + NUL
```

Hex, con padding final sólo para mostrar el último byte:

```text
02 00 00 00 10 06 08 04 1C 00 00 00 A4 DE EA DC C8 40 90 C2 DC C8 D8 CA E4 00 00
```

### Contenido RPC, `Phase=1`, 65 bits

```text
P=0: 1 bit
A=0: 1 bit
packed(4): 8 bits
stable=1: 1 bit
packed(N=46): 8 bits
inner:
    SerializeInt(17,27): 5 bits, emisión 1 0 0 0 1
    packed(M=33): 8 bits
    present=1: 1 bit
    Phase: int32 little-endian, 32 bits
```

```text
20 E4 8A 42 03 00 00 00 00
```

Para `Phase=0`, el parámetro se omite tras `present=0`: `M=1`, `N=14`, contenido total 33 bits. `IntProperty::Identical` devuelve verdadero al comparar cero con default nulo (`component-research/decompiled-int-property-leaf/141f4a970.c:5-11`); el serializador normal escribe cuatro bytes cuando el valor está presente (`component-research/decompiled-int-serialize-leaf/141f54fe0.c:13-25`).

```text
20 E4 88 02 00
```

El verificador lee ambos contenidos y el export, comprueba handle 17/max27, GUIDs, flags, nombre, longitudes y consumo exacto; los seis checks son `true`.

Estos hex no incluyen el envelope de ActorChannel ni el datagrama. Para el bunch RPC inmediato corresponde canal 2, fiable=1, sin open/close y el siguiente `ChSequence` runtime. Ese número de secuencia, el checksum opcional y el encabezado de paquete impiden presentar los hex como una captura completa oficial.

## Evidencia y límites

Todo se verificó con `analyzeHeadless -noanalysis -readOnly`. Las nuevas decompilaciones y salidas están bajo `analysis-actor-bootstrap/component-research/`. No se ejecutó Paragon ni se modificaron Rust, el ejecutable o `analysis-actor-bootstrap/INFORME.md`.
