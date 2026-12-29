# Servidor local y de red

## Requisitos

- Windows x86-64 para los ejecutables de release.
- Rust sólo si se compila desde fuente.
- Una instalación propia de Overprime para el cliente.

El crate usa Rust `std` y no declara dependencias externas.

## Servidor local con bots Custom

Desde `cmd` en la carpeta del paquete:

```bat
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-local.cmd
```

El cliente debe apuntar a `http://127.0.0.1:18080/` mediante el parche. `OVERPRIME_CUSTOM_STANDALONE=1` hace que el gamestart Custom use `UseDediServer:false`: el cliente aloja el mundo y ejecuta GameMode, BehaviorTree, navegación y combate nativos. El servidor Rust coordina login, lobby, salas y catálogo.

Servicios:

| Servicio | Puerto | Función |
|---|---:|---|
| CDN HTTP | 18080 | Configuración y endpoint de login |
| Login TCP | 19000 | Login y anuncio del frontal |
| Frontal TCP | 19001 | Lobby, perfiles, salas y matchmaking |
| Unreal UDP | 7777 | Ruta dedicada en desarrollo |
| Ping UDP | 27760 | Eco de región |

Para detener todos los procesos del servidor:

```bat
stop-server.cmd
```

## Compilar y ejecutar desde fuente

```bat
cargo build --release --offline --locked --manifest-path server/Cargo.toml --bin overprime-local-server --bin patch_client
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-local.cmd
```

Los lanzadores seleccionan en este orden:

1. `OVERPRIME_SERVER_EXE`, si está definido.
2. `target/debug/overprime-local-server.exe`, si existe.
3. `target/release/overprime-local-server.exe`.
4. `cargo build --release --offline` como fallback.

## Opciones

| Variable | Efecto |
|---|---|
| `OVERPRIME_CUSTOM_STANDALONE=1` | Activa Custom standalone con bots explícitos y latch de gamestart |
| `OVERPRIME_PLAY_TUTORIAL=1` | Conserva progresión normal del tutorial |
| `OVERPRIME_DRY_RUN=1` | Imprime los lanzamientos en lugar de abrir procesos |
| `OVERPRIME_SERVER_EXE=RUTA` | Selecciona otro ejecutable del servidor |
| `SPAWN_RANDOM_SEED` | Semilla de la ruta dedicada cuando hay equipos configurados |
| `SPAWN_RANDOM_SKIP` | Consumo previo de RNG dedicado |
| `SPAWN_SELECTION_RULE` | Regla de selección de spawn dedicado |

`start-local.cmd [MAPA]` usa `LV_Agolith_P` por defecto.

## Red local

```bat
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-network.cmd IP_DEL_SERVIDOR
```

Ejemplo:

```bat
start-network.cmd 192.168.1.50
```

El CDN anuncia `IP_DEL_SERVIDOR:19000`; los clientes deben usar `http://IP_DEL_SERVIDOR:18080/`. Abre los puertos documentados en el firewall sólo cuando comprendas el alcance. La validación visual actual es Custom de un humano con bots; compartir una sala listen entre varios jugadores sigue pendiente.

## Archivos generados

- `captures/`: transporte y paquetes para diagnóstico.
- `server/state/front-19001/`: tutorial, loadouts y directivas cuando se escriben.
- `server/target/`: builds locales.

Estas rutas no se publican. Haz copias antes de reutilizar un perfil que quieras conservar.

## Arquitectura del código

- `overprime.rs`: transporte Snappy/XOR/AES, lobby, party, perfil y región.
- `rooms.rs`: identidad de sesión, inventario/loadout, Custom, bots, leave, latch y matchmaking.
- `unlocked_catalog.rs` y `karma_catalog.rs`: IDs reales de assets y política universal.
- `unreal.rs`, `game.rs`, `round_*`, `bot_replication.rs`: ruta dedicada y replicación.
- `movement_*`, `game_inventory*`, `gameplay_rpc.rs`: capacidades parciales de gameplay dedicado.
- `bin/patch_client.rs`: parches originales y selectivos con validación de hashes/bytes.

Consulta `docs/ARCHITECTURE.md` para límites y relaciones entre standalone y dedicado.
