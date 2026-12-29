# Framing RPC de ActorChannel

## Resultado

Una RPC inmediata se escribe como un bloque de campo dentro de un bloque de contenido de actor. Ambos niveles tienen longitud en bits. El handle del bloque interno identifica metadatos de la función; no hay un bit independiente que marque «RPC» ni un nombre de `UFunction` en ese bloque.

El writer completo es `0x143773090` (wrapper `0x143773010`). Su camino de emisión coincide con la recepción `0x143587c20 -> 0x1435881c0 -> 0x1435b4b80 -> 0x1435b55c0`.

## Notación de bits

Todos los campos siguientes son consecutivos en el bitstream. No se inserta alineamiento a byte entre ellos.

`packed(u32)` ocupa grupos de 8 bits: bit 0 de continuación y bits 1..7 de datos, grupos de menos a más significativos, como máximo cinco para un `u32`.

```text
byteLógico = ((valor >> 7*k) & 0x7f) << 1 | (quedanMasGrupos ? 1 : 0)
valorDecodificado |= (byteLógico >> 1) << 7*k
```

«byteLógico» describe sus ocho bits antes de colocarlos en la posición actual; si ésta no está alineada, cruza bytes físicos. Los bits se escriben primero por el bit menos significativo del byte. Evidencia: `decompiled-packed/141d797f0.c:32-88`, `decompiled-writer/141d796b0.c:24-50` y `bit-masks.tsv` (`01 02 04 08 10 20 40 80`).

`SerializeInt(v,max)` es un entero acotado con codificación binaria adaptativa, no `packed`. Su writer está en `decompiled-param-framing/141d7b870.c`. Por tanto el ancho del handle no es una constante global.

## RPC inmediata: formato demostrado

```text
P: 1 bit                         // el writer RPC inmediato fija 0
A: 1 bit                         // 1 si target == ActorChannel.Actor
si A == 0:
    writeObject(target)          // writer virtual +0x130
    si IsServer():
        T: 1 bit                 // resultado de target virtual +0x1c8
        si T == 0:
            writeObject(target->qword_0x10)

packed(N)                        // tamaño en bits de innerBlock
innerBlock: N bits

innerBlock =
    H: SerializeInt(...)          // handle de la función/campo
    packed(M)                    // tamaño en bits de parameterPayload
    parameterPayload: M bits
```

Evidencia de escritura:

- `decompiled-rpc-entry/143773090.c:224-254`: crea el writer de parámetros, llama a `0x143597760`, envuelve con `0x143597650(...,0,...)` y envía por canal virtual `+0x2c8`.
- `decompiled-rpc-writer/143597760.c:17-46`: escribe `H`, `packed(M)` y copia exactamente `M` bits.
- `decompiled-writer/143597650.c:18-43`: escribe `P`, `A`, los objetos condicionales, `packed(N)` y copia exactamente `N` bits.

Evidencia de lectura:

- `decompiled-receiver-funclet/1435867f4.instructions.tsv:232-305`: llama a `0x143587c20`, lee `packed(N)`, crea el sub-reader y pasa el primer bit a `0x1435b4b80`.
- `analysis-game-transition/decompiled-actor-content/143587c20.c:41-83`: lee `P`, `A` y el objeto cuando corresponde.
- `analysis-actor-bootstrap/decompiled-replication-content/1435881c0.c:24-52`: lee `H`, `packed(M)` y construye el sub-reader del payload.
- `decompiled-writer/141d79d50.c:15-40`: el sub-reader tiene exactamente el tamaño indicado y el reader original consume esos bits.
- `analysis-game-transition/decompiled-replayout-receive/1435b55c0.c:154-157`: exige que la posición final sea igual al tamaño del sub-reader antes de ejecutar.

### Significado de P y ausencia de flag RPC

Hecho: `P=0` en una RPC inmediata. Si el primer bit recibido vale `1`, `0x1435b4b80` llama primero a `0x1438dae80` antes del bucle de bloques (`analysis-game-transition/decompiled-actor-content/1435b4b80.c:93-119`). La interpretación más directa es «hay payload inicial de propiedades»; ese nombre semántico es una inferencia, el comportamiento de la rama es un hecho.

`P` no selecciona RepLayout frente a NetField. Esa selección depende del bit 1 de flags en conexión `+0xa4`, comprobado por `0x1435881c0`, `0x1438db130` y `0x1438e04f0`.

Después, `H` resuelve una entrada de metadatos. `0x1435b4b80` distingue función/RPC de propiedad por esa entrada (`:139-169` y `:273-301`), sin consumir otro flag RPC del stream. `0x1435b55c0` resuelve la `UFunction` y obtiene su layout.

