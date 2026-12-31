# Registro cronológico de retroalimentación del usuario

Este archivo conserva el orden de los reportes del usuario y separa lo visto en pantalla de las pruebas técnicas posteriores. No reescribe el historial con conclusiones más recientes.

## 1. Ping 888 → Local 0 ms

- Síntoma inicial: la selección de región mostraba ping 888.
- Se reconstruyó el destino UDP 27760 y se desplegó un servicio de eco.
- Resultado del usuario: la región apareció como **Local** y **0 ms**.
- Evidencia: `analysis-actor-bootstrap/INFORME.md`, sección 27; `server/src/ping.rs`.
- Alcance: confirmación visual del selector. No validaba el intercambio de partida en 7777.

## 2. Reinicios en selección de región

- El cliente volvía/reiniciaba la selección de región repetidamente.
- Las capturas reales mostraron que cada `lobby_request` recibía otro `custom_ls_gameStart_Not/force_join`; al fallar el viaje, el request se repetía.
- Se retiró el auto-join de `lobby_request`, dejando el viaje en la ruta explícita de matchmaking.
- Evidencia: `analysis-actor-bootstrap/INFORME.md`, sección 45; plantilla actual `server/responses-auto-join/lobby_request.json`.
- Nivel: causa y corrección **C/P**; el posterior acceso al lobby cuenta con confirmación visual.

## 3. Primer botón, tutorial jugable y clear no reconocido

- Inicialmente el tutorial quedó en “Conexión en espera” aun cuando el ping ya funcionaba.
- Se reconstruyeron los ACK de región y `ls_add(no_add=true)`.
- El usuario confirmó después que el botón de entrada cargaba y que podía jugar el primer tutorial completo: **V**.
- Al volver, la finalización no quedó reconocida y el paso 2 continuó bloqueado: **V** para aquel corte.
- Después se cerró `checkpoint_set_ack`, la carga de progreso y el durable. Son mejoras **P**; no borran el resultado visual negativo de la prueba original.
- Evidencia: `analysis-actor-bootstrap/INFORME.md`, secciones 46, 49, 50, 53 y 88; `analysis-lobby-data/agent-tutorial-noserver/completion/INFORME.md`.

## 4. GUID, cuentas y duplicados

- El usuario pidió identidad persistente por instalación, perfiles separados y ausencia de actores duplicados.
- Se añadió el GUID por ejecutable y se unificó el sufijo frontal/Unreal.
- GUID instalado actual: `E8DFB0A34B4447428B6D8FF59B4F9147`.
- Se añadió el lease UDP con rechazo `duplicate_install_guid` antes de crear actores.
- Evidencia: `analysis-multi-instance/agent-install-id/RESULTADO.md`; `analysis-multi-instance/agent-active-account/INFORME.md`.
- Alcance: unicidad activa **P**; no hay prueba visual con dos instancias usando el mismo GUID.

## 5. Solicitud de skip para todas las cuentas

- El usuario pidió omitir el tutorial para todas las cuentas, no sólo para el perfil antiguo.
- Se extrajeron cuatro tutoriales PC y se desplegó `--skip-tutorial` con `tutorial_state:4`, manteniendo replay.
- El skip se activa por GUID sin depender de una conexión TCP concreta.
- Evidencia: `analysis-lobby-data/agent-tutorial-noserver/completion/skip-all/INFORME.md`; lanzadores `start-local.cmd` y `start-network.cmd`.
- La primera versión no incluía un checkpoint sintético y todavía dejaba abierto el onboarding independiente.

## 6. Placeholders de héroes/skins y texto coreano

- El usuario observó 16 tarjetas idénticas/placeholders y textos coreanos o “Bloque de texto” en colección.
- Se entregaron 41 héroes y 41 skins base, equipamiento y maestría. Los datos solos no seleccionaban el héroe visual.
- El análisis identificó defaults UMG y la ruta local `SelectHeroSlot`/delegates; después se aplicó `--collection-auto-select` para reutilizar la selección nativa del primer héroe real.
- Evidencia: `analysis-lobby-data/agent-hero-selection/INFORME.md`; `runtime-default/INFORME.md`; `runtime-default/fix/INFORME.md`.
- Alcance: explicación **R**, codecs/respuestas **P** y parche estático aplicado. La pantalla completa no quedó validada como reparada.

## 7. Primer tutorial forzado de nuevo y mitigación que permitió lobby

- Con el GUID nuevo, el cliente recibía `tutorial_state:4` pero volvía a entrar automáticamente al primer tutorial.
- La captura real mostró `join_game_mode_noserver(matching_type=6)`, `tutorial_state_set(stage=1,false)` y retorno/repetición.
- Se separó el autostart por `tutorial_state:-1` del gestor de checkpoints, que puede ejecutar `Play_Tutorial` de forma independiente.
- La mitigación desplegada superpone `user_checkpoint` grupo 1, paso mínimo 3 en el `lobby_response`, sin escribirlo en el durable.
- Resultado del usuario: pudo acceder al lobby: **V** para esa sesión/cuenta.
- El paso `1:3` es política local; no se recuperó un valor oficial de “todo onboarding completo”. La investigación del guard nativo continúa.
- Evidencia principal:
  - `analysis-lobby-data/agent-onboarding-skip/INFORME.md` y `runtime-evidence.tsv`.
  - `captures/front/1798396374144-0-127.0.0.1_65404-packets.jsonl`, referenciado por ese informe.
  - `server/src/overprime.rs::add_tutorial_progress`.
  - `server/state/front-19001/tutorial.json`, donde el GUID nuevo conserva únicamente `[[6,1]]` durable.

## 8. Maestría confirmada visualmente

- En la revisión posterior de colección, el usuario confirmó que **Maestría** se ve/actualiza correctamente: **V**.
- La ruta usa `user_hero_mastery_record` seguido de `hero_mastery_detail_info` con un `hero_id` válido.
- Los valores iniciales son nivel/puntos nativos y estadísticas en cero, sin XP inventada.
- Evidencia técnica complementaria: `server/responses-auto-join/hero_mastery_detail_info.json`; `analysis-lobby-data/agent-hero-selection/runtime-default/INFORME.md`, sección 5.
- No se localizó una captura de imagen específica de esta confirmación; se conserva el reporte directo del usuario como evidencia V.

## 9. Vista, Aspectos y Gesto rotos en la revisión anterior al lote

- En esa revisión, el usuario informó que **Vista**, **Aspectos** y **Gesto** continuaban rotos: **V** para el fallo de aquel corte.
- La selección visual y el catálogo completo estaban en investigación.
- El lote 17:12:19 instaló después catálogo completo, notificaciones y parche triple. Estos fallos se conservan como históricos y deben repetirse; no se convierten automáticamente en reparaciones ni se presupone que sigan idénticos.
- No se localizaron capturas de imagen específicas de aquel estado.

## 10. Solicitud de desbloquear todo

- El usuario solicitó todos los héroes, skins y gestos desbloqueados.
- En el corte de aquel feedback había 41 héroes base y una skin base por héroe; `emotion_info` estaba vacío y las derivadas no eran poseídas.
- El lote 17:12:19 entrega ahora 41 héroes, 227 skins y 58 gestos en el frontal desplegado, con equipamiento no base y gestos: **P postdeploy**, pendiente de V.
- En aquel corte, la posesión de lobby todavía no demostraba Pawn derivado en partida y `hero_skin_runtime.rs` aún no estaba registrado/conectado. La integración posterior se registra en `PROJECT_STATE.md`; sigue sin validación visual de partida.
- Evidencia: `analysis-lobby-data/agent-unlocked-catalog/INFORME.md`; `analysis-lobby-data/agent-derived-skin-runtime/INFORME.md`; `server/responses-auto-join/lobby_inven_info.json`.

## 11. Botón VS_AI deshabilitado en la revisión anterior al lote

- El feedback visual anterior al lote indicaba que **Batalla contra la IA / VS_AI** seguía deshabilitado: **V** histórica.
- `maps=[]` había sido un gate demostrado; después se añadió el mapa y el autómata de matchmaking, sin que eso probara el guard UMG.
- El nuevo lote añade party vacío único para ejercer ese guard. La habilitación, el click y el request real siguen sin validación visual.
- Los bots oficiales no están reconstruidos; el runtime activo usa un humano explícito y cero bots.
- Evidencia: `analysis-match-start/agent-bots/INFORME.md`; `agent-vs-ai-flow/INFORME.md`; `agent-vs-ai-button/INFORME.md`; `server/src/rooms.rs`.

