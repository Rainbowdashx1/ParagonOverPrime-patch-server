# Join posterior a Welcome y Netspeed

## Conclusión

El primer Join normal es un mensaje de Control con ID **9 (`0x09`) y sin campos**. Su payload lógico completo es un byte:

```text
09
```

El sender es `0x1438259b0`. Escribe únicamente `0x09`, marca `this+0xa9=1` antes de intentar usar el canal y fuerza el flush. No escribe FString, identificador de jugador, opciones ni JoinSplit.

Join **no se envía inline tras Netspeed** en el handler de Welcome. La llamada demostrada a `SendJoin` ocurre en `0x1438205eb`, dentro del callback posterior a una operación de viaje/carga del engine. Ese callback sólo toma la ruta Join cuando el resultado es verdadero y el texto de error está vacío.

La máquina de estados del cliente no espera un ACK de éxito de Join para terminar el pending game: tras el envío limpia `PendingNetGame+0x30`, y el engine pone después su puntero `+0x1a0` a cero. La operación de viaje/carga ocurre antes de Join, no como respuesta del servidor a Join.

## 1. IDs demostrados

El inicializador de nombres usa como base `0x1462a95b0`, con un puntero por ID:

```text
slot 4  = base+0x20 = 0x1462a95d0 -> Netspeed
slot 5  = base+0x28 = 0x1462a95d8 -> Login
slot 9  = base+0x48 = 0x1462a95f8 -> Join
slot 10 = base+0x50 = 0x1462a9600 -> JoinSplit
```

Evidencia: `join-message-name-disassembly.tsv`, instrucciones `0x140787ba0`, `0x140787c00`, `0x140787c60` y `0x140787cc0`.

El handler `0x140e9a71f` no es NMT_Join:

```text
../analysis-unreal-handshake/server-control-jump-table.tsv: ID 26 -> 0x140e9a71f
slot 26 = 0x1462a9680 -> cadena BeaconJoin (0x145390538)
```

El handler lee un FString en `0x140e9a754` y un identificador mediante `0x14375f8f0` en `0x140e9a760`. Es BeaconJoin. El slot 28 corresponde a BeaconNetGUIDAck. No hay que usar ese formato para el Join normal.

## 2. Sender exacto

`decompiled-join-tick/1438259b0.c` y el desensamblado de `send-join-disassembly.tsv` demuestran:

```c
void SendJoin(Pending *self)
{
    self->a9 = 1;

    NetDriver *driver = self->netDriver_30;
    Connection *connection = driver->connection_88;
    Channel *control = connection->channels_1310[0];

    if (control != NULL && (control->flags_30 & 2) == 0) {
        Bunch bunch = MakeReliableControlBunch(control);
        bunch.writeU8(9);             // único byte del payload NMT
        control->sendBunch_2c8(..., bunch, 1);
        destroyBunch(bunch);
    }

    connection->flush_2c0(1);
}
```

No hay otro campo antes de `sendBunch`. La ausencia de canal no provoca un reintento: `a9` ya vale 1 y el flush se ejecuta igualmente.

## 3. Momento de envío y carga previa

En el dispatcher de Welcome, `0x1438213b4` envía Netspeed y `0x143821479` escribe `this+0x80=1`; no hay llamada a `SendJoin` en ese bloque.

La ruta demostrada continúa en el tick de viaje del engine. En `engine-join-transition-disassembly.tsv` se observan estas condiciones:

```c
if (pending->a8 == 0) return;          // 0x143a1f5cc
if (pending->a9 != 0) return;          // Join ya marcado; 0x143a1f5d9

if (owner->object_218 != NULL &&
    owner->object_218->vfunc_350())    // bloqueo activo
    return;

if (!FUN_143a18120(travel, pending + 0x68)) {
    // ruta de fallo 3 mediante 0x143a02940
    return;
}
```

Después ejecuta la operación de viaje y su callback:

```c
UrlCopy url = FUN_143a00230(pending + 0x40);
bool ok = travel->vfunc_460(owner, &url, pending, &error);

if (owner->pending_1a0 != NULL) {
    pending->vfunc_288(travel, owner, ok, &error); // 0x143a1f6a9
    owner->pending_1a0 = NULL;                     // 0x143a1f6b0
}
```

El callback está en `post-load-join-callback-disassembly.tsv`:

```c
void Pending::vfunc_288(travel, owner, bool ok, ErrorString *error)
{
    if (!ok || !error->isEmpty()) {
        // 0x143820609: ruta de fallo; no envía Join
        return FailurePath(...);
    }

    travel->field_8a8 = 4;
    travel->vfunc_468(0);

    owner->pending_1a0->vfunc_280();  // SendJoin, 0x1438205eb
    owner->pending_1a0->netDriver_30 = NULL;
}
```

La vtable `0x145415520` confirma `+0x280 = 0x1438259b0` y `+0x288 = 0x143820590`. `+0x278 = 0x140b627a0` sólo devuelve `this+0x30`.

Por tanto, la secuencia demostrada es:

```text
Welcome/Netspeed
  -> estado pending que permite viaje (a8=1, a9=0, sin bloqueo 0x350)
  -> operación travel+0x460
  -> resultado exitoso y error vacío
  -> callback pending+0x288
  -> Join(09)
  -> limpiar pending/netDriver
```

## 4. Reintentos y respuesta esperada

No hay bucle ni temporizador de reenvío en `SendJoin`:

- `a9=1` se escribe antes de comprobar el canal.
- El gate del engine retorna cuando `a9!=0`.
- El callback limpia `netDriver_30` después de llamar al sender.
- El engine limpia `pending_1a0` al terminar el callback.

Esto excluye reintentos periódicos propios de NMT_Join en esta máquina de estados. La retransmisión del transporte fiable pertenece al framing ya documentado y no añade nuevos mensajes Join de aplicación.

La máquina de estados tampoco espera una respuesta de éxito del servidor para completar esta transición: el engine desinstala el pending inmediatamente después del envío. En particular, no se necesita un hipotético `JoinAck` para iniciar la carga, porque la operación `travel+0x460` ya ocurrió antes.

El procesamiento interno del ID 9 en el servidor y cualquier replicación posterior necesaria para jugar no quedaron reconstruidos aquí. No se debe confundir esa fase posterior con una respuesta requerida por el callback de Join.

## 5. Pseudocódigo de la transición completa

```text
onWelcome:
    sendNetspeed()
    pending.flag80 = 1
    // no SendJoin en este handler

travelTick:
    if pending == NULL: return
    pollPendingNetwork()
    if pending.flagA8 == 0: return
    if pending.joinSentA9 != 0: return
    if loadingBlockActive(): return
    if !checkTravel(pending.mapOrError68): fail(3)

    ok, error = travel.vfunc460(urlFromPending40, pending)
    if pending still installed:
        pending.vfunc288(ok, error)
        owner.pending = NULL

pending.vfunc288:
    if !ok or error not empty:
        failurePath()
        return
    travel.state8A8 = 4
    travel.vfunc468(0)
    pending.SendJoin()
    pending.netDriver = NULL

pending.SendJoin:
    pending.joinSentA9 = 1
    if usableControlChannel:
        sendControlPayload(09)
    flush(1)
```

## 6. Lo que queda indeterminado

- Quién escribe `pending+0xa8=1`. Welcome escribe `+0x80`, pero no se demostró que ambos flags sean equivalentes ni dónde se traduce uno en otro.
- Qué código consume `pending+0x80` después del handler de Welcome.
- La implementación concreta de `travel+0x460` y `travel+0x468`. El informe conserva esos nombres de virtual porque el análisis no justifica asignarles una firma `LoadMap` exacta.
- El handler base del servidor para NMT_Join ID 9 y sus efectos posteriores. El dispatcher especial del driver no contiene ese caso; ID 26 es BeaconJoin.

Estos puntos no alteran el vector lógico, el momento relativo a la operación de viaje ni la ausencia de reintentos/ACK en la máquina de estados del cliente.

## Evidencia y verificación

- `join-message.tsv`: sender, payload y cambios de estado.
- `join-transition.tsv`: cada condición y llamada en orden.
- `handler-comparison.tsv`: contraste Join/JoinSplit/BeaconJoin.
- `logical-vector.tsv`: vector `09` y alcance.
- `indeterminate.tsv`: puntos pendientes, sin rellenarlos por convención.
- `verification.tsv`: comandos y resultados.
- Desensamblados clave: `post-load-join-callback-disassembly.tsv`, `engine-join-transition-disassembly.tsv`, `join-message-name-disassembly.tsv`, `special-message-name-disassembly.tsv`.
