# Codec `FRepMovement` / `ReplicatedMovement`

## Resultado

El payload nativo queda definido por `0x143add2c0` y contiene **tres vectores**, con dos selectores de cuantización independientes:

```text
flags:2
Location        con LocationQuantizationLevel (+0x31)
Rotation        según RotationQuantizationLevel (+0x33)
LinearVelocity  con VelocityQuantizationLevel (+0x32), siempre
si flags&2:
    AngularVelocity con VelocityQuantizationLevel (+0x32)
```

Esto corrige dos interpretaciones del resumen inicial:

- el selector de rotación demostrado es `0 → 0x141d0aca0` (bytes), `1 → 0x141d0aea0` (shorts), otro → sin rotación;
- `Location` usa `+0x31`; `LinearVelocity` es incondicional y el bit 1 condiciona `AngularVelocity`, ambos con `+0x32`.

La identidad de los offsets está en `rep-movement-layout.tsv`, `decompiled/143add2c0.c`, `instructions-replicated-movement.tsv` y `analysis-actor-bootstrap/player-link-research/rep-movement-properties.tsv`.

Producción: `server/src/replicated_movement.rs`. No incluye selección de posiciones ni física. El framing RepLayout específico de `Hero_Twinblast_C` quedó cerrado posteriormente con handle wire 6 y está documentado en `hero-layout/INFORME.md`.

## 1. Método y evidencia

Se usó Ghidra 12.2 mediante `analyzeHeadless`, proyecto `ghidra/parallel-project/OverprimeParallel`, programa `ParagonClient-Win64-Shipping.exe`, con `-noanalysis -readOnly`. Las funciones se exportaron en `decompiled/`:

```text
143add2c0  FRepMovement/ReplicatedMovement NetSerialize
143add390  selector de vectores y lectores
143ada2c0  writer nivel 0
143ada590  writer nivel 1
1434b67a0  writer nivel 2
141d0aca0  rotación byte
141d0aea0  rotación uint16
```

El desensamblado exacto se hizo desde rangos `.pdata` dentro del proceso read-only y se descartó al terminar. Las constantes están exportadas en `codec-constants.tsv`; los logs `ghidra-*.log` conservan las invocaciones. El generador Java registra la ruta y SHA256 del programa importado en `ghidra-vectors.log`: `36b26c91f313e57dfe4585c854ea639687a1d0e566c71779474b951250747b6f`.

## 2. Flags y orden de campos

`0x143add2c0` lee/escribe `struct+0x30 & 3` con dos bits. Los otros seis bits del byte en memoria no entran al payload. El módulo acepta el byte crudo, escribe `flags & 3` y devuelve sólo los dos bits decodificados.

No se asigna significado físico a esos bits. El bit 1 se usa exclusivamente para la presencia demostrada de AngularVelocity.

| Orden wire | Campo | Offset | Nivel | Presencia |
|---:|---|---:|---:|---|
| 0 | flags crudos | `+0x30` | dos bits | siempre |
| 1 | Location | `+0x18` | `+0x31` | siempre |
| 2 | Rotation | `+0x24` | `+0x33` | según selector |
| 3 | LinearVelocity | `+0x00` | `+0x32` | siempre |
| 4 | AngularVelocity | `+0x0c` | `+0x32` | `flags&2` |

No hay bit de presencia exterior para el struct ni alineación entre campos.

## 3. Vectores cuantizados

| Nivel | Writer | Escala de escritura | Escala de lectura | `SerializeInt` máximo | Capacidad escalada |
|---:|---:|---:|---:|---:|---|
| 0 | `0x143ada2c0` | `1.0f` | entero→`float32` | 24 | `[-2^24, 2^24-1]` |
| 1 | `0x143ada590` | `10.0f` | `0.1f` / `0x3dcccccd` | 27 | `[-2^27, 2^27-1]` |
| 2 | `0x1434b67a0` | `100.0f` | `0.01f` / `0x3c23d70a` | 30 | `[-2^30, 2^30-1]` |