## 12. Regresión “Haz click” por plantilla/binario incompatible

- Antes del lote triple, el usuario reportó que el cliente quedaba en **Haz click** y volvía sin permitir seleccionar servidor: **V**.
- El agente84 cambió en vivo `responses-auto-join/lobby_inven_info.json` introduciendo `{hero_info}`, `{skin_info}` y `{emotion_info}` mientras el frontal viejo no los sustituía.
- El log frontal antiguo `bash-kz99303o` registró `invalid response template ... expected object key at byte 140/141`.
- Las capturas `1798401583629`, `1798401730507` y `1798401777742` terminan tras el request `lobby_inven_info`, sin respuesta de inventario: **C**.
- Steam conservaba SHA `64f976…` durante el fallo y el CDN entregaba config local correcta. No fue un fallo del parche triple, todavía no instalado.
- El lote posterior instaló juntos el servidor `4e54578e…`, que sustituye los placeholders, y la plantilla compatible.

## 13. Feedback sobre pisadas, propiedad de archivos y documentación

- El usuario pidió coordinación explícita para evitar que agentes pisen trabajo compartido y para que cada tarea deje contexto reusable.
- `AGENTS.md` ahora exige informe por agente en su propio directorio y reserva la consolidación de `docs/` y `REVISION_ACTUAL.md` al orquestador.
- También prohíbe editar plantillas activas, estado, CDN o ejecutables como trabajo aislado y exige transacciones de despliegue con binario/plantillas compatibles, respaldos, hashes, argumentos y sonda posterior.
- Este feedback no es una prueba funcional; es una regla de proceso originada por la regresión anterior.

## 14. Lote `catalogo-party-vsa` desplegado, pendiente de revisión visual

- Corte: **2026-12-27 17:12:19 -0300**.
- Servidor debug `4e54578e…`; cliente Steam/copia `1082d843…` con selección218 + lifecycle dedupe188 + onboarding81 reubicado.
- Frontal: catálogo41/227/58, `user_equip_not`, skins no base persistentes, gestos y party vacío una vez por conexión.
- UDP: GUID actual equipo1, seed0/skip0/rule0, `configured=1 zero_bots=true`.
- La sonda directa al frontal desplegado produjo:

```text
PASS deployed frontal: inventory ACK 41/227/58 -> user_equip_not; lobby tutorial4/map3 -> one empty party_info; no duplicate
```

- Esto es **P**, no feedback visual. Al documentar no existe una nueva confirmación del usuario sobre lobby, pestañas, selección manual o botón VS_AI con este lote.
- Detalle: `analysis-deployments/lote-catalogo-party-vsa/INFORME.md`.

## 15. Resultado visual posterior al lote triple

- El usuario confirmó que el acceso al lobby **funciona de nuevo** con servidor `4e54578e…` y cliente `1082d843…`: **V** para acceso restaurado.
- En la misma prueba, Vista, Aspectos y Gesto **siguen sin mostrar los héroes/contenido**: **V** para fallo persistente posterior al triple. Los agentes habían terminado análisis/bytes/protocolo, pero eso no equivale a aceptación visual.
- Captura real `captures/front/1798402346383-1-127.0.0.1_49881-packets.jsonl`: inventario 41/227/58 y `user_equip_not` correctos en líneas 5–6; `hero_mastery_detail_info` sigue enviando `hero_id:0` en líneas 21 y 37: **C**.
- Steam se verificó con SHA `1082d843…` después de esa sesión. El catálogo llega, pero `Collection_Hero+0x284` continúa sin una selección útil.
- Se abrieron tres investigaciones separadas y con informe obligatorio: `agent-selection-runtime-probe` para comprobar ejecución/valores nativos, `agent-vista-direct-fix` para Vista y `agent-skin-emotion-tabs-fix` para Aspectos/Gesto. No se desplegará otro candidato como si ya funcionara.

## 16. Capturas e imágenes disponibles

### Capturas de cliente real citadas por informes

- `captures/front/1798396374144-0-127.0.0.1_65404-packets.jsonl`: onboarding que vuelve a forzar tutorial con el GUID nuevo.
- `captures/front/1798360486385-0-127.0.0.1_63050-packets.jsonl`: lobby anterior con `maps=[]`, usado en investigación VS_AI.
- `captures/front/1798358583036-0-127.0.0.1_62730-packets.jsonl`: actividad local tutorial/entrenamiento.
- `captures/front/1798357721492-0-127.0.0.1_62596-packets.jsonl`: identidad frontal usada en investigación GUID.
- `captures/front/1798401583629-1-127.0.0.1_49724-packets.jsonl`: regresión, termina tras `lobby_inven_info`.
- `captures/front/1798401730507-2-127.0.0.1_49756-packets.jsonl`: segunda sesión detenida en el mismo request.
- `captures/front/1798401777742-3-127.0.0.1_49771-packets.jsonl`: tercera sesión detenida en el mismo request.
- Directorios generales: `captures/http`, `captures/game`, `captures/front`, `captures/game-udp`.

### Imágenes históricas existentes

- `captures/ui-auto-start.png`: lobby/pantalla de tutorial con el menú de Windows abierto; diagnóstico histórico de auto-start.
- `captures/ui-current.png` y `captures/ui-checker-before-retry.png`: pantalla de título.
- `captures/ui-supervised-60.png`: cinemática.
- También existen `ui-after-cinematic-key.png`, `ui-after-automated-click.png`, `ui-auto-untouched-45.png` y `ui-auto-untouched-90.png`.

Estas imágenes no documentan el lote 17:12:19 ni las mejoras P posteriores. Las confirmaciones V anteriores proceden del feedback manual del usuario; la nueva revisión debe aportar evidencia propia.

## Convención para nuevas entradas

Añadir fecha/orden, pantalla y acción exactas, resultado visual, GUID usado, build/parche, rutas de capturas y separación entre regresión y fallo persistente. No convertir una respuesta de protocolo en “funciona” hasta recibir confirmación visual del usuario.

## 17. Prioridades funcionales explícitas del usuario

1. Objetivo cercano: ver héroes, skins/aspectos y gestos, y jugar contra bots.
2. Objetivo de largo plazo intermedio: jugadores compartiendo salas privadas y jugando entre ellos y contra bots.
3. Último paso: añadir matchmaking y partidas rápidas.

El orquestador conserva estas fases en `PROJECT_STATE.md`. La investigación activa de Vista/Aspectos/Gesto y la integración de bots explícitos pertenecen a la primera fase. La infraestructura de matchmaking ya presente no cambia ese orden ni se considera partida rápida terminada.

## 18. Fallo visual de `direct-tabs` y despliegue de sonda

- El usuario inició desde `E:/SteamLibrary/steamapps/common/Overprime` con `585d9ccb…` y confirmó que Vista, Aspectos y Gesto seguían mostrando únicamente placeholders/coreano: **V** posterior al parche directo.
- Steam conservó SHA `585d9ccb…` después de esa prueba. La captura `captures/front/1798411358290-3-127.0.0.1_50834-packets.jsonl` entregó 41/227/58 y `user_equip_not`, pero mantuvo `hero_id:0` en la línea 21: **C**.
- Se descartó seguir añadiendo lógica de selección sin datos runtime. Se instaló `52adeea1…`, que conserva todos los arreglos y añade `.oplog` con trece eventos de observación.
- Respaldo directo: `client-patched/ParagonClient-Win64-Shipping-before-runtime-probe.exe`. Prueba solicitada: Vista → Aspectos → Gesto → Maestría y lectura posterior de `probe.bin`.
- La sonda es diagnóstico desplegado, no una reparación visual.

## 19. Crash de `population-probe` y rollback

