# Despliegue `skin-ownership`

- Base: `0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e`.
- Instalado: `27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-skin-ownership.exe`, SHA `0d278cba…`.
- Servidor `b4506c14…` y Custom standalone: sin cambios.

## Estado previo confirmado

El usuario confirmó que con `0d278cba…` los héroes ya aparecen como poseídos. Doble click abre el detalle del héroe y sus habilidades; Aspectos y Gesto seguían vacíos. La traza demostró que sus guards tempranos reciben HeroID válido y los widgets quedan inicializados, por lo que el vacío ocurre en filtros posteriores.

## Cambio

En `HasSkin`, raw `0x14ec2ee`, VA `0x1414eccee`:

```text
75 60 -> 90 90
```

Se omiten sólo la salida temprana por `IsSkinDisabled`; `param2==1`, la búsqueda exacta del SkinID en `InventoryClientData+0x50`, count/stride y precios quedan intactos. HasHero conserva `EB 0F`.

## Validación

- Dos diferencias contra0d278; tres contra8c82 (héroe + dos skin).
- Ghidra validó NOP/fallthrough, ID guards y HasHero preservado.
- Cargo fmt/check/test/build offline: correctos.
- HasEmotion no comparte este mecanismo; no se incluye parche de gestos.

## Prueba pendiente

Abrir detalle de héroe → Aspectos/Gesto. Comprobar aparición de skins, estado poseído, equipamiento y persistencia. Si Aspectos/Gesto siguen vacíos, continuar los filtros posteriores documentados en `agent-detail-skin-emotion-lists`.

Rollback: restaurar `client-patched/ParagonClient-Win64-Shipping-before-skin-ownership.exe` sobre Steam.
