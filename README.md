# Tensora Launcher

**Explore beyond the code.**

Launcher desktop para descobrir projetos open source. As regras e a arquitetura estão em [SPEC.md](SPEC.md), e a identidade visual em [docs/DESIGN.md](docs/DESIGN.md).

## Desenvolvimento

Requisitos no Windows: Rust, Node e Build Tools do Visual Studio com C++.

```powershell
cd apps/desktop
npm install
npm run tauri dev
```

Testes: `cargo test --workspace`

Se o linker falhar com `LNK1104`, o caminho da pasta é longo demais. Use uma pasta mais curta ou defina `CARGO_TARGET_DIR` com um caminho curto.