- Con `cdfc9acd…`, el usuario probó dos veces entrar en Héroes —directamente y desde otra sección— y el juego se cerró de golpe en ambas: **V** para la regresión.
- Se restauró inmediatamente Steam y `client-patched` a `52adeea1…`; el respaldo usado fue `client-patched/ParagonClient-Win64-Shipping-before-population-probe.exe`.
- La traza de crash quedó en `agent-selection-runtime-probe/population/probe-crash-cdfc9acd.bin`, SHA `cfb810a5…`, un único registro de 256 bytes.
- Auditoría: el decoder confundía `catalog_index` con subtype; se corrigió. El registro corresponde al índice de catálogo 8, con clase nula y sin ejecutar filtros. No demuestra `disabled=8`, 41 entradas ni estado vacío.
- La sonda omitía la validación nativa de UObject antes de llamar a HeroFName. Ésa es la hipótesis principal del crash, pero sin RIP/excepción no se declara instrucción confirmada.
- `cdfc9acd…` no debe reinstalarse como reparado. Informe: `analysis-lobby-data/agent-selection-runtime-probe/population/crash-analysis/INFORME.md`.

## 20. Custom standalone desplegado: protocolo superado, partida aún sin reporte visual

- El servidor pasó a `b4506c14…` y el frontal se reinició con `--custom-standalone`; los lanzadores admiten `OVERPRIME_CUSTOM_STANDALONE=1`.
- La sonda real postdeploy comprobó inventario41/227/58, sala Agolith, bot enemigo Grux1006/Jungle5, gamestart `UseDediServer:false` y ausencia de `force_join`/directiva:

```text
PASS deployed Custom standalone: inventory41/227/58; room+bot Grux/Jungle; start UseDediServer=false; no force_join/directive
```

- Es **P**, no una experiencia visual. El usuario todavía no reporta viaje/carga, draft, Activated90, spawn, IA, movimiento, habilidades o daño.
- La ruta es Custom local standalone de un humano con bots explícitos; no VS_AI, listen ni partida rápida. El modo OFF conserva Custom dedicado.
- Informes: `analysis-deployments/lote-custom-standalone/INFORME.md` y `analysis-match-start/agent-bot-standalone-integration/INFORME.md`.

## 21. Cliente actual `collection-unlock`: candidato instalado sin nueva sesión visual

- Después del rollback de cdf a52ad, se instaló `8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154` en Steam/client-patched.
- Es la línea triple → direct-tabs → sonda v2 → seis NOP en raw `0x197f19b`; no contiene `.oplist` ni el population-probe retirado.
- El NOP omite únicamente el descarte `IsHeroDisabled` durante población. Es política local explícita, no activación oficial ni writer de ProductClientData.
- La sesión v2 anterior había demostrado hooks ejecutándose con `firstHero=0`, pending/selected/widget0, settings0 y guards de Aspectos/Gesto con héroe0. Es antecedente de diagnóstico, no evidencia del resultado de8c82.
- **No hay todavía feedback visual posterior a8c82.** No afirmar que héroes, Vista, Aspectos o Gesto están reparados.
- Respaldo selectivo: `client-patched/ParagonClient-Win64-Shipping-before-collection-unlock.exe`, SHA52ad. Informe: `analysis-deployments/lote-collection-unlock/INFORME.md`.

## 20. Héroes visibles con `collection-unlock`; compra aún bloqueada

- Con `8c82db7b…`, el usuario confirmó que los héroes **ya aparecen**: **V** positiva para población de colección.
- En la misma revisión, los héroes piden comprarlos; el usuario reiteró que todos los héroes y skins deben estar desbloqueados como comprados para cualquier cuenta: **V** para bloqueo de posesión restante.
- La traza `analysis-lobby-data/agent-collection-unlock/decoded-runtime.tsv` muestra 42 entradas en delegate tras poblar y firstHero/selecciones no cero; los hooks publican héroes después del parche local de seis bytes.
- Se abrieron dos investigaciones separadas: `agent-hero-ownership-unlock` y `agent-skin-ownership-unlock`. No se simularán compras, monedas ni grants oficiales; se busca política local de posesión para IDs válidos del catálogo.

## 21. Karma añadido al alcance de desbloqueo

- El usuario reiteró que faltan skins/aspectos, emotes y una partida funcional con bots.
- Añadió **Karma**: debe estar completamente desbloqueado para todos por defecto.
- Captura aportada: Colección → Karma con The Fey visible, varios iconos oscuros y dos Karma seleccionables en la presentación. La pantalla carga parcialmente; no se interpreta como desbloqueo completo.
- Se abrió `analysis-lobby-data/agent-karma-unlock/` para identificar assets, IDs, posesión/unlock level, selección de hasta dos por héroe y cualquier protocolo. No se presupone que use el mismo mecanismo que gestos o ProductClientData.
- Custom standalone sigue desplegado para la prueba de bots; la funcionalidad visual de combate continúa pendiente.

## 22. Invariante universal de desbloqueo

El usuario precisó que Karma, posesión de héroes, emotes y skins deben estar desbloqueados **para todas las cuentas, nuevas o antiguas**. No basta con aplicarlo al GUID de prueba ni a perfiles ya inicializados.

`AGENTS.md` incorpora esta política como requisito normativo: cualquier GUID, sin depender de compras, saldo, progresión o historial durable. La validación debe incluir el perfil existente y una cuenta nueva. Los IDs siguen limitados a los catálogos reales y no se simularán compras o activación oficial desconocida.

## 23. Héroes poseídos; detalle con Aspectos/Gesto vacíos

- Con `0d278cba…`, el usuario confirmó que los héroes ya salen como poseídos: **V** positiva para `HasHero` local y política universal de inventario.
- Doble click abre información del héroe, modelo y habilidades. Aspectos y Gesto siguen vacíos; las capturas muestran Sevarog con nombre/modelo reales y las dos pestañas sin entradas.
- La traza `agent-hero-ownership-unlock/decoded-runtime.tsv` demuestra que los guards tempranos de Aspectos/Gesto reciben HeroID válido y que los widgets terminan inicializados. El bloqueo está en filtros posteriores, no en selección de héroe.
- Se desplegó `27429f3e…` con dos NOP en `HasSkin`, conservando IDs/inventario. Quedó pendiente la revisión visual de Aspectos y el análisis posterior de Gesto.

## 24. Lobby visual correcto, rueda duplicada y prioridad de partida bots

- El usuario confirmó que héroes, Aspectos y Karma se ven correctamente en el lobby: **V** positiva para presentación.
- El error al asignar gestos ocurrió al repetir un mismo gesto en posiciones distintas de la rueda. La captura mostró el array con `1010001` repetido y el servidor cerró por `duplicate emotion`.
- Se corrigió la validación para aceptar duplicados legítimos y conservar orden; el request exacto pasó aislado y contra el frontal desplegado sin desconexión.
- Se desplegó servidor `36890016…` con la corrección y Karma dedicado PC159→PS79→PS80, incluyendo late join y PreviousPlayerInfos.
- El usuario pidió priorizar una partida contra bots para comprobar héroes, Aspectos y Karma en gameplay. Custom standalone continúa habilitado; la validación visual de esa partida es el siguiente hito.

## 25. VS IA sin botón y Custom bloqueada por un aviso previo a crear sala

- Con cliente `4dca7d97…`, servidor `36890016…` y frontal `--custom-standalone`, el usuario informa que **Jugar > Batalla contra la IA** conserva el botón Jugar desactivado y muestra `Region Area`: **V negativa**.
- En **Partida personalizada**, al intentar crear una partida aparece el aviso «Se desactivó el modo de Partida personalizada para mejorar la estabilidad del servidor…». No llega a crear sala ni a probar bots: **V negativa**.
- Captura real `captures/front/1798435621850-1-127.0.0.1_53959-packets.jsonl`: lobby, mapa VS IA y party vacío llegan en líneas 7–9; `custom_ls_info result=1` representa ausencia de sala en líneas 12–13. El cliente solicita región `""` y el servidor la repite en líneas 15–17; sólo envía `custom_ls_roomlist`, no `custom_ls_create`, `custom_ls_gamestart` ni `mm_request`: **C**.
- Los hashes de Steam y `client-patched` se comprobaron directamente y coinciden con `4dca7d97…`. Los cinco servicios activos usan los argumentos registrados en `AGENT_HANDOFF.md`; el cliente está abierto durante esta investigación, por lo que no se reinicia ni despliega todavía.
- Se investigan por separado el consumo nativo de la región vacía/estado del botón VS IA y el guard UMG del aviso Custom. No se elevan las sondas standalone existentes a funcionalidad visual ni se afirma que la región vacía sea la causa sin cerrar ese guard.


## 26. Despliegues de región y mapa Custom: P superada, visual pendiente

