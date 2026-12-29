# Apertura inicial de ActorChannel

## Resultado

El receiver de apertura es `0x143589f60` (`ActorChannel+0x290`) y su implementación de apertura es `0x1435867d0`, con el cuerpo encadenado en `0x1435867f4`. El writer de payload es `0x143779cb0` (`PackageMap+0x290`), llamado por `ReplicateActor` en `0x14358db20`. `0x14358ace0` ocupa el slot `+0x2a0` y procesa ACK; no es el receiver de apertura.

El primer bunch normal usa índice automático, `open=1`, `close=0`, `reliable=1`, `ChSequence=1`, `ChType=Actor` y `partial=0` si cabe completo. Con sólo Control en canal 0 y sin override de la definición, el allocador automático entrega canal 1. El cliente admite también otro índice libre declarado en el bunch.

Para aceptar la apertura no basta el envelope: `ActorNetGUID` debe resolver un actor existente o permitir crear uno. La rama de GUID par escribe nivel, clase y transformación inicial; la rama de GUID impar resuelve el actor y no escribe esos datos. Después de asignar el actor, el receptor permite que el payload termine sin propiedades ni RPC.

No se emite un vector binario concreto: el binario cliente no determina una combinación de `ActorNetGUID`, nivel, clase y estado de cache que produzca un actor real no nulo. El envelope, el orden del payload y las longitudes simbólicas sí quedan cerrados.

## 1. Identificación y vtables

### ActorChannel

El constructor `0x14356f210` instala la vtable `0x145396920`. Los punteros de `channel-region-pointers.tsv` fijan estos slots:

```text
+0x270  0x143582620  Init de ActorChannel
+0x290  0x143589f60  ReceivedBunch de ActorChannel
+0x2a0  0x14358ace0  procesamiento de ACK
+0x2c8  0x14358f280  SendBunch
+0x308  0x1435846a0  notificación ReceivedActor
```

`0x14358b7f0` realiza primero la ordenación fiable/parcial común. `0x14358b030` termina llamando al virtual `+0x290`, que en esta vtable es `0x143589f60`.

### PackageMap y writer

El constructor `0x14375ec60` instala la vtable `0x1453f06a8`. Sus slots demostrados son:

```text
+0x278  0x14377a690  serializa una referencia de objeto/NetGUID
+0x290  0x143779cb0  serializa la apertura de un actor
+0x2c8  0x143772820  comprueba exports pendientes
```

La conexión guarda este objeto en `Connection+0x68` (`0x14374e9a0`). El desensamblado `actor-open-write-disassembly.tsv` muestra los argumentos de la llamada de escritura en `0x14358e237..0x14358e24d`; `actor-receive-open-disassembly.tsv` muestra la llamada simétrica de lectura en `0x143586828..0x143586844`.

`ReplicateActor` tiene entry real `0x14358db20`: `replicate-unwind-db4d.tsv` y `replicate-unwind-dcc1.tsv` resuelven los funclets encadenados `0x14358db4d` y `0x14358dcc1` hasta ese entry.

## 2. Cómo se crea el canal

### Lado servidor

La ruta `0x1435b767c` obtiene el FName interno `0x66`, llama a `0x143742520` con flags `2` e índice `-1` (automático), y después asigna el actor. Otra ruta de creación, `0x143777ef7`, usa el mismo FName y flags.

`0x143742520` hace lo siguiente:

1. Si el índice es `-1`, llama a `0x14374a7c0`.
2. Obtiene el objeto de canal por `ChType` mediante `0x143769f50`.
3. Llama a `Channel+0x270` con `Connection`, índice y flags.
4. Instala el puntero en `Connection+0x1310[index]` y en la lista de canales.

El allocador `0x14374a7c0` toma el `DefaultChannelIndex` de la definición si no es `-1`; en otro caso empieza en 1 y avanza hasta encontrar un slot vacío. Por eso canal 1 es el valor de la plantilla cuando sólo existe Control 0.

El inicializador base `0x143582680` guarda conexión e índice y copia el bit 1 de flags al bit `0x1000` del canal. Flags `2` lo activan en el emisor: hay apertura pendiente. En la creación por recepción se pasan flags `1` (`0x143754637`), por lo que el canal recién creado no vuelve a abrirse.

### Emisión

`ReplicateActor` construye un `FOutBunch` en `0x14358e1c0..0x14358e1c8`; el `OR 4` seguido de desplazamiento 2 fija el bit interno fiable. En la primera apertura llama a `PackageMap+0x290` antes de replicar el contenido inicial.

`0x14358f280` pone el flag interno open, incrementa `OutReliable[channel]` y guarda ese número en el bunch. Los arrays se inicializan a cero en el constructor de conexión; por tanto el primer fiable del canal lleva `ChSequence=1`. Finalmente `0x143756670` escribe el envelope.

### Recepción

Cuando no existe el canal, el parser de `UNetConnection` crea el objeto según `ChType`, llama a su `+0x270` con flags `1`, lo instala en `Channels[index]` y entra en `0x14358b7f0`. La evidencia de instrucciones está en `../analysis-packet-framing/control-channel-received-init-disassembly.tsv` y el flujo en `../analysis-packet-framing/decompiled-datagram-boundaries/143752e00.c:1054-1109`.

En `0x1435867f4`, si `Channel->Actor==NULL`, se exige `open=1`; después se llama a `PackageMap+0x290`. Si el resultado es un actor no nulo y válido, `0x143591f90` lo guarda en `Channel+0x68`, registra la relación actor-canal y se llama a `Channel+0x308`. Si el resultado es nulo, la ruta `0x1435869a0` marca el canal con error y puede emitir el fallo por Control.

## 3. Envelope exacto del bunch

Todos los campos son consecutivos y LSB-first. No hay alineación a byte antes del payload. `packed` es `SerializeIntPacked`: cada grupo aporta 7 bits en los bits 1..7 del byte y el bit 0 es continuación.

Plantilla mínima no fragmentada, usando la forma literal de FName para no depender de la tabla hash moderna:

```text
 1 bit                    openOrClosePresent = 1
 1 bit                    open = 1
 1 bit                    close = 0
 1 bit                    dormant = 0             # mínimo; puede ser 1
 1 bit                    reliable = 1
 packed(channelIndex)     1 -> valor 0x02 de 8 bits
 1 bit                    hasExports = 0          # si todas las refs se resuelven
 1 bit                    hasMustBeMappedGUIDs = 0
 1 bit                    partial = 0
 10 bits                   ChSequence = 1, SerializeInt(0x400)
 1 bit                    FName.mappedFlag = 0
 FString                  longitud i32LE 6, bytes 41 63 74 6f 72 00
 u32LE                    FName.number = 0
 13 bits                   payloadBitLength = P, SerializeInt(1024*8)
 P bits                    payload
```

No aparecen `closeReason`, `partialInitial` ni `partialFinal`. `ChType` está presente porque `reliable || open`.

La parte anterior al payload mide **152 bits** en esta forma literal: 26 bits hasta `ChSequence`, 113 bits de FName literal y 13 bits de longitud. El bunch completo mide `152 + P` bits.

Si se usa la forma mapeada, FName es `1 bit 1 + packed(mappedIndex)` y el encabezado mide `40 + packedBits(mappedIndex) + P`. El índice interno `0x66` y el ID legacy Actor `2` identifican Actor dentro del binario, pero no se sustituyen por un índice de la tabla hash moderna sin demostrar esa entrada.

El desglose está en `envelope.tsv`.

## 4. Payload de apertura

### Prefijo opcional de exports

En el wrapper `0x143589f60`, `hasExports=1` hace leer antes de la apertura:

```text
u16 count
count x packed(NetGUID)
```

El wrapper resuelve o registra esos GUIDs para las dependencias del bunch. Con `hasExports=0` este prefijo no existe.

### Actor y spawn

Después, `0x143779cb0` serializa `ActorNetGUID` y lo guarda en `Channel+0x70`. Cada referencia empieza por `packed(NetGUID)`.

```text
Ref(ActorNetGUID)

si ActorNetGUID != 0 y (ActorNetGUID & 1) == 0:
    Ref(LevelNetGUID)
    si Connection+0x1358 > 4:
        Ref(ActorClassNetGUID)

    1 bit hasLocation
    si hasLocation: Location

    1 bit hasRotation
    si hasRotation: Rotation comprimida

    1 bit hasScale
    si hasScale: Scale

    1 bit hasVelocity
    si hasVelocity: Velocity

initialContent: propiedades/RPC hasta completar payloadBitLength
```

El orden de transformación es Location, Rotation, Scale y Velocity. Los helpers `0x1437600b0` escriben el bit de presencia de cada vector y restauran el valor por defecto cuando vale cero. La codificación de un vector presente depende de la versión del archivo y de las opciones de cuantización; no se necesita para el payload mínimo con flags a cero.

Para un GUID impar no se emiten nivel, clase ni transformación: el GUID debe resolver el actor existente. Para un GUID par, el actor puede resolverse previamente o crearse. La creación exige que nivel y clase produzcan objetos válidos; el código comprueba la clase de actor y llama al spawn del mundo. Un GUID cero o una referencia que termina sin actor sigue la ruta de fallo.

### Referencias de paquete

Para una referencia ya representable por GUID, el caso normal es sólo `packed(NetGUID)`. Las rutas de default object/export demostradas en `0x14376bdb0` y `0x14376b100` añaden:

```text
packed(NetGUID)
si NetGUID == 1 o modo export:
    u8 flags
    si flags & 1:
        Ref(OuterNetGUID)
        FString path
        si flags & 4:
            u32 networkChecksum
```

El bit 1 de flags participa en el estado de paquete/cache; no hace falta fijarle una semántica adicional para el caso mínimo mapeado. `references.tsv` separa este formato del prefijo `u16 + GUID[]`.

El generador auxiliar `0x143766c90` crea exports con un bit inicial cero, un placeholder de contador `u32` y registros de referencia. `0x143767750` guarda la posición final, vuelve al inicio y reescribe ese mismo bit y el contador; no añade un terminador extra. `0x143575ec0` y `0x143761a80` transfieren los bunches auxiliares a la cola de salida.

La recepción queda fijada por `0x14358b7f0`: cuando el bunch tiene exports de PackageMap llama a `0x1437749f0` antes del procesamiento del actor. Para bit inicial cero, el receptor lee `u32 count`, exige `count <= 2048` y decodifica exactamente `count` referencias recursivas mediante `0x14376b100`, activando temporalmente el modo export (`analysis-game-transition/decompiled-export-bunch-reader/1437749f0.c`). El bit inicial uno entra en `0x1437743b0`, un grupo distinto de exports `NetField`; ese caso no se mezcla con el formato NetGUID anterior.

`server/src/unreal.rs` implementa la referencia mapeada, el formato export recursivo, checksum opcional, límite de anidación 16 y el stream NetGUID de bit inicial cero. Seis vectores generados dentro de Ghidra están en `analysis-game-transition/net-guid-vectors.tsv`; el generador es `analysis-game-transition/scripts/ExportNetGuidVectors.java`. La integración de la apertura de ActorChannel está descrita en la sección 12 y el codec básico de grupos NetField, en la sección 14. Los mappings concretos de NetField y las propiedades reales siguen pendientes.

## 5. Datos mínimos para aceptación

La apertura queda aceptada a nivel de canal/actor cuando se cumplen estas condiciones:

1. Canal e índice válidos, `ChType=Actor`, secuencia fiable esperada y longitudes sin overflow.
2. `open=1`, `close=0`; para el caso no fragmentado, `partial=0`.
3. `ActorNetGUID` distinto de cero y resoluble, o datos de spawn que devuelvan un actor no nulo.
4. Si es GUID par: nivel y clase válidos, seguidos de los cuatro flags y sus valores opcionales.
5. Exports y referencias de paquete suficientes para resolver los objetos que no estén ya mapeados.
6. `SetChannelActor` y la notificación `ReceivedActor` se completan sin error de lectura.

El caso mínimo de actor ya resuelto tiene `P = packedBits(ActorNetGUID)`. El caso mínimo de spawn con las tres referencias directas y sin transformación tiene:

```text
P = packedBits(ActorNetGUID)
  + packedBits(LevelNetGUID)
  + packedBits(ActorClassNetGUID)
  + 4
```

Si cada GUID cupiese en un grupo packed, serían 8 y 28 bits respectivamente. Estas cifras describen el layout condicionado; no prueban que GUIDs arbitrarios se resuelvan.

Tras la apertura, `0x1435867d0` comprueba `AtEnd` antes de cada elemento de contenido. Con `payloadBitLength` agotado sale sin exigir una propiedad o RPC adicional. Esto demuestra aceptación del canal y asignación del actor; las propiedades necesarias para una clase concreta o para continuar el juego dependen de esa clase.

## 6. Evidencia y verificación

Tablas principales:

- `envelope.tsv`: orden y tamaños del bunch.
- `payload.tsv`: payload mínimo y condiciones.
- `references.tsv`: NetGUIDs, pathnames, checksums y exports.
- `channel-lifecycle.tsv`: creación, emisión, recepción y asignación.
- `indeterminates.tsv`: valores no demostrados.
- `verification.tsv`: comprobaciones finales.

Desensamblados clave:

- `create-actor-disassembly.tsv`
- `actor-open-write-disassembly.tsv`
- `actor-receive-open-disassembly.tsv`

Decompilaciones principales: `final-validation/`, con apoyo en `decompiled-core/`, `decompiled-flow/`, `decompiled-netguid/`, `decompiled-exports/` y `decompiled-serializers/`. Los rangos proceden de `.pdata`; no se ejecutó autoanálisis general.

Validación final: 15 solicitudes de decompilación, 15 resultados `ok`, con `analyzeHeadless -noanalysis -readOnly`. No se ejecutó el juego, no se descargó contenido y no se modificaron ejecutables ni Rust.

## 7. Acceso offline a los paquetes del mapa

El análisis posterior localizó el contenido en `pakchunk0-WindowsClient.pak`, versión 11, con índice cifrado y GUID cero. La función `0x141a058d0` devuelve la clave estática de 32 bytes; `0x141d19810` configura AES-256 y procesa bloques de 16 bytes. El script `analysis-game-transition/scripts/DecryptPakIndex.java` descifra los índices mediante AES-256-ECB dentro de Ghidra y verifica sus SHA-1 antes de interpretarlos.

Los resultados en `pak-index-decrypted.tsv` confirman ambos hashes, punto de montaje `../../../`, 135882 archivos y 3868 directorios. El directorio completo se leyó con el mismo total exacto de archivos. `pak-monolith-files.tsv` conserva las rutas que contienen ese identificador y `pak-map-files.tsv` enumera los 59 `.umap` disponibles. Ningún `.umap` contiene literalmente `Monolith`. La selección de mapa `0x14198e1a0` distingue `3 -> LV_Agolith_P` y `101 -> Monolith`, y el fallback `0x1414dbac0` devuelve `LV_Agolith_P`. La ruta normal de esta instalación usa `LV_Agolith_P`; los mapas de tutorial y otros modos quedan pendientes de su propia selección.

## 8. Objetos reales recuperados de `LV_Agolith_P`

El decoder `0x1432f0a20` permitió extraer `LV_Agolith_P.umap`: un bloque zlib de 15179 bytes que produce 55807 bytes y comienza con el magic `0x9E2A83C1`. La extracción y sus campos están verificados en `analysis-game-transition/pak-index-decrypted.tsv`.

`analysis-game-transition/scripts/InspectUnrealPackage.java` recuperó 704 nombres, 225 imports y 212 exports. La tabla de nombres usa `FString` seguido de cuatro bytes de hash; los exports tienen stride 104. La tabla de nombres termina exactamente donde comienzan los imports y la tabla de imports donde comienzan los exports. `ResolvePackageObjects.java` resolvió las rutas en `LV_Agolith_P-objects.tsv`.

El actor `WorldSettings` existe con ruta `/Game/Maps/Agolith/LV_Agolith_P.LV_Agolith_P:PersistentLevel.WorldSettings` y clase `/Script/Engine.WorldSettings`. También se recuperaron `PersistentLevel`, diez `Point_PlayerSpawn` y el resto de actores del nivel con sus clases. Estos datos proporcionan paths reales para exports NetGUID; los GUIDs numéricos asignados por el servidor original y el primer actor que enviaba siguen sin determinarse. Las propiedades serializadas en el `.uexp` todavía no se han reconstruido.

