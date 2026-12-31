# Coordinación de Overprime Revival

## Política universal de contenido

- Todos los héroes, skins/aspectos, emotes/gestos y Karma deben estar desbloqueados y tratados como poseídos para **todas las cuentas**, nuevas o antiguas.
- La política se aplica a cualquier GUID y no puede depender de compras, saldo, progresión previa ni de un perfil durable concreto.
- Los IDs proceden del catálogo real de assets. No se simulan compras, monedas, recompensas o activación oficial desconocida.
- Toda corrección de ownership debe validarse tanto con el GUID existente como con una cuenta nueva; una excepción por perfil no cumple el requisito.

## Fuentes y restricciones

- Reconstruir con Ghidra y los assets instalados. No descargar ni instalar software, paquetes, dependencias o contenido externo.
- No ejecutar Paragon ni automatizar su UI. Las pruebas visuales las realiza el usuario.
- Rust usa `std`; las sondas se crean sólo bajo `server/target` y se eliminan al terminar, incluidos fuentes, ejecutables, PDB, estados y targets temporales.
- No sustituir datos indeterminados por IDs, respuestas, bots, progresión, física o comportamiento inventado.

## Lectura y estado antes de trabajar

1. Leer `docs/PROJECT_STATE.md`, `docs/ARCHITECTURE.md`, `docs/VALIDATION_MATRIX.md` y `docs/AGENT_HANDOFF.md`.
2. Leer el informe más reciente del subsistema y comprobar el código vivo: un informe describe su corte, no necesariamente el estado actual.
3. Revisar los servicios activos y sus argumentos antes de tocar cualquier artefacto que puedan leer.
4. Respetar el alcance de archivos asignado por el orquestador. No editar un archivo compartido que esté asignado a otro agente.

## Regla crítica de artefactos activos

- `server/responses/` y `server/responses-auto-join/` son leídos por el servidor activo en cada petición. Una plantilla nueva puede romper el lobby inmediatamente aunque el Rust todavía no se haya desplegado.
- No modificar plantillas, configuración CDN, estado durable, ejecutables o parches del cliente instalado como trabajo aislado.
- Los cambios que requieren una versión nueva del servidor se preparan en código/artefactos de análisis y los aplica el orquestador en una transacción de despliegue.
- Una plantilla con placeholders nuevos sólo puede instalarse junto con un binario que los sustituya. Una versión antigua de plantilla debe conservarse hasta ese momento.
- No reiniciar ni detener servicios para una tarea aislada. El orquestador coordina los reinicios.

## Documentación obligatoria de cada agente

Cada tarea debe dejar un informe en su propio directorio `analysis-*/NOMBRE/INFORME.md` o actualizar el informe de esa tarea. Debe incluir:

1. Objetivo y alcance exacto de archivos.
2. Hallazgos demostrados, con direcciones Ghidra, assets o capturas que los respaldan.
3. Archivos creados/modificados y si son investigación, fuente, artefacto de prueba o despliegue.
4. Comandos de validación y resultados reales, incluidos fallos o comprobaciones que no pudieron ejecutarse.
5. Hashes de binarios, plantillas o vectores relevantes.
6. Límites: qué falta por integrar, desplegar o validar visualmente.
7. Limpieza de procesos y temporales.
8. Handoff concreto para el siguiente agente, sin dar por hecho que otro conoce el contexto.

Usar estas etiquetas sin mezclarlas:

- **Investigación:** evidencia estática o assets, sin implementación.
- **Fuente:** código presente, todavía no desplegado.
- **Protocolo:** handler/codec probado offline o mediante socket real.
- **Desplegado:** binario/configuración instalados y proceso reiniciado.
- **Visual:** confirmado manualmente por el usuario.

Los agentes no editan simultáneamente los documentos compartidos de `docs/`; cada uno documenta su propio directorio. El orquestador consolida `docs/` y `REVISION_ACTUAL.md` para evitar pisadas.

## Builds y despliegue

- Antes de integrar: `cargo fmt --check`, `cargo test --offline` y build offline. No corregir archivos ajenos para hacer pasar una tarea; informar el conflicto.
- El despliegue es una transacción: validar árbol completo, detener procesos afectados, crear respaldo, instalar binario y plantillas compatibles, reiniciar con los argumentos documentados y probar el flujo real por protocolo.
- Registrar hashes, hora/corte, procesos, argumentos y resultado en `docs/PROJECT_STATE.md` y `docs/VALIDATION_MATRIX.md`.
- No declarar una función visual por compilar o responder a una sonda.
- Ante una regresión, revisar primero capturas recientes, errores del servicio, hashes desplegados y diferencias entre plantilla y binario. Identificar la causa antes de cambiar código.

## Telemetría obligatoria durante desarrollo y pruebas

- Mientras el usuario realiza pruebas manuales, los cinco servicios se inician como tareas Bash independientes con `run_in_background=true` y `disable_timeout=true`, ejecutando directamente el binario con los argumentos de `start-local.cmd`/`docs/ARCHITECTURE.md`.
- `start-local.cmd` es el método manual del usuario; su comando `start` no sustituye tareas monitorizadas en desarrollo porque separa los procesos de la salida del agente.
- Crear una tarea por servicio: CDN18080, login19000, frontal19001, UDP7777 y ping27760. Confirmar `listening`, puertos y argumentos; registrar IDs `bash-…`, PIDs reales y resultado en el informe de despliegue y los documentos de estado.
- Antes de reiniciar, identificar tareas/procesos propios y sus argumentos. Coordinar el reinicio sin dejar listeners duplicados ni detener procesos ajenos.
- Ante un reporte del usuario, consultar primero la salida de la tarea afectada y las capturas de esa sesión. Correlacionar hora/hash, conservar minidumps cuando existan y separar evidencia de servidor, protocolo y V visual.
- Para detener servicios monitorizados, usar los IDs de tarea exactos. Los scripts manuales no sustituyen el seguimiento de tareas del orquestador.
