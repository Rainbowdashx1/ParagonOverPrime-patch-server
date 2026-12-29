# Release: reproducción del parche y empaquetado

## Objetivo y alcance

Preparar el código público del parcheador/servidor, documentar el estado real y validar los artefactos Windows sin modificar el cliente instalado ni los cinco servicios de trabajo. No se ejecutó Paragon ni se automatizó su UI.

Archivos principales:

- `server/src/bin/patch_client.rs`.
- `server/start-local.cmd`, `start-network.cmd` y `restore-original.cmd`.
- `scripts/build-release.ps1` y `.github/workflows/build-release.yml`.
- `README.md`, `docs/` y `docs/patch-manifests/`.
- Blobs textuales requeridos por `include_str!` y generador histórico bajo `analysis-lobby-data/`.

## Corrección de reproducibilidad

La primera receta documental no reproducía `64f976…`: incluía `--auto-start`, ausente del cliente activo, y el modo original actual instala el stub nuevo de 218 bytes mientras la base histórica contiene el stub anterior de 85 bytes.

Se comprobó directamente:

- Sin `--auto-start` ni selección, el modo original reproduce `bf11e1ac97da55caf91f774e13d9ffa89e9fe3988f6a069c825ceaeee81e4bd6`, byte por byte contra `client-patched/...-guid.exe`.
- `--legacy-collection-auto-select` se añadió como opción explícita junto a `--collection-auto-select`. Usa los 85 bytes y hook antiguo ya presentes en la evidencia Ghidra; conserva el nuevo hook site original y exige cueva INT3. Excluye lifecycle, onboarding, auto-start y modos selectivos.
- `--unlock-hero-ownership` integra en Rust el cambio histórico del generador JS: raw `0x14ebda4`, VA `0x1414ec7a4`, `74 0F → EB 0F`. Exige tamaño/hash/contexto, mapping, una sola posición y SHA de salida `0d278cba…`.

El generador JS y su manifiesto se conservan como procedencia; ya no son necesarios para aplicar la cadena.

Después se integró la fuente OPRP0006 entregada por la investigación Equipment. Con el mismo parcheador fusionado se regeneró el candidato opcional `499e69846cbc283532312ecc157805fd4913ac037189d78b7c045c51ebfbecd0` y pasó `cmp` contra el artefacto validado por Ghidra. Se repitió la cadena completa y volvió a producir `131b0bd1…`. La sonda no se instaló ni ejecutó; su manifiesto textual está en `docs/patch-manifests/lobby-equip-probe/`.

## Validación del cliente

Se ejecutó la secuencia de 14 etapas desde el `.original` `6b1abb…`, sin instalar ninguna salida. Cada etapa produjo exactamente:

```text
64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641
1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7
585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee
52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4
8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154
0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e
27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52
cad11569b9b0c910e9cfab9bb7dfb8352e6ea7d5629ac60960b07e8ba38434d4
4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27
2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11
87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3
980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
```

`64f976…`, `0d278cba…` y `131b0bd1…` también pasaron `cmp` contra los archivos históricos correspondientes. El último `cmp` fue contra el cliente activo de Steam y terminó en cero. Ningún archivo del juego fue escrito.

Controles negativos: ownership con base `52ad` rechazado por SHA; ownership ya aplicado rechazado; legacy sin selección rechazado; legacy con auto-start rechazado. No dejaron salidas.

## Build y paquete

`build-release.ps1` ejecutó:

```text
cargo test --offline --locked            PASS; crate sin tests permanentes
cargo build --release --offline --locked PASS; servidor + patch_client
```

Se generaron dos EXE versionados, un ZIP y `SHA256SUMS.txt`. `sha256sum -c` pasó para los tres assets. El ZIP se extrajo y se comprobó:

- `server/target/release/overprime-local-server.exe` presente.
- `tools/patch_client.exe` presente y `--help` ejecutable.
- Entrada inválida rechazada por SHA sin crear salida.
- `start-local.cmd` y `start-network.cmd` con `OVERPRIME_DRY_RUN=1` seleccionan el binario release y propagan `--custom-standalone`.
- Sin archivos de imagen en el paquete.

## Sonda del servidor empaquetado

Se iniciaron procesos aislados en `28080/29000/29001/27777/37760`; los cinco servicios de trabajo conservaron sus puertos y procesos. Una sonda Rust temporal reutilizó los codecs públicos del crate y ejerció sockets reales contra el binario extraído del ZIP:

```text
welcome + login + advertise
enter_server + login_load_ok
inventario + user_equip_not
lobby + party + my_profile
custom_ls_create result0
custom_ls_slotchangebot Grux1006/Jungle5
primer gamestart UseDediServer:false sin force_join
segundo gamestart ACK sin push adicional
```

Resultado:

```text
PASS packaged release: CDN/login/inventory/lobby/Custom/bot/start/latch
```

Los procesos aislados fueron detenidos. Esta es validación P de empaquetado, no una nueva V de gameplay.

## Imágenes y contenido excluido

La búsqueda de extensiones de imagen en minúsculas/mayúsculas y la búsqueda de imágenes Markdown/HTML incrustadas no devolvieron archivos ni embeds. `.gitignore` excluye imágenes, capturas, binarios, assets del juego, dumps, estado y respaldos. Las notas textuales de validación se conservan.

## Limpieza y límites

- Las salidas de reproducción de clientes se eliminaron; no se publican.
- Las sondas temporales y artefactos de build están bajo rutas ignoradas.
- No se descargó ni instaló software o dependencias.
- No se reiniciaron los servicios de trabajo ni se escribió el cliente activo.
- El workflow remoto no se considera ejecutado por haber pasado la build local; debe ejecutarse mediante **Run workflow** o al publicar una release.
- Equipment lobby, VS IA, privadas multijugador y matchmaking conservan los límites de `docs/STATUS.md`.
