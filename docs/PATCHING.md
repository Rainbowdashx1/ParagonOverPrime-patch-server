# Parche del cliente

## Alcance

`patch_client` modifica una copia del ejecutable de Overprime para usar un CDN propio, login local y las correcciones reconstruidas de colección y Custom. La release distribuye el **parcheador**, no el juego ni un cliente ya parcheado.

La cadena documentada aquí reproduce el cliente local de prueba `131b0bd1…`. Es específica de esta revisión del juego:

```text
ParagonClient-Win64-Shipping.exe original
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
Tamaño 107000712 bytes
ImageBase 0x140000000
```

Otra revisión, otro CDN o cambiar el GUID de instalación produce hashes base distintos. Los modos selectivos rechazan esos archivos porque sus offsets y precondiciones ya no son los verificados.

## Preparación

1. Cierra el juego y Steam si puede reemplazar archivos.
2. Localiza `Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe` dentro de tu instalación.
3. Conserva una copia del original como `ParagonClient-Win64-Shipping.exe.original`. No pises un respaldo existente.
4. Comprueba su SHA-256:

```bat
certutil -hashfile "RUTA\ParagonClient-Win64-Shipping.exe" SHA256
```

Desde el paquete de release, el parcheador está en `tools/patch_client.exe`. Desde el código fuente, primero se compila:

```bat
cargo build --release --offline --locked --manifest-path server/Cargo.toml --bin patch_client
```

En `cmd`, desde la raíz del repositorio o del paquete:

```bat
set "PATCH=server\target\release\patch_client.exe"
if exist tools\patch_client.exe set "PATCH=tools\patch_client.exe"
mkdir patch-work
```

`patch_client` exige archivos de entrada y salida distintos. Por defecto no sobrescribe una salida existente; `--overwrite` es explícito.

## Cadena exacta del cliente local de prueba

Esta receta usa el CDN local `http://127.0.0.1:18080/` y el GUID histórico de la sesión. Sirve para reproducir los bytes estudiados; no asigna identidades independientes a varios jugadores.

### 1. Configuración local y selección antigua

```bat
"%PATCH%" --input "RUTA\ParagonClient-Win64-Shipping.exe.original" --output patch-work\01-local.exe --cdn-url http://127.0.0.1:18080/ --guest --direct-login --local-token --multi-instance --install-id --install-id-hex E8DFB0A34B4447428B6D8FF59B4F9147 --collection-auto-select --legacy-collection-auto-select
```

Salida: `64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641`.

`--legacy-collection-auto-select` reproduce el hook histórico de 85 bytes que la siguiente etapa actualiza. El modo normal desde original instala directamente el stub nuevo y no produce esta base selectiva. La línea activa no contiene el parche `--auto-start`.

### 2. Triple de selección, lifecycle y onboarding

```bat
"%PATCH%" --input patch-work\01-local.exe --output patch-work\02-triple.exe --update-collection-auto-select --collection-lifecycle-select --skip-onboarding
"%PATCH%" --input patch-work\02-triple.exe --output patch-work\03-direct-tabs.exe --update-collection-direct-tabs
"%PATCH%" --input patch-work\03-direct-tabs.exe --output patch-work\04-runtime-probe.exe --update-collection-runtime-probe
"%PATCH%" --input patch-work\04-runtime-probe.exe --output patch-work\05-heroes.exe --unlock-collection-heroes
```

Resultados, en orden:

```text
1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7
585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee
52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4
8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154
```

La instrumentación heredada usa las secciones `.oprev` y `.oplog`. No es una cadena compuesta únicamente por NOPs.

### 3. Ownership de héroes

```bat
"%PATCH%" --input patch-work\05-heroes.exe --output patch-work\06-hero-ownership.exe --unlock-hero-ownership
```

Cambia un byte en raw `0x14ebda4`, VA `0x1414ec7a4`: `74 0F` (`JZ`) pasa a `EB 0F` (`JMP`) en `HasHero`. Exige el SHA de entrada, tamaño, contexto original y mapping; comprueba que sólo cambie una posición y que el resultado tenga el hash histórico. Conserva la comprobación de pertenencia al inventario y no añade IDs.

El generador JavaScript original queda como evidencia en `analysis-lobby-data/agent-hero-ownership-unlock/`, pero ya no es necesario para aplicar la cadena.

Salida: `0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e`.

### 4. Contenido, bots y draft

