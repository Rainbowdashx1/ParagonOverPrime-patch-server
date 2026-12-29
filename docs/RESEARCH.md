# Investigación y evidencia

## Método

La reconstrucción usa el ejecutable instalado con Ghidra en `-noanalysis -readOnly`, assets locales y sondas Rust `std`. Las pruebas visuales se realizan manualmente. No se sustituyen datos desconocidos por IDs o respuestas inventadas.

Los proyectos Ghidra, el juego, dumps y capturas completas no se publican. Los informes conservan direcciones, hashes, vectores y comandos para revisar la procedencia de cada conclusión.

## Hallazgos principales

| Subsistema | Evidencia nativa | Informe |
|---|---|---|
| Región global/deseada | callback `0x141522360`, setter `0x141500b00`, guard `mm_request 0x1414fb5c0` | `analysis-match-start/agent-vs-ai-button/empty-region-gate/` |
| Popup Custom | `CreateRoomByData 0x14198c5d0`; selector `0x14198ec40` exige mapa tipo 5 | `analysis-match-start/agent-custom-disabled-gate/` |
| Perfil propio | `0x14155ee30` escribe account/nickname/región; host compara `my_profile.account_id` | `analysis-lobby-data/agent-request-userprofile/` |
| Slots/AddBot | slots `0x141989ad0`; click `0x14199fbf0`; disponibilidad `0x1419abfe0` | `analysis-match-start/agent-custom-room-slots/` |
| Héroe inicial bot | `SetBot 0x1419ad6b0`, ABI y `rand()` nativo | `analysis-match-start/agent-custom-addbot-defaults/` |
| Crash de gamestart | RIP `0x1414e1489`, timers independientes y PlayerController | `analysis-match-start/agent-custom-start-crash/` |
| Grid y bots draft | `UpdateHeroList 0x14189ccdb`; activación bots `0x1416168ff` | `analysis-match-start/agent-custom-draft-access/` |
| Aspectos draft | filtros `0x14189ace5` y `0x141874716`; click SelectHeroSkin conservado | `analysis-match-start/agent-custom-draft-skins/` |
| Equipment lobby | binding `0x141937b6c`, thunk `0x141919020`, handler `0x1419173a0`; sonda OPRP0006 opcional `499e…` | `analysis-lobby-data/agent-lobby-skin-equip/` y `runtime-probe/` |
| Autoridad IA | `SpawnUnit → Possess → ReceivePossess → BehaviorTree` | `analysis-match-start/agent-bot-ai-runtime/` |
| Selector de bots | dropdown derivado de availability de seis IDs, no catálogo 41 | `analysis-match-start/agent-custom-bot-hero-dropdown/` |

## Cadena de despliegues

`analysis-deployments/` documenta cada instalación con hashes, respaldos, comandos y validación. Los hitos recientes son:

1. Catálogo universal, party y región.
2. `my_profile`, respuesta self y `custom_ls_leave`.
3. Mapa Custom tipo 5.
4. AddBot availability/defaults.
5. Latch de gamestart tras analizar minidumps.
6. Draft de héroes y activación de bots.
7. Aspectos en draft y fallback de Equipment en lobby.

`docs/FEEDBACK_LOG.md` separa feedback visual, capturas, protocolo, crashes y rollbacks.

## Scripts Ghidra

`ghidra/scripts` incluye exportadores dirigidos de decompilación, desensamblado, referencias, memoria PE y evidencia de red. Ejemplo de forma de ejecución:

```bat
analyzeHeadless.bat DIRECTORIO_PROYECTO PROYECTO ^
  -process ParagonClient-Win64-Shipping.exe ^
  -noanalysis -readOnly ^
  -scriptPath ghidra/scripts ^
  -postScript DecompileAtAddresses SALIDA 0xDIRECCION
```

El PE original tenía SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`. Los clientes parcheados se usan para validar bytes/offsets, no como sustituto del programa original en Ghidra.

## Material no incluido

Los informes pueden citar rutas del entorno de investigación. Esas rutas documentan procedencia; no implican que el archivo binario esté en este repositorio. En particular se excluyen `.exe`, `.dmp`, `.uasset`, `.uexp`, `.pak`, proyectos Ghidra, capturas, imágenes y estado de cuentas.