- Se desplegó servidor debug `dcd71e3d…`/release `6fa50446…` con `user_region_setting_request region:""` → `Local`; regiones explícitas se conservan. El frontal real19001 pasó welcome, login, inventario41/227/58, lobby, party único y los tres casos de región. Captura `1798439143436-0-…`: **P postdeploy**, no V.
- Ghidra cerró el popup Custom: `0x14198c5d0` muestra `ERR.Service_102` cuando el selector tiene cero mapas; `0x14198ec40` sólo admite `use=true && lock=false && match_type=5`. La plantilla anterior sólo tenía tipo3.
- Se instaló lobby `71af4cfa…` con Agolith tipos3 y5. Postdeploy pasó lobby con ambos, party único, create Agolith, bot Grux1006/Jungle5 y gamestart standalone `UseDediServer:false`, sin force_join/directiva. Capturas `1798439622978-2-…` y `1798439623400-3-…`: **P postdeploy**.
- El usuario debe confirmar en una sesión nueva si desaparece el popup, si create abre sala y hasta dónde llega viaje/draft/spawn/IA/combate. No se promociona P a partida funcional.
- VS IA conserva tipo3. El ACK de región escribe el estado global; `mm_request` consume el estado deseado y su propagación/botón siguen abiertos. Penalización fue descartada por constructor con valor cero.


## 27. Cliente real supera el selector Custom; perfil y leave bloquean la permanencia en sala

- Captura `captures/front/1798439460895-1-127.0.0.1_54389-packets.jsonl`, GUID real: lobby entrega mapas3/5 (línea8), región Local (15–20) y `custom_ls_create` llega con `result:0` (23–24). Esto es **C positiva** de superación del guard de selector y llegada del create real; no sustituye una descripción visual del usuario.
- Tras crear, `request_userprofile` queda sin respuesta (26). Después `custom_ls_leave` tampoco recibe ACK ni elimina membresía (27). Roomlist conserva `PlayerCount:1`, join/create posteriores devuelven `result:1`: **C del siguiente fallo**.
- Se implementó `custom_ls_leave` en fuente `rooms.rs` (`c17149f3…`) compartiendo lifecycle con disconnect, conservando identidad/sink y borrando salas standalone sin humanos. Sondas aisladas standalone/multi-humano pasaron; build candidato debug `f63db6b7…`/release `53b32264…`. **Fuente/P aislada, todavía no desplegada** porque el cliente está abierto y no se interrumpirá su sesión.
- Respaldos preparados: `before-custom-leave-debug.exe`=`dcd71e3d…` y `before-custom-leave-release.exe`=`6fa50446…`.
- `request_userprofile`/`my_profile` se investiga por separado, incluida su relación con el setter de región deseada. No se inventa respuesta de perfil.


## 28. V de sala Custom sin controles; lote de perfil desplegado

- Usuario confirmó visualmente que Custom abre sala, pero sólo muestra el host Player4, sin AddBot ni Start; aparece el texto de diez participantes. VS IA sigue sin iniciar y muestra `Region Area`: **V negativa posterior al mapa tipo5**.
- Captura `1798440947467-4-…`: create tipo6/maxplayer10/region vacía llega con result0; no hay my_profile/slotchangebot/gamestart. Leave vuelve a quedar sin ACK en el binario entonces activo: **C**.
- `agent-custom-room-slots` cerró que el cliente crea cinco huecos/equipo sin placeholders; AddBot/Start dependen de identidad host, y tipo6 no aplica la regla de diez. `my_profile.account_id` es el candidato de alineación. Región de gameWaitRoom no participa en esos guards.
- `agent-request-userprofile` cerró respuesta self con ACK, `user_profile` y `my_profile`; esta última propaga Local al setter de región deseada.
- Se desplegó `session-profile` debug `bc4aa069…`/release `ccdf87eb…`: my_profile temprano único, self, custom leave y lifecycle. Dos GUIDs, AddBot/Start standalone y leave pasaron postdeploy. Capturas `1798445097585-0-…` y `1798445098411-1-…`: **P**, no V.
- Siguiente V: cinco slots/equipo, AddBot por equipo, Start, carga/draft/spawn/IA; y VS IA texto/botón/mm_request tras my_profile Local.


## 29. Primera partida Custom jugable con bots nativos

- Con servidor `7b3166da…` (latch) y cliente `980f29f0…` (draft-access), el usuario confirmó que un solo Start carga correctamente, los carriles funcionan, el draft permite escoger héroe, los bots reciben sus héroes y la partida **se juega bien**: primera **V positiva de gameplay Custom con bots nativos**.
- Capturas aportadas: selección de carril con Player5 y bots asignados; pantalla de carga Paragon con Aurora para el humano y Kallari/Sevarog/Grux/Sparrow/Bélica para bots, equipos completos e iconos Karma.
- Queda un fallo de cosméticos: el usuario no pudo seleccionar Aspecto durante la fase de selección. La ubicación nativa correcta es doble: lobby Héroes→Aspectos para predeterminado y fase draft «Selección de aspecto y karma» para la partida. No se cambia código en esta entrada documental.
- La investigación previa `agent-custom-draft-cosmetics` separa población de skins (`HeroSkinData`/`IsSkinDisabled`) de posesión/click (`HasSkin`) y de Karma. La próxima corrección debe distinguir tarjetas ausentes de tarjetas visibles que no responden.
- VS IA queda como trabajo separado; esta V Custom no prueba matchmaking dedicado ni privadas multijugador.


## 30. Crash de la sonda VS IA `71c9…`, rollback y servicios monitorizados

- El usuario ejecutó manualmente el cliente `71c9d333…` y reportó que carga antes de entrar al lobby y luego se cierra de golpe: **V negativa de la sonda**, antes de poder abrir VS IA.
- Captura `captures/front/1798529170111-0-127.0.0.1_55893-packets.jsonl`, SHA `56c9652eda6cad3d0731fafa2bbfe7ccd12eeb425c54509e2581205869365b3c`: enter_server, inventario y user_equip_not; no llega lobby_request, party ni mm_request. No se creó `probe.bin` ni un minidump nuevo.
- La investigación estática confirmó un defecto ASLR compartido por los trece hooks: el emisor calcula destinos de sampler con la base preferida `0x140000000`. El fallo ocurriría antes del writer, compatible con la ausencia de log. Sin RIP/base/dump nuevo, la atribución exacta del cierre queda como hipótesis fuerte y el defecto como hecho independiente.
- Se restauró Steam/client-patched a `131b0bd1…` y se verificaron ambos hashes. `71c9…` queda retirado; cualquier sucesor necesita tabla de desplazamientos i32, MOVSXD y validación SEC_IMAGE reubicada 13/13. Informe: `analysis-match-start/agent-vs-ai-button/runtime-probe/crash-analysis/INFORME.md`.
- A petición del usuario, los servicios se reiniciaron como tareas Bash monitorizadas: CDN `bash-rr2h6ie3`, login `bash-nih4y23h`, frontal `bash-416e3z4d`, UDP `bash-bc1f1h1a` y ping `bash-s9olotjl`. Todas confirmaron listening. Esta telemetría quedó incorporada a `README.md`, `AGENTS.md` y la guía del repositorio público para futuras sesiones.
- No hay una nueva prueba lista hasta completar la corrección estática de la sonda; el usuario no debe reinstalar `71c9…`.


## 31. Sonda VS IA v2 `0a70…` desplegada; medición manual pendiente

- Se corrigió el defecto ASLR de `71c9…`: tabla i32 relativa a la dirección real, MOVSXD y ADD antes del CALL. La base preferida sólo queda como VA canónica del log.
- Cargo fmt/test/build, determinismo, diff1325, replay/ABI, cuevas, `.oplog`/AddBot, idempotencia/rechazos y regresiones pasaron. Dos vistas SEC_IMAGE reubicadas verificaron 35/35 blobs y 13/13 destinos; Ghidra final no tuvo fallos de decodificación en código.
- Se añadieron lecturas directas `this+0x310/+0x349` en eventos21/22 con máscaras19/20, sin nuevas llamadas nativas.
- El orquestador instaló `0a70e09a…` en Steam/client-patched con respaldo `131b0bd1…`, hashes verificados y `probe.bin` ausente. Los cinco servicios conservan tareas Bash monitorizadas; no se ejecutó el juego durante el despliegue.
- **No hay V nueva todavía.** Se solicita una única sesión: lobby → Jugar → Batalla contra la IA → como máximo un click → cerrar. Un eventual cierre debe reportarse por separado y no reintentarse. Informe: `analysis-deployments/lote-vs-ai-runtime-probe-v2/INFORME.md`.


