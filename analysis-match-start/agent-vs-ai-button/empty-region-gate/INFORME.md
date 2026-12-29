# VS_AI: región vacía, estado deseado y guard de `mm_request`

## Resultado

**Investigación dirigida, sin cambios de producción.**

1. La cadena vacía tiene un guard exacto y suficiente en `0x1414fb5c0`: después de validar el mapa, el constructor copia `MatchClientData+0xf8/+0x100` (`GetDesiredMatchMakingRegion`) y, si la longitud interna del `FString` es menor que 2, sale sin serializar ni enviar `mm_request`. `Local` supera ese guard.
2. No se encontró un guard equivalente de enabled del botón. `OnDesiredMatchMakingRegionUpdated` termina en `0x141a3ee50`, que sólo actualiza el texto cuando la región tiene longitud mayor que 1. No llama `SetDisabled_LobbyPlayButton`, `CanShowPlayButton` ni `Bind_BTN_Start`. `CanShowPlayButton` (`0x141a06350`) tampoco consume el getter de región.
3. El texto inferior que permanece como placeholder “Region Area” es compatible con este código: con región vacía no se ejecuta la actualización de texto. Esto explica la presentación, pero no demuestra que la cadena vacía sea la causa del botón apagado.
4. Responder `Local` al request correlacionado vacío es compatible con el parser y con el catálogo actual (`realm=1`, `region_ips.Local`). El callback acepta la respuesta aunque no coincida con el request. Sin embargo, ese ACK escribe primero la **región global actual** en `MasterServerClientData+0x28+0xf0`; no prueba que actualice el **estado deseado de matchmaking** en `MatchClientData+0xf8`.
5. La copia global→deseado encontrada en `0x1415663ab` pertenece a la rama `my_profile`, no al callback del ACK. Por tanto, el candidato `Local` puede corregir el fallback de roomlist y aun así dejar vacío el valor que bloquea `mm_request`. Para superar ese último guard hace falta además que la selección nativa de UI o una respuesta real `my_profile` ejecute el setter `0x141500b00` con `Local`.

No se justifica repetir ni modificar `party_info`. `party_guid=-1`, `party_region=Local` y el envío único ya aparecen correctamente en la captura.

## 1. Alcance, capturas y procedencia

Archivos revisados:

- `AGENTS.md`, los documentos de coordinación indicados y el informe vivo padre `agent-vs-ai-button/INFORME.md`;
- captura nueva `1798435621850-1-127.0.0.1_53959-packets.jsonl`;
- captura previa `1798434210106-6-127.0.0.1_53783-packets.jsonl`;
- `server/src/overprime.rs:397-408`, sin editarlo;
- assets `MatchMakingRegionGroup` y `MatchMakingRegionSlot` del pak instalado;
- proyecto Ghidra `OverprimeParallel`, con `-noanalysis -readOnly`.

Captura nueva, GUID `E8DFB0A34B4447428B6D8FF59B4F9147`:

- líneas 7-9: lobby con mapa VS_AI y `Local`, seguido de `party_info=[]`, `party_guid=-1`, `party_region=Local`;
- líneas 15-17: request sin PID y request correlacionado con `region:""`; ACK con `region:""`;
- líneas 18-24: roomlists y perfil con región vacía;
- no hay `mm_request`.

La captura previa contiene dos ciclos correlacionados con `Local` y el mismo party vacío. La diferencia nueva relevante es la región vacía, no una regresión del centinela party.

Hashes:

- base original importada en Ghidra: `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`;
- ejecutable Steam actual, parcheado: `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`; no se usó como base para nuevos offsets;
- lobby activo: `726c7f9125bcd140c085e8cce5075599a1d0874afa8438b9bd1ca881302b6e0b`;
- captura nueva: `c7880ae13c6c108c323763dcfde3487e65ee8cd087f31bf1e7ca87538e45ec2a`;
- captura previa: `7ab30bba9503cf15d6913a3464154d227ef127b32b8b710b29fbbcffbc3ba08f`.

Los hashes individuales de los cuatro assets extraídos están en `assets/pak-extract.tsv`; índice y directorio del pak validan SHA-1.

## 2. Qué escribe exactamente el callback `0x141522360`

Cadena de recepción:

```text
user_region_setting_request con pid
  -> ACK correlacionado por ack=pid
  -> thunk 0x141526c10
  -> implementación 0x141522360
```

Pseudocódigo cerrado por la decompilación original:

```c
if (json_contains(response, "s_result")) {
    read_bool(response, "s_result");       // el valor no se ramifica

    if (json_contains(response, "region")) {
        FString selected = read_string(response, "region");
        master = FUN_14153d080(pc);         // MasterServerClientData
        aux = master->aux_0x28;
        if (aux != null)
            aux->region_0xf0 = selected;    // admite "" y "Local"

        compare(selected, original_request_region); // resultado no utilizado
    }
}
```