## 9. Primera apertura local de `WorldSettings`

El asignador `0x143762390` separa dos contadores en `NetGuidCache+0xa0/+0xa4`: incrementa el seleccionado y calcula `GUID = contador*2 | tipo`; los GUIDs pares corresponden a objetos dinámicos y los impares a nombres estables. Después de asignar el objeto consulta recursivamente su outer (`decompiled-netguid-allocator/143762390.c`).

La implementación local inicia la cadena de `WorldSettings` con actor `3`, nivel `5`, mundo `7` y paquete `9`. Las rutas son las recuperadas del mapa, con flag de path y sin checksum opcional. Estos valores son la asignación inicial de esta implementación, no una captura de los GUIDs del servidor oficial.

Tras `NMT_Join`, `server/src/game.rs` envía un ActorChannel 1 fiable con `ChSequence=1`, flag de exports, el stream recursivo y la referencia estática del actor. No envía nivel/clase/transformaciones de spawn porque el GUID es impar. Los reintentos de Join reutilizan el mismo payload y secuencia, actualizando el ACK del paquete entrante. Una sonda UDP completó Hello, Login, Netspeed y Join, verificó los cuatro mappings y comprobó la retransmisión. La aceptación por el cliente real sigue pendiente.

## 10. `WorldSettings` y `GameMode` recuperados del `.uexp`

El extractor de `analysis-game-transition/scripts/DecryptPakIndex.java` reproduce los 19 bloques zlib de `LV_Agolith_P.uexp`, desde el offset codificado `2440760`, y produce 1.188.966 bytes. El resultado cubre los offsets seriales de los exports hasta el final de `WorldSettings`.

`InspectObjectProperties.java` decodificó cuatro propiedades de `WorldSettings`: `NavigationSystemConfig`, `KillZ`, `DefaultGameMode` y `BookmarkArray`. `DefaultGameMode` es un `ObjectProperty` con índice `-12`, que corresponde al import 11 `OP_GameMode_NewAgora_C`. Su outer es el paquete `/Game/InGame/Core/GameMode/OP_GameMode_NewAgora`, por lo que la clase exacta es:

```text
/Game/InGame/Core/GameMode/OP_GameMode_NewAgora.OP_GameMode_NewAgora_C
```

La evidencia está en `WorldSettings-properties.tsv` y `WorldSettings-object.tsv`. El mapa también importa `/Game/InGame/Core/PlayerController/OP_PlayerControllerBP.OP_PlayerControllerBP_C`. Los defaults del GameMode, su GameState y los actores dinámicos que deben crearse en el servidor todavía deben extraerse antes de implementarlos.

## 11. Defaults de GameMode, GameState y PlayerController

El extractor también reproduce el cifrado de contenido de los assets: AES-256 por bloques alineados a 16 bytes antes de zlib. `OP_GameMode_NewAgora.uasset` quedó validado con magic Unreal y 4364 bytes.

El CDO `Default__OP_GameMode_NewAgora_C` contiene `GameStateClass=-3`, que resuelve al import 2 y fija:

```text
/Game/InGame/Core/GameMode/OP_GameStateBP_NewAgora.OP_GameStateBP_NewAgora_C
```

La superclase `OP_BattleGameModeBP_C` aporta el resto de defaults. Su CDO contiene `PlayerControllerClass=-13` y `PlayerStateClass=-12`, correspondientes a:

```text
/Game/InGame/Core/PlayerController/OP_PlayerControllerBP.OP_PlayerControllerBP_C
/Game/InGame/Core/GameMode/OP_PlayerStateBP.OP_PlayerStateBP_C
```

También fija `GameSessionClass`, `SpectatorClass` y `ReplaySpectatorPlayerControllerClass`. Las evidencias están en `OP_GameMode_NewAgora-CDO-properties.tsv` y `OP_BattleGameModeBP-CDO-properties.tsv`. Estas clases y rutas ya no son suposiciones; la creación dinámica, el orden de replicación y las propiedades iniciales de sus instancias siguen pendientes.

## 12. Spawns iniciales PC → GameState → WorldSettings

La revisión de `UNetConnection::ReceivedPacket` muestra que crear un canal desconocido antes de asignar PlayerController puede seguir la rama de cierre (`analysis-packet-framing/decompiled/143752f07.c:797-823,931-956`). Por ello, la implementación envía primero PlayerController y no abre WorldSettings como primer actor.

El plan local usa estos mappings, sin atribuirlos al servidor oficial:

```text
canal 1  PlayerController dinámico 4, clase 15, paquete 17
canal 2  GameState dinámico 2, clase 11, paquete 13
canal 3  WorldSettings estático 3, nivel 5, mundo 7, paquete 9
```

El primer bunch exporta también la cadena del nivel 5 antes del spawn de PlayerController; así los dos actores dinámicos pueden resolver su nivel. Las rutas de clase son las recuperadas de los CDO. Cada canal usa `ChSequence=1`, flag de exports y cuatro flags de transformación a cero. `server/src/unreal.rs` codifica y decodifica el payload dinámico y concatena los tres bunches en un datagrama; `server/src/game.rs` reutiliza el plan completo en reintentos de Join.

La sonda UDP verificó los tres canales, GUIDs, clases, paths, orden, nivel previo y retransmisión. `cargo test --offline` y `cargo build --offline` pasan. Falta verificar la aceptación por el cliente y reconstruir propiedades/RPC; estos spawns sin contenido inicial no demuestran todavía una partida funcional.

## 13. Contenido de actores y defaults de GameState

El encabezado `0x143587c20` comienza con un bit que controla la rama inicial de propiedades y otro que selecciona actor u objeto serializado por PackageMap. La clasificación posterior entre propiedad y función depende del handle resuelto; el primer bit no selecciona RepLayout frente a NetField. El payload vacío ya implementado sigue siendo válido, pero todavía no se ha incorporado un bloque de contenido concreto a los spawns.

Los CDO de `OP_GameStateBP_NewAgora_C` y su padre `OP_GameStateBP_C` fueron extraídos y decodificados. Cada uno referencia 18 componentes por defecto: eventos, daño, ronda, unidades, habilidades, timers, spawns, volúmenes, waypoints, inventario, estadísticas y dirección, entre otros. La subclase fija:

```text
GameStartMinionActivationDelay       = 55.0
GameStartJungleMinionActivationDelay = 85.0
SendMatchDataToServerWhenEnd         = true
```

El padre deja `SendMatchDataToServerWhenEnd=false`. Ninguno de los CDO incluye `RoundStatus` ni `PlayerArray`; esos valores y los componentes replicados deberán mantenerse en runtime. La evidencia está en `OP_GameStateBP_NewAgora-CDO-properties.tsv` y `OP_GameStateBP-CDO-properties.tsv`. La serialización RepLayout de estos valores y las RPC siguen pendientes.

## 14. Codec básico de exports NetField

La rama con bit inicial uno de `0x1437749f0` entra en `0x1437743b0` cuando la conexión admite NetField. Allí se lee un `u32 count` y cada entrada contiene un `packed(groupNetGUID)` y un bit de path. Si el path está presente le siguen un `FString` y un `u32 fieldCount`; `0x14377b1e0` demuestra que ese entero dimensiona un array de campos de 20 bytes.

Cada campo se serializa mediante `0x14375faf0`: un byte de validez (`0` ausente, `1` presente), un `packed(handle)`, un `u32` cuyo significado permanece sin determinar y un FName de red. El receptor exige `0 <= handle < fieldCount`. El FName tiene un bit de mapeo; la forma literal lleva `FString + u32 number` y la mapeada un índice empaquetado. El emisor usa la tabla hasta `0x19a`; el receptor admite índices hasta `0x2be` (`0x141f14d90`).

`server/src/unreal.rs` ahora implementa `encode_net_field_exports` y `decode_net_field_exports`, con grupos, campos opcionales, índices y FName literales/mapeados. No se incorporaron estos exports a los spawns: todavía faltan los paths, layouts y contenido concretos de cada clase.

`analysis-game-transition/net-field-vectors.tsv` contiene dos vectores construidos dentro de Ghidra a partir de esos formatos: stream vacío de 33 bits y dos grupos con un campo válido y otro ausente, de 348 bits. Una sonda Rust temporal comparó ambos byte por byte, verificó igualdad estructural y consumo exacto con longitud real y padding, y rechazó siete variantes inválidas. Después se eliminó la sonda. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan. Los valores `G` y `RoundStatus` del vector son exclusivamente datos de prueba; no son un mapping recuperado del servidor oficial.

## 15. Encabezado común de contenido de actores

El emisor `0x143597650` y el receptor `0x143587c20` fijan el encabezado común. Primero se escribe un bit que controla la rama de payload inicial de propiedades y después un bit que indica si el objeto es el actor del canal. Para el actor no se escribe una referencia adicional. Para otro objeto se serializa su referencia NetGUID; en la rama de mundo/servidor, un bit adicional decide si se omite la clase (`1`) o se escribe su referencia (`0`). Finalmente se escribe `packed(payloadBitLength)` y exactamente esa cantidad de bits.

`server/src/unreal.rs` implementa `ActorContentBlock`, `ActorContentObject`, `encode_actor_content_block` y `decode_actor_content_block`. La referencia y sus exports reutilizan el codec NetGUID ya validado. El parámetro `include_object_class` selecciona explícitamente la rama de clase. El campo `has_property_payload` representa el primer bit sin usarlo como selector RepLayout/NetField. La longitud adicional leída por `ActorChannel` antes del sub-reader forma parte de la integración exterior y no se duplica en este bloque.

`analysis-actor-bootstrap/actor-content-vectors.tsv` contiene cuatro vectores derivados de Ghidra: actor con payload de propiedades, objeto con clase, objeto que omite la clase y objeto sin selección de clase. Una sonda temporal verificó bytes, longitudes de 13, 36, 19 y 23 bits, igualdad estructural, consumo exacto con padding, longitudes truncadas y combinaciones inválidas. Los GUIDs 42 y 84 y los payloads son datos sintéticos de prueba. El codec está verificado, pero los objetos reales, los comandos interiores y su integración en los spawns siguen pendientes.

## 16. Framing de comandos de replicación

El emisor `0x143597760` y el receptor `0x1435881c0` delimitan cada comando mediante un handle acotado, `packed(payloadBitLength)` y el payload exacto. En la rama RepLayout se usa `SerializeInt(handle, param_3[0] + param_3[10] + 1)`. En la rama NetField se usa el índice dentro del grupo con máximo `max(2, fieldCount)`; `0x14377db90` puede exportar el campo que falta antes de escribir el handle. El significado de los offsets del layout y los handles concretos de cada propiedad todavía no se asignan por intuición.

El primitivo `0x141d7b870` confirma el algoritmo LSB-first ya presente en `server/src/unreal.rs`: cada bit se emite mientras `mask + accumulated < maximum`; esto incluye handles de cero bits cuando el máximo es uno y codificaciones abreviadas para máximos no potencia de dos.

`ReplicationCommand`, `encode_replication_command` y `decode_replication_command` implementan el framing con `handle` y `handle_max` explícitos. No se han añadido comandos a los spawns porque todavía no se han recuperado los layouts reales.

`analysis-actor-bootstrap/replication-command-vectors.tsv` contiene tres vectores de Ghidra de 20, 9 y 9 bits: RepLayout con máximo 13, NetField con máximo 2 y máximo 1 con handle de cero bits. La sonda temporal comprobó bytes, roundtrip, padding y cinco errores de rango o truncado. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan; la sonda fue eliminada.

## 17. Metadatos nativos de `UOPRoundHandlerComponent`

El constructor `0x141bbc180` registra `/Script/Overprime` y el nombre en `0x144e3e802`, correspondiente a `OPRoundHandlerComponent`. Por tanto, el `RoundStatus` analizado pertenece a este componente y no directamente a `GameState`. El registrador `0x141f6a6f0` procesa 33 descriptores de propiedades desde el array de punteros `0x144e3e530` y 43 funciones desde `0x144e3dc70`.

`0x141f68a40` fija el descriptor de propiedad de 48 bytes: nombre, notificador, flags, tipo, flags de objeto, cantidad de elementos, offset y dato auxiliar. La tabla normalizada está en `round-handler-property-descriptors.tsv`; incluye propiedades replicadas y descriptores auxiliares anidados, por lo que su índice no se usa como handle de red. `round-handler-functions.tsv` conserva las 43 funciones con sus getters.

`RoundStatus` tiene tipo `0x1e` (enum), offset `0x1f8`, flags `0x0010000100000034` y notificador `OnRoundStateChanged_Event`. El constructor auxiliar `0x141aa5090` conduce al descriptor `ERoundStatus` en `0x145d7d800`. Sus 16 pares nombre/valor están en `round-status-enum-values.tsv`:

```text
0, 10, 15, 20, 25, 30, 35, 40, 45, 50, 60, 70, 80, 85, 90, 100
```

El serializador de enum `0x141e37e90`, para la versión de red usada por el cliente, limita el ancho por el tamaño de almacenamiento y por el máximo del enum. Máximo 100 exige 7 bits; no se envía necesariamente el byte completo.

La función `BroadcastSelectPositionPhaseStart`, descriptor `0x145dc98d0`, tiene flags `0x00044cc1`, almacenamiento de parámetros de 4 bytes y un parámetro `Phase` de tipo `int32`. `BroadcastPauseStatus_S2C_Reliable`, descriptor `0x145dc9880`, tiene flags `0x00024cc0` —incluido el flag fiable `0x80`— y parámetros `InState` (enum), `InValue` (int32) e `InPauser` (objeto), además de un descriptor auxiliar. Sus tablas están en `BroadcastSelectPositionPhaseStart-parameters.tsv` y `BroadcastPauseStatus-parameters.tsv`.

El writer RPC completo es `0x143773090`: no añade un bit independiente para distinguir RPC; el handle resuelve la `UFunction`. El análisis detallado está en `rpc-research/INFORME.md`. Los handles concretos de estas funciones y propiedades siguen pendientes, por lo que todavía no se envían como tráfico del servidor.

## 18. Codecs escalares reales implementados

`server/src/unreal.rs` incorpora `RoundStatus` con los 16 valores exactos, codificación/decodificación de 7 bits y validación de valores desconocidos. También implementa parámetros `int32` con default cero: `0x1438e04f0` escribe un bit de presencia según la comparación con el valor por defecto; cero sólo necesita un bit y un valor distinto de cero usa 1 + 32 bits. `0x141f54fe0` confirma cuatro bytes little-endian para el valor presente. Hay wrappers específicos para los parámetros de `BroadcastSelectPositionPhaseStart`.

`scalar-property-vectors.tsv` contiene seis vectores Ghidra: tres estados de ronda y `Phase` igual a 0, 5 y -2. Una sonda temporal comparó bytes y bits, verificó los 16 valores, roundtrip con padding y tres entradas inválidas. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan. Los codecs escalares están validados; falta integrarlos en comandos con handles y layouts reales.

## 19. Handles RepLayout reconstruidos y primer comando RPC real

`0x141e2f790` construye primero el cache del padre y fija `BaseHandle = parent.BaseHandle + parent.FieldCount`. Después asigna las propiedades propias y, a continuación, las funciones propias mediante `handle = BaseHandle + FieldCount`. `0x141e1cda0` filtra propiedades con flag de red `0x20` y las ordena por offset/nombre; las funciones de red usan flag `0x40`, se ordenan por nombre y se colocan detrás de las propiedades. Los arrays no multiplican handles.

La reconstrucción estática de la herencia da dos campos heredados de `UActorComponent`, diez propiedades y catorce funciones de red propias de `UOPRoundHandlerComponent`: 24 campos y `SerializeIntMax = 2 + 24 + 1 = 27`. Resultados principales:

```text
RoundStatus                         = 2 + 1      = 3
BroadcastPauseStatus_S2C_Reliable   = 2 + 10 + 4 = 16
BroadcastSelectPositionPhaseStart   = 2 + 10 + 5 = 17
```

