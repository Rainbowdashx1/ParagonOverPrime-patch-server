# Revisión actual

## Resultado

**Custom standalone con bots nativos ya inicia, carga y se juega correctamente.** También funciona la selección de Aspectos en el draft, incluida Aurora **El corazón helado** con cambio de modelo.

- Cliente documentado: `131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e`.
- Servidor debug desplegado: `7b3166da5b820ea4c0b901294c8b3817ff1968b05a08446541b4d4b4bb6d2b3c`.
- Servidor release desplegado: `073309799a975193d24bf90c9d0dd43ba4f5ac3d5318a03beb70207f4ed0c9c3`.
- Lobby: `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86`.

La primera partida completa fue confirmada con cliente `980f29f0…`; `131b` añade las etapas de cosméticos posteriores. Detalle y límites: `docs/PROJECT_STATE.md` y `docs/VALIDATION_MATRIX.md`.

## Arranque de la ruta validada

Desde `cmd`, en el paquete o repositorio compilado:

```bat
cd server
set OVERPRIME_CUSTOM_STANDALONE=1
start-local.cmd
```

El cliente de la revisión exacta debe parchearse con CDN `http://127.0.0.1:18080/`; consulta `docs/PATCHING.md`. El flujo confirmado es:

1. Entrar al lobby.
2. Jugar → Partida personalizada.
3. Crear Agolith y añadir bots a los equipos.
4. Iniciar una vez.
5. Elegir carril y héroe; en la fase siguiente se muestran Aspectos y Karma.

## Pendientes visibles

- Héroes → Aspectos permite preview, pero Equipment no emite `lobby_inven_change_equip` ni fija el Aspecto predeterminado.
- Batalla contra la IA conserva el botón desactivado.
- El selector de bots procede de seis héroes nativos y descuenta los usados; ampliarlo a 41 sería una extensión con IA por revisar.
- Privadas con varios humanos, listen LAN/Internet y matchmaking dedicado no están terminados.
- La ruta dedicada Rust conserva límites de física, habilidades, daño, tienda y autoridad de bots.

## Dónde está la evidencia

- `docs/FEEDBACK_LOG.md`: historial visual, incluidos fallos y rollbacks.
- `docs/RESEARCH.md`: direcciones Ghidra y mapa de investigaciones.
- `docs/patch-manifests/`: bytes, hashes y validaciones de cada etapa.
- `analysis-deployments/`: cada despliegue y prueba posterior.
- `analysis-lobby-data/`, `analysis-match-start/` y demás `analysis-*`: investigación por subsistema.

Los documentos antiguos describen su propio corte. Este archivo y `docs/STATUS.md` son el resumen actual; no se debe tomar un “pendiente” histórico como el estado posterior.
