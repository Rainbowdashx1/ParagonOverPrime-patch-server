# Despliegue `emote-karma-sync`

## Corte

- Servidor debug anterior: `b4506c14…`.
- Servidor debug instalado: `36890016170b68ac1dcbf01affee144092d04162e78e7067885f625b71ae5abc`.
- Servidor release instalado: `f57bf0703ead52fc1afa0e2b5f4ada70b209a692618b6ec52eca2b8545e3d182`.
- Cliente: `4dca7d97…`, sin cambios.
- Respaldo servidor: `server/backups/overprime-local-server-before-emote-karma-sync.exe`, SHA `b4506c14…`.

## Corrección de gestos

La captura real mostró que la rueda envía duplicados legítimos, por ejemplo:

```text
[1010001,1010002,1010003,1010004,1010001,1010001,1010007,1010008]
```

El servidor rechazaba `1010001` repetido y cerraba la conexión. Se eliminó esa restricción, conservando IDs, compatibilidad héroe/global, orden y multiplicidad.

Prueba aislada y postdeploy exacta:

```text
PASS deployed emotion wheel duplicates preserved: [1010001,1010002,1010003,1010004,1010001,1010001,1010007,1010008]
```

## Karma dedicado desplegado

- 15 IDs reales universales, sin nivel/compra/GUID concreto.
- PC159 selección, PS79 actualización y PS80 `SendSelectedSpellInfo` completo.
- Secuencias consecutivas, swap, fanout, retransmisión y late join.
- `PreviousPlayerInfos.spell_ids` incluye selección actual.
- Validación aislada previa: 3 peers, late PS80, Had spell IDs, wrap, ACK/retransmisión, fanout y swap.

Persistencia tras eliminar completamente una conexión, FName Mapped y efectos de combate permanecen como límites separados.

## Servicios

- CDN `bash-kwo9r0os`, PID2620.
- Login `bash-iwcqyive`, PID19144.
- Frontal `bash-gfj2gbrr`, PID17624, `--custom-standalone`.
- UDP `bash-sci5yrvb`, PID20300, Karma/bots/skins.
- Ping `bash-b4ato9uu`, PID11884.

## Prueba prioritaria

El usuario confirmó que héroes, Aspectos y Karma se ven correctamente en lobby. El siguiente paso es una sala **Partida personalizada → LV_Agolith_P → bot enemigo → iniciar** para probar selección de héroe/skin/Karma, spawn, IA y combate.

Rollback: detener servicios, restaurar `server/backups/overprime-local-server-before-emote-karma-sync.exe` como debug y reiniciar con los argumentos previos.
