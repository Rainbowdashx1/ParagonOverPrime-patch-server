# Karma dedicado: PS80 y sincronización late join/rejoin

**Fuente + Protocolo. Sin despliegue ni validación visual.** Esta fase completa PS80 y la sincronización de selecciones previas para peers tardíos. No se ejecutó Paragon/UI, no se reiniciaron servicios, no se tocó cliente/Steam y no se amplió RoundHandler.

## 1. Alcance

Archivos modificados en esta fase:

- `server/src/unreal.rs`: codec PS80 `SendSelectedSpellInfo`, comando/content/bunch fiable.
- `server/src/game.rs`: emisión ordenada PS79→PS80, snapshots PS80, `RemotePlayer.karma_slots` y `PreviousPlayerInfos.spell_ids`.

`karma_catalog.rs`, `main.rs` y `lib.rs` conservan la versión de la integración anterior. Bots, Custom standalone, `hero_skin_runtime`, rooms/overprime, plantillas, lanzadores, `patch_client` y demás módulos no cambiaron.

Evidencia y resultados: `dedicated-integration/sync-completion/ghidra/` y `probe-results.txt`.

## 2. PS80 cerrado con Ghidra

### Identidad, parámetros y dirección

```text
AOP_PlayerState.SendSelectedSpellInfo
handle: 80
flags: 0x24cc0 (NetMulticast + fiable)
parameter block size: 0x10
UFunction descriptor: 0x145d94a00
writer: 0x141af1830
thunk: 0x141af4a40
receiver: vtable+0x810 -> 0x1417a9850
```

El descriptor tiene dos entradas de propiedad en `0x144cd4a38`:

| Descriptor | Nombre | Tipo |
|---|---|---|
| `0x144cd49e0` | `InSelectedSpell` | `ArrayProperty`, raw type `0x14` |
| `0x144cd4a08` | `InSelectedSpell` | `NameProperty` interno, raw type `0x16` |

Por tanto el parámetro es `TArray<FName> InSelectedSpell`. El writer copia el TArray completo; no recibe slot ni bool adicionales.

La forma wire usa el patrón UFunction de arrays ya cerrado en los codecs Ghidra existentes:

```text
u16 count
repetir count veces:
    NetworkName/FName
```

No hay bit de presencia exterior. Los contadores UFunction `u16` están documentados también para `TArray<SlotData>` y los arrays de respuesta; no se copia el contador de `ResponseClientHello` como una suposición nueva.

### Receptor y destino

`0x1417a9850` copia el array recibido a `PlayerState+0x7f8`. Es otro destino que el array de selección `PS+0x618` usado por PS79 y por el productor de `PreviousPlayerInfos`.

PS80 comparte flags NetMulticast/fiable con PS79. Se emite en el canal PlayerState de cada destinatario:

- canal4 para el PS local;
- canal dinámico del PS remoto para fanout;
- secuencia fiable propia de ese canal, módulo 1024.

La secuencia activa implementada y validada es:

```text
PC159 admitido
  -> PS79(slot, SpellID, EditorTool)  ChSequence S
  -> PS80(array actual completo)      ChSequence (S+1) mod 1024

siguiente selección: S+2 mod 1024
```

Los dos bunches se codifican y validan antes de confirmar el estado. Se encolan juntos en `pending_remote_actor_bunches`, por lo que ACK/retransmisión conserva el mismo contenido y orden.

## 3. Late join y Had/rejoin

### Plan de actores de un peer tardío

`RemotePlayer` ahora transporta los dos slots actuales. Al abrir un PS remoto que ya tiene selección:

- se añade **una PS80 con el array completo** después de las selecciones de héroe/skin y antes del Pawn;
- consume una secuencia fiable en ese canal;
- no se inventan PS79 históricas ni operaciones EditorTool sintéticas;
- el contador siguiente queda reservado para el fanout posterior.

Si llega una selección mientras el destinatario todavía construye su plan inicial, se actualiza el snapshot en memoria sin encolar una PS79 fuera de contexto. El plan final contiene la PS80 más reciente.

Un array `[0,0]` no genera snapshot. Si sólo un slot está ocupado, se conserva el otro como FName cero para no perder su posición.

### `PreviousPlayerInfos.spell_ids`

El productor nativo `0x141761fe0` copia `PS+0x618/+0x620` al campo `SpellID` de cada entrada. Rust ahora hace lo equivalente con los slots actuales:

- PS remotos: desde `RemoteActor.karma_slots`;
- jugador local: desde `GameConnection.karma_slots`;
- `[0,0]`: array vacío;
- estado parcial: dos posiciones con FName cero en el slot vacío;
- estado completo: dos FName reales.

Esto complementa PS80: Had entrega el array de selección de todos los PS presentes, mientras el plan de actores entrega la información completa de los PS remotos. No hay nivel, compra, durable ni excepción por GUID.

Una sesión completamente nueva después de eliminar la conexión anterior no obtiene una caché post-desconexión: esta fase cubre el roster activo y Had/late join, sin introducir persistencia prohibida.

## 4. Validación offline

```text
KARMA_SYNC_OFFLINE=PASS spells=15 ps80_array=u16+fname wrap=true invalid=true swap=true
```