```bat
"%PATCH%" --input patch-work\06-hero-ownership.exe --output patch-work\07-skin-ownership.exe --unlock-skin-ownership
"%PATCH%" --input patch-work\07-skin-ownership.exe --output patch-work\08-karma.exe --unlock-karma
"%PATCH%" --input patch-work\08-karma.exe --output patch-work\09-content.exe --unlock-skin-emotion-visibility
"%PATCH%" --input patch-work\09-content.exe --output patch-work\10-bot-availability.exe --unlock-custom-bot-availability
"%PATCH%" --input patch-work\10-bot-availability.exe --output patch-work\11-bot-defaults.exe --init-custom-bot-defaults
"%PATCH%" --input patch-work\11-bot-defaults.exe --output patch-work\12-draft-heroes.exe --unlock-custom-draft-heroes
"%PATCH%" --input patch-work\12-draft-heroes.exe --output patch-work\13-draft-skins.exe --unlock-custom-draft-skins
"%PATCH%" --input patch-work\13-draft-skins.exe --output patch-work\14-current.exe --unlock-lobby-skin-equip
```

Resultados, en orden:

```text
27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52
cad11569b9b0c910e9cfab9bb7dfb8352e6ea7d5629ac60960b07e8ba38434d4
4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27
2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11
87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3
980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
```

`--unlock-lobby-skin-equip` no cerró Equipment en lobby. La selección de Aspectos en draft sí está confirmada; el diagnóstico actual está en `analysis-lobby-data/agent-lobby-skin-equip/post-deploy-gap/INFORME.md`.

### 5. Instalar la copia final

Con el juego cerrado y después de verificar el último hash:

```bat
copy /b /y patch-work\14-current.exe "RUTA\ParagonClient-Win64-Shipping.exe"
```

Inicia primero los cinco servicios como indica [SERVER.md](SERVER.md). Para la ruta Custom validada se necesita `OVERPRIME_CUSTOM_STANDALONE=1`.

## Verificación realizada

Se ejecutó esta cadena desde el `.original` con el `patch_client` incluido en el repositorio. Los 14 hashes coincidieron con los valores anteriores; `64f976…`, `0d278cba…` y el resultado final también superaron comparación binaria contra sus respaldos históricos. El resultado `131b0bd1…` es byte por byte idéntico al cliente activo estudiado. Los archivos temporales se eliminaron y el cliente instalado no fue modificado.

## Sonda opcional de Equipment

`--probe-lobby-skin-equip` es una etapa de diagnóstico separada y no forma parte de la instalación funcional anterior. Sobre una copia exacta de `131b` genera `499e69846cbc283532312ecc157805fd4913ac037189d78b7c045c51ebfbecd0`:

```bat
"%PATCH%" --input patch-work\14-current.exe --output patch-work\15-equip-probe.exe --probe-lobby-skin-equip
```

Registra OPRP0006 para distinguir binding, input, handler y transporte. No se instaló ni ejecutó durante la preparación de esta release. La prueba manual y el rollback están en `analysis-lobby-data/agent-lobby-skin-equip/runtime-probe/INFORME.md`.

## Restauración

El script restaura el respaldo completo `.original`; no deshace sólo la última etapa:

```bat
server\restore-original.cmd "RUTA\ParagonClient-Win64-Shipping.exe"
```

En una release el script está dentro de `server/`. Para volver a una etapa selectiva, conserva por separado el archivo anterior que generaste. Ningún respaldo de cliente se incluye en el repositorio ni en la release.

## Manifiestos y procedencia

`docs/patch-manifests/` conserva las diferencias, rangos, hashes y validaciones de cada etapa. La investigación nativa principal está en:

- `analysis-lobby-data/agent-selection-widget-lifecycle/` y `agent-selection-hook-fix/`: selección y lifecycle.
- `analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/`: stubs y sonda `.oplog`.
- `analysis-lobby-data/agent-collection-unlock/` y `agent-hero-ownership-unlock/`: población y `HasHero`.
- `analysis-lobby-data/agent-skin-ownership-unlock/`, `agent-karma-unlock/` y `agent-content-unlock/`: posesión, Karma y visibilidad.
- `analysis-match-start/agent-custom-addbot-availability/`, `agent-custom-addbot-defaults/`, `agent-custom-draft-access/` y `agent-custom-draft-skins/`: bots y draft.
- `analysis-deployments/`: instalación, respaldos, hashes y pruebas posteriores de cada lote.

## Ramas retiradas y límites

- `cdfc9acd…` (`population-probe`, `.oplist`) produjo dos crashes y fue retirada. No pertenece a la línea `131b`; `--update-collection-population-probe` se conserva como evidencia experimental, no como paso recomendado.
- `e72b33b0…` fue descartado por un ModRM incorrecto.
- No hay un salto directo `980f29f0… → 131b0bd1…`: `d88b86a9…` es una etapa necesaria.
- Sustituir el GUID en el primer comando cambia el hash `64f976…` y hace que la siguiente etapa rechace la base. Generalizar las precondiciones para otras identidades/revisiones sigue pendiente.
- `--auto-start` y los demás flags reproducen el cliente estudiado; no se acompañan scripts de clicks ni automatización de la interfaz.
