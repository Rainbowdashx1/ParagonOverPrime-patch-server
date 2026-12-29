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


## 30. Aspectos seleccionables en draft; Equipment de lobby aún sin request

- Con cliente `131b0bd1…`, el usuario confirmó que la fase «Selección de aspecto y karma» ya muestra tarjetas base/no base y permite elegir Aurora **El corazón helado** (`1016003`), con cambio visible de modelo: **V positiva** para la ruta draft.
- En Héroes → Aspectos, la preview y el texto «Objeto en posesión» funcionan, pero Equipment no deja el Aspecto como predeterminado; doble click tampoco produce ese resultado: **V negativa** para la ruta lobby, separada de draft.
- La captura `1798500468260-6-127.0.0.1_58911-packets.jsonl` no contiene `lobby_inven_change_equip`. El fallback HeroID de `131b` está instalado; la investigación posterior acotó binding/input anterior al handler sin instalar otra corrección.
- Fuente: `analysis-lobby-data/agent-lobby-skin-equip/post-deploy-gap/INFORME.md`. Esta V de cosméticos no se presenta como repetición exhaustiva de toda la matriz de gameplay con `131b`.

## 31. Selector de bots: seis candidatos nativos, no una lista 41 bloqueada

- El usuario informó que los bots disponibles parecen siempre los mismos. La investigación dirigida del dropdown demostró que availability se inicializa con seis héroes: Twinblast 1002, Kallari 1005, Grux 1006, Sparrow 1009, Sevarog 1010 y Bélica 1019.
- `SetBot (0x1419ad6b0)` copia esa disponibilidad del equipo, añade el héroe actual y elimina los ya usados. No hay evidencia de un menú original que enumere los 41 y quede reducido por un filtro a seis.
- Las capturas revisadas contienen altas iniciales y ACK de bots, pero no un intento explícito de elegir otra opción del dropdown. Cambiar entre las opciones nativas disponibles queda como prueba discriminante pendiente.
- Ampliar a otros héroes sería una extensión nueva y requiere comprobar BehaviorTree/IA; no se incorporó una lista inventada de 41.
- Fuente: `analysis-match-start/agent-custom-bot-hero-dropdown/INFORME.md`.