El mapa completo está en `handle-research/round-handle-map.tsv`; `handle-research/handle-validation.tsv` valida base, cantidades, máximo y handles. No se usaron los índices de los descriptores como handles.

`server/src/unreal.rs` conserva esos valores como constantes y añade `encode_broadcast_select_position_phase_start_command` y su decoder. El comando escribe `SerializeInt(17, 27)`, la longitud de los parámetros y su payload: 14 bits para `Phase=0` y 46 bits cuando el entero está presente. `broadcast-select-position-command-vectors.tsv` contiene tres vectores Ghidra para 0, 5 y -2. La sonda temporal verificó bytes, handle, máximo, roundtrip con padding y rechazo de handle incorrecto o parámetros con bits sobrantes.

La compilación completa y las pruebas del proyecto pasan. El comando interno tiene handle y formato reales de esta build; para enviar la RPC completa todavía hay que mapear el componente `Round Handler`, construir su referencia en `ActorContentBlock` y emitirla por el canal apropiado. No se ejecutó el cliente ni se capturó un bunch oficial.

## 20. Mapping de `Round Handler` y bunch RPC completo

`0x143773090` envía la RPC por el ActorChannel recibido, sin crear otro canal para el componente. `Round Handler` comparte el canal 2 de GameState. `0x143586780` y `0x14357d4f0` aseguran el replicator del subobjeto sin escribir un bloque de inicialización; no se encontró un requisito de enviar antes `RoundStatus`. La instancia default y su mapping deben existir.

El export usa outer GameState y el nombre relativo exacto `Round Handler`; no hace falta inventar el nombre runtime completo de la instancia. Para el outer dinámico, el componente recibe un GUID par distinto. El vector sintético usa GameState 2 y componente 4 con flags `0x03` para el componente y `0x02` para el outer; esos valores se validan en `component-research/synthetic-rpc-vectors.tsv`. El componente 4 ya pertenece a PlayerController en el plan local actual, por lo que el encoder admite otros GUIDs pares y se verificó también el 6 sin fijar todavía una asignación en los spawns.

Para server→client, el default subobject usa `stable=1`, por lo que la cabecera contiene `P=0`, `A=0`, referencia mapeada del componente y ningún path ni clase inline. Outer, nombre y flags viajan en el stream `hasExports` antes del contenido. La función es fiable y usa el siguiente `ChSequence` del canal.

`server/src/unreal.rs` añade el encoder fiable sin apertura, el export `round_handler_component_export`, el contenido RPC y `encode_broadcast_select_position_phase_start_rpc_bunch`. La refactorización conserva la ruta de apertura anterior, comprobada también por la sonda.

`component-rpc-bunch-vectors.tsv` contiene dos bunches completos derivados de Ghidra: 392 bits para `Phase=0` y 424 bits para `Phase=1`, con canal 2, `ChSequence=2`, `hasExports=1` y componente sintético 4. La sonda comparó todos los bytes, decodificó un paquete Unreal, verificó exports, outer, nombre, referencia mapeada, ausencia de clase, handle 17/max27 y parámetros. También comprobó GUIDs inválidos y la apertura original. La compilación completa y las pruebas pasan.

El servidor ya puede construir la RPC completa. La emisión queda pendiente de la lógica de partida y de asignar el componente en el plan de actores; no se envía una fase arbitraria al entrar. No se ejecutó Paragon.

## 21. PlayerState: metadatos nativos y cuarto spawn validado

Se localizaron los registros nativos de `AOP_PlayerController` (`0x141adcbd0`, 60 descriptores y 202 funciones), `AOP_PlayerState` (`0x141aef960`, 91 descriptores y 67 funciones) y `AOP_GameState` (`0x141ad0c00`). La herencia y los caches se reconstruyeron con el mismo algoritmo de handles ya validado.

El enlace replicado es `AController.PlayerState`: descriptor `0x1454bf3f0`, offset `0x228`, `OnRep_PlayerState` y handle **10**. `AActor` aporta diez campos anteriores y PlayerState es el primer campo de `AController`. Otros handles recuperados son `PlayerId=16`, `UniqueId=19`, `PlayerNamePrivate=20`, `ControllingCharacter=42` y `PlayerIndex=43`. Las clases nativas tienen máximos 209 para PC y 97 para PS, pero las clases BP añaden campos: todavía falta su `SerializeInt.max` real para codificar el enlace.

`PlayerArray` existe en `AGameStateBase` (`0x1454f96b0`, offset `0x238`), pero sus flags `0x10000000002014` no contienen el bit de red `0x20` exigido por el constructor ordinario del cache. No se le asigna un handle RepLayout ni se inventa una ruta de replicación. Tampoco se ha demostrado todavía el método oficial de login que crea PlayerState, asigna Owner o inserta en PlayerArray.

Los CDO y constructores recuperados fijan `PlayerIndex=-1`, `ControllingCharacter=null`, `ClientLoginID` vacío y `PlayerNamePrivate` vacío. No se recuperaron IDs de login para `PlayerId` o `UniqueId`. La evidencia completa está en `player-state-research/INFORME.md` y sus TSV.

PlayerState es un actor con canal propio, no un default subobject de PC. El plan local añade una asignación sintética compatible:

```text
actor 6, canal 4, clase 19, paquete 21, nivel 5
clase /Game/InGame/Core/GameMode/OP_PlayerStateBP.OP_PlayerStateBP_C
```

`server/src/game.rs` conserva el orden PC → GameState → WorldSettings y añade PlayerState como cuarto bunch fiable con `ChSequence=1`. Estos GUIDs son locales y no se atribuyen al servidor oficial. El enlace `PC.PlayerState` todavía no se envía porque falta el máximo de la clase BP.

Una sonda UDP temporal ejecutó stateless, Hello, Login, Netspeed y Join contra el servidor real en `127.0.0.1:17777`, con Oodle sin compresión. Verificó los cuatro canales, actores 4/2/3/6, nivel 5, clases/paquetes exactos y el mapping de WorldSettings. Un Join con secuencia nueva reprodujo los cuatro payloads y secuencias fiables; una repetición exacta devolvió bytes idénticos. La compilación completa y las pruebas pasan. La sonda, el servidor temporal y sus capturas fueron eliminados. No se ejecutó Paragon.

## 22. Máximos Blueprint y enlace PC → PlayerState integrado

El análisis de `UStruct::Serialize`, `UClass::Serialize` y `UFunction::Serialize` permitió reconstruir los campos BP desde los assets. `OP_PlayerControllerBP_C` declara 26 propiedades, ninguna replicada, y 44 funciones, tres de red. Su máximo real es `208 + 0 + 3 + 1 = 212`. `OP_PlayerStateBP_C` sólo añade `DefaultSceneRoot`, sin flag de red, y ninguna función: su máximo es `96 + 0 + 0 + 1 = 97`.

El enlace heredado conserva handle de cache **10**, pero el stream RepLayout ordinario usa el comando **38** después de expandir `ReplicatedMovement` en 17 comandos y `AttachmentReplication` en 12. Son niveles distintos y no se intercambian. `ObjectProperty+0x98` (`0x141f51e70`) delega en PackageMap; para PS6 ya exportado, el valor inline es únicamente `packed(6)`.

El caso de una sola propiedad quedó cerrado:

```text
RepLayout: debug=0 | packed(38) | packed(6) | packed(0)
25 bits: 98180000

ActorContentBlock: P=1 | A=1 | packed(25) | payload
35 bits: cb60620000
```

No contiene change mask, bit de presencia RPC ni longitud individual alrededor de ObjectProperty. La evidencia está en `player-link-research/playerstate-property-vectors.tsv` y `playerstate-replayout-prefix.tsv`.

El envelope ordinario posterior es **no fiable**, sin open/close, exports, `ChSequence` ni `ChType`. Usa canal 1 y una longitud exterior de 35 bits; el bunch completo mide **62 bits**: `10c0085806130300`. La apertura PC consumió la secuencia fiable 1; este bunch no consume otra. Un futuro bunch fiable de PC usaría 2. Evidencia: `player-link-research/bunch-envelope/`.

`server/src/unreal.rs` implementa el payload, contenido y bunch del enlace, con decoders y validación de referencias. `server/src/game.rs` lo añade como **quinto bunch**, inmediatamente después del open fiable PS6 y en el mismo datagrama. Así el receptor despacha primero PlayerState y después la referencia PC → PS6, evitando una referencia unresolved sin hacer fiable el update de PC.

Una sonda comparó los tres vectores Ghidra y ejecutó el handshake UDP completo. Verificó cinco bunches, PS6/canal4 antes del enlace, canal1 no fiable sin secuencia ni exports, payload de 35 bits, referencia 6, retransmisión de los cinco payloads y duplicado exacto. También comprobó padding y GUID impar inválido. La compilación completa y las pruebas pasan; sonda, servidor temporal y capturas fueron eliminados.

El enlace protocolar está implementado y validado offline. Siguen pendientes el flujo oficial de login, IDs runtime, Owner/PlayerArray y la replicación continua de partida. No se ejecutó Paragon.

## 23. Owner de PlayerState y mantenimiento local de PlayerArray

La ruta nativa de creación `0x143582730` y la ruta Overprime `0x141763280` preparan el spawn de PlayerState con `Owner=Controller`. `0x1436eb180` pasa ese parámetro a `0x1433a1d40`, que ejecuta el virtual `Actor+0x450`; la implementación `0x1433a86d0` escribe `Actor+0x0e0 Owner`. La reutilización de PlayerState también asigna el Controller como Owner.

`AActor.Owner` tiene handle de cache **7**, comando absoluto cero-based14 y handle wire **15** en esta clase. Para PS6.Owner=PC4, el payload usa `debug=0 | packed(15) | packed(4) | packed(0)`. La auditoría posterior corrigió el valor histórico35, que procedía de expansiones incorrectas de structs. Los vectores actuales son:

```text
contenido 35 bits: cbf0400000
bunch canal 4, 62 bits: 40c0085886070200
```

Evidencia corregida: `possession-research/agent-pawn-spawn-plan/layout-correction/corrected-vectors.tsv`.

`server/src/unreal.rs` reutiliza un codec común de propiedad-objeto para Owner y Controller.PlayerState, con wrappers y decoders específicos. La regresión reprodujo el contenido y bunch PC → PS anteriores sin cambios. `server/src/game.rs` inserta Owner como quinto bunch, desplazando el enlace PC → PS al sexto:

```text
PC4/canal1 open
GameState2/canal2 open
WorldSettings3/canal3 open
PS6/canal4 open
PS6.Owner=PC4, canal4 update no fiable
PC4.PlayerState=PS6, canal1 update no fiable
```

`PlayerArray` no necesita un bloque de red adicional. `APlayerState+0x490` (`0x1438ae540`) llama a `GameState+0x688` durante BeginPlay sin exigir autoridad; `0x14360fda0` realiza AddUnique. El borrado se ejecuta en destrucción y los cambios de inactivo actualizan la pertenencia. Como GameState se abre antes que PS6, el cliente mantiene el array localmente. Esto explica sus flags sin CPF_Net y evita inventar una serialización.

Una sonda comparó los tres vectores Owner y la regresión PC → PS, y ejecutó UDP con seis bunches. Verificó el orden open PS → Owner PC4 → PC.PlayerState PS6, canales 4/1, updates no fiables sin secuencia, 35 bits de cada contenido, retransmisión completa y duplicado exacto. La compilación completa y las pruebas pasan; sonda, servidor temporal y capturas fueron eliminados.

La creación, Owner, enlace y PlayerArray local están resueltos a nivel protocolar para el plan sintético. Persisten los valores runtime de PlayerId, UniqueId, ClientLoginID/DefaultPlayerName, la conexión completa NMT Join → PreLogin/PostLogin y la replicación continua. Evidencia nativa: `login-flow-research/INFORME.md`. No se ejecutó Paragon.

## 24. ACK continuo, keepalive y resistencia a desconexión UDP

`GameConnection` ya no limita la respuesta posterior a Netspeed/Join. Después de Welcome, todo paquete válido con secuencia nueva actualiza el tracker de ACK y recibe un datagrama con historial actualizado, aunque no tenga bunches reconocidos. Los duplicados se asocian a la secuencia concreta de la solicitud: una repetición exacta conserva la misma respuesta, mientras un paquete viejo distinto no vuelve a emitir el plan de actores.

Se añadió `tick`/`tick_oodle`. Para conexiones Joined, como máximo una vez por segundo y cuando no hubo otra salida reciente, generan un paquete con ACK/historial y cero bunches. No modifican la respuesta cacheada de Join ni reenvían actores. El bucle UDP de `main.rs` usa timeout de lectura de 50 ms y evalúa periódicamente cada conexión; también ejecuta ticks entre datagramas entrantes.

La primera ejecución detectó un fallo real de Windows: al cerrar el cliente, `recv_from` devolvió OS error 10054 (`ConnectionReset`) y el servidor terminó. Se corrigió recepción y envío para registrar ese reset y continuar. La segunda prueba confirmó que el proceso permanece activo después del cierre y de varios resets. La expiración de sesiones inactivas queda pendiente para retirar esos peers de la colección.

La sonda UDP final verificó:

- regresión de los seis bunches y los dos enlaces;
- reintento Join y duplicado exacto;
- ACK-only con cero bunches, ACK del cliente 50 y secuencia saliente siguiente;
- duplicado ACK-only idéntico;
- keepalive recibido tras silencio, sin tráfico del cliente, con cero bunches y sin repetir actores;
- supervivencia del proceso a `ConnectionReset`.

`cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan. Sonda, servidor temporal y capturas fueron eliminados. Esto mantiene viva la conexión, pero todavía no implementa actualizaciones continuas de actores, movimiento ni RPC de cliente. No se ejecutó Paragon.

## 25. Expiración de sesiones inactivas

`GameConnection` registra el tiempo del último datagrama válido recibido. Una sesión Joined se considera expirada cuando transcurren 30 segundos sin actividad; el keepalive saliente no cuenta como actividad de cliente. Antes de emitir ticks, `main.rs` retira esas sesiones del `HashMap`, de modo que un cliente desaparecido deja de recibir keepalives y libera su estado.

La sonda usó el handler real con tiempos sintéticos para completar Hello, Login, Netspeed y Join, verificar los seis bunches y comprobar:

- una conexión no Joined no expira;
- 29,999 segundos conserva la sesión y 30 segundos la expira;
- un paquete válido a los 31 segundos reinicia la ventana;
- la nueva frontera es 61 segundos;
- `HashMap::retain` conserva la sesión activa y elimina la inactiva.

`cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan. La sonda temporal fue eliminada. Esto complementa la supervivencia a `ConnectionReset` sin mantener peers desconectados indefinidamente. No se ejecutó Paragon.

## 26. Aislamiento de dos clientes UDP simultáneos

Una sonda abrió dos sockets UDP con puertos distintos y completó stateless, Hello, Login, Netspeed y Join en cada uno. Ambos recibieron los seis bunches del flujo inicial, incluidos Owner PC4 y Controller.PlayerState PS6. Los mappings son iguales por diseño dentro de cada PackageMap, pero el estado de conexión, cookies, secuencias, ACKs y respuestas cacheadas permanece separado por peer.

Después envió ACK-only desde cada socket y verificó respuestas vacías con el ACK correspondiente a su propia secuencia. Cada cliente recibió keepalives independientes con cero bunches. Al cerrar el primer socket, el segundo continuó recibiendo keepalives con su ACK correcto mientras el servidor absorbía el reset del peer desaparecido.

La prueba pasó sin modificar el código de producción ni ejecutar Paragon. Sonda, servidor temporal y capturas fueron eliminados. Esto valida el aislamiento básico multicliente del bucle UDP, pero no la interacción de jugadores dentro de una partida compartida.

## 27. Ping UDP: destino, puerto 27760 y servicio de eco

`ping-research/decompiled-sendto/1421ee640.c` confirma que el virtual `Socket+0x50` es `FSocketBSD::SendTo`: invoca WinSock `sendto` con el buffer, longitud y dirección recibidos. En `0x141a5cb80` se solicita el envío de **10 bytes**; el callback `0x141a6f9d0` identifica la respuesta por IP/puerto de origen y no consulta su payload. No se determinaron escrituras que inicializaran esos 10 bytes antes del envío, por lo que el servidor no debe imponer un valor concreto a ese contenido.

