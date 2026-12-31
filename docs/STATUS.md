# Estado funcional y validaciones

Corte documentado: cliente `a4f258a50a1ce8d39f52196cff01a7f803eed97b28a87fa276bde79964e17795`, servidor debug `16463d8b614011e8f6bd368178649afb2ede014d1485dc5bc5f94c983095d3a0`, release `e45947612b615f24b500960e971f866cf3ef4151d74628eeed805141d5a9acd9` y lobby `77224115cc5a6ccec09abc7ad119095033f0bb6ada48116c12df876b02b1c831`.

## Niveles de evidencia

- **V**: confirmación visual del usuario en el juego real.
- **C**: captura de una ejecución real del cliente.
- **P**: protocolo, socket real aislado/postdeploy o validación binaria.
- **R**: investigación estática; no implica ejecución visual.

## Confirmado visualmente

- Acceso al lobby y tutorial opcional.
- Héroes visibles y poseídos; Aspectos, gestos y Karma disponibles en colección.
- Creación de partida personalizada en Agolith, alta de bots y equipos completos.
- Inicio standalone con un solo gamestart y draft con héroes reales.
- Partida Custom con bots nativos y selección de skins.
- **Batalla contra la IA inicia y permite jugar y combatir correctamente.** La captura alcanza `state90` y registra el héroe1038.
- **«Conexión en espera» ya no aparece** durante draft ni partida.
- El aviso de partida personalizada al entrar o volver al lobby quedó corregido mediante `custom_ls_info result:0` cuando no existe membresía.

## Implementación VSIA

La ruta validada es una adaptación al host Custom5 nativo:

1. `mm_request` construye una sala 5v5 y la entrega antes de `mm_matched`.
2. `PendingMatch` conserva exactamente esa instancia y `mm_accept` la reutiliza en `custom_ls_gameStart_Not` con `UseDediServer:false`.
3. Se envía `mm_server_full` como mensaje independiente para limpiar el estado de búsqueda después del inicio.
4. El cliente ejecuta mundo, posesión, BehaviorTree, navegación y combate nativos.

No se afirma que el servidor Unreal dedicado original esté terminado. La ruta dedicada anterior se conserva cuando standalone está desactivado.

## Validado por protocolo

- Cargo fmt/test y builds debug/release offline.
- TCP real aislada y postdeploy para tipos3/9: sala preparada y aceptada idéntica, roster5v5, limpieza posterior y `force_join` dedicado conservado.
- `custom_ls_info`: initial `result:0` sin sala, create/info de sala real y leave/info posterior sin errores ni salas ficticias.
- Inventario universal 41 héroes, 227 skins y 58 gestos para GUID nuevos o existentes.
- Karma, región Local, `party_info`, `my_profile`, `request_userprofile`, Custom addbot/gamestart/leave y latch de inicio.
- `matches.json` permanece `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`.

## Pendientes importantes

1. **Equipment en lobby:** la vista previa funciona, pero no llega `lobby_inven_change_equip`. Se investiga delegate/input/handler antes del request.
2. **Servidor Unreal dedicado:** handshake Actor, ClientHello, movimiento, habilidades y daño conservan límites. VSIA usa el host nativo y no cierra esta autoridad alternativa.
3. **Privadas multijugador:** listen, NetDriver, autenticación, endpoint y fanout no están validados de extremo a extremo.
4. **Selector original de bots:** el dropdown procede de seis héroes y descuenta usados; ampliarlo exige revisar BehaviorTree/IA por héroe.
5. **Internet:** los lanzadores pueden abrir interfaces de red, pero autenticación, exposición y seguridad no constituyen un servicio público validado.

La compilación o una sonda TCP no se presentan como V. El detalle histórico está en `docs/FEEDBACK_LOG.md`, `docs/VALIDATION_MATRIX.md` y `analysis-deployments/`.
