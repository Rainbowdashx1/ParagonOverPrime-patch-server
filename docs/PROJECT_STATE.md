# Estado del proyecto Overprime Revival

Este documento consolida el estado publicado. Los informes bajo `analysis-*` conservan el corte de cada investigación; una afirmación histórica de “pendiente” o “no desplegado” no sustituye este resumen ni los despliegues posteriores.

## Resultado principal

**La partida personalizada standalone con bots nativos carga y es jugable.** El usuario confirmó creación de sala, selección de carril, draft, equipos con bots y gameplay. Con una revisión posterior también confirmó tarjetas de Aspectos en draft y selección de **Aurora — El corazón helado** con cambio de modelo.

El servidor oficial no se emula como un servicio completo. La ruta positiva combina un frontal Rust para login/lobby/salas con el mundo, GameMode, IA y combate nativos del cliente en modo standalone.

## Corte de binarios validados

| Artefacto del entorno de prueba | SHA-256 |
|---|---|
| Cliente original | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| Cliente activo al cerrar esta documentación | `131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e` |
| Servidor debug desplegado | `7b3166da5b820ea4c0b901294c8b3817ff1968b05a08446541b4d4b4bb6d2b3c` |
| Servidor release desplegado | `073309799a975193d24bf90c9d0dd43ba4f5ac3d5318a03beb70207f4ed0c9c3` |
| Lobby `responses-auto-join/lobby_request.json` | `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86` |

La primera V completa de partida corresponde a cliente `980f29f0…` y servidor `7b3166da…`. Las etapas `d88b86a9…` y `131b0bd1…` añadieron cosméticos; su V posterior cubre el draft de Aspectos, no una repetición exhaustiva de toda la matriz de gameplay.

Los hashes de una compilación nueva del repositorio deben calcularse sobre sus propios artefactos. No se reutilizan los hashes anteriores como certificación de otro build.

## Confirmado visualmente

- Login y acceso al lobby; selector de región Local y tutorial opcional.
- Héroes visibles y poseídos; Aspectos y Karma presentados en colección.
- Sala Custom en Agolith con AddBot/Start y bots en ambos equipos.
- Carriles, héroe humano, lock-in y héroes de bots durante el draft.
- Carga de Agolith y partida Custom standalone jugable con bots nativos.
- Tarjetas base/no base en la fase de Aspectos y Karma del draft; selección de `1016003` con cambio de modelo.
- Vista previa de Aspectos en Héroes/Colección.

Evidencia: `docs/FEEDBACK_LOG.md` secciones 24, 29 y 30, más `analysis-lobby-data/agent-lobby-skin-equip/post-deploy-gap/INFORME.md`.

## Validado por protocolo o análisis binario

- Catálogo universal para GUID nuevo/existente: 41 héroes, 227 skins y 58 gestos; `analysis-lobby-data/agent-unlocked-catalog/universal-accounts.tsv`.
- Karma con 15 IDs reales y ruta dedicada PC159 → PS79/PS80, fanout, late join y retransmisión.
- Party inicial, `my_profile`, self-profile y `custom_ls_leave`.
- Región vacía normalizada a Local; lobby con Agolith tipo 3 y tipo 5.
- Custom standalone: alta/actualización/borrado de bots, validación de host/slots/capacidad y `UseDediServer:false` sin `force_join` ni directiva dedicada.
- Latch de gamestart: el primer request produce notificación; las repeticiones sólo reciben ACK. La V exitosa usó un solo click.
- `hero_skin_runtime`: 227 selecciones y 908 planes de replicación local/remota en la ruta dedicada; no equivale a 227 validaciones visuales.
- Cada etapa del cliente conserva hashes/manifiestos en `docs/patch-manifests/` y su procedencia en `analysis-deployments/`.

## Pendientes actuales

1. **Equipment en lobby:** preview y texto “Objeto en posesión” funcionan, pero no se emite `lobby_inven_change_equip` ni queda `1016003` predeterminado. El fallback HeroID de `131b` no fue suficiente; la brecha de binding/input anterior al handler está documentada en `post-deploy-gap`.
2. **Batalla contra la IA:** el botón sigue desactivado y no hay `mm_request` real ni partida VS_AI validada. Región Local ya está presente, así que no se atribuye el bloqueo únicamente al texto de región.
3. **Bots:** el menú original deriva de seis IDs (`1002`, `1005`, `1006`, `1009`, `1010`, `1019`) y descuenta héroes usados. No hay evidencia de un selector original de 41 bloqueado. Cambiar explícitamente entre las opciones disponibles sigue necesitando una prueba discriminante.
4. **Privadas multijugador:** Custom standalone validado admite un humano. Listen, NetDriver, endpoint, autenticación y fanout entre amigos no están cerrados.
5. **Ruta Rust dedicada:** bots explícitos/replicación, selección, movimiento y skills tienen componentes parciales. La IA nativa no se obtiene replicando AIController/PlayerState; faltan física, daño, tienda y autoridad completa.
6. **Internet:** los lanzadores aceptan una IP y bind de red, pero no constituyen validación LAN/Internet ni configuración de seguridad para un servicio público.

## Arquitectura operativa

Se usan cinco procesos del mismo ejecutable Rust:

| Servicio | Endpoint local | Papel |
|---|---|---|
| CDN | `127.0.0.1:18080` | Configuración y endpoint de login |
| Login | `127.0.0.1:19000` | Acceso y anuncio del frontal |
| Frontal | `127.0.0.1:19001` | Lobby, perfiles, catálogo y Custom; requiere `--custom-standalone` para la ruta validada |
| Unreal UDP | `127.0.0.1:7777` | Ruta dedicada en desarrollo |
| Ping | `127.0.0.1:27760` | Eco de región |

Las plantillas `responses*` se releen por petición. Binario y placeholders deben desplegarse juntos. `server/state/`, capturas, respaldos y clientes no se publican.

## Incidentes que deben conservarse

- `cdfc9acd…` (`population-probe`) causó dos cierres al abrir Héroes y se revirtió antes de `8c82db7b…`. No forma parte de `131b`.
- Un gamestart repetido generaba timers independientes y crashes; el latch redujo el flujo a una notificación. La prueba positiva no justifica reactivar pushes repetidos.
- Una plantilla de inventario con placeholders fue instalada una vez con un frontal viejo y devolvió al cliente a “Haz click”. La compatibilidad binario/plantilla es obligatoria.
- `e72b33b0…` fue descartado por ModRM incorrecto.

## Orden de trabajo

1. Cerrar Equipment midiendo binding/ButtonState antes del request.
2. Medir el estado runtime del botón VS IA.
3. Comprobar el dropdown nativo de bots sin inventar un roster de 41.
4. Cerrar listen/privadas para varios humanos y después validar LAN/Internet.
5. Continuar matchmaking y autoridad dedicada sin confundirlos con la V Custom standalone.

La guía práctica está en `README.md`, `docs/PATCHING.md`, `docs/SERVER.md` y `docs/STATUS.md`.