El segundo llamador, `0x14154c130`, proporciona el puerto que faltaba. Las instrucciones `0x14154c677`–`0x14154c685` cargan `R8D=0x6c70` antes de llamar al emisor: el destino usa puerto **27760**. La evidencia está en `ping-research/decompiled-second-caller/14154c130.c:270-271` y `14154c600.instructions.tsv:32-35`.

Se corrigió la interpretación anterior del llamador `0x141503a20`: `0x141503a55` pone `R12D=0` y `0x141503c1c` lo pasa como puerto. No lee `manager+0x400ea` en esa llamada. El campo `+0x400ea` sí conserva el puerto local del socket obtenido por `getsockname`, pero no es la evidencia del puerto de destino de esta ruta. Tampoco se infiere un servicio en 7777/19001 a partir de este mecanismo.

`server/src/ping.rs` implementa el servicio UDP: recibe un datagrama y devuelve sus mismos bytes al remitente. Absorbe `ConnectionReset` en recepción y envío para seguir atendiendo a otros peers. Se invoca con:

```text
overprime-local-server --mode ping --bind 0.0.0.0:27760
```

La instancia local activa usa `127.0.0.1:27760`. Una sonda Rust temporal abrió dos sockets, envió solicitudes simultáneas de 10 bytes con contenidos distintos —incluidos cero y valores altos— y verificó origen, longitud y bytes exactos de cada eco. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan; la sonda y sus ejecutables fueron eliminados. Los servicios CDN, login, frontal y Unreal se reiniciaron con la nueva build.

El servicio quedó validado inicialmente mediante tráfico UDP real, sin ejecutar Paragon desde el agente. Después, la prueba realizada por el usuario confirmó que el cliente muestra **Local** y **0 ms** en el selector de región, en lugar de 888. El tutorial inicial continúa en «Conexión en espera», por lo que el ping queda resuelto de forma independiente del intercambio de partida todavía pendiente.

## 28. Identidades de Login y asignación compartida de PlayerId

`server/src/game.rs` añade `PlayerIdentity`, que conserva el `Login` completo decodificado, `ClientLoginID` y el `PlayerId` asignado. El `UniqueNetId` permanece dentro del Login con flags, tipo opcional y datos de texto/bytes/ausencia; no se sustituye por un identificador de cuenta fijo. `GameConnection::identity` expone ese estado para las siguientes fases de replicación.

La segunda cadena de `NMT_Login` es la URL/opciones que recibe `AOP_GameMode::Login`. Se decompiló su extractor `0x14362a620` y los auxiliares `0x14361fe90` y `0x14361da30`: recorre opciones que empiezan por `?`, separa cada opción en el siguiente `?`, divide clave/valor en el primer `=` y devuelve la primera clave coincidente. Los literales están confirmados en `login-id-research/url-getoption-literals.tsv`.

La comparación `0x141c73aa0` no es un thunk de importación. Sus instrucciones comparan UTF-16 directamente y, para ASCII, usan una tabla de conversión antes de comparar; el nombre de opción no distingue mayúsculas ASCII. Evidencia: `login-id-research/url-comparison-thunk.tsv`. `server/src/unreal.rs:url_option` reproduce este comportamiento, incluidos valor vacío, opción sin `=`, primera coincidencia y rechazo de una cadena que no comienza por `?`.

`PlayerIdAllocator` es único para el bucle UDP del proceso y empieza en `0x100`. El ID se asigna al procesar Join, antes de crear el plan de PlayerState, no al recibir el socket o el Login. El primer Join obtiene 256 y deja el contador en 257. Reintentos del mismo Join conservan el ID; clientes nuevos reciben 257, 258… mediante incremento `u32` envolvente como el contador nativo. La reutilización de un PlayerState entre conexiones diferentes todavía no está implementada.

Una sonda temporal ejecutó el handler real de Hello, Login, Netspeed y Join para tres jugadores con un único allocator. Verificó:

- conservación exacta de `Login`, UniqueNetId textual y binario —incluidos bytes `00`, `ff`, `10` y `80`— y cuarta cadena de identidad;
- `OPUserID=alpha`, clave con mayúsculas mezcladas para `beta`, valor vacío, primera coincidencia y ausencia de prefijo;
- IDs 256, 257 y 258, sin consumo adicional en duplicados o reintentos de Join;
- los mismos seis bunches iniciales de actores/enlaces y respuesta idéntica para un duplicado exacto.

La sonda, sus ejecutables y el directorio temporal de compilación fueron eliminados. Después se ejecutaron `cargo fmt --check`, `cargo test --offline` y `cargo build --offline` sobre la build estándar y se reiniciaron los cinco servicios con esta integración. La build desplegada contiene las identidades y el ping confirmado; el comportamiento de estas identidades con el cliente real y el avance del tutorial siguen pendientes de la siguiente prueba del usuario.

## 29. Secuenciación fiable entrante de ActorChannel

La revisión de las decompilaciones Ghidra ya archivadas cierra una pieza necesaria para integrar RPC de cliente. `0x14358b7f0`, antes del virtual `Channel+0x290`, comprueba los bunches fiables contra `Connection+0x1330[channel]`: sólo despacha inmediatamente el valor `InReliable[channel]+1`. Los bunches adelantados se insertan en una lista ordenada por `ChSequence`; si el mismo número ya está en esa lista, el duplicado se descarta. Después de cada despacho se drena la lista mientras el siguiente elemento sea exactamente el esperado. La cola tiene límite 255 y superarlo marca error en el lector.

`0x14358b030` escribe `InReliable[channel]=Bunch.ChSequence` al inicio del despacho fiable, antes de llamar al virtual `+0x290`. En ActorChannel ese virtual es `0x143589f60`; el contenido se procesa después de la ordenación común. Evidencias: `decompiled-flow/14358b7f0.c:38-91`, `analysis-join-protocol/decompiled-control-channel-receive-impl/14358b030.c:31-36` y `channel-lifecycle.tsv:13-16`.

La integración Rust deberá mantener esta secuencia por canal, separada de `PacketAckTracker` y de las secuencias fiables salientes. Un ACK de datagrama no equivale a haber procesado una RPC, y dos canales pueden tener el mismo `ChSequence` sin ser duplicados entre sí. Esta sección documenta la evidencia de recepción; el dispatcher y sus pruebas todavía están en integración mediante los subagentes. No se ejecutó Paragon para esta comprobación.

## 30. Decoder común de contenido RPC de actor

`server/src/unreal.rs:789` añade `decode_actor_rpc_content(data, bit_count, handle_max)`. La función compone los codecs ya validados: exige un `ActorContentBlock` sin exports, sin payload de propiedades y dirigido al actor del canal; después decodifica un único `ReplicationCommand` con el máximo de handles indicado. Exige consumo exacto del contenido exterior y del comando interior, sin bits sobrantes.

Una sonda temporal verificó handle 95/max212 con payload binario de 20 bits, roundtrip y consumo exacto de 45 bits en un buffer de 48; también reprodujo la regresión `BroadcastSelectPositionPhaseStart` handle17/max27. Rechazó payload de propiedades, subobjetos, handle fuera de rango y bits sobrantes exteriores/interiores. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline --target-dir target/rpc-codec-check` pasaron en el subagente; sonda, ejecutables y directorio de build temporal fueron eliminados. El codec está disponible, pero todavía no está conectado a `GameConnection` ni sustituye la ordenación fiable por canal.

Una revisión independiente no encontró errores de parsing, límites o consumo para ese contrato unitario. Precisó que el receptor nativo admite varios bloques de contenido y varios comandos (`player-link-research/bunch-envelope/decompiled-receiver/1435867d0.c:174-181,274-275`; `analysis-game-transition/decompiled-actor-content/1435b4b80.c:135-136,318-322`). Por tanto, las comprobaciones de consumo exacto son correctas para una RPC unitaria, pero el dispatcher deberá iterar cuando procese bunches con múltiples elementos en vez de descartarlos como simples trailing bits.

## 31. Ordenador fiable por ActorChannel implementado

`server/src/reliable.rs` añade `ReliableChannelReceiver`, exportado desde `lib.rs`. Cada instancia pertenece a un canal y ofrece `offer(DecodedBunch)`: los bunches no fiables pasan directamente; los fiables se entregan en orden, se deduplican y se retienen como máximo 255 pendientes. `new` usa semilla cero y `with_initial_sequence` reproduce `initial_sequence & 0x3ff` para conexiones con semilla distinta.

La investigación adicional cerró dos comportamientos que faltaban en la sección 29. `player-link-research/bunch-envelope/decompiled-receiver/143752e00.c:687-695` extiende el valor wire con `delta=((wire-InReliable-0x200)&0x3ff)-0x200`, por lo que `1023→0` es el sucesor. El mismo archivo en `:929-931` descarta secuencias extendidas ya entregadas antes de la cola. El constructor `analysis-packet-framing/final-validation/14374f6a0.c:24-33` siembra `InReliable` con la secuencia entrante, no con un cero universal.

La sonda del subagente verificó paso no fiable, secuencias 1/2, adelantados, duplicados en cola y ya entregados, independencia de canales, errores, 255 pendientes y error en 256, drenaje posterior, wrap directo/reordenado y semilla no cero. Pasaron `cargo fmt --check`, `cargo test --offline` y `cargo build --offline --target-dir target/reliable-check`; los temporales fueron eliminados. El módulo está disponible, pero su conexión con `GameConnection` se valida aparte.

## 32. Censo de capturas y clamp nativo del historial ACK desplegado

El censo de `incoming-rpc-research/INFORME.md` examinó 13 sesiones y 586 datagramas recibidos. Tras aplicar la lectura nativa del historial se decodificaron los 560 paquetes conectados: 207 bunches, todos de Control —123 Hello del checker, 60 PID y 24 cierres—. No hay ActorChannels entrantes, Login, Netspeed, Join, ClientHello ni ClientSyncID en ese corpus. Por tanto, las capturas anteriores no contienen valores de RPC que recuperar y muestran que los intentos se detenían antes de la conexión de juego.

El error inmediato era la validación Rust `history_count>8`. Los paquetes reales codifican `historyCount=15` en el nibble, pero contienen ocho palabras. Ghidra demuestra en `0x143752fa1..0x143752fd5` y `0x143752ff0..0x143753036` que el receptor lee `min((packed&0xf)+1,8)` palabras y continúa ahí; no salta las entradas restantes. Evidencia completa: `ack-history-research/INFORME.md`, `native-header-read.instructions.tsv` y `decompiled-native/143752e00.c:359-385`.

`server/src/unreal.rs:decode_packet_header` ahora aplica ese clamp. El emisor conserva su límite de 1..8. En aquella investigación el origen del nibble `0xe` quedó indeterminado; la sección 40 lo resolvió posteriormente: insertar Oodle después del header desplazaba un nibble nativo 7 y producía el valor cable 0xe. El clamp sigue siendo la lectura nativa correcta, aunque el framing bit0 corregido evita esa falsa interpretación.

La sonda posterior al cambio usó las siete capturas reales del peer 56051. Verificó secuencia/ACK/historial, consumo de cabecera, bunches y roundtrip Oodle exacto en las siete; comprobó todos los códigos 1..16, centinela posterior, truncados y límites del emisor. El censo independiente necesitó el clamp en 309 paquetes y después decodificó los 560 sin excepciones.

`cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan sobre la build estándar. Los cinco servicios se reiniciaron con el fix y la sonda fue eliminada. La aceptación está validada offline; hace falta una sesión nueva del cliente para comprobar si supera el checker y produce por primera vez Login/Join y tráfico de actores. No se lanzó Paragon desde el agente.

## 33. Revisión de solicitudes del lobby

La revisión de las capturas frontales no encontró apertura de Héroes, Colección o Perfil, por lo que ver personajes sigue sin demostrarse. El flujo observado contiene `enter_server`, `lobby_inven_info`, `lobby_request`, `ff_request_list`, `custom_ls_info`, región y `mm_failedtojoinds`. `lobby_inven_info` y `ff_request_list` no tienen plantilla ni handler y reciben una lista de respuestas vacía (`server/src/overprime.rs:270-299`). No se observaron solicitudes `hero`, `heroes`, `collection`, `profile` o `tutorial`, ni errores HTTP en el CDN. Estas dos respuestas ausentes quedan pendientes de investigación; la ausencia de una captura de Héroes no se interpreta como funcionamiento ni como fallo de esa pantalla.

## 34. Orden fiable integrado en GameConnection

`GameConnection` mantiene ahora un `ReliableChannelReceiver` por índice de ActorChannel, con semilla tomada de los diez bits bajos de la secuencia del Hello normal. Al recibir paquetes posteriores a Welcome, entrega los bunches de canales distintos de cero al ordenador correspondiente y conserva sólo los listos para despacho. `take_ready_actor_bunches` drena esa cola; el bucle UDP la consume después de cada datagrama y registra canal, fiabilidad, secuencia y bits. Un Hello normal nuevo limpia receivers, pendientes y bunches listos.

Esta etapa no interpreta todavía el contenido actor ni cambia los seis bunches salientes iniciales. El canal Control conserva su flujo previo. El ACK del paquete se calcula independientemente de cuántos bunches actor queden listos.