Un selector distinto de 1 o 2 toma la rama de nivel 0 en `0x143add390`; `VectorLevel::from_raw` reproduce ese fallback.

Escritura con operaciones `float32`:

1. multiplicar XYZ por la escala;
2. si algún resultado no es finito, serializar el vector cero y devolver `bOutSuccess=false`;
3. clamp común a `0xce800000 = -2^30` y `0x4e7fffff = 2^30-64`; cualquier cambio marca `Saturated`;
4. `q = CVTSS2SI(x+x+0.5f) >> 1`, nearest-even y desplazamiento aritmético;
5. `M=max(abs(qx),abs(qy),abs(qz))`;
6. `n=0` para cero, si no `n=BSR(2*M+1)`;
7. `size=clamp(n,1,maxBits)`, `header=size-1`;
8. `bias=1<<(header+1)`, `componentMax=1<<(header+2)`;
9. `raw=clamp(q+bias,0,componentMax-1)`, marcando saturación si cambia.

La cabecera usa el `SerializeInt` adaptativo LSB-first; no debe escribirse como un campo fijo de cinco bits. Cada componente usa `header+2` bits porque su máximo es potencia de dos. El vector cero ocupa 11 bits. Los máximos son 80 bits en nivel 0, 89 en nivel 1 y 98 en nivel 2.

Lectura:

```text
header = SerializeInt(maxBits)
rawXYZ = SerializeInt(1 << (header+2))
scaledXYZ = rawXYZ - (1 << (header+1))
vectorXYZ = float32(scaledXYZ) * inverseScale   // sin multiplicación en nivel 0
```

`QuantizedMovement` y `encode_scaled` conservan los enteros para reenviar vectores nativos sin pasar por una reconversión de grados o floats.

## 4. Rotación cruda

Los tres ejes se serializan en orden Pitch/Yaw/Roll. Para cada eje:

```text
present: 1 bit
si present: uint8 LSB-first   // selector 0
si present: uint16 LSB-first  // selector 1
```

Un valor cero se representa con presencia cero. Un selector mayor que 1 omite completamente la rotación. `RawRotation` conserva `Bytes([u8;3])`, `Shorts([u16;3])` o `None`; `degrees()` aplica `1.40625f` o `0x3bb40000 = 360/65536` sin cambiar el payload crudo.

Los writers de grados usan las escalas `0x3f360b61` y `0x43360b61`, seguidas de la misma fórmula `CVTSS2SI(x+x+0.5f)>>1` y truncamiento a 8/16 bits. No comprueban finitud, no normalizan y no devuelven error de cuantización. Con el modo x86 normal, NaN/Inf o overflow de conversión producen el entero indefinido `0x80000000`, cuyos bits bajos tras shift/cast son cero. La API de payload recibe los valores ya crudos y no añade una validación inventada.

## 5. API Rust

```rust
ReplicatedMovementCodec::new(location_level, velocity_level, rotation_level)
ReplicatedMovementCodec::from_raw_levels(location_u8, velocity_u8, rotation_u8)
codec.encode(&ReplicatedMovement) -> Result<EncodedPayload, EncodeError>
codec.encode_scaled(&QuantizedMovement) -> Result<EncodedPayload, EncodeError>
codec.decode(bytes, bit_len) -> Result<DecodedPayload, DecodeError>
```

`ReplicatedMovement` y `QuantizedMovement` exponen:

```text
flags
location
rotation
linear_velocity
angular_velocity: Option<_>
```

`EncodedPayload` contiene bytes, longitud en bits y `Quantization` de los tres campos. Cada `Quantization` expone `requested`, `raw`, `header`, `error` y `scaled()`.

