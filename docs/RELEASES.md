# Releases y paquetes

## Disparadores

El workflow `.github/workflows/build-release.yml` se ejecuta:

- al publicar una release de GitHub;
- manualmente mediante **Run workflow**, para generar artifacts sin tocar una release.

Usa `windows-latest`, Rust ya presente en el runner, `actions/checkout` y `actions/upload-artifact`. La subida a releases usa el `gh` preinstalado en el runner con `GITHUB_TOKEN`; no requiere instalar `gh` en el PC local.

## Compilación

Cada ejecución realiza:

```text
cargo test --offline --locked
cargo build --release --offline --locked --bin overprime-local-server --bin patch_client
```

Después `scripts/build-release.ps1` crea:

- `overprime-local-server-VERSION-windows-x86_64.exe`.
- `patch_client-VERSION-windows-x86_64.exe`.
- `ParagonOverPrime-server-VERSION-windows-x86_64.zip`.
- `SHA256SUMS.txt`.

El ZIP contiene el servidor en `server/target/release`, plantillas, CDN, lanzadores, `tools/patch_client.exe` y documentación. No contiene el juego ni un cliente parcheado. La cadena completa está en [PATCHING.md](PATCHING.md).

## Publicar una release

1. Revisa que el commit esté en GitHub y que el workflow exista en la rama por defecto.
2. Crea un tag y una release desde GitHub.
3. Al publicarla, espera el job **build-release**.
4. Comprueba que los dos EXE, el ZIP y SHA256SUMS estén adjuntos.

También puedes crear el tag desde Git:

```bat
git tag v0.1.0
git push origin v0.1.0
```

El tag por sí solo no compila: la acción se dispara al **publicar la release**.

## Verificación local del paquete

En Windows, con Rust instalado:

```bat
powershell -ExecutionPolicy Bypass -File scripts/build-release.ps1 -Version local
```

Los archivos quedan en `dist/`. Para comprobar un hash:

```bat
powershell -Command "Get-FileHash RUTA -Algorithm SHA256"
```

La ejecución del workflow queda registrada en GitHub Actions; una build local correcta no se presenta como ejecución remota ya completada.
