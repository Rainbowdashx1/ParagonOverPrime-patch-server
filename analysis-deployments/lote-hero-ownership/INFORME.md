# Despliegue `hero-ownership`

- Base: `8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154`.
- Instalado: `0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-hero-ownership.exe`, SHA `8c82db7b…`.
- Servidor `b4506c14…` y Custom standalone: sin cambios.

## Cambio

En `HasHero`, raw `0x14ebda4`, VA `0x1414ec7a4`:

```text
74 -> eb    JZ 0x1414ec7b5 -> JMP 0x1414ec7b5
```

La política local omite la salida anticipada por producto ausente/desactivado y llega siempre a la conversión del HeroID y búsqueda exacta en `InventoryClientData+0x40`. No devuelve owned para IDs ausentes ni altera rotación, saldo o compras.

## Verificación

- `cmp` independiente: exactamente una posición modificada.
- Hash base e instalado verificados.
- El agente importó el candidato en Ghidra para validación; su análisis del botón Equipment continúa y no se presenta como finalizado aquí.
- Servidor entrega las mismas 41 posesiones a GUID existente/nuevo.

## Prueba pendiente

Abrir Héroes/Colección y comprobar que los héroes no pidan compra, puedan seleccionarse/equiparse y conservar selección. Skins, emotes y Karma permanecen en trabajos separados. La prueba es candidata hasta confirmación visual.

Rollback: restaurar `client-patched/ParagonClient-Win64-Shipping-before-hero-ownership.exe` sobre Steam.
