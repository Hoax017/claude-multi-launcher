# Claude Multi-Account Launcher

Lanceur open-source et multiplateforme (Windows en priorité, macOS, Linux) pour gérer et exécuter plusieurs comptes **Claude Desktop / Claude Code** avec des profils isolés.

## Prérequis de développement

- Node.js 20+ & `pnpm`
- Rust (toolchain stable) & dépendances système Tauri v2

## Commandes

```bash
pnpm install
pnpm tauri dev
pnpm tauri build
```

Pour lancer les tests unitaires Rust du backend :

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```
