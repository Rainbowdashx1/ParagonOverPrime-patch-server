# Paragon Overprime: parche y servidor local

Parche y servidor local para volver a jugar partidas personalizadas de Overprime con bots.

## Qué puedes jugar

**La partida personalizada con bots ya carga y es jugable.**

- Acceso al lobby y tutorial opcional.
- Héroes, Aspectos y Karma disponibles.
- Creación de salas en Agolith con bots en ambos equipos.
- Selección de carril, héroe y Aspectos.
- Partidas con la IA y el combate del propio juego.

### Limitaciones actuales

- No puedes fijar un Aspecto como predeterminado desde el lobby; la selección durante el draft sí funciona.
- **Batalla contra la IA** todavía tiene el botón Jugar desactivado.
- Los bots ofrecen los seis héroes disponibles en el modo Custom original.
- Las partidas con varios jugadores por LAN o Internet todavía no están disponibles.
- El matchmaking y el servidor dedicado completo siguen en desarrollo.

## Descarga

Ve a [Releases](https://github.com/Rainbowdashx1/ParagonOverPrime-patch-server/releases) y descarga:

```text
ParagonOverPrime-server-VERSION-windows-x86_64.zip
```

Necesitas Windows x86-64 y tu propia instalación de Overprime. El paquete incluye el servidor y el parcheador; no incluye el juego.

## 1. Prepara el juego

Cierra Overprime. Busca este archivo dentro de la instalación:

```text
Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe
```

Haz una copia de seguridad en la misma carpeta con este nombre:

```text
ParagonClient-Win64-Shipping.exe.original
```

Esta versión del parche sólo funciona con el ejecutable original que tenga:

```text
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
Tamaño 107000712 bytes
```

Puedes comprobarlo en `cmd` con:

```bat
certutil -hashfile "RUTA\ParagonClient-Win64-Shipping.exe.original" SHA256
```

Si el hash es diferente, no apliques este parche.

## 2. Aplica el parche

Descomprime el paquete descargado. Abre `cmd` en esa carpeta y ejecuta:

```bat
set "PATCH=tools\patch_client.exe"
set "ORIGINAL=RUTA\ParagonClient-Win64-Shipping.exe.original"
if not exist patch-work mkdir patch-work
```

Sustituye `RUTA` por la ubicación real del juego. Después ejecuta en orden los comandos siguientes:

<details>
<summary>Mostrar los 14 comandos del parche</summary>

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

</details>

Al terminar, comprueba el archivo generado:

```bat
certutil -hashfile patch-work\14-current.exe SHA256
```

Debe mostrar:

```text
131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
```

Con el juego cerrado, instala el resultado:

```bat
copy /b /y patch-work\14-current.exe "RUTA\ParagonClient-Win64-Shipping.exe"
```

Utiliza los comandos tal como están: esta versión está preparada para conectarse al servidor local `127.0.0.1`.

## 3. Inicia el servidor

En `cmd`, dentro de la carpeta descomprimida:

```bat
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-local.cmd
```

Se abrirán las ventanas del servidor. Déjalas ejecutándose mientras juegas.

Inicia Overprime y entra en:

1. **Jugar**.
2. **Partida personalizada**.
3. Crea una sala en Agolith.
4. Añade los bots.
5. Pulsa **Iniciar partida** una vez.

Para cerrar el servidor:

```bat
stop-server.cmd
```

## Restaurar el juego original

Con Overprime cerrado, ejecuta desde la carpeta descomprimida:

```bat
server\restore-original.cmd "RUTA\ParagonClient-Win64-Shipping.exe"
```

Esto restaura la copia `.original` que creaste antes de aplicar el parche.

## Más ayuda

- [Guía detallada del parche](docs/PATCHING.md)
- [Opciones del servidor](docs/SERVER.md)
- [Estado actual de las funciones](docs/STATUS.md)