## 32. v2 retirada por dos terminaciones; v3 con slots ABI corregidos

- La build v2 `0a70…` tuvo dos sesiones C que terminaron tras inventario/equipamiento, sin lobby_request ni probe.bin. WER registró `0xc0000005` en `0x7ff6338c2625`, bad_module_info/unknown, en ambos procesos. No hay base/RIP contextual ni dump accesible. Se restauró `131b…` y v2 quedó retirada.
- La auditoría ASLR exhaustiva no encontró otra transferencia dependiente de base y no generó v3 por esa hipótesis. Una revisión independiente posterior sí demostró un defecto ABI: samplers leían R9/R10 como RCX/RAX y podían desreferenciarlos antes del writer.
- v3 `87bf7d4d…` corrige RCX+30,RDX+28,RAX+38,R8+18,R9 opaco+10,RDI+20 y conserva ASLR/campos adicionales. Cargo, diff, determinismo, centinelas, ambas paridades, Ghidra y SEC_IMAGE exhaustivo pasaron. Revisión independiente: PASS; v2→v3 cambia exactamente17 bytes de slots.
- Se instaló v3 en Steam/client-patched con respaldo `131b…`, hashes verificados, log limpio, decodificador preparado y servicios monitorizados. **No hay V nueva.** Se solicita una única sesión VS IA; cualquier cierre se reporta y no se reintenta. Informe: `analysis-deployments/lote-vs-ai-runtime-probe-v3/INFORME.md`.


## 33. Sesión v3 válida: VS IA sigue bloqueado, PartyUpdated rechazado

- El usuario confirmó **V**: con `87bf…` entra al lobby y a Jugar→Batalla contra la IA sin el cierre anterior, pero el botón sigue bloqueado y el click no funciona.
- Captura `1798537614596-2-…`: lobby/party/perfil presentes, sin mm_request/matched/accept. Log `runtime-results-v3/probe-v3.bin` SHA `9ed40bee…`: 61 registros OPRP0004, sin gaps/duplicados y sin eventos añadidos por el click.
- PartyUpdated ocurre después de NativeConstruct; penalty/cola están correctos. ButtonState0, Enabled0, +0x301=1 y +0x7df=0 persisten tras Show(true,true). No hay eventos OnReset/SetDisabled ni click precheck/body.
- `ETopSubMenu::Play_Fake_AI_2=19` es la pantalla correcta; no debe confundirse con ELobbyFlowType16.
- El candidato NativeConstruct→PartyUpdated queda formalmente rechazado. Enabled0 no prueba por sí solo el gate: falta localizar activación original, delegate/visibilidad/hitability antes del handler. Informe completo: `analysis-match-start/agent-vs-ai-button/runtime-results-v3/INFORME.md`.


## 34. Sonda de input `5464…` desplegada

- Tras la sesión v3, se añadió diagnóstico pasivo de delegate/captura, thunk, handler, post-guards, ruta y dispatcher UMG, además de Master+264/Match+178. No se fuerza Enabled ni se altera PartyUpdated.
- Autor y revisor independiente verificaron ABI/ASLR, replay, diff1759, cuevas, Ghidra y dos SEC_IMAGE con18 cadenas. Cargo y regresiones pasaron. Visibilidad posterior/IsEnabled quedan no muestreados por falta de offsets seguros.
- Se instaló `5464efe2…` en Steam/client-patched con respaldo v3 `87bf…`, log v3 archivado y decoder ampliado. Servicios continúan monitorizados.
- **No hay V de esta variante todavía.** Se solicita una sesión VS IA con como máximo un click y cierre normal. Informe: `analysis-deployments/lote-vs-ai-input-probe/INFORME.md`.


## 35. Selection v2 `666a…` desplegada

- La revisión independiente bloqueó selection `5d58…` antes de instalar por índice incorrecto en eventos40–44 y admisión desde RDI heredado. No llegó al usuario. El sucesor `666a…` corrige ID completo/guarda de tabla y uso del RAX devuelto.
- También se demostró que input escribía campos `>=0x80` con `disp8` con signo fuera del campo. El supuesto tipo0 y los booleanos altos no son fiables; la cadena delegate/handler/guards sí lo es. Input fue retirado y v3 restaurado antes de instalar selection v2.
- Selection v2 pasó 256 valores de evento, cruce3f/40, procedencia RAX, sufijos disp32, ABI/ASLR, diff, Ghidra, SEC_IMAGE y revisión independiente PASS.
- Se instaló `666a46c0…` con respaldo v3 `87bf…`, log input archivado y decoder actualizado. Servicios monitorizados sin reinicio.
- **No hay V nueva.** Se solicita una sesión Fake_AI_2 con como máximo un click para medir actualización, callback, setter, escrituras y admisión. Informe: `analysis-deployments/lote-vs-ai-selection-probe-v2/INFORME.md`.


## 36. Negociación Fake_AI_2=9 desplegada y validada por protocolo

- Se añadió Agolith tipo9 conservando3/5. PendingMatch conserva el modo; matched usa el número correcto y accept lo propaga a directiva/force_join. Se añadió directiva FakeAi2=9 y RoundHandler/RoundMatch propagan SyncGameModeType9.
- Una revisión independiente detectó una posible mezcla al unirse otro modo a una ronda existente. Se movió el guard antes de bots/equipos/roster/snapshot; las mezclas3/9 se reinician sin encolar bytes, uniones coherentes conservan su snapshot y segunda revisión dio PASS.
- Postdeploy TCP real: lobby3/5/9, inventario/perfil/party, matched3/9, aceptación inversa con force_join correcto, duplicados/inválidos rechazados y ausencia de mm_request automático. Directivas de prueba verificadas y estado restaurado a ausencia previa.
- Instalados debug `123ce427…`, release `db69f20a…`, lobby `c4f12343…`. Respaldos `before-fake-ai2`. Servicios continúan monitorizados con nuevas tareas `bash-mho91w8h`, `bash-3duke4lx`, `bash-j2qv4ryr`, `bash-lfj9bzdn`, `bash-rpdz115y`.
- **No hay V ni partida completa.** Siguiente prueba manual: botón → mm_request/matched → aceptación → viaje; roster/draft/IA/combate por separado. Informe: `analysis-deployments/lote-fake-ai2-frontend/INFORME.md`.


## 37. Guard de versión corregido con `newest_client_version`

- El usuario recibió `Your game version is not lastest. please update` al pulsar Jugar. La captura no contenía mm_request: el fallo era anterior al envío.
- Se demostró que `MasterServerClientData+0x88` conservaba `1.0` mientras el cliente usa `1.1.0`. El parser nativo reconoce `newest_client_version` y escribe el campo que falla la comparación.
- Se añadió esa clave a lobby sin cambiar binarios ni descargar nada. Respaldo `lobby_request-before-newest-client-version.json` (`c4f12343…`); activo `77224115…`.
- Postdeploy TCP confirmó la clave, Agolith3/5/9, matched9, force_join9 y restauración de estado. Detalle: `analysis-match-start/agent-fake-ai2-frontend/INFORME.md` y `analysis-deployments/lote-fake-ai2-frontend/INFORME.md`.
- Falta confirmación manual de que desaparece el aviso y se produce mm_request/matched/aceptación. La partida completa sigue pendiente.


## 38. Request/matched reales; timeout sin aceptación y sonda específica

- Tras corregir `newest_client_version`, el usuario emitió `mm_request matchingType:"9"` y recibió `mm_matched matchingType:9`. El aviso de versión quedó superado.
- En la sesión real `1798591175922-5-…`, dos ciclos terminaron en `mm_timeout`; no hubo `mm_accept`. La interfaz mostró espera de conexión y devolvió el botón. No es una prueba de que falte team ni un campo JSON.
- La investigación cerró que `mm_matched` inicia espera DS y emite JustMatched. El plazo de aceptación y la espera DS son mecanismos distintos. Falta determinar si el delegado/instancia no existe, OnMatched no llega, apertura falla o Accept no se ejecuta.
- Se desplegó sonda v2 `34b96f40…` con eventos JustMatched, OnMatched_BP, apertura, espera DS y Accept. Dispatch validado para los256 IDs; InWaitingTime e InMapKeyID corregidos. Autor/revisor independiente, Cargo, Ghidra, ASLR y regresiones pasaron. Botones/visibilidad quedan no medidos.
- Se archivó el log selection, se creó respaldo `666a…` y decoder actualizado. Servicios continúan monitorizados. Falta la sesión manual de esta variante; no hay reparación funcional aún. Informe: `analysis-deployments/lote-mm-accept-probe-v2/INFORME.md`.


