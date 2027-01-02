<p align="center">
  <a href="README.ja.md" lang="ja">日本語</a> | <a href="README.zh.md" lang="zh">中文</a> | <a href="README.es.md" lang="es">Español</a> | <a href="README.fr.md" lang="fr">Français</a> | <a href="README.hi.md" lang="hi">हिन्दी</a> | <a href="README.it.md" lang="it">Italiano</a> | <a href="README.md" lang="en">English</a>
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

Gerador procedural 3D de navios para pipelines de ativos de jogos. Define protótipos de navios como especificações parametrizadas, gera geometria (casco, convés, corrimãos, estrutura, velas, superestrutura) e exporta arquivos GLB com grupos nomeados.

---

## O que isso faz

- **6 protótipos de navios** — clássico, cargueiro, pesca, mercante leve, patrulha, contrabandista.
- **Geração parametrizada** — curvas do casco, geometria do convés, estilos de corrimãos/amarrações, estrutura (mastro, boche, booma, gafa), velas (vela mestra + vela de proa com cambra/rebite/enrolamento), superestrutura (cabine, escotilhas, leme).
- **Exportação GLB** — arquivo binário glTF válido com grupos de malhas nomeados por componente.
- **Cores de materiais** — tons de casco, convés, vela e metal derivados da especificação do protótipo.
- **Migração de esquema** — migração de especificação v1 → v2 com validação.

## Bibliotecas

| Biblioteca | Propósito |
|-------|---------|
| `ship-schema` | Tipos de especificações de navios, valores padrão do protótipo, validação, sistema de estilos, migração v1 → v2. |
| `ship-hull` | Geração de geometria — seções do casco, convés, corrimãos, estrutura, velas, superestrutura, tampas. |
| `ship-export` | Exportação GLB com grupos nomeados e saída de manifesto. |
| `ship-testkit` | Fixas de teste e verificadores de invariantes geométricos. |

## Início rápido

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

A saída é direcionada para `output/` — um `.glb` e um `.json` de manifesto por protótipo.

## Requisitos

- Rust 1.75+
- Sem dependências de tempo de execução além de serde/serde_json/thiserror.

## Segurança e Escopo de Dados

| Aspecto | Detalhe |
|--------|--------|
| **Data touched** | JSON de especificação do navio (leitura), arquivos GLB + manifesto (escrita em `output/`). |
| **Data NOT touched** | Sem rede, sem dados do usuário, sem credenciais, sem bancos de dados. |
| **Telemetry** | Nenhum. |

Consulte [SECURITY.md](SECURITY.md) para relatar vulnerabilidades.

## Licença

[MIT](LICENSE)

---

Criado por <a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a>
