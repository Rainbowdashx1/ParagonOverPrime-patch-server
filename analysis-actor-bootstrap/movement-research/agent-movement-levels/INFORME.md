# Niveles reales de `FRepMovement` para las 41 clases base

## Resultado

Las 41 clases base del catálogo comparten estos niveles al producir `FRepMovement`:

| Campo | Byte raw | Codec |
|---|---:|---|
| LocationQuantizationLevel `+0x31` | **0** | `VectorLevel::Level0` — escala 1, maxBits 24 |
| VelocityQuantizationLevel `+0x32` | **0** | `VectorLevel::Level0` — escala 1, maxBits 24 |
| RotationQuantizationLevel `+0x33` | **0** | `RotationLevel::BYTE` — presencia + uint8 por eje |

Son valores **estáticos** en la ruta nativa analizada. No se encontró CVar, INI ni override OP/Blueprint que los modifique.

Producción nueva: `server/src/hero_movement_config.rs`. No utiliza como defaults los niveles de los vectores sintéticos anteriores.

## 1. Inicialización nativa

`AActor.ReplicatedMovement` está en `AActor+0x60`; por tanto los tres bytes están en el actor en `+0x91/+0x92/+0x93`.

Cadena verificada:

```text
AActor::constructor 0x143387430
  -> 0x1435e47c0(actor+0x60)
  -> 0x14339d3b0 (restantes defaults AActor)
APawn      0x14380f790
ACharacter 0x1434914c0
OP         0x1415bdf90 / 0x141acdc80
```

`0x1435e47c0` escribe:

```text
word  [FRepMovement+0x31] = 0   // Location=0 y Velocity=0
byte  [FRepMovement+0x33] = 0   // Rotation=0
```

El constructor CppOps `0x143adacc0`, usado por la infraestructura de reflexión, reproduce el mismo estado cero. `0x14339d3b0` y los constructores derivados no sobrescriben los niveles.

## 2. Productor al replicar

El cuerpo `0x143394ee7` fue localizado por sus escrituras conjuntas al bloque ReplicatedMovement. Es el productor correspondiente a GatherCurrentMovement en esta build:

- LinearVelocity en `AActor+0x60`;
- AngularVelocity en `+0x6c`;
- Location en `+0x78`;
- Rotation en `+0x84`;
- flags en `+0x90`.

Actualiza transform y velocidades desde RootComponent/física, pero **no lee ni escribe `+0x91/+0x92/+0x93`**. Conserva por tanto los niveles del constructor.

Evidencia: `decompiled-gather/143394ee7.c` y `gather.instructions.tsv`.

## 3. CVars, INI y overrides

El reconocimiento de cadenas no encontró `net.RepMovement*`, `net.Quantize*`, `RepMovementQuant*` ni CVars de QuantizationLevel.

Se extrajeron del pak y revisaron:

```text
Engine/Config/BaseEngine.ini
Engine/Config/BaseGame.ini
Engine/Config/BaseGameUserSettings.ini
Engine/Config/Windows/WindowsEngine.ini
Overprime/Config/DefaultEngine.ini
Overprime/Config/DefaultGame.ini
```

También se revisaron los INI de `AppData/Local/Overprime/Saved/Config/WindowsClient`. Ninguno contiene overrides relacionados.

Los CVars `net.QuantizeActorLocationOnSpawn`, `net.QuantizeActorScaleOnSpawn` y `net.QuantizeActorVelocityOnSpawn` pertenecen a DynamicActorSpawn y no cambian estos niveles FRepMovement.

Para las 41 clases y OP_CharacterBP:

- 168 comprobaciones de FName sobre ReplicatedMovement y sus niveles: cero ocurrencias;
- ningún CDO serializa esos campos;
- ninguna UFunction Blueprint llamada GatherCurrentMovement o de niveles;
- todas las cadenas siguen siendo `Hero_C → OP_CharacterBP_C → AOP_Character`.

Por tanto no hay variantes por `hero_id`. `level-evidence.tsv` e `ini-and-override-review.tsv` resumen las fuentes.

## 4. API Rust

```rust
pub const HERO_LOCATION_QUANTIZATION_RAW: u8 = 0;
pub const HERO_VELOCITY_QUANTIZATION_RAW: u8 = 0;
pub const HERO_ROTATION_QUANTIZATION_RAW: u8 = 0;

pub struct HeroMovementConfig {
    pub location_level: VectorLevel,
    pub velocity_level: VectorLevel,
    pub rotation_level: RotationLevel,
}

pub const SHARED_HERO_MOVEMENT_CONFIG: HeroMovementConfig;
pub const SHARED_HERO_REPLICATED_MOVEMENT_CODEC: ReplicatedMovementCodec;

pub fn hero_movement_config(hero_id: u32) -> Option<HeroMovementConfig>;
pub fn hero_replicated_movement_codec(hero_id: u32)
    -> Option<ReplicatedMovementCodec>;
```

La lookup valida `hero_id` contra los 41 registros de `hero_classes.rs`. IDs desconocidos devuelven `None`.

El codec devuelto es:

```rust
ReplicatedMovementCodec::new(
    VectorLevel::Level0,
    VectorLevel::Level0,
    RotationLevel::BYTE,
)
```

No hay entrada runtime porque no se encontró dependencia CVar para estos bytes.

## 5. Vectores y pruebas

`ExportMovementLevelVectors.java` generó 41 filas en `movement-level-vectors.tsv` y un payload independiente que distingue Level0 de los antiguos ejemplos sintéticos:

```text
Location       = [0.5,1.5,-1.5]  -> scaled [1,2,-1]
Rotation raw   = uint8 [1,0,255]
LinearVelocity = [2.5,-2.5,0.25] -> scaled [3,-2,0]
flags          = 0, sin AngularVelocity
payload        = 49 bits
hex            = 847a03fc0f1701
```

Una sonda Cargo temporal compiló `hero_classes.rs`, `replicated_movement.rs` y `hero_movement_config.rs`:

```text
41/41 configuraciones raw y tipadas exactas
41/41 codecs reprodujeron 49 bits y el hex Java
41/41 roundtrips de enteros y rotación correctos
168/168 comprobaciones Blueprint sin overrides
Gather escribe 0x60/0x6c/0x78/0x84 y no 0x91/0x92/0x93
IDs desconocidos: None
cargo test: 3 passed, 0 failed
cargo fmt --check: PASS
cargo build: PASS
```

Resultados adicionales en `level-validation.tsv` y `movement-level-validation.tsv`.

## 6. Límites

1. El resultado cubre las 41 clases base de `hero_classes.rs`. Las skins derivadas `_0101`, `_0201`, `_0301`, etc. necesitan revisar su propia cadena si se instancian directamente.
2. Otros tipos de AActor pueden elegir otros niveles; esta metadata no es global para todo actor.
3. No se capturó una sesión runtime. La conclusión procede de constructores, productor nativo, configuración instalada y ausencia demostrada de overrides en los assets.
4. No se modificó `replicated_movement.rs`, `lib.rs`, GameConnection ni mappings NetGUID.
