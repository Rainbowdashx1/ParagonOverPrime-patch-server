# Paragon Overprime: parche y servidor local

Reconstrucción del protocolo de Overprime mediante Ghidra, assets de la instalación y Rust `std`. Incluye el parcheador del cliente, un servidor CDN/login/lobby/UDP y la evidencia técnica de investigación.

## Alcance actual

**La partida personalizada standalone con bots nativos ya carga y es jugable.** Está confirmado visualmente en el juego real:

- Login, lobby y tutorial opcional.
- Héroes visibles y poseídos; Aspectos y Karma en colección.
- Creación de sala Custom en Agolith y bots en ambos equipos.
- Selección de carril y héroe; bots con héroes asignados.
- Carga y gameplay con la IA y el combate nativos del juego.
- Selección de Aspectos en el draft, incluida Aurora **El corazón helado** con cambio de modelo.

En esta ruta, Rust coordina CDN, login, lobby, catálogo y salas. El cliente aloja el mundo standalone y ejecuta GameMode, BehaviorTree, navegación y combate originales.

### Trabajo pendiente

- Equipment/predeterminado de Aspectos en el lobby: la preview funciona, pero no llega `lobby_inven_change_equip`.
- Batalla contra la IA: el botón Jugar continúa desactivado.
- El selector original de bots usa seis héroes y elimina los ya elegidos; no hay una lista original de 41 bloqueada.
- Partidas privadas con varios humanos, listen LAN/Internet y matchmaking dedicado.
- La ruta UDP dedicada conserva límites de física, habilidades, daño, tienda y autoridad de IA.

Estado detallado: [docs/STATUS.md](docs/STATUS.md) y [matriz de validación](docs/VALIDATION_MATRIX.md).

## Archivos de una release

- `ParagonOverPrime-server-VERSION-windows-x86_64.zip`: servidor, plantillas, CDN, lanzadores, parcheador y documentación.
- `overprime-local-server-VERSION-windows-x86_64.exe`: servidor independiente.
- `patch_client-VERSION-windows-x86_64.exe`: parcheador independiente.
- `SHA256SUMS.txt`: hashes de los assets.

La release **no incluye Overprime ni un cliente ya parcheado**. Necesitas tu propia instalación de la revisión analizada.

## Cómo usar el servidor local

Descomprime el ZIP. En `cmd`, desde la carpeta resultante:

```bat
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-local.cmd
```

Se abren cinco procesos:

| Servicio | Puerto | Función |
|---|---:|---|
| CDN HTTP | 18080 | Configuración y endpoint de login |
| Login TCP | 19000 | Acceso y anuncio del frontal |
| Frontal TCP | 19001 | Lobby, perfiles, catálogo y Custom |
| Unreal UDP | 7777 | Ruta dedicada en desarrollo |
| Ping UDP | 27760 | Eco de región |

`OVERPRIME_CUSTOM_STANDALONE=1` es necesario para la ruta Custom validada. Para detener los procesos del servidor:

```bat
stop-server.cmd
```

Después inicia el cliente parcheado y entra en **Jugar → Partida personalizada**. Crea Agolith, añade bots y pulsa Iniciar una vez.

Más opciones: [guía del servidor](docs/SERVER.md).

## Cómo usar el parche

### Requisito exacto

La cadena publicada reproduce el cliente local estudiado y exige este ejecutable original:

```text
ParagonClient-Win64-Shipping.exe
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
Tamaño 107000712 bytes
```

Está dentro de `Overprime/Binaries/Win64/` en la instalación del juego. Cierra el juego y conserva una copia como `ParagonClient-Win64-Shipping.exe.original`.

Comprueba el hash con:

```bat
certutil -hashfile "RUTA\ParagonClient-Win64-Shipping.exe.original" SHA256
```

Otra revisión no es compatible con estos offsets. Cada modo selectivo comprueba el hash de su entrada y rechaza una base distinta.

### Aplicar la cadena completa

Desde `cmd`, en la raíz del paquete de release:

```bat
set "PATCH=tools\patch_client.exe"
set "ORIGINAL=RUTA\ParagonClient-Win64-Shipping.exe.original"
if not exist patch-work mkdir patch-work
```

Si compilaste desde fuente, usa `set "PATCH=server\target\release\patch_client.exe"`.

Ejecuta estos comandos en orden:

```bat
"%PATCH%" --input "%ORIGINAL%" --output patch-work\01-local.exe --cdn-url http://127.0.0.1:18080/ --guest --direct-login --local-token --multi-instance --install-id --install-id-hex E8DFB0A34B4447428B6D8FF59B4F9147 --collection-auto-select --legacy-collection-auto-select

"%PATCH%" --input patch-work\01-local.exe --output patch-work\02-triple.exe --update-collection-auto-select --collection-lifecycle-select --skip-onboarding
"%PATCH%" --input patch-work\02-triple.exe --output patch-work\03-direct-tabs.exe --update-collection-direct-tabs
"%PATCH%" --input patch-work\03-direct-tabs.exe --output patch-work\04-runtime-probe.exe --update-collection-runtime-probe
"%PATCH%" --input patch-work\04-runtime-probe.exe --output patch-work\05-heroes.exe --unlock-collection-heroes
"%PATCH%" --input patch-work\05-heroes.exe --output patch-work\06-hero-ownership.exe --unlock-hero-ownership
"%PATCH%" --input patch-work\06-hero-ownership.exe --output patch-work\07-skin-ownership.exe --unlock-skin-ownership
"%PATCH%" --input patch-work\07-skin-ownership.exe --output patch-work\08-karma.exe --unlock-karma
"%PATCH%" --input patch-work\08-karma.exe --output patch-work\09-content.exe --unlock-skin-emotion-visibility
"%PATCH%" --input patch-work\09-content.exe --output patch-work\10-bot-availability.exe --unlock-custom-bot-availability
"%PATCH%" --input patch-work\10-bot-availability.exe --output patch-work\11-bot-defaults.exe --init-custom-bot-defaults
"%PATCH%" --input patch-work\11-bot-defaults.exe --output patch-work\12-draft-heroes.exe --unlock-custom-draft-heroes
"%PATCH%" --input patch-work\12-draft-heroes.exe --output patch-work\13-draft-skins.exe --unlock-custom-draft-skins
"%PATCH%" --input patch-work\13-draft-skins.exe --output patch-work\14-current.exe --unlock-lobby-skin-equip
```

El resultado debe tener:

```text
SHA-256 131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
```

Esta secuencia se verificó desde el original: los 14 hashes coinciden y el resultado final es byte por byte idéntico al cliente activo estudiado.

Con el juego cerrado, instala la copia final:

```bat
copy /b /y patch-work\14-current.exe "RUTA\ParagonClient-Win64-Shipping.exe"
```

Para restaurar el original completo:

```bat
server\restore-original.cmd "RUTA\ParagonClient-Win64-Shipping.exe"
```

La receta fija el GUID y CDN de la sesión local para reproducir exactamente los bytes estudiados. Cambiar GUID, CDN o IP altera la primera base y las etapas selectivas siguientes la rechazan. La generalización para identidades independientes y otras revisiones sigue pendiente.

Hashes intermedios, explicación de cada etapa y respaldos: [docs/PATCHING.md](docs/PATCHING.md).

## Uso en red

El lanzador de red se invoca con:

```bat
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-network.cmd IP_DEL_SERVIDOR
```

Esto configura bind/advertise para red. Las partidas con varios humanos y la conexión LAN/Internet todavía no tienen validación extremo a extremo. No cambies la URL de la receta anterior sin generalizar antes los hashes base del parche.

## Compilar desde fuente

Requisito: Rust con soporte para edition 2024. El crate no tiene dependencias externas.

```bat
cargo test --offline --locked --manifest-path server/Cargo.toml
cargo build --release --offline --locked --manifest-path server/Cargo.toml --bin overprime-local-server --bin patch_client
```

Resultados:

```text
server/target/release/overprime-local-server.exe
server/target/release/patch_client.exe
```

## Releases automáticas

Al publicar una release en GitHub, `.github/workflows/build-release.yml` compila ambos ejecutables, crea los paquetes Windows x86-64, calcula SHA-256 y adjunta los archivos a esa release. **Run workflow** permite generar artifacts manualmente sin publicar una release.

Detalles: [docs/RELEASES.md](docs/RELEASES.md).

## Investigación y evidencia

- [Parche y cadena de hashes](docs/PATCHING.md)
- [Servidor y opciones](docs/SERVER.md)
- [Arquitectura](docs/ARCHITECTURE.md)
- [Método y direcciones Ghidra](docs/RESEARCH.md)
- [Historial de feedback](docs/FEEDBACK_LOG.md)
- `analysis-*`: informes por subsistema.
- `analysis-deployments/`: despliegues, hashes, respaldos y pruebas.
- `docs/patch-manifests/`: diferencias y validaciones binarias.
- `ghidra/scripts`: scripts de extracción y análisis.

No se publican clientes originales/parcheados, proyectos Ghidra, dumps, capturas, imágenes, cuentas ni estado persistente.