La comparación final con el request original está en `141522360.c:214-216`; no hay rama condicional que rechace una respuesta distinta. Por eso el ACK `Local` para un request vacío es compatible con el parser.

`0x14153d070` es un salto a `0x14153d080`. Este último obtiene `MasterServerClientData` desde el objeto en `PlayerController+0x230`; el campo de región escrito está en su objeto auxiliar `+0x28+0xf0`.

No hay validación de longitud, búsqueda en catálogo ni llamada al setter de matchmaking dentro de este callback.

## 3. Consumidores y los dos estados de región

### 3.1 Estado global actual: `MasterServerClientData+0x28+0xf0`

Consumidores dirigidos confirmados:

- `0x141451520`, constructor de `custom_ls_roomlist`: primero toma el estado deseado de matchmaking; si su longitud es menor que 2, usa como fallback la región global `aux+0xf0`.
- `0x14155fd20`, rama `my_profile`: copia `aux+0xf0` y la pasa al setter de matchmaking.

No apareció un símbolo reflejado `GetCurrentRegion` en las tablas consultadas. Los accesos demostrados a esta región global son directos sobre `aux+0xf0`; no se le asigna un nombre de getter no recuperado.

### 3.2 Estado deseado de matchmaking: `MatchClientData+0xf8/+0x100`

Getter:

```text
GetDesiredMatchMakingRegion
  exec thunk 0x141b95ad0
  cuerpo     0x1414dbbd0
  retorno    copia de MatchClientData+0xf8/+0x100
```

La correspondencia nombre→thunk está confirmada por los bytes de registro en `raw-region-evidence.tsv`.

Setter `0x141500b00`:

```c
if (match->desired_0xf8 != input) {
    assign(match->desired_0xf8, input);  // también acepta vacío
    broadcast(match->delegate_0x38, 0);
}
```

Setter reflejado:

```text
SetDesiredMatchMakingRegion -> thunk 0x141b97270 -> 0x141500b00
```

La tabla de registro correspondiente está en `leaf-region-bytes.tsv`.

### 3.3 Propagación global→deseado: límite esencial

En `0x141566373…0x1415663ab`, dentro de `0x14155fd20`:

```c
FString current = copy(master->aux_0x28->region_0xf0);
match = FUN_1414e04a0(pc);
FUN_141500b00(match, current);
```

El contexto de llaves y la cadena `0x144b81f88` identifican esta rama como **`my_profile`**. No es una cola común ejecutada después de cualquier ACK. Las capturas actuales no contienen `my_profile`.

Consecuencia: el ACK `Local` escribe inmediatamente la región global, pero no demuestra que escriba el estado deseado. El primer roomlist posterior puede salir con `Local` por fallback aunque `mm_request` siga viendo el deseado vacío.

### 3.4 Party

`PartyInfo+0x30` contiene `PartyRegion`, un estado separado. Algunas rutas de presentación/matching como `0x141a33b10` lo sustituyen cuando existe party. En la captura `party_guid=-1`, por lo que no hay party real cuya región deba sustituir el estado deseado.

El party push actual no llama al setter de matchmaking y no resuelve el guard de región vacía.

## 4. Inicialización y selección de región en UI

### 4.1 Assets

Se extrajeron:

- `/Game/UI/Lobby/Flow/MatchMaking/Slot/MatchMakingRegionGroup`;
- `/Game/UI/Lobby/Flow/MatchMaking/Slot/MatchMakingRegionSlot`.

`MatchMakingRegionGroup` deriva de `MatchMakingRegionGroupComponent`; su Blueprint contiene presentación, scroll y animaciones Open/Close. `MatchMakingRegionSlot` deriva de `MatchMakingRegionSlotComponent` y contiene `Bind_Text_RegionName`, ping, colores y estados del botón. La población y selección de región residen en código nativo, no en un guard Blueprint de enabled.

### 4.2 Población y selección inicial

`0x14198d430`:

1. limpia/reconstruye la lista nativa;
2. recorre el array de realms en `MatchClientData+0xb0+0x10/+0x18`;
3. crea slots sin duplicar realm;
4. obtiene `GetDesiredMatchMakingRegion`;
5. convierte el texto en realm mediante `0x1414e24a0`;
6. obtiene el texto localizado mediante `0x1414e2640` y selecciona la opción correspondiente.

`0x1414e24a0` compara la región deseada con el nombre de cada entrada y devuelve su realm ID. Si la cadena está vacía o no hay coincidencia, devuelve **0**. En el lobby actual, `Local` es **realm 1**. Por tanto, vacío no selecciona `Local`; `Local` sí coincide con el catálogo.