Una sonda temporal ejecutó Hello, Login, Netspeed y Join reales del handler y verificó: sequence 2 retenida y drenaje ordenado 1/2 al llegar 1; duplicado ya entregado descartado; canales 1 y 4 independientes; no fiable inmediato; drenaje vacío al tomar la cola; y wrap wire 0 con semilla 1023, incluido su duplicado. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline --target-dir target/game-order-check` pasan; sonda y build temporal fueron eliminados. El despliegue se reserva para el dispatcher, ya que esta etapa por sí sola no cambia respuestas a RPC.

## 35. Checker real: ausencia de PID y corrección Hello+PID

La sesión nueva 60602, posterior al clamp, ya no presenta errores de historial, pero sigue sin Login/Join. El censo dirigido de `analysis-checker-protocol/agent-current-rejection/INFORME.md` encontró nueve Hello y siete cierres de Control, sin PID. El segundo bunch del datagrama 8 es `close=1`, `close_reason=0`, `ChSequence=881` y payload vacío. Por tanto, la hipótesis de que Hello ocultaba un PID no explica esa sesión.

Las respuestas `ReceivedHelloMessage.` conservan FString, FName mapped255, open, Oodle y `ChSequence=554`; coinciden con respuestas de sesiones antiguas que sí fueron seguidas por PID. La discrepancia inicial pendiente está en la creación de la conexión: para 60602, `cookie_in=11817`, `cookie_out=879`, el Hello real tiene `packetSequence=1759`, `ack=7248`, `ChSequence=880`, mientras la inicialización genérica predecía 879/11816/880. `ChSequence` sí coincide. La investigación posterior resolvió esa discrepancia: la inicialización de secuencias era correcta y el error era la posición del flag Oodle. El factory y la cadena de construcción quedaron cerrados; véase la sección 40. No se enmascaran ni filtran cookies por una correlación sin demostrar.

Sí quedó confirmado y corregido un bug independiente en la sesión real 55425: Hello `ChSequence=636` y PID `637` llegan juntos y el servidor respondía otra vez ReceivedHello. `GameConnection` ahora prioriza PID al recibir un paquete nuevo en `ReceivedHelloSent`; en `StartGameSent` lo prioriza también en duplicados para reutilizar la respuesta StartGame. La regresión reproduce toda la sesión y exige exactamente:

```text
20d0e06b051000001000f8fe1700041c0b000000537461727447616d652e0003
```

Son 32 bytes, `packet_seq=6904`, `ack=3330`, `ChSequence=760`, payload `StartGame.` de 128 bits. Un duplicado exacto Hello+PID devuelve el mismo StartGame, no ReceivedHello. Esto corrige las sesiones con PID, pero no afirma resolver la ausencia de PID de 60602.

## 36. PlayerId/UniqueId replicados y revisión de paquetes atrasados

`server/src/unreal.rs` implementa los campos PlayerState con vectores Ghidra: `PlayerId` comando RepLayout **44**, int32 LE; `UniqueId` comando **47**, hoja custom `FUniqueNetIdRepl`. El máximo de cache/RPC sigue siendo97 y no se usa como máximo de estos comandos packed. UniqueId conserva flags, tipo custom opcional y texto/bytes/invalid; no lleva contador de array, handles internos, bit de presencia ni longitud exterior. Evidencia y 27 vectores: `player-state-replication-research/agent-fields/INFORME.md`.

`GameConnection` añade una actualización no fiable canal4 después de PS.Owner y antes de PC.PlayerState. El plan local pasa a siete bunches:

```text
PC → GameState → WorldSettings → PS open → PS.Owner
→ PS.PlayerId+UniqueId → PC.PlayerState
```

Una sonda con dos jugadores verificó IDs 256/257, UniqueId inválido y binario, siete bunches, orden, referencias Owner4/PS6, duplicado exacto y reintento Join. Otra revisión detectó que un paquete atrasado no podía llenar un hueco fiable: `handle_post_welcome` ahora ofrece bunches actor fiables incluso en paquetes no nuevos, mientras los no fiables se ignoran en esa rama. La sonda paquete11/ChSeq2 → paquete10/ChSeq1 drena1/2 y no duplica unreliable en repeticiones.

Las compilaciones y sondas pasaron antes de la packetización. Una identidad textual grande podía hacer que la suma de siete bunches y cabeceras superara 1024 bytes aunque cada bunch individual fuese válido. La salida en varios datagramas y la confirmación transaccional de Join quedaron implementadas y revalidadas con Oodle bit0; véase la sección 41. No se descartan identidades para evitar el límite.

## 37. ClientHello y ClientSyncID: flujo nativo y codecs

`client-hello-research/agent-native/INFORME.md` localizó el origen `0x141772d70`, emisor `0x141adebe0`, vtable `0x144bbf7b0`, Validate `0x140802f70` e Implementation `0x14175ade0`. ClientHello handle95 contiene doce argumentos; constantes del emisor: `ClientToken=1`, `IsAnonymousMode=false`, `InClientRevision=""`. ClientVersion usa el global con fallback `0.1.1`; MachineID es GUID sin guiones. La RPC de respuesta identificada es `HadServerRevisionCheck` handle113; sus arrays internos y valores runtime todavía no están cerrados.

`server/src/unreal.rs` ahora implementa `ClientHelloParams`, `ClientSyncIdParams`, `BuildConfig` y codecs de parámetros/comando/contenido para handles95/96 max212. Cada argumento tiene bit de presencia; FString usa el codec estándar, int32 32 bits, bool un bit y BuildConfig tres bits0..5. `ClientSyncID` handle96 contiene LoginID y ClientName; su implementación nativa `0x14175bec0` ignora ambos y usa PS.ClientLoginID.

Cuatro vectores Ghidra ClientHello y cuatro ClientSyncID coinciden con Rust byte a byte y por bits en las tres capas. Cubren ausentes/defaults, ASCII, UTF-16, bool, enum, negativos, `i32::MIN`, handles cruzados, padding, truncados y consumo exacto. El subagente añadió seis pruebas inline que pasaron; al integrar se retiró ese bloque para respetar la convención del proyecto de no mantener tests permanentes, conservando vectores y evidencias. El dispatcher todavía no está conectado y HadServerRevisionCheck no se envía.

## 38. Posesión: secuencia demostrada y Pawn indeterminado

`possession-research/agent-sync/INFORME.md` confirma en PC/canal1: `ClientRestart` handle40 S→C con NewPawn, `ServerAcknowledgePossession` handle66 C→S con Pawn, `OnPossessToClient` handle128 S→C sin parámetros y `PossessToMyCharacter_Internal` handle132 C→S sin parámetros. La cadena mínima demostrada es ClientRestart → posesión local → ACK. OnPossessToClient tiene implementación vacía y no se encontró requisito de enviarla.

Los GameMode/CDO examinados fijan `DefaultPawnClass=null`. Se identificaron clases de espectador en sus contextos, pero la clase del primer Pawn y el disparador de la posesión normal siguen indeterminados. Por ello no se envía una posesión arbitraria ni se inventa una clase para desbloquear el cliente.

## 39. lobby_inven_info: envelope y contenido recuperados

La petición real es `{"Protocol":"lobby_inven_info","pid":1265370624}`. Ghidra localizó el constructor `0x1414f9910`, callback `0x1414d3de0` y dispatcher `0x141a61cf0`: el campo **`ack` igual a pid** es necesario para llegar al callback. El parser acepta una respuesta satisfactoria mínima con `s_result:true`; el nombre `lobby_inven_info` es la opción local compatible, pero el nombre original no queda confirmado porque el dispatcher no compara Protocol cuando usa ack.

El esquema contempla `hero_info` —tuplas numéricas cuyos nombres semánticos no están cerrados—, listas `[id,unix_seconds]` para skins/emblemas/emociones, monedas, cambio de nickname, recompensa diaria y `smart_shop_product_list`. No hay evidencia para inventar IDs, catálogo, monedas o timestamps de cuenta. La respuesta mínima no puebla héroes ni demuestra renderizado. Todo el detalle está en `analysis-lobby-data/agent-inventory/INFORME.md`.

Se añadió `server/responses-auto-join/lobby_inven_info.json` con únicamente `Protocol=lobby_inven_info`, `ack={pid}` y `s_result=true`. Una sonda TCP real negoció el welcome, envió la petición cifrada con `pid=1265370624` y decodificó `{"Protocol":"lobby_inven_info","ack":1265370624,"s_result":true}`. Verificó que no incluyera `hero_info` ni `gold_point`. El frontal temporal, sus capturas, la sonda y ejecutables fueron eliminados. El frontal activo usa el mismo directorio de plantillas y la leerá en la siguiente petición, sin reinicio. Esto completa el envelope mínimo; no afirma que el catálogo de héroes esté poblado.

## 40. Oodle en bit0: causa raíz del checker y progreso real

La investigación `analysis-checker-protocol/agent-current-rejection/agent-initial-state/INFORME.md` cerró la cadena de construcción y demostró que la inicialización de secuencias era correcta. `UIpNetDriver+0x468=0x140e86310` configura el socket; `0x140e964d0` crea ServerConnection reflexivamente; el constructor IP `0x140e7aab0` instala UIpConnection y su `+0x328` conserva `0x14374f6a0`.

La discrepancia estaba en el framing: el cliente escribe el flag de Oodle sin compresión en el **bit0, antes de PacketHeader**. Rust lo insertaba después del header. En 60602, `native packed=0x0dbee280` aparecía como `0x1b7dc500 = native<<1`; por eso packetSequence879/ACK11816 se interpretaban como1759/7248. También explica el nibble `0xe` de la sección 32.

`decode_oodle_identity_packet_with_lag` ahora retira Oodle con `header_bits=0` y `game.rs::encode_outgoing` lo inserta con cero. El codec general conserva el parámetro para otros usos, pero esta conexión usa bit0. La validación de producción decodificó y reescribió exactamente **574/574 paquetes conectados** del corpus, con28 stateless. La primera respuesta de 60602 reproduce exactamente:

```text
e06d487103000000fe8f0050f1bf0036e0b0000000902a1b2b4bb32b23432a63637b6b2a9b9b0b3b2b730118
```

Decodifica seq11817, ACK879, history1, ChSequence554 y ReceivedHello; pasa las validaciones nativas. En la prueba real posterior, los peers54164 y61536 avanzaron ambos a `StartGameSent` con `OPControlMsg:PID:25874078`. El checker queda confirmado por el cliente, no sólo por sondas.

## 41. Packetización del plan inicial desplegada

`GameConnection` empaqueta los siete bunches en prefijos ordenados de máximo1024 bytes wire. `pending_initial_actor_bunches` se drena en ticks inmediatos antes del keepalive; cada envío recalcula secuencia/ACK/history y confirma el estado sólo después de codificar. Duplicados exactos conservan respuesta y cola; un Join nuevo sustituye la emisión pendiente por una sola copia completa del plan.

La construcción valida cada bunch con el peor header de ocho histories antes de confirmar Join/PlayerId. Un bunch que no cabe devuelve error sin joined, ID, allocator, cache, ACK ni secuencia parcial. No se inventó fragmentación Actor partial.

La revalidación con Oodle bit0 midió: normal `[596]`; UniqueId600 identidad `[560,635]` y Oodle `[561,635]`, frente a1187 bytes del plan antiguo. Todos <=1024, siete bunches exactos, drenaje50ms y keepalive posterior9 bytes. UniqueId970 produce bunch individual1025/1026 bytes y error transaccional sin consumir ID. También pasaron duplicados/retrans Join, paquetes atrasados y StartGame semántico. Detalle: `outgoing-packetization/RESULTADO.md`.

## 42. Listas de amigos vacías del lobby

`analysis-lobby-data/agent-friend-list/INFORME.md` demuestra que `ff_request_list` no lleva pid ni callback. El receptor `0x1414c46f0` procesa campos por presencia, sin consultar Protocol/ack/result. `friend_lists` es array; `friend_request_sent_lists` y `friend_request_recv_lists` son objetos.

Se añadió `server/responses-auto-join/ff_request_list.json` con las tres colecciones vacías y sin entradas inventadas. Una sonda TCP cifrada real validó en una misma sesión lobby_inven_info con ACK y ff_request_list con array/objetos vacíos y tipos exactos. El servidor temporal, capturas y sonda fueron eliminados; el frontal activo lee ambas plantillas. Las posiciones indeterminadas de tuplas de amigos no se rellenaron.

## 43. Login real con firstPacket=true aceptado

Tras superar el checker, las conexiones54165/61537 enviaron Hello27 bytes, recibieron Challenge31 y respondieron Login164 sin obtener Welcome. `analysis-unreal-handshake/agent-login-current/INFORME.md` demostró que todos los campos decodificaban correctamente y que la única guarda que rechazaba era `packet.first_packet` en `handle_login`. Ghidra usa firstPacket para timestamp/jitter, no para aceptar Login.

Se eliminó esa única condición. Los Login reales tienen canal0 fiable, firstPacket=true, primer FString `0`, URL con `Name` y `OPUserID=25874078`, UniqueNetId flags08 con texto de48 caracteres y cuarto FString `Null`. El consumo fue1176/1176 bits.

La sonda de producción reprodujo ambos Hello→Login y obtuvo exactamente los Welcome42 bytes de `welcome-vectors.tsv`, con mapa LV_Agolith_P, opciones/game vacíos y payload208 bits. Conservó OPUserID y UniqueNetId completos. La corrección y el dispatcher se compilaron y desplegaron juntos; la siguiente prueba real debe determinar el avance posterior a Welcome.

## 44. Dispatcher ClientHello/ClientSyncID integrado

`GameConnection` almacena `ClientHelloParams` y `ClientSyncIdParams`, y expone `ClientRpcEvent`, `client_hello`, `client_sync_id` y `take_client_rpc_events`. Despacha después de la ordenación fiable, decodifica hasta64 bloques ActorContent y exige consumo exacto. Handles95/96 usan max212. Main registra versión/LoginID y presencias, sin volcar MachineID.

Duplicados fiables no repiten eventos. Property, subobjetos, exports y handles desconocidos se conservan completos en `ready_actor_bunches`; un bunch mixto no publica eventos parciales. Un95/96 reconocido pero malformed devuelve error sin sobrescribir el struct anterior. Reset limpia structs y eventos.

La sonda validó desorden2→1, duplicados, múltiples bloques, límite64, malformed, unknown preservado, reset, Oodle bit0, StartGame y packetización. No se añadió respuesta RPC: HadServerRevisionCheck se reconstruye aparte para no contestar con datos indeterminados. Evidencia: `incoming-rpc-research/agent-dispatch/RESULTADO.md`.

## 45. Join real alcanzado y separación del auto-join del lobby

Después de desplegar Login firstPacket y el dispatcher, el cliente real completó en múltiples pares de conexiones checker → Hello/Challenge/Login/Welcome → `NMT_Netspeed speed=100000` → `NMT_Join`. Los IDs de proceso se asignaron 256,257,258… como estaba previsto. Esto confirma realmente la recepción de Login y Join, no sólo su reproducción offline.

El primer peer56901 recibió el plan inicial de635 bytes y después envió ACKs de9/18 bytes; no aparecieron ActorChannels entrantes ni ClientHello antes del reset. La aceptación del contenido del plan y la causa del cierre posterior quedan en investigación dirigida, sin confundir Join con una partida ya funcional.

El frontal mostró además que cada `lobby_request` recibía otra respuesta `custom_ls_gameStart_Not/force_join`. Como el cliente repite lobby_request tras el fallo, esta plantilla provocaba el bucle de reinicios en selección de región. Se retiró force_join de `responses-auto-join/lobby_request.json`, conservando únicamente lobby_response y matchmaking_setting. `responses-auto-join/mm_request.json` mantiene el force_join explícito al puerto7777.

Una sonda TCP cifrada comprobó que lobby_request devuelve una sola respuesta de configuración sin force_join y que mm_request devuelve custom_ls_gameStart_Not con puerto7777. La plantilla activa se lee por petición y no requirió reinicio. Las peticiones repetidas `user_region_setting_request`, con y sin pid, y `user_region_ping` siguen sin respuesta y se investigan por separado; no se atribuye su comportamiento a una región ficticia.

## 46. Actividad local del tutorial observada tras separar el lobby

Con el auto-join retirado, el frontal dejó de emitir force_join en cada lobby_request. Al accionar el tutorial, el cliente envió `join_game_mode_noserver matching_type=6`, `ff_round_state`, `tutorial_state_set stage=1` y `ls_add` para LV_Agolith_P con `no_add=true` e IP LAN192.168.1.82. Después registró varios `heartbeat`.

En la misma conexión apareció posteriormente `ff_round_state time_since=301` con `user_array["25874078"]={hero_name:"1002",user_level:2}` y `checkpoint_set group_id=1,step=1`. Estos mensajes demuestran que el cliente ejecutó y avanzó estado de al menos una parte del tutorial local, aunque no prueban por sí solos qué imagen vio el usuario. Más tarde volvió a lobby_request e inició un segundo intento con hero None/stage1.

Por tanto, join_game_mode_noserver no debe tratarse automáticamente como un request bloqueado que impide todo arranque: existe actividad posterior real. Se investigan qué mensajes son notificaciones y cuáles requieren ACK, junto con la coordinación de región/UI. No se inventaron respuestas para heartbeat/checkpoint ni se atribuyó hero1002 a otro ID.

## 47. HadServerRevisionCheck: codec completo y primera entrada de PlayerArray

`server/src/unreal.rs` incorpora `HadServerRevisionCheckParams`, `ResponseClientHello` y los elementos de arrays para handle113/max212. Incluye enums Rejoin/GamePauseState de2 bits, contadores u16, FName, NetGUID, FString, floats y FText vacío. `OP_SERVER_REVISION="80843"` procede del constructor de OP_GameInstance; RoundStatus Waiting, rejoin FirstJoined, pausa None y arrays Respawn/ARAM vacíos tienen defaults nativos demostrados.

Cinco vectores Ghidra validan datos/parámetros/comando/contenido/bunch. El mínimo condicionado a PlayerArray vacío mide92/175/198/216/366 bits y usa canal1/ChSequence2. La sonda comparó bytes y bits, roundtrip, consumo, padding, truncados, enums y límites. Detalle: `client-hello-research/agent-response/INFORME.md`.

El productor nativo `agent-native/decompiled-response-flow/141761fe0.c:94-204` recorre todas las entradas de GameState.PlayerArray sin filtrar. Por tanto, un ClientHello posterior a abrir PS6 debe incluir ese jugador en PreviousPlayerInfos; el vector vacío no se reutiliza por conveniencia.

Para PS6, los getters adicionales demuestran: SelectedHeroID devuelve FName cero cuando PS+5dc es cero; SelectedHeroSkinID usa5d4 o deriva5cc; PlayerNamePrivate vacío se copia en la ruta no bot. PlayerBotName es FText vacío y SelectedSpell nace vacío. Evidencias: `agent-response/decompiled-player-info-defaults/`. La integración en curso genera un vector específico con una entrada PS6 y comprueba la codificación FName default antes de emitir HadServerRevisionCheck con ChSequence2 y retransmisión cacheada.

## 48. Datagramas de 10 bytes: keepalives por Welcome ausente

`ping-research/agent-game-port/RESULTADO.md` clasificó 1.419/1.419 datagramas de10 bytes en7777 como paquetes Unreal Oodle sin compresión, firstPacket=true, timestamp10 bits y cero bunches. No pertenecen al ping de región de27760 ni necesitan eco de aplicación.

Ejemplo 54165: `60 6f 67 46 02 00 00 00 12 67` decodifica seq2252, ACK15227, history[1], timestamp452 y cero bunches. La respuesta compatible es ACK Unreal vacío9 bytes, no una respuesta de ping. Esos keepalives aparecían cada200ms mientras Login no recibía Welcome; a los60,002–60,007 segundos el cliente enviaba Control.close y reintentaba unos4s después.

En el log posterior al fix de Login hay32 Welcome,32 Netspeed y32 Join, y cero datagramas de10 bytes. Por tanto, su causa fue la espera de Welcome y ya quedó resuelta por la sección43. El ping de región continúa independiente en27760. No se añadió tráfico nuevo ni supresión de capturas basada en una clasificación errónea.

## 49. Primer tutorial jugable confirmado y ACK de región/ls_add

El usuario confirmó que el botón de entrada carga y que puede jugar el primer tutorial completo. Esto valida visualmente la ruta local reconstruida, más allá de los heartbeats y checkpoints del log. La finalización todavía no se conserva al volver, por lo que el paso2 permanece bloqueado.

`analysis-lobby-data/agent-tutorial-noserver/INFORME.md` demuestra que join_game_mode_noserver, ff_round_state y tutorial_state_set son envíos sin callback. matching_type6 continúa localmente con LV_Agolith_P; el frontal no necesita crear la sala. ls_add sí registra callback por pid y su ACK habilita ls_update/ls_update_state. Para no_add=true se responde únicamente `{"Protocol":"ls_add","ack":pid}` y no se registra en lista pública.

`analysis-lobby-data/agent-region/INFORME.md` demuestra que user_region_setting_request se emite primero sin pid y después con pid/callback. La variante sin pid y user_region_ping no requieren respuesta. Con pid se responde ack igual, s_result=true y el mismo region; el eco evita inventar regiones.

Se implementaron ambos handlers en `overprime.rs`, con ls_add limitado a no_add=true. Una sonda TCP cifrada validó: silencio sin pid, ACK1358043136 con región Local, silencio user_region_ping, ACK1696368384 para ls_add y ausencia de interceptación para no_add=false. La build estándar pasó y los cinco servicios se reiniciaron con estos ACK. La persistencia de tutorial_state/checkpoint y la carga inicial que desbloquea el paso2 se investigan aparte.

## 50. Progreso de tutorial conservado por machine_id

`RoomService` sólo conservaba Identity por connection_id y la eliminaba en disconnect. Se añadió `TutorialProgress {stage,is_clear}` y un mapa `tutorial_progress` indexado por machine_id, separado del ciclo de vida de las conexiones. `tutorial_state_set` se registra mediante `RoomService.handle`, exige stage numérico/is_clear booleano y una identidad previa de enter_server, y devuelve cero respuestas como demuestra Ghidra.

`tutorial_progress(connection_id)` consulta el machine_id actual. Al desconectar se elimina la identidad de conexión, pero el progreso permanece; una conexión nueva que registra el mismo machine_id recupera el estado. Dos máquinas tienen progresos independientes. Esta fase es almacenamiento en memoria del proceso, no persistencia en disco ni carga inicial al cliente.

Una sonda verificó reconexión A1→A2 con la misma máquina, actualización false→true, aislamiento de otra máquina en stage2, cero responses/pushes y errores malformed/sin identidad sin sobrescribir el valor anterior. `cargo test --offline` y build temporal pasan; la sonda fue eliminada. La respuesta que entrega este estado al cliente y el ACK de checkpoint siguen pendientes antes de afirmar desbloqueo del tutorial2.

Una revisión posterior detectó que una plantilla podía interceptar tutorial_state_set antes de RoomService. Se movió este protocolo antes de load_template_responses. Otra sonda real comprobó A→B→A en una conexión y que un tutorial_state_set.json de respuesta ya no rompe el almacenamiento silencioso. Esta mejora quedó incluida en el despliegue junto con HadServerRevisionCheck; la carga inicial sigue pendiente.

## 51. HadServerRevisionCheck con PS6 integrado y desplegado

Se demostró que FName None usa `NetworkName::Mapped(0)` —mapped1+packed0, 9 bits— mediante el FNamePool y el receptor nativo. El vector `ps6_single_player_defaults` tiene206/289/312/330/480 bits en datos/parámetros/comando/contenido/bunch. Incluye exactamente una entrada PreviousPlayerInfos: PS6, hero/skin None, nombre vacío, bot FText vacío y spells vacío.

`GameConnection` crea Had sólo para el primer ClientHello y cuando joined, plan PS6 y cola inicial drenada están listos. Usa handle113/max212, canal1, ChSequence2, revisión80843 y defaults new_server. Las aperturas pendientes conservan prioridad. ClientSyncID no genera Had y otra secuencia ClientHello no crea una segunda respuesta.

Duplicados exactos devuelven el mismo datagrama; retry fiable reutiliza bunch/ChSequence2 con ACK/history exterior actualizado. Dos conexiones mantienen caches independientes. La sonda validó Oodle bit0, plan pendiente, ausencia de plan, malformed, Welcome real, vector60602, consumo/padding/truncados y <=1024. Límites: disponibilidad PS6 se basa en plan transmitido/drenado, no ACK específico de actor; Had se reenvía por duplicado/retry, sin temporizador ACK propio.

`cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan. Los cinco servicios se reiniciaron con esta integración y el progreso en memoria. Evidencia completa: `client-hello-research/agent-response/INTEGRACION.md`.