Comprobó:

- 15 IDs únicos, `SpellID == SkillID`, admisión universal y swap;
- IDs desconocidos, slot inválido, espectador y fases 50/60/70;
- PS80 vacío, un elemento, estado parcial y dos elementos;
- `u16 count` y roundtrip FName por elemento;
- params/content, trailing bits rechazados;
- PS79 y PS80 en secuencias 1022, 1023, 0 y 1;
- `ReliableChannelReceiver` en wrap 1023→0→1.

## 5. Validación UDP real con tres peers

Se usó un servidor aislado en `127.0.0.1:18779`, tres sockets/GUID independientes y la ruta EditorTool, sin tocar el servicio activo 7777 ni abrir una ronda VS_AI.

Resultado final:

```text
KARMA_SYNC_UDP=PASS peers=3 order=79_80 late_ps80=true had_spell_ids=true retransmission=true fanout3=true swap=true invalid=true
KARMA_SYNC_PROBE=PASS
```

Escenario:

1. A y B entran primero.
2. A selecciona slot0=`40101018` y slot1=`40101016`.
3. B selecciona slot0=`40101015`.
4. C entra después.

Antes de C:

- cada selección local produjo PS79→PS80 con secuencias consecutivas;
- B recibió el fanout ordenado de A y viceversa;
- la siguiente selección comenzó dos secuencias después;
- el primer datagrama PS79/PS80 no se ACKó deliberadamente: ambos bunches reaparecieron con las mismas secuencias/payloads y luego se ACKaron.

Al entrar C:

```text
PS80 A = [40101018,40101016]
PS80 B = [40101015,0]
sin PS79 históricas para C
```

Had de C contenía tres `PreviousPlayerInfos`:

```text
A spell_ids = [40101018,40101016]
B spell_ids = [40101015,0]
C spell_ids = []
```

Después del late join:

- C seleccionó slot1=`40101014`; C recibió su par local y A/B recibieron fanout, quedando C=`[0,40101014]`;
- `40101007` desde C fue rechazado (`executed=false`) y no apareció en PS79/PS80 de ningún peer;
- A ejecutó swap a `[40101016,40101018]`; B y C recibieron PS79→PS80 con ese array final;
- slots A/B/C permanecieron independientes.

Dos intentos de sonda fallaron al clasificar retransmisiones válidas anteriores como respuesta al ID inválido posterior. Se añadió drenaje/ACK y el chequeo se limitó al ID rechazado. Los logs del servidor siempre mostraron `executed=false` para `40101007`; la pasada final fue limpia.

El timeout VS_AI RoundStatus50 del informe anterior no se repitió ni se amplió. Permanece como límite separado; esta fase no afirma resolverlo.

## 6. Build final

```text
cargo fmt --all -- --check    PASS
cargo check --offline        PASS
cargo test --offline         PASS, 0 tests permanentes
cargo build --offline        PASS
```

Todo se construyó en targets temporales bajo `server/target/agent-karma-sync/`. Ejecutable aislado no instalado:

```text
SHA-256 1accbd262aed1b310cbc0f5dc876d39270f8701b3d11a15aee06a20812ae15ad
```

## 7. Hashes de fuente

```text
67c855b09a64732606f7b8790e6a3f86804f2f1bf55c03a35b222b9f558e2068  server/src/unreal.rs
27019349a4593de6bde287bd9e2b494153e0dd87d6073cd3fce60d5c24771c2e  server/src/game.rs
f2ab1ada217e007c8a43da3078e7de258f99111962ea4b2fa229ed8ef06977b5  server/src/karma_catalog.rs
e2b4cc881186a11681841a428ebf73cdc1ab93b0bfad638569cc135cc87b69a4  server/src/main.rs
b53b559185bd1eaef29be012414706e4145bcbcaadba41b02ea03422ca659ac9  server/src/lib.rs
```

## 8. Límites restantes y handoff

- **VS_AI normal:** el timeout RoundStatus50 anterior sigue abierto y separado. La sincronización PS79/PS80 se validó mediante EditorTool.
- **Reconexión post-desconexión:** no se añade estado durable/caché de cuenta; la cobertura es roster activo, Had y late join.
- **Mapped FName:** continúa rechazado hasta disponer de mappings Spell exportados/inversos.
- **Espectador/carril:** conservan los límites de representación del runtime descritos en el informe padre; las 15 filas no tienen restricción de posición.
- **Gameplay:** no se implementan efectos, cooldown, targeting ni instalación en Pawn/SkillComponent/InventoryManager.
- **Visual:** iconos, dos slots y efectos requieren despliegue transaccional y confirmación del usuario.

Limpieza: se eliminó completamente `server/target/agent-karma-sync/`, incluidos fuentes de sonda, Cargo.lock, EXE/PDB, RLib/RMeta, configs y capturas. No quedan procesos aislados. Los cinco servicios preexistentes conservan sus procesos y no se detuvieron.

Próxima transacción: revisar/instalar coordinadamente esta fuente junto a la integración Karma previa, repetir la sonda de tres peers y una ronda normal que alcance50, y pedir al usuario validación visual de selección/swap. Los efectos en partida son una fase posterior independiente.
