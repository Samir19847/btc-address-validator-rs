# btc-address-validator-rs 🦀

Validador de direcciones Bitcoin en formato Base58Check (direcciones que empiezan con `1` o `3`), hecho en Rust como proyecto de práctica dentro de mi camino de aprendizaje del lenguaje.

Verifica que una dirección sea estructuralmente válida: alfabeto correcto, longitud correcta, y checksum criptográfico verificado con doble SHA-256.

## Motivación

Proyecto de práctica de la Fase 1 de mi roadmap de Rust, buscando un caso de uso real conectado a blockchain (una de mis áreas de interés) en vez de un ejercicio aislado. Fue también mi primera vez usando crates externos (`sha2`, `bs58`) y aplicando `?` junto con `.map_err()` para propagar errores de forma idiomática.

## Cómo funciona

El proceso de validación sigue los mismos pasos que usa la red Bitcoin internamente:

1. **Alfabeto** — confirma que la dirección solo use caracteres del alfabeto Base58.
2. **Decodificación** — convierte el texto Base58 a bytes crudos usando el crate `bs58`.
3. **Longitud** — verifica que el resultado decodificado tenga exactamente 25 bytes.
4. **Separación** — divide esos 25 bytes en 21 bytes de datos + 4 bytes de checksum.
5. **Verificación de checksum** — aplica SHA-256 dos veces sobre los 21 bytes de datos, y compara los primeros 4 bytes del resultado contra el checksum que traía la dirección.

Si todos los pasos pasan, la dirección es válida. Si cualquiera falla, se devuelve un error específico indicando la causa exacta.

## Detalles técnicos

- **Manejo de errores propio**, implementando `Display` para mensajes legibles.
- **`?` + `.map_err()`** para propagar y convertir errores externos (del crate `bs58`) al tipo de error propio del proyecto, sin necesitar un `match` completo en cada paso.
- **Separación de responsabilidades**: `validar_direccion()` solo calcula y devuelve un `Result`, sin imprimir nada — toda la lógica de mostrar el resultado vive en `main()`.
- **Crates externos**: `sha2` para el hash SHA-256, `bs58` para la decodificación Base58.

## Cómo correrlo

bash
git clone https://github.com/<tu-usuario>/btc-address-validator-rs.git

cd btc-address-validator-rs

cargo run

## Planes futuros

- Soporte para direcciones Bech32/SegWit (`bc1...`), que usan un formato y algoritmo de checksum distinto a Base58Check.
- Posible extensión a direcciones Ethereum como comparación entre formatos de distintas blockchains.

## Sobre el proyecto

Hecho como parte de mi aprendizaje de Rust, aplicado a un caso real del ecosistema blockchain. Cualquier sugerencia o corrección es bienvenida. 🦀