## 52. Post-Join: NACK activo del plan inicial

`post-join-research/INFORME.md` analizó32 sesiones reales. En peer56901 el ACK posterior marca el plan como no recibido; 31/32 repeticiones contienen NACK explícito y todas cierran Control razón0 a los16ms de Join. No es timeout. Los paquetes9 bytes son ACK y el18 bytes contiene cierre Control, no ActorChannels.

Los campos binarios examinados —envelope, exports, spawns, RepLayout, PlayerId y UniqueId— consumen correctamente y no se encontró una discrepancia probada. El primer fallo runtime posible es la apertura/spawn PC, que puede propagarse a updates posteriores. La ausencia de ClientHello a16ms no se atribuye al último bunch: su llamador normal encontrado es un temporizador.

La investigación continúa en `0x14358b030` y out-param received de `0x143752e00` para determinar si actor nulo/canal roto basta para NACK o exige reader error. No se aplicó un fix sin validar.

## 53. Finalización del tutorial y carga del progreso desplegadas

`analysis-lobby-data/agent-tutorial-noserver/completion/INFORME.md` cerró el ACK: checkpoint_set exige `Protocol=checkpoint_set_ack`, ack=request.pid, error_code0 y el mismo group_id/step. El callback nativo actualiza el mapa interno sólo con ese mensaje. Después, la continuación de tutorial genera tutorial_state_set is_clear=true; no se eleva cleared_stage antes de recibirlo.

`TutorialProgress` ahora conserva stage/is_clear de diagnóstico, `cleared_stage` monotónico y `checkpoints: BTreeMap<group_id,step>`. checkpoint_set persiste y responde ACK. tutorial_state_set false conserva clear/checkpoints; true eleva cleared_stage con max. Ambos protocolos se procesan antes de plantillas.

Al construir lobby_response, una cuenta sin clear conserva la plantilla original. Tras clear se combinan matchmaking_setting y demás campos con:

```json
"user_options":{"tutorial_state":cleared_stage},
"user_checkpoint":{"grupo":step}
```

user_checkpoint contiene siempre el mapa completo. Tras completar paso1 se envía tutorial_state1, no2: el paso2 queda habilitado, no marcado como completado. Empezar paso2 con is_clear=false no reduce el valor persistido.

La sonda TCP cifrada validó checkpoint ACK exacto, ausencia de campos antes del clear, carga tutorial_state1 tras true, conservación al iniciar stage2 false, mapa completo con dos grupos, reconexión con la misma máquina y cuenta nueva sin campos. `cargo fmt --check`, `cargo test --offline` y `cargo build --offline` pasan; los cinco servicios se reiniciaron con esta versión.

El almacenamiento sigue siendo en memoria del proceso, no en disco. El usuario debe terminar el paso1 con esta build para producir la secuencia checkpoint ACK→clear; la activación visual del tutorial2 requiere confirmación real.

## 54. Catálogo local de 41 héroes en lobby_inven_info

`analysis-lobby-data/agent-hero-catalog/INFORME.md` demuestra que hero_info[][0] es HeroID y HasHero comprueba la presencia de esa clave. Las posiciones1/2 son enteros opacos; la compra nativa crea `[HeroID,0,0]`. La cuarta posición se lee pero no se conserva en CollectionHeroInfo. Nivel/maestría pertenecen a otro protocolo.

El join validado de DT_HeroList/DT_HeroSkin produjo41 clases habilitadas:1001–1007,1009–1038,1040–1043. Se excluyeron1008/1039/1044 por no tener HeroClass registrada. `hero-info-candidate.json` contiene41 tuplas `[HeroID,0,0,0]` como política local de todos desbloqueados con altas nuevas, no respuesta oficial ni progresión recuperada.

Se insertó exactamente esa candidata en `responses-auto-join/lobby_inven_info.json`, sin user_hero_mastery_record ni skins extra. Una sonda TCP cifrada comparó el array completo byte/lógicamente con la candidata, verificó41 IDs únicos, tuplas de4 posiciones, ceros y exclusiones. La plantilla activa se lee en la próxima entrada al lobby sin recompilar. La UI tiene código para construir slots desde assets locales; la visualización real de Héroes/Colección queda pendiente de confirmación del usuario.

## 55. Persistencia durable y endpoints LAN desplegados

Se añadió `--tutorial-progress-file PATH` para mode overprime. El frontal activo usa `state/front-19001/tutorial.json`, con un único escritor. El formato local v1 conserva por machine_id stage/is_clear/cleared_stage y todos los checkpoints. Carga valida tipos, duplicados, overflow y recursos; archivo ausente equivale estado vacío y no se crea hasta la primera actualización.

Cada cambio se aplica sobre copia, escribe temporal completo con flush/sync_all y reemplaza destino. Windows usa MoveFileExW REPLACE_EXISTING|WRITE_THROUGH. Un fallo conserva memoria/archivo anteriores y no envía ACK satisfactorio. La sonda cubrió tres reinicios, dos frontales con rutas distintas, JSON corrupto, duplicados, overflow y fallo real de reemplazo con handle exclusivo; el archivo previo quedó idéntico. Detalle: `completion/DURABLE.md`.

Para LAN, region_ips usa `{ip}` de advertise. mm_request usa nuevos `{game_ip}`/`{game_port}` derivados de --game-endpoint; así IP frontal y endpoint de juego pueden diferir. La sonda comprobó región192.0.2.10 y force_join192.0.2.20:7778 en la misma configuración. Los comandos LAN requieren bind0.0.0.0 y advertise/game endpoint de la IP LAN; cada cliente debe parchearse con el CDN alcanzable. No se abrieron puertos ni se cambió firewall.

La build estándar pasó y los cinco servicios se reiniciaron con disco, héroes y placeholders. El modo local conserva127.0.0.1 al renderizar.

## 56. NACK post-Join: enlace restante en exports

`post-join-research/nack-cause/INFORME.md` distinguió received=0 explícito de cierre fatal sin actualización ACK. b54b pertenece a partial y no aplica a nuestros bunches; b74a marca Archive error pero no selecciona por sí solo NACK. Actor nulo/canal roto tampoco basta.

PC LevelNetGUID5/clase15/paths/herencia son coherentes; no hay condición runtime fallida demostrada. ChType Actor/number0 coincide con emisor nativo y no debe corregirse. El siguiente enlace causal es `0x14358b85b → 0x1437749f0` y `bunch+0x29 bit0`: un error de exports podría abortar apertura y hacer que un update posterior produzca NACK. No hay fix validado todavía.

## 57. Modelo de cuentas actual y trabajo GUID solicitado

Actualmente el perfil frontal se indexa por enter_server.machine_id; en el usuario es DESKTOP-D3K0ALF-1508AD3CE2AF4C46B5F2E9F9584A489E en Unreal y el componente32hex en frontal. OPUserID=25874078 y UniqueNetId se conservan en GameConnection; PlayerId256+ es identidad de actor por sesión, no cuenta persistente. RoomService genera nickname PlayerN para salas custom, sin autenticación de plataforma.

El servidor local confía en los identificadores presentados. Dos conexiones con el mismo machine_id comparten perfil; conexiones con otro machine_id tienen perfiles distintos. La persistencia durable usa esa clave actual.

A petición del usuario se investigan: ID aleatorio128bits por ejecutable parcheado, enlace frontal/UniqueNetId, y rechazo de un segundo actor activo con el mismo ID. Un GUID incrustado puede copiarse con el ejecutable; el servidor podrá impedir duplicados activos, pero no prometer que los bytes no se copien. La protección adicional requeriría credenciales/desafío criptográfico. No se presenta ese trabajo como desplegado todavía.

## 58. Skip de los cuatro tutoriales desplegado para todas las cuentas

`completion/skip-all/INFORME.md` extrajo DT_TutorialPage: cuatro filas PC con TutorialNum1–4 y N_enable0–3, más sus equivalentes PlayStation. El máximo válido es **4**:3 completa1–3/habilita4;4 completa1–4. El autoarranque `0x1419cfea0` exige player+0x930==-1, por lo que4 lo evita. Las filas conservan TutorialEnable/Lock y la selección permite replay.

Se añadió `--skip-tutorial` para mode overprime. En lobby_response:
- cuenta nueva: `user_options.tutorial_state=4`, sin user_checkpoint sintético;
- cuenta existente: `max(estado,4)` y mapa user_checkpoint completo preservado;
- replay/notificación posterior: el estado efectivo no baja de4.

Sin la opción se conserva progresión normal. No se fabricó user_checkpoint{"1":3/4}: DT_User_CheckPoint no demuestra ese sentinel. El onboarding independiente puede tener escenas propias; su límite queda documentado si aparece otra pantalla.

La sonda con dos frontales validó skip nuevo/existente/replay, cuenta aislada, ausencia de checkpoints sintéticos, modo normal1 y rechazo CLI fuera de overprime. La build estándar pasó y el frontal activo quedó con `--tutorial-progress-file ... --skip-tutorial`. Replay sigue disponible por código; la interacción visual requiere confirmación del usuario.

## 59. Rechazo de cuenta duplicada: protocolo y alcance

`analysis-multi-instance/agent-active-account/INFORME.md` identifica NMT_Failure ID6 con payload uint8+FString reason; vector `duplicate_install_guid` validado. La reserva debe ocurrir en Login antes de Welcome/PlayerId, no en Join. Un registry por proceso UDP con lease peer+cookie/generación permite retry del propietario y rechaza otro peer; expiración/reset/cookie liberan.

Frontal y UDP son procesos separados: unicidad de actor puede implementarse localmente en UDP sin IPC; una única sesión combinada requeriría grant compartido o autoridad IPC, no disponible. OPUserID actual no es único y PlayerId no es persistente. La implementación depende del formato canónico del install GUID aún en investigación. No se desplegó registry ni se prometió autenticación contra copias.

## 60. NACK: primera discrepancia binaria demostrada en ChSequence

`post-join-research/nack-cause/exports-error/INFORME.md` cerró exports: marker NetGUID0, count2, profundidad3 y1425 bits exactos; nivel/clase/paquetes/paths son válidos y unresolved queda pendiente sin reader error. No corresponde cambiar exports.

La siguiente guarda `0x14358b8a8` exige Bunch.ChSequence==InReliable[channel]+1. En peer56901, initial_out_sequence3034→seed986→primer fiable esperado987 en cada canal Actor. Control ya usaba987/988. Los cuatro opens locales llevaban literal1, que el receptor extendía a1025 y dejaba pendiente antes de apertura/spawn. Con987 se entrega inmediatamente. Esto explica el NACK sin necesidad de error exports.

