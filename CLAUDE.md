# Reglas Oficiales del Proyecto: DigyNotary (DGN) v2.0

## Identidad y Génesis
- Nombre de red: DigyNotary | Ticker nativo: DGN (8 decimales) | Hard Cap fijo: 100,000,000,000 DGN.
- ChainID Mainnet: 77440 (0x12E80) | Testnet: 77441 (0x12E81).
- Gas pagado EXCLUSIVAMENTE en DGN nativo. Prohibido integrar tokens externos como gas.
- baseFee mínima ultrabaja ($0.00001 USD eq.) con quema del 30% de comisiones de gas (EIP-1559 modificado).
- Reciclaje de quema: los tokens enviados a la dirección de quema (burn address) se contabilizan y se reintegran dinámicamente al pool restante por minar en Fase 2.
- extraData del bloque génesis (UTF-8): "La verdad vive en cada nodo, si lo apagas eres un corrupto"
- extraData en hex: 0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f

## Arquitectura Obligatoria (Fork de paradigmxyz/reth)
- Consenso híbrido en 2 fases:
  - Fase 1 (Bloques 1 a 10,000): PoW GPU acotado, 10,000 DGN/bloque (100,000,000 DGN total). Apagado irreversible en el bloque 10,001.
  - Fase 2 (Bloque 10,001+): Supernodos (mín. 10M DGN) con bloques de 400 ms (2.5 bloques/seg), delegación desde 100 DGN y halving matemático decreciente partiendo de 100 DGN/bloque.
- Almacenamiento On-Chain (CERO IPFS):
  - SSTORE2 nativo (AVIF/WebP en bytecode prefijo 0x00 STOP, lectura vía EXTCODECOPY como Data URI Base64).
  - Metadatos JSON-LD comprimidos con Brotli + estado inmutable append-only (previousRecordHash).
- Seguridad y Longevidad:
  - Checkpoints de finalidad cada 100 bloques (2/3 Supernodos) anti-ataque 51%.
  - Aislamiento P2P estricto por GenesisHash y ChainID 77440.
  - Precompilado EIP-7212 (Passkeys secp256r1) activo en bloque 0.
  - TxType 0x04 preparado para firmas híbridas post-cuánticas (ML-DSA / Dilithium).
  - Rate-limiting dinámico en el mempool y PoW ligero de transacción anti-spam/IA.

## Flujo de Trabajo
- Documento de referencia completo: `docs/especificacion_tecnica_digynotary_dgn_v2.pdf`.
- Trabaja siempre de forma modular en crates nuevos con prefijo `digynotary-*`.
- Tras cada cambio en Rust, ejecuta `cargo check` para verificar que compila sin errores.
