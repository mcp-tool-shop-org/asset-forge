<p align="center">
  <a href="README.ja.md" lang="ja">日本語</a> | <a href="README.zh.md" lang="zh">中文</a> | <a href="README.es.md" lang="es">Español</a> | <a href="README.md" lang="en">English</a> | <a href="README.hi.md" lang="hi">हिन्दी</a> | <a href="README.it.md" lang="it">Italiano</a> | <a href="README.pt-BR.md" lang="pt-BR">Português (BR)</a>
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

Générateur 3D procédural de navires pour les pipelines de création d'assets de jeux. Définit les archétypes de navires comme des spécifications paramétrées, génère la géométrie (coque, pont, rambardes, mât, voiles, superstructure) et exporte des fichiers GLB avec des groupes nommés.

---

## Ce que cela fait

- **6 archétypes de navires** — voilier classique, transporteur, pêcheur, navire marchand léger, patrouilleur, contrebandier
- **Génération paramétrée** — courbes de la coque, géométrie du pont, styles de rambardes, mât (mât, étai, bôme, hunier), voiles (grand-voile + foc avec cambre/récifs/enroulement), superstructure (cabine, hublots, barre)
- **Export GLB** — Fichier glTF binaire valide avec des groupes de maillages nommés par composant
- **Couleurs des matériaux** — tons de la coque, du pont, des voiles et du métal dérivés des spécifications de l'archétype
- **Migration du schéma** — migration de la spécification v1 vers v2 avec validation

## Modules

| Module | Objectif |
|-------|---------|
| `ship-schema` | Types de spécifications de navires, valeurs par défaut des archétypes, validation, système de style, migration v1→v2 |
| `ship-hull` | Génération de géométrie — coque, pont, rambardes, mât, voiles, superstructure, capot |
| `ship-export` | Export GLB avec groupes nommés et sortie de manifeste |
| `ship-testkit` | Fixtures de test et vérificateurs d'invariants géométriques |

## Démarrage rapide

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

La sortie est enregistrée dans `output/` — un `.glb` et un `.json` manifeste par archétype.

## Prérequis

- Rust 1.75+
- Aucune dépendance d'exécution autre que serde/serde_json/thiserror

## Sécurité et portée des données

| Aspect | Détail |
|--------|--------|
| **Data touched** | Fichier JSON de spécification du navire (lecture), fichiers GLB + manifeste (écriture dans `output/`) |
| **Data NOT touched** | Aucun réseau, aucune donnée utilisateur, aucune identité, aucune base de données |
| **Telemetry** | Aucun |

Consultez [SECURITY.md](SECURITY.md) pour signaler les vulnérabilités.

## Licence

[MIT](LICENSE)

---

Créé par <a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a>