La corrección quedó integrada y desplegada: las cuatro aperturas usan `(initial_out_sequence(cookie)+1)&0x3ff`, mismo valor en canales1/2/3/4, sin contador global ni contador Control actual. Had en canal1 usa `(initial_out_sequence+2)&0x3ff` si no hay fiable intermedio. El vector real corregido conserva635 bytes y cambia sólo ocho posiciones de los cuatro ChSequence a987; Had usa988. `post-join-research/nack-cause/exports-error/FIX.md` documenta además wrap, dos conexiones, retransmisiones, plan pendiente, packetización, Welcome real y checker. La aceptación del cliente con esta build queda pendiente: no hay una sesión UDP real posterior a ese despliegue en las capturas disponibles.

## 61. Progresión de las cuatro fases y replay

`analysis-lobby-data/agent-tutorial-noserver/phases/INFORME.md` confirma PC101–104: habilitación con cleared_stage0/1/2/3 y clear produce1/2/3/4. Las cuatro usan LV_Agolith_P/matching_type6. Sólo fase1 tiene CompleteTutorial group1/step1; grupos2/3 son primera victoria/derrota, no fases2/3. Clear4 no crea fase5. Clears2–4 no necesitan ACK especiales.

Cada fase declara Reward_Item10000201/RewardValue100, moneda subtipo201, pero no se encontró protocolo de entrega por fase ni enlace DT_Reward suficiente. No se inventó saldo/JSON. Onboarding group1/step2 tiene recompensa separada documentada con cinco objetos exactos.

La sonda del agente validó clear1→1,2→2,3→3,4→4, replay4→fase1 sin downgrade, mapa completo, reconexión y recarga durable. Detectó que checkpoint sin clear se omitía en lobby; se añadió el caso cleared_stage0 cuando checkpoints no está vacío. La sonda posterior verificó checkpoint-before-clear→tutorial_state0+mapa, cuatro clears, replay y group1/step2 completo. El cambio queda listo para el próximo despliegue. Falta validación visual real de clears2–4 cuando se jueguen sin skip.






















## 62. GUID por instalación y actor único desplegados

`patch_client --install-id` genera un UUIDv4 con el RNG del sistema y parchea el getter `0x141c69220` y la rama StableNullID `0x1413b1604`, de modo que frontal y NMT_Login usan el mismo sufijo de32 hex. El servidor canonicaliza ese sufijo en `Name` y `UniqueNetId`, exige que coincidan y reserva el GUID antes de Welcome. Un peer distinto recibe NMT_Failure ID6 con `duplicate_install_guid`; no obtiene PlayerId ni actores. Reintentos del mismo peer+cookie conservan su sesión. Cambio de cookie, expiración y Hello nuevo liberan la reserva.

Se verificó el Welcome real de42 bytes, Failure28 bytes, dos GUID distintos con PlayerId256/257, retransmisiones, IDs inválidos y reconexión. Una prueba por sockets ejerció stateless, Oodle y el bucle UDP real: duplicado, distinto, cookie y expiración pasaron. Ghidra validó el ejecutable instalado con ID `E8DFB0A34B4447428B6D8FF59B4F9147` y SHA256 `bf11e1ac97da55caf91f774e13d9ffa89e9fe3988f6a069c825ceaeee81e4bd6`. Detalle: `analysis-multi-instance/agent-active-account/INFORME.md`, sección10. La validación de una ejecución real del nuevo cliente queda pendiente.

## 63. Equipamiento, skins base y maestría integrados

`analysis-lobby-data/agent-hero-selection/INFORME.md` recuperó `hero_id` numérico y `equip_info` como cadena para actualizar equipamiento. La política local inicial usa héroe1002/skin1002001, ambos observados en el catálogo y la actividad del tutorial. `lobby_inven_info` contiene41 héroes y sus41 skins base únicas; no se rellenan timestamps ficticios de gestos/emblemas. Las16 caras iguales eran slots serializados del widget con héroe cero, no16 skins duplicadas enviadas por Rust.

`hero_mastery_detail_info` devuelve `user_hero_mastery_record` y detalle con el héroe correspondiente, nivel/punto nativos por defecto y estadísticas cero. `lobby_inven_change_equip` responde `ack=pid`, `s_result=true`, `hero_id` y `equip_info`. El handler acepta la skin base del héroe poseído y rechaza IDs de héroe desconocidos y skins no base no poseídas; no concede skins arbitrarias.

Una sonda TCP real negoció welcome y validó cifrado, inventario, héroe inicial, maestría0→1002, héroe1019, ACK5353/5354, base1019001, no poseída1019002, héroe inválido1008 y formato de las41 tuplas. La selección visual, actualización de los16 slots y sustitución de placeholders requieren la siguiente validación de runtime; no se afirma todavía que esa pantalla esté reparada.

## 64. Gate de Batalla contra IA y Pawn inicial

`analysis-match-start/agent-bots/INFORME.md` demostró que `maps=[]` impide emitir `mm_request`. Se añadió la entrada `LV_Agolith_P`, habilitada, cinco jugadores y `match_type=3`; `mm_request` conserva `force_join` y ahora usa tipo3. La sonda TCP verificó mapa, tutorial4 y endpoint independiente192.0.2.20:7778. No se afirma que VS_AI cree bots ni que el mapa ejecute ese GameMode: eso exige continuar el flujo de partida.

`analysis-actor-bootstrap/possession-research/agent-pawn-class/INFORME.md` identificó JoinBattle handle122 como disparador de spawn y PossessToMyCharacter_Internal132 para poseer CurrentCharacter. El tutorial1 configura skin1002006 y clase `/Game/InGame/Heroes/Hero_Twinblast_0301.Hero_Twinblast_0301_C`; dedicated depende de SelectedHeroSkinID y lock-in, no de esa clase tutorial fija. El setter del default tutorial y el emisor posterior a JoinBattle siguen en investigación.

Los lanzadores `start-local.cmd` y `start-network.cmd` ahora levantan CDN, login19000, frontal19001 con tutorial completo/persistencia, UDP7777 y ping27760, con endpoints LAN separados y LV_Agolith_P por defecto. No lanzan el cliente ni automatizan UI.

## 65. Selección de héroe asociada al perfil

`RoomService` conserva ahora `HeroLoadout {hero_id,skin_id}` por machine_id, con default local1002/1002001. Los machine_id de32 hex se canonicalizan a mayúsculas; reconectar con otro connection_id y el mismo GUID recupera la selección. El mapa no se elimina en disconnect y distintos perfiles tienen selecciones independientes durante la vida del proceso frontal.

Tras un `lobby_inven_change_equip` válido, el servidor guarda héroe/skin antes de entregar el ACK. Las siguientes respuestas `lobby_inven_info` usan `{selected_hero_id}` y `{selected_equip_info}`; `hero_mastery_detail_info` con hero_id0 usa el héroe seleccionado en vez del default fijo. El request de equipamiento exige pid numérico, héroe poseído y skin base; una skin no poseída, héroe desconocido o ausencia de enter_server no cambia el estado guardado.

La sonda TCP cifrada validó selección1003/1003001, inventario posterior, maestría0→1003, reconexión con GUID en minúsculas/mayúsculas, segundo perfil independiente1002, skin explícita1003001 y conservación tras skins1003002, héroe1008 o equipamiento anónimo rechazados. Resultado: `ALL PROFILE LOADOUT CHECKS PASSED`. La persistencia de loadout entre reinicios del frontal todavía no está implementada; el progreso durable de tutorial sí conserva su archivo separado.

## 66. Selección durable compartida entre frontal y UDP

`--hero-loadout-file PATH` guarda `[1,[[machine_id,hero_id,skin_id],...]]`, con GUID32hex canónico,41 héroes permitidos y sólo la skin base correspondiente. La escritura usa temporal/create_new, flush/sync y reemplazo atómico; un fallo conserva mapa/archivo y no envía ACK. El frontal escribe y Unreal lee un snapshot por GUID tras NMT_Login. Las cuentas sin entrada usan1002/1002001 sin crear una entrada default.

El agente verificó tres reinicios del frontal, dos cuentas, canonicalización, JSON corrupto/duplicados/límites y fallo real de reemplazo. Una prueba adicional entre procesos equipó A1003 y B1004 por TCP cifrado; UDP generó nueve bunches con esos héroes/skins y PlayerId256/257. Una cuenta sin entrada usó1002/1002001; tras actualizar A1005 y reemplazar su cookie, la nueva sesión recibió1005/1005001 y PlayerId259. Detalle durable: `analysis-lobby-data/agent-hero-selection/DURABLE.md`.

## 67. RPC de selección en el plan inicial

Se añadieron codecs para SetSelectedHero_S2AC handle92 (FName HeroID + bool lock-in) y SetSelectedHeroSkin_S2AC handle91 (FName SkinID), máximo PlayerState97, contenido Actor y bunch fiable canal4. Los FName numéricos usan NetworkName::Unmapped con número0; una referencia de bits independiente produjo106 bits para1002+true y129 para1002006.

`GameConnection` acepta una HeroSelection antes de crear el plan. Sin selección, el plan real corregido peer56901 permanece exacto en635 bytes/siete bunches. Con selección, añade héroe y skin tras el enlace PC→PS: apertura PS987, héroe988, skin989, todos aceptados por ReliableChannelReceiver. También pasaron retry exacto, nueve bunches, Oodle y wrap apertura0→héroe1→skin2. Los vectores están en la evidencia de `agent-possession-trigger` y `agent-battle-codecs`.

## 68. Dispatcher JoinBattle/posesión/ACK integrado

`ClientRpcEvent` incluye ahora JoinBattle122, PossessToMyCharacter_Internal132 y ServerAcknowledgePossession66. El handler guarda parámetros/estado por conexión y main registra los eventos. Los codecs de `agent-battle-codecs` verificaron13 vectores Ghidra: booleanos con presence/value, Pawn con presence+NetObjectReference y132 sin parámetros.

Una sonda partiendo del Hello/Login/Join real comprobó JoinBattle(false,false), duplicado entregado una vez, ACK318 retenido hasta recibir Possess317 y liberación ordenada Possess→ACK. Un JoinBattle truncado devolvió error sin sobrescribir el valor anterior y conservó el bunch para inspección. Un Hello nuevo limpió selección, JoinBattle, posesión, ACK y lease. No se generó Pawn ni ClientRestart automático: esos pasos necesitan el actor real y su NetGUID.

## 69. Causa de los placeholders visuales

`analysis-lobby-data/agent-hero-selection/runtime-default/INFORME.md` demostró que lobby_inven_info actualiza equipamiento, pero no InventoryClientData+0x28/+0x30/+0x38 ni selecciona el primer Collection slot. Por eso los datos de41 héroes no bastan para la vista inicial. `Bloque de texto` procede de Bind_TXT_HeroSubTitle; las claves reales son HeroDescription/HeroSubName y UI.Stat_*. Gesto necesita héroe no cero; Maestría sí llega a sus setters con record→detail e ID no cero.

La corrección local mínima de SelectHeroSlot/delegates está en investigación. No se añadió un campo JSON inexistente ni se afirmó que las tarjetas ya se vean correctamente.

## 70. Autómata de matchmaking VS_AI

La investigación `analysis-match-start/agent-bots/matchmaking/INFORME.md` recuperó mm_matched con wait_time20, aceptación mm_accept sin pid correlacionada por conexión, mm_update sólo de progreso y force_join posterior a MATCH_READY. La implementación intercepta estos protocolos antes de las plantillas: mm_request válido crea una generación WAIT_ACCEPT y responde mm_matched; extend_region no requiere ACK; decline/remove invalidan; aceptación tardía no viaja.

Para la política local VS_AI de un jugador, una aceptación válida marca MATCH_READY y devuelve force_join tipo3 al game_endpoint. No se infiere que esto sea el algoritmo oficial multiusuario ni se crean bots con este mensaje. La validación cubre precedencia sobre la antigua plantilla, duplicados, conexión cruzada, cancelación/rechazo, modos inválidos, expiración y nueva generación.

## 71. SelectHero/SelectHeroSkin cliente→servidor integrados

El dispatcher reconoce ahora SelectHero157 (FName HeroID + IsLockIn) y SelectHeroSkin158 (FName HeroSkinID) con máximo PlayerController212. Conserva los últimos valores por conexión en campos separados de la HeroSelection inicial cargada desde disco; así preview/lock-in posteriores no reescriben retroactivamente el plan ya transmitido.

La sonda partió del Join real y comprobó preview1002 false, duplicado entregado una vez, skin1002001 independiente, lock-in posterior true conservando skin, y ausencia de mutación del plan inicial. Un SelectHeroSkin truncado fue rechazado sin sobrescribir la selección anterior y su bunch quedó preservado. La build estándar pasó y el incremento quedó desplegado. La creación del Pawn y la réplica a otros jugadores dependen del plan de spawn en investigación.

## 72. NetGUID únicos de PC/PS por jugador

`PlayerIdentity` conserva `PlayerNetGuids {controller,player_state}` asignados transaccionalmente en Join. El primer jugador mantiene PC4/PS6; el allocator reserva22/24 para el segundo,26/28 para el tercero y evita overflow. Los NetGUID de clase/package y los actores compartidos GameState2/WorldSettings3 permanecen como antes.

El plan usa el controller para el spawn PC y Actor.Owner, y el player_state para spawn PS, enlace PC→PS y HadServerRevisionCheck. Owner permanece en canal4; la prueba detectó y corrigió una parametrización que habría usado el GUID como canal. PlayerId y NetGUID se confirman juntos después de codificar el plan.

La validación reprodujo exactamente el plan real635B del primer jugador. Después comprobó PlayerId256/257/258 con PC4/PS6,22/24,26/28, Owner y enlaces correctos, retry sin consumo y Had del segundo con PreviousPlayerInfos→PS24. Esta es la base de identidad de actores para una partida compartida; la replicación de actores remotos y movimiento sigue pendiente.

## 73. Selección inicial dedicated como preview y Had coherente

La revisión del handler SelectHero demostró que un lock-in previo impide la selección posterior. Por ello UDP ahora carga el HeroLoadout del archivo como preview `is_lock_in=false`; el lock-in definitivo debe llegar mediante SelectHero157. El flujo tutorial con true permanece disponible en los codecs, pero no se impone al inicio dedicated.

HadServerRevisionCheck ya no devuelve hero/skin None cuando existe una HeroSelection inicial: copia los NetworkName de héroe y skin junto al PlayerState NetGUID correspondiente. Una prueba UDP real con `heroes.json` comprobó plan1003/1003001 con lock_in=false y Had PS6 con exactamente esos mismos nombres. La build estándar pasó y la corrección quedó desplegada.

## 74. Parche de selección visual del primer héroe instalado

El cliente original ya contiene `FUN_141938f80`, que conserva una selección existente o toma el primer HeroID real de Collection y emite el delegate correspondiente. Se añadió `--collection-auto-select` al parcheador para reintentar esa apertura desde `0x141934f4f` sólo cuando no hay selección actual ni pending. El stub reutiliza las funciones originales, no fija un ID y conserva selección manual.

La primera cueva propuesta se descartó por incluir padding virtual sin respaldo raw. La aplicada usa cueva CC real de719 bytes en VA140575d31, sin referencias y precedida por RET. Ghidra validó los85 bytes, tres call targets y el GUID E8DF...; el diff del baseline quedó limitado a89 bytes hook/stub. El cliente Steam y client-patched tienen SHA256 `64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641`; el original y el backup GUID se conservan. La validación visual runtime queda pendiente.

## 75. PC/PS remotos, PlayerArray y Had compartido desplegados

`agent-remote-actors` implementó snapshots al Login y fanout al primer Join. Los PC/PS remotos usan canales5/6,7/8… por receptor, aperturas fiables sin exports y nivel/clases ya mapeados. Incluyen Owner, PlayerId/UniqueId, enlace PC→PS y selección opcional. Las colas propias tienen prioridad y los datagramas permanecen <=1024. Tres clientes/sockets, llegada tardía, retries y fanout bidireccional pasaron; el plan propio sin remotos sigue exacto en635B.

