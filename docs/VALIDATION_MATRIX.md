# Matriz de validación

Corte: cliente `131b0bd1…`, servidor desplegado `7b3166da…`/`07330979…`, lobby `71af4cfa…`. Hashes completos en `PROJECT_STATE.md`.

- **V:** confirmación visual/manual del usuario.
- **C:** captura/log de una ejecución real del cliente.
- **P:** protocolo, socket, serialización o validación binaria.
- **S:** fuente presente sin evidencia de despliegue.
- **R:** investigación estática o hipótesis acotada.
- **B:** bloqueo o dato indeterminado.

## Acceso y colección

| Elemento | Estado | Evidencia y límite |
|---|---|---|
| Login/lobby | V histórica positiva + P | Acceso restaurado; una regresión antigua de placeholders quedó corregida. |
| Tutorial opcional | V/P | Skip para cuentas nuevas; replay normal configurable. |
| Catálogo 41/227/58 | P comparada | Mismo inventario para GUID nuevo y existente. No prueba por sí solo la UI. |
| Héroes visibles/poseídos | V positiva | Población con `8c82`, ownership con `0d278`, heredado por `131b`. |
| Aspectos en lobby | V de preview; V negativa de Equipment | Modelo/texto cambian; no llega `lobby_inven_change_equip` ni queda predeterminado. |
| Aspectos en draft | **V positiva** | Tarjetas, selección de Aurora `1016003` y cambio de modelo. |
| Karma en lobby | V de presentación + P dedicada | 15 IDs reales; efectos de combate no validados por esa evidencia. |
| Gestos | P de rueda/duplicados | No se afirma una V visual completa de todos los gestos. |
| ProductClientData Activated | R/B | Writer original no identificado; se evitaron filtros locales con parches específicos. |

## Custom standalone

| Elemento | Estado | Evidencia y límite |
|---|---|---|
| Mapa tipo 5 y creación | V positiva + C/P | Se superó el popup de modo desactivado. |
| Perfil/host/controles | V positiva + P | AddBot/Start aparecen tras alinear `my_profile` y host. |
| Alta de nueve bots | V positiva + C | Ambos equipos completos, ACK y actualización de `gameWaitRoom`. |
| Gamestart con latch | V positiva con un click + P | Primer request con push; repetición con ACK. No prueba exhaustiva de repeticiones. |
| Carriles | **V positiva** | Selección humana y posiciones de bots visibles. |
| Draft de héroes | **V positiva** | Humano puede elegir; bots dejan de mostrar `None`. |
| Carga y gameplay | **V positiva** | Cliente `980f`, servidor `7b3166da`; “se juega bien”. |
| IA/combate | V positiva dentro de Custom | La autoridad es nativa del host standalone. No es IA implementada en Rust. |
| Aspectos draft | V positiva con `131b` | No implica repetición de toda la matriz de partida con ese cliente. |
| Modo OFF dedicado | P conservada | `UseDediServer:true`, force_join/directiva; no hay V de partida dedicada completa. |

La evidencia principal está en `docs/FEEDBACK_LOG.md` sección 29 y `analysis-deployments/lote-custom-start-latch/INFORME.md`.

## Bots y selección

| Elemento | Estado | Evidencia y límite |
|---|---|---|
| Availability nativa | R cerrada + P de parche | Seis héroes: Twinblast, Kallari, Grux, Sparrow, Sevarog y Bélica. |
| Dropdown | R cerrada | Copia availability del equipo, añade el héroe actual y elimina usados. No parte del catálogo 41. |
| Cambio explícito de opción | Pendiente V/C | Las capturas existentes muestran altas, no un intento de seleccionar otra opción. |
| Bots dedicados | P de replicación | AIController/PS/draft/PreviousPlayerInfos; no demuestran Pawn posesionado ni BehaviorTree activo. |
| `hero_skin_runtime` | P de 227/908 planes | Serialización local/remota, sin 227 pruebas visuales. |
| Autoridad nativa | R + V Custom | `SpawnUnit → Possess → ReceivePossess → BehaviorTree`; confirmada la experiencia Custom, no una autoridad Rust equivalente. |

Fuente: `analysis-match-start/agent-custom-bot-hero-dropdown/`, `agent-bot-ai-runtime/` y `analysis-lobby-data/agent-derived-skin-runtime/integration/`.

## Pendientes y bloqueos

| Elemento | Estado | Evidencia y límite |
|---|---|---|
| VS IA / botón Jugar | **V negativa** | Región Local presente; botón desactivado y sin `mm_request`. Causa runtime todavía abierta. |
| Equipment lobby | **V/C negativa** | Fallback HeroID instalado; falta medir delegate/input antes del handler. |
| Privadas multijugador/listen | Pendiente | Un solo humano en la ruta validada; NetDriver/auth/fanout abiertos. |
| Matchmaking rápido | P parcial | Autómata frontal no equivale a partida completa. |
| Movimiento/física dedicada | P/B | RPC, validación y física parciales; segundos spawns/trazas conservan límites. |
| Skills/daño dedicado | P decode/R | RPC decodificados sin ejecución completa de targeting, cooldown y daño. |
| Inventario/tienda dedicada | P parcial | `inventory_rpc_handler=None`; no hay runtime de tienda configurado. |
| LAN/Internet | Pendiente V | Parámetros de red presentes; sin prueba extremo a extremo con amigos. |

## Incidentes y rollbacks

| Revisión/incidente | Resultado |
|---|---|
| `cdfc9acd…` population-probe | Dos crashes visuales; rollback a `52adeea1…` completado antes de `8c82`. |
| `e72b33b0…` | Descartado por ModRM incorrecto. |
| Repeticiones de gamestart | Causa de timers/crashes investigada con dumps; latch desplegado. |
| Plantillas incompatibles | Regresión histórica “Haz click”; despliegues posteriores son transaccionales. |

## Pruebas pendientes prioritarias

1. En lobby, observar pasivamente `Equipment+0x2a0`, binding y thunk antes de cambiar más bytes.
2. En VS IA, medir enabled/ButtonState del widget durante Construct/reset/click.
3. En Custom, abrir el dropdown de un bot y elegir explícitamente otra de las opciones nativas.
4. Para cualquier cambio posterior, repetir login → sala → bots → carriles → héroe → Aspecto → carga → gameplay.
5. Para privadas, validar dos identidades independientes y el viaje de ambos clientes antes de anunciar LAN/Internet.

Una compilación correcta o una sonda P no se promociona a V.