## 39. Sonda widget v2 para el popup de aceptación

- La sesión anterior con sonda mm-accept v2 registró JustMatched, pero no OnMatched_BP, PlayOpenAnimation ni Accept; el usuario sólo vio Conexión en espera y terminó en mm_timeout.
- Los análisis paralelos descartaron configuración `type.normal/rank` y otros campos de lobby. La fila `ELPFT_MatchMakingAccept=2` y clase MatchMaking_C son válidas; no hay llamador original a OpenPopup(2) identificado en assets examinados.
- Se añadió medición de OpenPopup, caché/instancia, constructor, escritura, delegate data/count y OnMatchClientDataEvent. La primera variante fue rechazada por dos guardas; v2 `b86ca3ec…` valida RCX y data antes de leer, distingue puntero nulo de count cero real y pasó revisión independiente.
- Se instaló con respaldo `34b96…`, log archivado y decoder actualizado. Servicios continúan monitorizados. **No hay V nueva ni reparación funcional.** La próxima sesión debe separar OpenPopup ausente, falla de clase/factory, instancia reutilizada, falta de suscriptor o actualización sin OnMatched. Informe: `analysis-deployments/lote-mm-widget-probe-v2/INFORME.md`.


## 40. Activación funcional de OpenPopup(2) desplegada

- La investigación descartó R14 como MainLobbyComponent: es UOP_MatchClientData. La activación se movió al receptor válido `MainLobbyComponent::OnMatchClientDataEvent` en `0x1419e6a60`, cuyo `this` sí es compatible con OpenPopup.
- Ahora, sólo para EMMSE_JustMatched(1), se llama `OpenPopup(2)` en `0x1419e9df0` antes de OnMatchClientDataEvent_BP. Otros eventos conservan el flujo original. No se acepta por el usuario ni se añade force_join o cambios de protocolo.
- La identidad del this/vtable, stub/ABI, ASLR, diff3170, cuevas, SEC_IMAGE y siete regresiones pasaron. Revisión independiente: PASS. No hay deduplicación: cada JustMatched invoca OpenPopup y reutiliza caché si existe.
- Se instaló `e84f08d6…` con respaldo `34b96…`, log archivado y decoder actualizado. Servicios continúan monitorizados.
- **Falta V de apertura, aceptación y partida completa.** Prueba manual: botón una vez, aceptar una vez si aparece; reportar popup/espera/retorno/crash. Informe: `analysis-deployments/lote-main-lobby-openpopup/INFORME.md`.



## 41. Aceptación Fake_AI_2 confirmada; viaje detenido por NACK del snapshot

- Con cliente `e84f08d6…`, el usuario confirmó **V positiva de apertura**: aparece Map Name, Accepted5/6, Aceptar/Rechazar. Al aceptar intenta cargar y vuelve al lobby; los avisos de espera/partida personalizada pertenecen al viaje fallido.
- Captura frontal `1798623992909-8-127.0.0.1_63702-packets.jsonl`: request9, matched9, `mm_accept` manual y `force_join` tipo9. El popup y la activación funcionan; no hay aceptación automática.
- Tres sesiones UDP completan checker, Login, Welcome, Netspeed y Join. El snapshot Actor732 queda sin ACK, el pequeño update posterior RoundHandler sí recibe ACK y el cliente inicia Control close reason0. No hay timeout del servidor ni evidencia C de mapa/draft/spawn.
- Los nueve bunches están completos y las secuencias Actor coinciden con la cookie. La investigación estática acota el fallo a PC/canal1 o PlayerState/canal4; no identifica todavía un campo culpable ni justifica cambiar mapa, modo, exports o roster.
- Se prepara una medición pasiva del canal/flags y exports del receptor. No hay una corrección de partida desplegada ni una nueva prueba lista en esta entrada. Evidencia: `analysis-actor-bootstrap/agent-snapshot-nack/INFORME.md` y `agent-snapshot-content/INFORME.md`.



## 42. Sonda pasiva del NACK desplegada; medición manual pendiente

- Se instaló `b8d1dd31…` en Steam/client-patched, con respaldo `e84f08d6…`, log anterior archivado y servicios monitorizados. La sonda registra canal/flags/exports en0x50/0x51 y conserva OpenPopup, replay y RFLAGS.
- `00e0c4f8…` fue rechazado antes de instalar por disp8 `0x8c` con signo; se corrigió a disp32. La revisión independiente detectó además que el contrato anunciaba contexto RDI no emitido; se declaró correctamente que no se usa. La versión final obtuvo PASS independiente.
- Cargo fmt/test/build, Ghidra, determinismo, SEC_IMAGE, diff206 y regresión OpenPopup pasaron. **No hay V/runtime nuevo ni corrección de partida.** Se solicita una única sesión Jugar→Aceptar para obtener probe.bin. Informe: `analysis-deployments/lote-snapshot-nack-probe/INFORME.md`.



## 43. Primera sonda NACK: popup sigue igual y no aparecen eventos0x50/0x51

- Con `b8d1dd31…`, el usuario confirmó otra vez aceptación→intento de carga→Conexión en espera. Nuevas capturas UDP peer56868/player259 y50789/player260 repiten snapshot732 sin ACK y cierre del cliente. No hay V de partida.
- `probe-b8d1.bin` tiene75008 bytes/293 registros íntegros y eventos anteriores hasta0x4f; el writer funciona. No contiene ningún0x50/0x51. SHA `3dce93f7…`.
- La salida puede ser anterior al wrapper/exports o existir un límite específico de dispatch; no se afirma ChType ni actor culpable. Se preparan hooks wrapper0x14358b80d y lookup ChType0x14375434d, conservando RFLAGS/replay.
- Juego cerrado, log archivado y decoder temporal eliminado. No repetir b8d1 para el mismo objetivo. Informe: `analysis-actor-bootstrap/agent-snapshot-nack-probe/runtime-results/INFORME.md`.



## 44. Sonda channel-open desplegada para localizar la salida previa

- Se instaló `7e9c8b8a…` en Steam/client-patched, respaldo b8d1, log ausente y servicios activos. Añade0x52 wrapper/ChannelIndex/flags y0x53 lookup ChType signed, conservando OpenPopup y0x50/0x51.
- `565efc54…` fue rechazado antes de instalar por guardar EDX en vez de EAX y una máscara incorrecta. Se corrigieron exactamente dos bytes; revisión independiente final PASS, Cargo/Ghidra/SEC_IMAGE/determinismo/regresiones PASS.
- Siguiente prueba: una sesión Jugar→Aceptar y cierre normal; reportar retorno/cierre/carga. Se decodificarán0x52/0x53 junto con UDP. No hay corrección de partida declarada. Informe: `analysis-deployments/lote-channel-open-probe/INFORME.md`.



## 45. Channel-open alcanza cuatro wrappers; lecturas de valores inválidas

- Con7e9c, el usuario confirmó el mismo retorno tras aceptar. UDP peer59804/player261 repite snapshot732/cierre. No hay partida.
- Se registraron cuatro0x52, uno por apertura, y cero0x50/0x51/0x53. La máscara0xfffffffe y los valores basura revelaron defectos de la sonda: OR en vez de AND y RAX/RDX sustituidos por dispatcher. Esos datos no son flags/canales reales.
- La corrección de igual tamaño restaura RDX desde R10+0x28 y RAX desde R10+0x38; revisión estática independiente la validó.0x53 no es universal; otros lookups existen.0x51 puede omitirse por flags o salida dentro de exports.
- Log `probe-7e9c.bin` SHA c23efe49… archivado; juego cerrado y temporales eliminados. No repetir esta variante. Informe: `analysis-actor-bootstrap/agent-channel-open-probe/runtime-results/INFORME.md`.



