<p align="center">
  <a href="README.ja.md" lang="ja">日本語</a> | <a href="README.zh.md" lang="zh">中文</a> | <a href="README.es.md" lang="es">Español</a> | <a href="README.fr.md" lang="fr">Français</a> | <a href="README.hi.md" lang="hi">हिन्दी</a> | <a href="README.md" lang="en">English</a> | <a href="README.pt-BR.md" lang="pt-BR">Português (BR)</a>
</p>

<!-- polyglot:source-sha256=f4cbba0b1b190158db51f0730ad4d95ec285b36dad066c714663130a6d5aa36d -->

<p align="center">
  <img src="https://raw.githubusercontent.com/mcp-tool-shop-org/brand/main/logos/asset-forge/readme.png" width="400" alt="Asset Forge">
</p>

<p align="center">
  <a href="https://github.com/mcp-tool-shop-org/asset-forge/actions/workflows/ci.yml"><img src="https://github.com/mcp-tool-shop-org/asset-forge/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="https://mcp-tool-shop-org.github.io/asset-forge/"><img src="https://img.shields.io/badge/Landing_Page-live-blue" alt="Landing Page"></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/mcp-tool-shop-org/asset-forge"><img src="https://api.scorecard.dev/projects/github.com/mcp-tool-shop-org/asset-forge/badge" alt="OpenSSF Scorecard"></a>
  <a href="https://www.bestpractices.dev/projects/17724"><img src="https://www.bestpractices.dev/projects/17724/badge" alt="OpenSSF Best Practices"></a>
</p>

# Asset Forge

Generatore procedurale 3D di navi per pipeline di risorse di gioco. Definisce gli archetipi di navi come specifiche parametrizzate, genera la geometria (scocca, ponte, ringhiere, albero, vele, sovrastruttura) ed esporta file GLB con gruppi nominati.

---

## Cosa fa

- **6 archetipi di navi** — nave da corsa classica, corriere, da pesca, mercantile leggera, pattuglia, contrabbandiera
- **Generazione parametrizzata** — curve dello scafo, geometria del ponte, stili di ringhiera/parabordi, albero (albero maestro, bompresso, sartiame, trinchetto), vele (vela maestra + fiocco con camber/reef/arrotolamento), sovrastruttura (cabina, boccaporti, timone)
- **Esportazione GLB** — file binari glTF validi con gruppi di mesh nominati per componente
- **Colori dei materiali** — tonalità dello scafo, del ponte, della vela e del metallo derivate dalla specifica dell'archetipo
- **Migrazione dello schema** — migrazione dello schema da v1 a v2 con validazione

## Librerie

| Libreria | Scopo |
|-------|---------|
| `ship-schema` | Tipi di specifiche della nave, valori predefiniti dell'archetipo, validazione, sistema di stili, migrazione da v1 a v2 |
| `ship-hull` | Generazione della geometria — sagoma dello scafo, ponte, ringhiere, albero, vele, sovrastruttura, coperture |
| `ship-export` | Esportazione GLB con gruppi nominati e output del manifest |
| `ship-testkit` | Fixture di test e controlli di invarianza geometrica |

## Guida rapida

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

L'output viene salvato in `output/` — un manifest `.glb` e un manifest `.json` per ogni archetipo.

## Requisiti

- Rust 1.75+
- Nessuna dipendenza di runtime oltre a serde/serde_json/thiserror

## Sicurezza e ambito dei dati

| Aspetto | Dettaglio |
|--------|--------|
| **Data touched** | File JSON delle specifiche della nave (lettura), file GLB + manifest (scrittura in `output/`) |
| **Data NOT touched** | Nessuna rete, nessun dato utente, nessuna credenziale, nessun database |
| **Telemetry** | Nessuno |

Consultare [SECURITY.md](SECURITY.md) per la segnalazione di vulnerabilità.

## Licenza

[MIT](LICENSE)

---

Creato da <a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a>
