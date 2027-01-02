<p align="center">
  <a href="README.ja.md" lang="ja">日本語</a> | <a href="README.zh.md" lang="zh">中文</a> | <a href="README.md" lang="en">English</a> | <a href="README.fr.md" lang="fr">Français</a> | <a href="README.hi.md" lang="hi">हिन्दी</a> | <a href="README.it.md" lang="it">Italiano</a> | <a href="README.pt-BR.md" lang="pt-BR">Português (BR)</a>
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

Generador procedural 3D de barcos para flujos de trabajo de activos de juegos. Define arquetipos de barcos como especificaciones parametrizadas, genera geometría (casco, cubierta, barandillas, aparejo, velas, superestructura) y exporta archivos GLB con grupos nombrados.

---

## ¿Qué hace esto?

- **6 arquetipos de barcos** — velero clásico, transporte, pesca, mercante ligero, patrulla, contrabandista.
- **Generación parametrizada** — curvas del casco, geometría de la cubierta, estilos de barandillas, aparejo (mástil, palo trinquete, botavella, artimon), velas (vela mayor + vela de proa con cámara/rejilla/enrollador), superestructura (cabina, escotillas, timón).
- **Exportación GLB** — binario glTF válido con grupos de mallas nombrados por componente.
- **Colores de materiales** — tonos de casco, cubierta, vela y metal derivados de la especificación del arquetipo.
- **Migración de esquema** — migración de especificación v1 → v2 con validación.

## Módulos

| Módulo | Propósito |
|-------|---------|
| `ship-schema` | Tipos de especificaciones de barcos, valores predeterminados del arquetipo, validación, sistema de estilos, migración v1 → v2. |
| `ship-hull` | Generación de geometría — diseño del casco, cubierta, barandillas, aparejo, velas, superestructura, tapas. |
| `ship-export` | Exportación GLB con grupos nombrados y salida de manifiesto. |
| `ship-testkit` | Herramientas de prueba y verificadores de invariantes geométricos. |

## Inicio rápido

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

La salida se dirige a `output/` — un manifiesto `.glb` y un manifiesto `.json` por arquetipo.

## Requisitos

- Rust 1.75+
- Sin dependencias de tiempo de ejecución más allá de serde/serde_json/thiserror.

## Seguridad y alcance de datos

| Aspecto | Detalle |
|--------|--------|
| **Data touched** | JSON de especificaciones de barcos (lectura), archivos GLB + manifiesto (escritura en `output/`). |
| **Data NOT touched** | Sin red, sin datos de usuario, sin credenciales, sin bases de datos. |
| **Telemetry** | Ninguno. |

Consulte [SECURITY.md](SECURITY.md) para informar sobre vulnerabilidades.

## Licencia

[MIT](LICENSE)

---

Creado por <a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a>