`agent-player-array` demostró que GameState.PlayerArray es un TArray local sin CPF_Net ni comando RepLayout. No hay que enviar un array en canal2: el cliente añade cada PS al abrirlo y completar BeginPlay. Por ello Had ahora construye PreviousPlayerInfos desde todos los snapshots compartidos, ordenados por PlayerId, y espera a drenar los actores remotos pendientes.

Los contenidos Had `[6,24]` y `[6,24,28]` coincidieron exactamente con los vectores independientes Ghidra (444 y558 bits). También se comprobó que un ClientHello con remotos aún en cola no produce Had prematuro. La baja/destrucción remota al desconectar, Pawn, movimiento y validación visual multijugador siguen pendientes.

## 76. Plan de Pawn base: estructura cerrada, transform aún abierta

`analysis-actor-bootstrap/possession-research/agent-pawn-spawn-plan/INFORME.md` cierra skin1002001→`/Game/InGame/Heroes/Hero_Twinblast.Hero_Twinblast_C`. La auditoría `layout-correction/` fija los handles reales Pawn Owner15, Pawn.PlayerState19, Pawn.Controller20, PC.Pawn19 y PS.ControllingCharacter58, además de ClientRestart40, ACK66 y PS71. Los antiguos35/39/40/78 están marcados como obsoletos. Las41 clases base comparten metadata net y mappings validados; los NetGUID de actor son mappings locales.

No se desplegó el spawn. `FirstSpawn` mezcla puntos, filtra equipo, puntúa actores runtime y puede ajustar Z mediante trazas; los diez transforms de `Point_PlayerSpawn` están extraídos, pero elegir uno estáticamente no reproduce esa selección. La codificación de vectores no nulos y las propiedades iniciales de movimiento/estadísticas tampoco están cerradas. El vector estructural con flags de transform a cero no se presenta como Pawn posicionado ni jugable.

## 77. Sala personalizada de dos clientes validada por TCP

Una sonda con dos perfiles GUID y frames cifrados ejerció el frontal real: A creó `room-1` para LV_Agolith_P, B la descubrió por roomlist y se unió con ID string/password. El ACK de join y `custom_ls_Join_Not` entregaron la misma sala actualizada A+B, con host A y B en slot1.

B no pudo iniciar y no produjo fanout. A recibió ACK de `custom_ls_gamestart` y ambos clientes recibieron exactamente el mismo `custom_ls_gameStart_Not` con `force_join=192.0.2.40:7781`, match_type0. Al desconectar B se eliminó su membresía; al desconectar A desapareció la sala vacía. Resultado: `ALL CUSTOM ROOM CHECKS PASSED`.

Esto valida el transporte y la coordinación de sala para amigos, separado del autómata VS_AI. El inicio actual depende del host; no existe un protocolo readiness implementado en esta ruta. La partida posterior sigue requiriendo Pawn/movimiento.

## 78. Correcciones de timeout y ciclo de vida frontal

Una revisión estática encontró cuatro fallos que quedaron corregidos: los mm_request duplicados vigentes ahora son silenciosos y no vuelven a anunciar20s con deadline viejo; cada conexión revisa su deadline con lecturas de500ms y envía `mm_timeout` activamente aunque el cliente no transmita; un error de push ya no desregistra otra sesión; y disconnect devuelve pushes `custom_ls_leave_Not`/`custom_ls_changeHost_Not` con los campos recuperados por Ghidra.

La prueba real midió mm_timeout a20,392s sin ningún paquete cliente, comprobó aceptación tardía inválida y nueva generación. En salas, la baja de invitado envió leave con roster actualizado y sin cambio de host; la baja del host envió leave+changeHost y el invitado promovido pudo iniciar. Resultado: `ALL STATE FIX CHECKS PASSED`. La build estándar pasó y los servicios quedaron desplegados.

## 79. Correcciones de transporte desordenado y selección efectiva

La auditoría UDP identificó y la implementación corrigió: Hello antiguo que podía reiniciar otra sesión, Hello nuevo antes de Login que no renovaba seed, primer Join atrasado ignorado y ausencia de ACK para paquetes fuera de orden. PacketAckTracker ahora marca llegadas tardías dentro de256 posiciones, conserva secuencias pendientes y amplía las palabras de historial necesarias. Un primer Join se procesa aunque su packet sequence sea anterior al high-water; duplicados ya confirmados conservan cache.

Las pruebas cubrieron Join15679 después de15680, RPC15699 después de15700, un paquete40 posiciones atrasado con segunda palabra ACK/bit8, paquete antiguo fuera de ventana, Hello nuevo pre-Login y Hello viejo tras la nueva sesión. Resultado: `ALL TRANSPORT FIX CHECKS PASSED`.

`effective_selection` separa el plan inicial de la selección viva. SelectHero preview/lock y SelectHeroSkin actualizan snapshots y Had pendiente; lock calcula skin base y una skin explícita posterior la sobrescribe. La prueba conservó plan1002, produjo effective1003/1003001 y comprobó Had y snapshot remoto futuro con esos valores. Resultado: `ALL EFFECTIVE SELECTION CHECKS PASSED`.

Queda pendiente una capa de retransmisión por ACK para fanout remoto posterior al Join; drenar la cola antes de send_to no basta para pérdida UDP. No se declara resuelto ese punto. Los fixes de transporte desordenado y selección efectiva de esta sección quedaron desplegados tras pasar la build estándar.

## 80. Movimiento packed y transforms de spawn determinados

`analysis-actor-bootstrap/movement-research/agent-server-move/INFORME.md` determinó ServerMovePacked39 y ClientMoveResponsePacked30, no fiables en OP_Character, máximo nativo50, con default NetUsePackedMovementRPCs=1 y max2048 bits. ClientAckGoodMove23, ClientAdjustPosition24 y ClientVeryShortAdjustPosition31 reemplazan la suposición ServerAckGoodMove. InAccel usa Vector_NetQuantize10, ClientLoc Vector_NetQuantize100 y AdjustPosition transporta float32. Sus vectores y validación están documentados; la réplica a otros clientes requiere ReplicatedMovement y estado asociado.

`agent-pawn-spawn-plan/transform/INFORME.md` cerró EngineNetVer17: Location de spawn usa QuantizeActorLocationOnSpawn=1, precision17/tres enteros19 bits y `(valor-262144)*0.1`; Rotation lleva presencia+uint16 por componente. Point1 y Point6 producen payloads exports+spawn de663 bits verificados independientemente. FirstSpawn quedó modelado con mezcla RNG, equipos, reglas0/1/2, score XY y21 escenarios. La coordenada final todavía depende de RNG, actores runtime y posible traza; el modelo evita fijar una coordenada arbitraria.

## 81. Recompensas de tutorial: protocolo de onboarding, fases aún sin grant

`analysis-lobby-data/agent-tutorial-noserver/rewards/INFORME.md` confirmó para checkpoint1/2 una candidata con `reward_group_id=Reward_UserCheckPoint_NewUser_Tutorial1st` y cinco héroes reales1020,1023,1012,1002,1003. La captura demuestra que ese checkpoint puede preceder tutorial_state_set clear, por lo que los grants deben ser independientes. La posesión se sincroniza por hero_info antes del popup.

Para fases1–4 no existe ACK en tutorial_state_set ni una fila DT_Reward10000201/100; lobby_response/inven_info pueden sincronizar, pero el saldo absoluto oficial no está determinado. diamond/diamond_free/gold son setters absolutos, no deltas. Una implementación necesita ledgers durables separados por cuenta/fase y cuenta/onboarding para impedir duplicados en replay. No se generó JSON de fase ni saldo. La asociación item201→gold queda como política local no demostrada. La política actual de41 héroes ya posee los cinco objetos de onboarding; no se añadió un grant duplicado.

## 82. Bajas remotas y respuestas owner de selección desplegadas

El codec ActorChannel close recuperado usa open0/close1/reason0, fiable, payload vacío y siguiente ChSequence; mide156 bits. La baja cierra PS→PC, elimina PS de PlayerArray por EndPlay y deduplica PlayerId+NetGUID sin reutilizar canales. Main propaga expiry, cookie replacement, Hello reset y close explícito. Las pruebas cubrieron tres clientes, B2 PlayerId259/PC30/PS32, cleanup antiguo sin borrar B2, Had nuevo[6,28,32] y cache antiguo intacto, sockets con expiración real30s y máximo1023B.

SelectHero aceptado ahora emite PS92 al owner; SelectHeroSkin emite PS91. Las secuencias propias continúan tras apertura/selección inicial: prueba987/988/989→preview990/lock991/skin992. Had espera esas respuestas y usa effective selection. Un segundo lock y SkinID cero se ignoran sin respuesta ni cambio. Resultado: `ALL OWNER SELECTION CHECKS PASSED`.

`server/src/spawn.rs` quedó incorporado al crate con diez puntos reales, RNG/mezcla, reglas0/1/2, score, equipos y ajuste/traza explícito. Sus21 escenarios coincidieron con la simulación Ghidra. Todavía no crea Pawn ni serializa wire transforms; la retransmisión por ACK de fanout/cierres posteriores y RoundHandler siguen pendientes.

## 83. Codecs numéricos de spawn y movimiento incorporados

`unreal.rs` añade DynamicActorSpawnTransform con Location Quantized EngineNetVer17/RawFloat explícito, Rotation por ejes y Scale/Velocity opcionales. Los wrappers anteriores quedaron byte-idénticos. Point1/Point6 generan663 bits y conservan Actor8/Level5/Class23. La implementación corrigió el vector previo que empezaba transform en576 y convertía Class23 en87: el inicio válido es577 y no lleva InitialContent. Pasaron roundtrip, reencode, todos los truncados, padding, campos opcionales e inválidos.

`server/src/movement.rs` quedó incorporado con VectorNetQuantize10/100, CVTSS2SI, clamps/saturación, payload LSB-first y decodificación estricta. Los13 vectores Ghidra y casos NaN/Inf/overflow/redondeos/padding pasaron. `spawn.rs` continúa como selección de puntos y `unreal.rs` como wire; todavía no se crea el Pawn en GameConnection ni se procesa ServerMovePacked.

## 84. RoundHandler, posesión y red de 41 héroes integrados

La auditoría `possession-research/agent-pawn-spawn-plan/layout-correction/` corrigió los handles RepLayout: Owner15, PC.PlayerState18, PC.Pawn19, PS.PlayerId24, PS.UniqueId27, PS.ControllingCharacter58 y Hero Pawn15/19/20. El baseline vigente es `layout-correction/native-layout-plan-peer56901.hex`, de635 bytes; el vector anterior conserva el mismo tamaño pero contenidos obsoletos. ReplicatedMovement usa handle6 y `replicated_movement.rs` reproduce23/23 payloads y ActorContent.

`hero_classes.rs`, `hero_pawn.rs` y `hero_network_metadata.rs` cubren41 clases base. Todas comparten SerializeIntMax50,53 comandos y handles6/15/19/20, sin funciones o propiedades net BP añadidas. Murdock fue validado con apertura, posesión, ACK66 y proxy; los proxies no reciben ClientRestart ni PS71.

RoundHandler tiene codecs, countdown por segundo, RPC21, autómata VS_AI, snapshots y fanout por GameState2. El guard Blueprint de JoinBattle exige Activated90+lock para visibilidad; el click no añade otra fase. El proceso UDP inicia el reloj con `--round-teams-file` y cero bots explícitos; una prueba de socket real recibió Waiting60. La composición oficial de bots VS_AI no quedó determinada y no se autocompleta 5v5.

`match_spawner`/`battle_runtime` ya crean Pawn tras JoinBattle con semilla y regla explícitas. La prueba del binario real completó Hello/Had→SelectHero157(lock)→JoinBattle→Pawn8 con ClientRestart/PS71 derivados de cookie. Los segundos spawns exigen CharacterData y trazas reales; no se inventan cápsula, colisión o navegación.

El dispatcher ServerMovePacked39 conserva eventos y no genera ACK automático. Handle30 y ReplicatedMovement de proxies usan una cola no fiable de una emisión; las pruebas confirmaron reenvío escalado idéntico y ausencia de retransmisión. La validación/reconciliación de posición y la ejecución visual con Paragon siguen pendientes.

## 85. Runtime de movimiento y commit autoritativo

Los 41 héroes comparten LocationQuantizationLevel0, VelocityQuantizationLevel0 y RotationQuantizationLevel BYTE. `hero_movement_config.rs` lo fija desde la cadena AActor y las comprobaciones CDO/INI; no usa los ejemplos sintéticos Level1/2 anteriores como configuración runtime. `session_movement.rs` aporta los CDO OP (ventana240, ACK0.06, corrección0.06/0.03), el INI efectivo y el adaptador ACK66. `GameConnection` ya puede inicializar ese runtime con world time y previous timestamp explícitos y procesar old→pending→current.

El procesamiento y el commit están separados: primero el backend reconcilia, después se libera su acceso al mundo, se aplica AuthoritativeMovement a WorldCharacters y se replica a proxies; sólo entonces se entrega handle30 al propietario. `WorldCharacters::set_movement_state` conserva por separado world location y replicated location para no sobrescribir una posición relativa. Las sondas comprobaron ACK, corrección, fallo de commit sin respuesta, una emisión owner y una proxy, decodificación exacta del payload y ausencia de retransmisión unreliable. El bucle UDP todavía no activa esta ruta: necesita el productor real de reloj/controller/física/posición; no se sustituyen por valores neutros.

## 86. Cápsulas de héroes y límite demostrado de Agolith

`hero_collision.rs` registra radio/altura de las41 clases base, con21 variantes y bits f32 contrastados contra42 paquetes CDO/capsule. Un Pawn recién creado guarda esos datos con escala inicial(1,1,1); un CharacterData runtime suministrado se conserva. WorldAdjustment sigue usando el personaje ya existente y exige su estado actual si habilidades posteriores cambian dimensiones o escala.

`possession-research/agent-agolith-trace/INFORME.md` extrajo467 StaticMeshActor,119 BlockingVolume y712 tiles VAND versión7, además del orden FHitResult.Time y la conversión UE→Detour. No obtuvo ningún hit.Location aceptado: faltan la escena PhysX registrada, respuestas efectivas, initial overlaps, clasificación runtime, actores dinámicos y filtros de navegación. Por tanto no existe agolith_trace.rs de producción y los segundos spawns mantienen MissingTraceData; una lista vacía o geometría parcial no se publica como traza válida.

## 87. Selección remota y snapshots de Pawn actuales

Los cambios SelectHero/SelectHeroSkin ahora se propagan a los demás clientes por PS remoto con secuencias fiables propias, incluyendo lock-in y skin. Duplicados no emiten bunches y ActorChannel.Close continúa desde la última secuencia de selección. Las pruebas compararon bytes RPC, deduplicación y cierre.

Al crear un snapshot remoto, su DynamicActorSpawn Location se sincroniza con la posición autoritativa actual de WorldCharacters y conserva encoding/rotación. Así un cliente que entra después no abre el proxy en la coordenada inicial si el mundo ya tiene otra. Se validaron posición actual, errores PlayerId/NetGUID/Location, build y redespliegue.

## 88. Ledger durable de tutorial y recompensas aún no publicadas

`analysis-lobby-data/agent-tutorial-rewards/INFORME.md` cerró item10000201/100→ItemTypeID201→Gold en DT_Currency. El formato de progreso versión2 guarda en el mismo archivo atómico stage, checkpoints, completed_stages, granted_stages y ambos flags de onboarding. La lectura versión1 conserva únicamente clear/checkpoint observados, sin backfill de fases. `checkpoint_set` mantiene el ACK mínimo demostrado y `tutorial_state_set` no recibe un ACK inventado.

Una prueba TCP cifrada real ejecutó enter_server→checkpoint1:2→clear1, reinició el proceso, comprobó lobby tutorial_state1/checkpoints y registró clear2. El archivo recargado contiene completed[1,2], grants vacíos y onboarding observado sin grant. Las escrituras preceden al ACK; estados desconocidos o grants sin clear se rechazan. El momento oficial de grants, saldo absoluto inicial, duplicados y overflow siguen indeterminados, por lo que el ledger no publica Gold todavía.