### 4.3 Confirmación de una selección nativa

`0x141a2e9d0` lee la clave seleccionada en `this+0x398/+0x3a0` y ejecuta, en orden:

```text
FUN_141749620 (preferencias de usuario)
FUN_141500b00 (SetDesiredMatchMakingRegion)
FUN_1415558e0 (user_region_setting_request)
```

`0x141555800` es otra ruta diferida: exige flag pendiente y longitud de clave mayor que 1 antes de llamar al setter y enviar. Una clave pendiente vacía queda filtrada en esta ruta.

El envío reflejado `SendPacket_ChangeRegionForUserSetting` usa `0x141c18890 -> 0x1415558e0`; ese API envía la cadena, pero no ejecuta por sí solo el setter. `0x1415558e0` emite primero sin PID y después con PID/callback, exactamente como muestran las capturas.

La captura no permite determinar cuál de los callers nativos produjo el request vacío; no se atribuye a un widget concreto sin evidencia runtime.

## 5. Guard exacto: botón frente a `mm_request`

### 5.1 `mm_request`: guard demostrado

`0x1414fb5c0`, líneas 45-64 de la decompilación nueva:

```c
map = find_map(match->maps, requested_map, matching_type);
if (map == null)
    return;

FString region = copy(match->desired_0xf8);
if (region.internal_length < 2)
    return;                       // no JSON ni send

// serializa region, matchingType, map, etc.
// 0x141a71cf0 envía mm_request
// 0x1414fb4e0 envía mm_request_extend_region
```

El mapa se comprueba antes que la región. Con el mapa VS_AI actual válido, región vacía es causa suficiente de ausencia de `mm_request`. `Local` tiene longitud interna 6 y pasa este guard.

### 5.2 Actualización de texto: no es guard enabled

Cadena completa:

```text
OnDesiredMatchMakingRegionUpdated
  thunk 0x141b833b0
  salto  0x141a24740
  salto  0x141a3ee50
```

Los saltos se verificaron con bytes de la base original. `0x141a3ee50`:

```c
region = GetDesiredMatchMakingRegion();
if (region.internal_length > 1 && this->text_widget_0x318 != null)
    set_text(this->text_widget_0x318, region);
```

Con vacío no escribe texto y puede quedar el placeholder observado. No modifica enabled, `ButtonState`, party, mapa ni matchmaking.

### 5.3 Límite visual concreto

- `CanShowPlayButton` (`0x141a06350`) no llama `0x1414dbbd0` ni lee `MatchClientData+0xf8`.
- `OnDesiredMatchMakingRegionUpdated` sólo actualiza texto.
- La lista de regiones cambia estados de sus propios slots, no `Bind_BTN_Start`.

Por tanto, esta investigación cierra el guard de request y el origen compatible del placeholder, pero **no cierra la causa visual del botón apagado**. Presentar `Local` como reparación visual sería una inferencia no demostrada.

## 6. Cambio candidato mínimo y precondiciones

### Candidato de política para el handler correlacionado

Para el request capturado, el vector sería:

```json
{
  "Protocol": "user_region_setting_request",
  "ack": 267763296,
  "s_result": true,
  "region": "Local"
}
```

En una sesión futura, `ack` debe ser dinámicamente el `pid` del request; el número anterior sólo documenta esta captura.

Política mínima:

```text
si request.region == "" y el catálogo activo configurado contiene Local:
    response.region = "Local"
si request.region no está vacío:
    response.region = request.region
conservar Protocol, ack=pid y s_result=true
no responder a la copia sin pid
```

Precondiciones:

- `region_realms` contiene `[1,"Local"]` y `region_ips` contiene `Local`, como en el lobby actual;
- la política local ha elegido `Local` como región por defecto; no generalizar este default a un catálogo multirregión;
- no alterar regiones no vacías ni inventar validación de regiones remotas;
- no repetir `party_info`, no cambiar `party_guid` ni `party_region`;
- no añadir `mm_request`, ACK de party ni otro push.

Efecto demostrado por el código: la respuesta es aceptada y escribe la región global actual `Local`; el fallback de roomlist puede usarla.

Precondición adicional para superar el guard de `mm_request`: `MatchClientData+0xf8` debe terminar en `Local` mediante el setter nativo de UI o la propagación `my_profile`. El ACK aislado no establece ese hecho. No se propone fabricar un `my_profile` cuyo contenido completo no se ha cerrado.

## 7. Qué probar por protocolo y qué requiere visual

### 7.1 Prueba de handler/protocolo

En una variante aislada del handler:

1. enviar lobby y comprobar que party vacío sigue apareciendo exactamente una vez;
2. enviar `user_region_setting_request` sin PID con `region:""` y comprobar que no recibe ACK propio;
3. enviar la copia con PID y vacío; exigir una única respuesta correlacionada con `ack=pid`, `s_result=true`, `region:"Local"`;
4. control con `region:"Local"`: conservar `Local`;
5. control con cualquier región no vacía: no reescribirla;
6. verificar que no se genera `mm_request` automáticamente.

Esto valida la política del servidor, no el estado nativo del cliente ni el botón.

### 7.2 Captura del cliente real después del candidato

Sin inyectar requests de juego:

- Un `custom_ls_roomlist` posterior con `region:"Local"` es el resultado mínimo esperado por fallback global. **No prueba que el deseado de matchmaking esté actualizado.**
- Un request posterior que dependa directamente del deseado, o el propio `mm_request` con `region:"Local"`, sí aporta evidencia de que el setter se ejecutó.
- Si roomlist usa `Local` pero los mensajes dependientes del deseado siguen vacíos, queda confirmada la limitación ACK-global/fallback; no corresponde repetir party ni añadir flags de lobby.

### 7.3 Validación visual manual necesaria

El usuario debe comprobar por separado:

1. si el texto “Region Area” cambia a `Local`;
2. si el botón cambia a enabled;
3. si puede seleccionar manualmente `Local` en el selector de región;
4. después de un click manual, si aparece:
   ```text
   mm_request matchingType="3" map="LV_Agolith_P" num_players=5 region="Local"
   mm_request_extend_region
   ```

La selección manual de `Local` usa la ruta nativa que sí llama al setter y es el control más directo para el guard de `mm_request`. Si roomlist está en `Local` pero el placeholder y el deseado siguen vacíos, la siguiente investigación debe cerrar una respuesta real `my_profile` o el evento UI que falta; no modificar party.

Un request o un travel posterior no probaría partida, bots ni spawn.

## 8. Verificación, archivos y limpieza

### Ghidra y assets

Todas las pasadas usadas emplearon `OverprimeParallel -noanalysis -readOnly`. Los `summary.tsv` nuevos utilizados terminan `ok`; los leafs sin `.pdata` se resolvieron con bytes crudos de la base original. Hubo bloqueos temporales de proyecto (`LockException`) entre pasadas; se repitieron posteriormente y no se usó salida incompleta.

Artefactos de investigación en este directorio:

- `evidence-map.tsv`: mapa de hechos y límites;
- `verification.tsv`: comprobaciones y resultados;
- `direct-region-callers.tsv`, `setter-and-region-name-refs.tsv`: referencias dirigidas;
- `decompiled-core/`, `decompiled-setter/`, `decompiled-ui-state/`, `decompiled-button-region/`, `decompiled-region-ui-final/`, `decompiled-region-lookup/`: cuerpos nativos;
- `raw-region-evidence.tsv`, `leaf-region-bytes.tsv`: thunks y registros de funciones;
- `assets/`, `inspect/`: paquetes UMG y metadatos;
- `ghidra-*.log`: invocaciones y resultados.

El destino `0x141a24740` era un leaf sin `.pdata`; su resolución está en `leaf-region-bytes.tsv` y `decompiled-core/141a3ee50.c`.

### Sonda std

La sonda temporal Rust/std usó el `json.rs` real y el lobby activo. Resultado final **7/7 PASS**:

- catálogo Local realm1/IP;
- forma del ACK sin mutación party;
- vectores vacío/Local del guard;
- fallback roomlist;
- distinción ACK-only frente a setter;
- setter Local→realm1 y paso del guard;
- preservación de regiones no vacías.

La primera compilación de la fuente temporal falló por una lifetime ausente en el helper de roomlist; se corrigió esa fuente temporal y la ejecución final pasó. No hubo fallos de producción porque no se editó producción.

Se eliminaron `server/target/agent-vs-ai-empty-region/` con fuente/EXE/PDB y el script temporal `RegionBytes.java`. No quedan procesos de sonda, targets, estados ni capturas temporales. No se ejecutó Paragon/UI, no se instaló contenido, no se reiniciaron servicios y no se modificaron binarios, plantillas, Rust ni documentos compartidos.

## Handoff concreto

El orquestador puede probar la política `vacío correlacionado→Local` bajo las precondiciones anteriores. El criterio de éxito debe dividirse en:

- **Protocolo servidor:** ACK correcto y no duplicación de party;
- **Estado global cliente:** roomlist posterior `Local`;
- **Estado deseado/request:** setter UI/`my_profile` demostrado o `mm_request region=Local`;
- **Visual:** texto y enabled observados por el usuario por separado.

Si el ACK sólo produce el segundo punto, la investigación siguiente es la propagación real al setter (`my_profile`/UI), no otro cambio de `party_info`.
