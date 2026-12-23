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

### Login com o GitHub

O login usa um OAuth App do GitHub. Sem o Client ID, o app funciona normalmente, mas não mostra a opção de entrar.

1. No GitHub, abra **Settings > Developer settings > OAuth Apps > New OAuth App**.
2. Preencha o nome, um endereço em *Homepage URL* e `http://localhost` em *Authorization callback URL* (não é usado).
3. Ligue **Enable Device Flow** e desligue **Expire user access tokens**, se aparecer.
4. Copie o **Client ID** para `GITHUB_CLIENT_ID`, em `apps/desktop/src-tauri/src/lib.rs`. Ele é público. Não crie nem guarde um *client secret*.
