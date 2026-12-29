# Estado funcional y validaciones

Corte documentado: cliente `131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e`, servidor debug `7b3166da5b820ea4c0b901294c8b3817ff1968b05a08446541b4d4b4bb6d2b3c`, release `073309799a975193d24bf90c9d0dd43ba4f5ac3d5318a03beb70207f4ed0c9c3` y lobby `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86`.

## Niveles de evidencia

- **V**: confirmación visual del usuario en el juego real.
- **C**: captura de una ejecución real del cliente.
- **P**: protocolo, socket real aislado/postdeploy o validación binaria.
- **R**: investigación estática; no implica ejecución visual.

## Confirmado visualmente

- Acceso al lobby y tutorial opcional.
- Héroes visibles y poseídos; Aspectos, gestos y Karma disponibles en colección.
- Creación de partida personalizada en Agolith.
- Alta de bots con héroe/posición, equipos completos y selección de carril.
- Inicio standalone con un solo gamestart; el latch evita timers repetidos que producían crashes.
- Draft con héroes reales, selección/lock humano y bots con héroe en lugar de `None`.
- **Partida Custom con bots nativos cargando y jugándose correctamente.**
- Tarjetas de Aspectos en draft y selección de una skin no base con cambio de modelo.

## Validado por protocolo

- Inventario universal: 41 héroes, 227 skins y 58 gestos para GUID nuevos o existentes.
- Karma: 15 IDs reales y RPC PC159/PS79/PS80 en la ruta dedicada.
- Región vacía normalizada a `Local`; regiones explícitas conservadas.
- `party_info` y `my_profile` una vez por conexión; respuesta self de `request_userprofile`.
- Create/addbot/gamestart/leave Custom, borrado de salas sin humanos y gamestart dedicado conservado con standalone OFF.
- Primer gamestart standalone con notificación; repeticiones con ACK y sin push adicional.
- Componentes dedicados de handshake Unreal, actores, movimiento, selección, skins y bots descritos en arquitectura. Estas capacidades P no equivalen a una partida dedicada completa.

## Pendientes importantes

1. **Equipment en lobby:** la vista previa funciona, pero no llega `lobby_inven_change_equip`. Se investiga delegate/input/handler antes del request. El fallback HeroID ya instalado no fue suficiente.
2. **Batalla contra la IA:** región `Local` ya llega al estado deseado, pero el botón continúa desactivado. Se requiere medición runtime del widget antes de otro parche.
3. **Selector de bots:** el juego original construye el dropdown desde seis héroes y descuenta los usados en el equipo. No hay evidencia de un listado original de 41 bloqueado. Ampliarlo sería una extensión y exige revisar BehaviorTree/IA por héroe.
4. **Privadas multijugador:** listen, NetDriver, autenticación, endpoint y fanout no están validados de extremo a extremo.
5. **Matchmaking dedicado:** existen autómatas y replicación parcial; no hay una partida rápida VS IA completa con autoridad de IA en Rust.
6. **Física/combate dedicado:** movimiento, trazas, ejecución de habilidades y daño conservan límites. Custom reutiliza la autoridad nativa del juego.
7. **Internet:** los lanzadores pueden abrir interfaces de red, pero autenticación, exposición y seguridad no constituyen un servicio público validado.

La compilación o una sonda TCP no se presentan como V. El detalle histórico está en `docs/FEEDBACK_LOG.md`, `docs/VALIDATION_MATRIX.md` y `analysis-deployments/`.