## 46. Sonda channel-open corregida e instalada

- Se instaló `9eab4b31…`, respaldo7e9c y diff10. Restaura RDX/RAX originales desde R10+0x28/+0x38 antes de leer bunch/lookup; elimina OR0xfffffffe y conserva stores EAX/máscaras correctas.
- Simulación de dispatcher, Cargo, Ghidra, SEC_IMAGE, determinismo y revisión delta independiente: PASS. probe.bin parte ausente y servicios continúan monitorizados.
- Siguiente prueba: una sesión Jugar→Aceptar y cierre normal. Se decodificarán0x52/0x53 junto con0x50/0x51 y UDP. No se declara partida corregida. Detalle: `analysis-deployments/lote-channel-open-probe/INFORME.md`.



## 47. Corrección de interpretación: los0x52 son Control, no aperturas Actor

- La sesión9eab repitió retorno al lobby tras aceptar. `probe-9eab.bin` contiene cuatro0x52 con canal0/flags0x08; la correlación temporal y revisión independiente demuestran que son mensajes Control del handshake, no las cuatro aperturas Actor.
- El snapshot conserva canales1–4/Actor:0. No se demuestra conversión a Control ni una cabecera inválida. Ningún bunch Actor alcanza0x14358b80d; cero0x50/0x51/0x53.
- Los campos restaurados y el writer sí son válidos. Se descarta la interpretación preliminar de cuatro aperturas y se investiga la salida anterior del parser. No repetir esta variante.
- Log final SHA `9c90732d…` archivado; juego cerrado y temporales eliminados. Detalle: `analysis-actor-bootstrap/agent-channel-open-probe/runtime-results/INFORME.md`.



## 48. Sonda reliable-gate desplegada

- Se instaló `6886f5b5…` con respaldo9eab. Mide0x54 deduplicación/ChannelIndex/ChSequence/InReliable/R15/archive_error y0x55 lista de canales cerrados, conservando OpenPopup y0x50..0x53.
- `.oplog` se amplió512; certificado, checksum, PE, campos signed, guards, replay, RFLAGS, tabla y ASLR pasaron autor y revisión independiente. Cargo/Ghidra/determinismo/regresiones PASS.
- Siguiente prueba: una sesión Jugar→Aceptar y cierre normal. Se usará `analysis-actor-bootstrap/agent-reliable-gate-probe/decode.rs` para separar Control/Actor y evaluar dedup/canal cerrado. No hay corrección de partida declarada. Informe: `analysis-deployments/lote-reliable-gate-probe/INFORME.md`.



## 49. Reliable-gate: ningún Actor llega a dedup; investigación paralela

- El usuario reportó que continúa igual y exigió acelerar. Con6886 sólo hay cuatro0x54 Control0 (807/808 checker,828/829 normal); cero Actor0x54,0x55 y0x50..0x53.
- Peer63360/player263 repite snapshot732 y cierre18 ms tras Join. ACK posterior deja snapshot15167 como hueco y confirma RoundHandler15168. No hay una discrepancia binaria nueva en el snapshot.
- Deduplicación y canales cerrados quedan fuera de la ruta alcanzada. Se investigan en paralelo parser temprano/exports, entrada0x143752e00+final0x1437548c9, timing Welcome→Join, fanout Rust, Actor positivo histórico y alternativa Fake_AI_2 local nativa.
- Log `probe-6886.bin` SHA `82516a21…` archivado. No repetir6886 para esas guardas. No hay corrección ni partida nueva. Informe: `analysis-actor-bootstrap/agent-reliable-gate-probe/runtime-results/INFORME.md`.



## 50. Medición combinada packet-outcome desplegada

- Se instaló `789b859a…` con respaldo6886. Añade0x56 entrada,0x57 secuencia,0x58 ACK/NACK con R12B,0x59/0x5a archive y0x5b PackageMap; OpenPopup y0x50..0x55 preservados.
-6ec fue rechazado por guardar DL;60ac también quedó fuera por codificación inválida. La entrega final45 88 a3 fue verificada por revisor independiente: MOV R12B→R11 correcto, checksum/diff y simulación reales.
- Cargo, Ghidra, SEC_IMAGE, determinismo, regresiones y extensión PE/certificado: PASS. Servicios continúan monitorizados.
- Siguiente prueba: una sesión Jugar→Aceptar y cierre normal; se decodificará `decode_packet_outcome.rs` junto con UDP. No hay partida corregida declarada. Informe: `analysis-deployments/lote-packet-outcome-probe/INFORME.md`.



## 51. Packet-outcome demuestra salida fatal antes de PackageMap/dedup

- El usuario confirmó otra vez popup→Aceptar→carga→retorno. UDP snapshot732 es packetSequence14323, canales1–4/Actor:0/secuencia1008.
- La sonda789b registró entrada14323, archive0, header14323 y una entrada posterior, pero no0x58/0x5b para ese paquete. Es una salida fatal sin ACK, no un NACK explícito del objetivo.
- Challenge/Welcome demuestran Control válido; la candidata principal es PlayerController no asignado+presencia en ClientConnections en0x143753f97..fc3. Falta medirla antes de cambiar producción.
- Se implementa0x5c en0x143753f4d para Channels0/canal, PlayerController y self_present. Log `probe-789b.bin` SHA1d4253c0… archivado; no repetir el desenlace.



## 52. Sonda connection-state corregida e instalada

- Se instaló `64ae49ef…` con respaldo789b. Mide current Channels[R10], Channels0, PlayerController y self_present, evaluando ClientConnections sólo en la ruta nativa. Distingue evaluación de `not_evaluated`.
-04ca fue rechazado por semántica;cf99 por usar R10D como índice. La entrega final usa48 63 d2 y pasó revisión binaria y semántica, casos cruzados, Cargo, Ghidra, SEC_IMAGE y regresiones.
- Servicios continúan monitorizados. Siguiente prueba: una sesión Jugar→Aceptar y cierre normal. Se decodificará0x5c para decidir ControlClose frente a PlayerController no asignado. No hay partida corregida declarada. Informe: `analysis-deployments/lote-connection-state-probe/INFORME.md`.



## 53. Connection-state: ningún Actor llega a PlayerController; corte antes del constructor

- El usuario confirmó que el fallo continúa. Con64ae sólo se registraron0x5c Control0; ninguno Actor ni0x5b para snapshot1167. Entrada/header sí,0x5a no: el corte es antes del constructor del payload.
- `Actor:0` como FString y payloadBitLength1453 son válidos; no se cambia por mapped sin evidencia. PlayerController/ClientConnections no se alcanzan.
- Se implementan0x5d canal/tipo y0x5e archive/cursor/longitud. Raws verificados0x3753462 y0x37534b7; esperado cursor217/longitud1453. El campo nativo[RSP+0x30] se leerá como[R10+0x90] porque RSP nativo=R10+0x60; R10+0x48 es sólo RSP al entrar al emisor.
- Log `probe-64ae.bin` SHA f7bd622c… archivado. No repetir estados posteriores. Informe: `analysis-actor-bootstrap/agent-connection-state-probe/runtime-results/INFORME.md`.



## 54. Payload-reader desplegado con correlación por secuencia

- Se instaló `f3b5724c…` con respaldo64ae. Mide0x5d canal/tipo/FName/archive y0x5e cursor/longitud. `[R10+0x90]` entrega el campo nativo correcto; replay/RFLAGS/OpenPopup preservados.
- Revisión binaria PASS. El decoder final `fc7044b9…` correlaciona conexión+archive+packetSequence y la secuencia vigente; dos0x57 consecutivos seleccionan1168, no1167. Revisión semántica independiente: PASS.
- Cargo, Ghidra, SEC_IMAGE, determinismo, CLI y regresiones pasaron. Servicios continúan activos.
- Siguiente prueba: una sesión Jugar→Aceptar y cierre normal; se decodificarán0x5d/0x5e y el snapshot real. No hay partida corregida declarada. Informe: `analysis-deployments/lote-payload-reader-probe/INFORME.md`.



## 55. Causa demostrada: canal previo con ChType incompatible