## Valores exactos del handle H

RepLayout, rama normal:

```text
H = metadata->int_0x10
max = fieldCache->int_0x0 + fieldCache->int_0x28 + 1
```

El receptor busca el tramo cuyo rango contiene `H` y calcula la entrada de 0x20 bytes. Evidencia: `decompiled-rpc-writer/143597760.c:18-21,42` y `analysis-actor-bootstrap/decompiled-replication-content/1435881c0.c:27-44`.

NetField:

```text
H = índice 0-based dentro del NetFieldExportGroup
max = max(2, group->int_0x20)
```

El writer busca en el grupo la entrada cuyo handle coincide con `metadata->int_0x14` y asegura el export con `0x14377db90`. El receptor convierte el índice en el handle exportado y después en metadatos. Evidencia: `decompiled-rpc-writer/143597760.c:22-41` y `analysis-actor-bootstrap/decompiled-replication-content/1435881c0.c:58-105`.

`0x143768db0` sólo obtiene o crea/cachea el layout asociado a la `UFunction`; no añade bytes al stream (`decompiled-core/143768db0.c:22-71`).

## Delimitación de parámetros

### RepLayout

`0x1438e04f0` y `0x1438db130` son simétricos:

```text
para cada entrada de parámetro aplicable del layout:
    si el flag 0x20000 de la propiedad está activo:
        serializar el valor sin bit de presencia
    si no:
        present: 1 bit
        si present == 1:
            serializar los comandos/valor correspondientes
```

El writer calcula `present` mediante la comparación virtual de propiedad `+0x88`; el receptor inicializa primero el almacenamiento de parámetros. No hay una longitud por parámetro: cada serializador y el layout determinan su fin, y `M` delimita el conjunto completo.

Evidencia: `decompiled-rpc-writer/1438e04f0.c:30-77`, `decompiled-core/1438db130.c:41-64,84-177` y `decompiled-param-framing/1438e34f0.c`.

### NetField, modo normal sin marcas de depuración

```text
debugBit: 1 bit                  // el writer toma (_DAT_1462c3310 == 1); el receptor RPC salta 1 bit
repetir:
    h: packed(u32)               // cmdIndex + 1
    si h == 0: terminar
    packed(n)
    fieldPayload: n bits
```

Evidencia: `decompiled-callers/1438e07b0.c:42-48,100-118`, `decompiled-param-framing/1438e0a20.c:78-149`, `decompiled-core/1438db130.c:186-225` y `decompiled-core/1438db860.c:44-83,173-190`.

## RPC encolada y flags del bunch

En la rama encolada, `0x143773090` escribe primero `innerBlock` y `0x143587bf0` copia sus bits a la cola del replicator. Después `0x1435b7a70` los anexa al payload de contenido y `0x143597650` añade la envoltura exterior. Por eso el writer encolado no duplica `P/A/N` en el momento de encolar.

Evidencia: `decompiled-rpc-entry/143773090.c:229-254`, `decompiled-rpc-writer/143587bf0.c:20-107` y `decompiled-core/1435b7a70.c:97-117`.

El flag `0x80` de `UFunction+0xb0` activa el flag interno fiable `0x10` del `FOutBunch` (`decompiled-rpc-entry/143773090.c:133-137`). El flag `0x4000` interviene en la decisión de encolar (`:229-247`). Estos flags no son campos adicionales de `parameterPayload`.

## Queda sin determinar

- Handles numéricos, bases, tamaños de layout y exports de cualquier RPC concreta del juego; requieren los metadatos/cache de esa clase y función.
- Nombres de RPC y argumentos concretos. No se ha generado un vector binario de juego.
- La codificación interna de cada tipo de parámetro y todos los casos de arrays/grupos anidados; pertenece al RepLayout/NetField general.
- Todas las ramas de recuperación de objetos no resueltos en `0x143587c20`. Para `A=1` no aparecen.
- Compatibilidad receptora del modo NetField con `debugBit=1`: el writer inserta marcas `0xABADF00D`, pero la rama RPC receptora examinada salta el bit y pasa el modo normal; no se demostró simetría para esas marcas.

## Verificación

Análisis exclusivamente con `analyzeHeadless -noanalysis -readOnly` sobre `OverprimeQuick`. Las funciones principales quedaron con estado `ok` en los `summary.tsv` de `rpc-research/`. Los rangos que `.pdata` presenta como funclets están exportados y etiquetados expresamente como `funclet`; no se usó análisis global. No se ejecutó Paragon ni se modificaron el ejecutable, Rust o `analysis-actor-bootstrap/INFORME.md`.