- `NonFinite`: el writer serializa cero y conserva el error.
- `Saturated`: conserva el resultado clampado y conserva el error.
- `EncodedPayload::is_valid()` combina los errores de Location, LinearVelocity y AngularVelocity. El `Result` sigue devolviendo el payload para reproducir el comportamiento nativo, que continúa serializando con `bOutSuccess=false`.
- `EncodeError` se reserva para AngularVelocity ausente/inesperada o rotación que no coincide con su selector.

`DecodedVector` contiene enteros escalados, floats decodificados y cabecera. `DecodedPayload::to_quantized()` y `to_movement()` permiten reenviar por la ruta cruda o consumir la ruta float.

## 6. Decoder estricto y tamaños

El decoder exige:

- exactamente `ceil(bit_len/8)` bytes;
- padding alto de la última unidad a cero;
- lectura LSB-first y enteros dentro de sus máximos;
- consumo exacto de `bit_len`, sin bits ni bytes sobrantes;
- error `Truncated` al faltar cualquier bit.

Distingue `InvalidBitLength`, `NonZeroPadding`, `Truncated`, `InvalidBoundedValue` y `TrailingBits`. Estas reglas pertenecen al decoder standalone; no se presentan como validación anti-cheat del receptor nativo.

Tamaños extremos del payload completo:

```text
mínimo: 2 + 11 + 0 + 11 = 24 bits   // rotación omitida, sin AngularVelocity
máximo: 2 + 98 + 51 + 98 + 98 = 347 bits
```

El máximo corresponde a niveles 2/2, tres ejes `uint16` presentes y AngularVelocity presente.

## 7. Vectores y validación

`replicated-movement-vectors.tsv` contiene casos sintéticos generados por `scripts/ExportReplicatedMovementVectors.java` dentro de Ghidra. El script lee las escalas y clamps del programa importado, sigue los serializers y hace su propia lectura inversa. Las entradas float se guardan como bits `float32`; las entradas escaladas, como enteros con signo.

La batería cubre niveles independientes, los tres selectores de rotación, presencia por eje, LinearVelocity obligatoria, AngularVelocity condicional, flags altos, redondeos, cabeceras, límites, overflow escalado, NaN/Inf, overflow al multiplicar y saturación. Los resultados ejecutados se registran en `replicated-movement-validation.tsv`.

Resultado final:

```text
23/23 vectores Ghidra: bytes y bit_count exactos
23/23 decode + encode_scaled: bytes y bit_count exactos
5/5 casos float válidos: roundtrip exacto
27 prefijos truncados del vector mínimo: todos rechazados
cargo test: 4 passed, 0 failed, con RUSTFLAGS="-D warnings"
cargo fmt --check: PASS
cargo build: PASS, con RUSTFLAGS="-D warnings"
rustc standalone --deny warnings: PASS
```

La sonda Cargo usó `#[path]` apuntando al archivo de producción real, sin editar `server/src/lib.rs`. Para ella se ejecutaron `cargo fmt --manifest-path <sonda> -- --check`, `cargo test --manifest-path <sonda>` y `cargo build --manifest-path <sonda>`.

La sonda Cargo vive únicamente bajo `server/target` durante la validación y se elimina con sus fuentes, binarios, PDB y target. No se añaden dependencias ni tests permanentes.

## 8. Límites

1. El framing de una sola propiedad ReplicatedMovement para `Hero_Twinblast_C` se cerró en `hero-layout/`: comando cero-based 5 y handle wire 6. No se añadieron otros campos ni framing multi-comando.
2. No se seleccionó ninguna posición ni se modeló física. El codec transforma únicamente los valores suministrados.
3. Los vectores son sintéticos; no sustituyen una captura de una sesión ni prueban integración con proxies.
4. `CVTSS2SI` depende del modo de redondeo x86. Se reproduce nearest-even; el análisis estático no leyó MXCSR en runtime.
5. La ruta float reproduce la aritmética `float32`; para reenvío bit-exact de valores ya cuantizados debe usarse `encode_scaled`, especialmente con enteros grandes que `float32` no representa todos.