- La sonda f3b identificó snapshot15470: R15 no nulo, ChType0x2cf frente a FName esperado0x16a, archive_error0. La rama nativa cierra antes del constructor. No es longitud, FString, PackageMap ni PlayerController.
- Dos revisiones confirmaron la comparación `[RBP+0x5c]` frente a `[R15+0x40]`, la alineación cursor204 y la correlación de sesión. El canal1 está ocupado; los controles compatibles sí continúan.
- No se cambia Actor:0 ni se reasigna1–4 a2–5 sin conocer esos slots. Se amplía0x5d para vtable `[R15]` y Channels[2..5], identificando clase y huecos antes de corregir.
- Evidencia: `analysis-actor-bootstrap/agent-payload-reader-probe/runtime-results/decoded-15470.tsv`. No repetir f3b para volver a medir la causa.



## 56. BaseEngine confirma Voice1; corrección Actor desde2 en implementación

- `BaseEngine.ini:991-993` fija Control0, Voice1 y Actor dinámico. El allocator nativo salta ocupados: primer Actor libre2. Esto explica la colisión real detectada por la sonda al asignar PlayerController a1.
- Se implementa PC2,GameState3,WorldSettings4,PlayerState5 y remotos/Pawn desde6, propagando enlaces y RPC. `round_handler_component_export(2,…)` es GameState NetGUID y permanece2; no es canal.
- Cliente f3b instrumentado se conserva para validar viaje posterior. Respaldos servidor `before-actor-channel-allocation-debug/release.exe` (`123ce427…`/`db69f20a…`).
- La implementación todavía no se despliega ni tiene V. No repetir la prueba hasta instalar el servidor corregido y validar el plan completo.



## 57. Ampliación vtable/slots instalada antes de corregir canales

- Se instaló `a4f258a5…` con respaldo f3b. La sonda ahora lee vtable `[R15]` y Channels2..5, además del ChType incompatible ya demostrado. No cambia el snapshot.
- Revisión binaria independiente PASS: guards, REX/disp8, replay, RDI/RFLAGS, tabla bound20/21 entradas, PE/certificado y SEC_IMAGE. Cargo, simulación, determinismo y seis regresiones pasaron.
- La corrección Rust Actor2-5/remotos/Pawn desde6 sigue en implementación. `probe-f3b-final.bin` quedó archivado y la ruta probe.bin limpia para la prueba posterior.
- No hay nueva V ni partida corregida todavía. Informe: `analysis-deployments/lote-channel-vtable-probe/INFORME.md`.



## 58. Corrección Actor desplegada y protocolo UDP completo

- Servidor debug `f640a482…`, release `d30d4ef4…` instalados con respaldos anteriores. PC2,GameState3,WorldSettings4,PlayerState5 y remotos/Pawn desde6. Control0/Voice1 y GameState NetGUID2 conservados.
- Se reiniciaron los cinco servicios con tareas nuevas: CDN `bash-ddzulzh0`, login `bash-f05dx8hq`, frontal `bash-umouiw5r`, UDP `bash-aml6b6u1`, ping `bash-pcgvtscl`. Todos confirmaron listening.
- Sonda UDP real: Challenge/ACK/Hello/Login/Netspeed/Join completos, snapshot732. Aperturas2/3/4/5, owner/enlaces/RPC coherentes y RoundHandler canal3 con outer2. `VS_AI round started` registrado.
- Revisión independiente PASS; `cargo fmt/test/build`, reconstrucción repetida determinista y evidencia en `analysis-deployments/lote-actor-channel-allocation/`.
- **Pendiente V del usuario:** mapa, draft, spawn, bots, movimiento, habilidad y daño. GitHub se actualizará sólo cuando la función completa esté validada.



## 59. Actors construidos; pantalla negra en el handshake posterior

- El usuario aceptó VS_AI y reportó pantalla negra con «Conexión en espera» intermitente, sin retorno inmediato al lobby. La sesión `player_id=257` terminó finalmente con `explicit_disconnect`.
- La sonda final `a5e8acd3…` demuestra que los nueve recorridos del snapshot358 consumieron5852 bits y retornaron del constructor con archive sin error. Canales `2,3,4,5,5,5,2,5,5`; slots2..5 ocupados.
- La vtable runtime corresponde a ActorChannel tras restar ASLR. Las etiquetas `Unidentified` y los `expected=0` del decoder no prueban otra colisión ni un fallo fatal.
- No llegaron `ClientHello` ni `JoinBattle`. El bloqueo se desplaza al handshake posterior a los Actors; se investigan en paralelo ACK/tráfico UDP y el gate nativo.
- Evidencia archivada y límites: `analysis-actor-bootstrap/agent-channel-vtable-runtime/INFORME.md`. No se solicita otra prueba hasta disponer de una corrección respaldada.



## 60. ACK358 positivo; el cliente no origina ClientHello

- Se decodificaron sin errores los42.969 archivos UDP de la sesión257. El datagrama358 recibió ACK a +408 ms; hubo29 ACK consecutivos iniciales y cero NACK en todo el corpus. Después llegaron `NMT_NetGUIDAssign` para2/3/4/5.
- No entró ningún bunch Actor: cero ClientHello95, ClientSyncID96, JoinBattle122 o selección. El servidor siguió emitiendo countdowns, FakeAi2=9, SyncDraftState21, Ready y Activated90 a +145 s; el cliente cerró Control reason0 a +295 s.
- ClientHello95 debe originarlo el cliente en PC/canal2. Had113 sólo se crea tras recibirlo y JoinBattle122 también debe llegar del cliente para el spawn; fabricar Had/JoinBattle en servidor no está respaldado.
- Próxima medición: temporizador `+0x1a4`, PC local, PlayerState/validez y guardas de `0x14168c060 → 0x1417652e0 → 0x141772d70 → 0x141adebe0`. Validación `PASS files=42969 post=42956 decode_errors=0`, codec vivo9/9 y hashes30/30.
- Informe y vectores: `analysis-actor-bootstrap/agent-post-actor-handshake/INFORME.md`.



## 61. Sala preparada: primera entrada VSIA y draft en curso

- Se sustituyó la ruta dedicada incompleta por una adaptación al host Custom5 nativo. `mm_request` prepara `gameWaitRoom` antes de `mm_matched` y `PendingMatch` conserva exactamente esa sala hasta `mm_accept`; OFF sigue dedicado.
- Build debug `b5903a01…`, release `9f22f470…`; Cargo fmt/test/build y TCP real aislada/postdeploy 3/3. `matches.json` permanece en `0c491cc1…`.
- **V parcial:** el usuario confirmó que entró y se inició la partida. La captura de esa sesión registra `ls_add → state10 → 20 → 25 → 50 → 70 → 80 → 90` y el héroe1038, superando el corte previo a `state 10` y alcanzando Activated.
- El aviso «Conexión en espera» aparece intermitentemente durante el draft y también durante la partida, sin impedir ese avance. Queda como problema visual del estado de emparejamiento coexistiendo con el host local; no se cambia código durante la prueba.
- Siguen pendientes V de spawn/control, bots, movimiento, habilidad y daño; GitHub se actualizará después de validar el combate. Informe: `analysis-deployments/lote-vs-ai-prepared-room/INFORME.md`.



## 62. VSIA jugable y avisos de lobby corregidos

- El usuario confirmó que la partida y el combate funcionan correctamente. La captura alcanza `state90` y registra el héroe1038. La adaptación usa el host Custom5 nativo con humano+cuatro aliados contra cinco enemigos; no se declara recuperado el dedicado original.
- `mm_request` prepara `gameWaitRoom` antes de `mm_matched`; `mm_accept` reutiliza esa instancia desde `PendingMatch`. Después se envía `mm_server_full` como segundo mensaje, evitando que el inicio reactive el estado de búsqueda. **V positiva: «Conexión en espera» desapareció.**
- El aviso de partida personalizada al entrar/volver se rastreó a `custom_ls_info result:1` sin membresía. Se cambió a `result:0` sin `gameWaitRoom`; una sala real conserva su respuesta. TCP comprueba initial/create/info/leave/info sin errores ni salas ficticias.
- Build final debug `16463d8b…`, release `e4594761…`, fuente `rooms.rs` `30c3a96c…`, lobby `77224115…`, cliente `a4f258a5…`. `matches.json` permanece `0c491cc1…`.
- Evidencia: `analysis-deployments/lote-vs-ai-prepared-room/`, `lote-vs-ai-clear-after-start/` y `lote-custom-info-no-room/`. El usuario autorizó guardar y publicar la implementación tras la validación.
