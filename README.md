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

### Instalador

```powershell
cd apps/desktop
npm run tauri build
```

O arquivo sai em `target/release/bundle/nsis`. A versão vem de `apps/desktop/src-tauri/tauri.conf.json`, e aumentar esse número faz o instalador atualizar quem já tem o app. Mantenha o mesmo número em `Cargo.toml` e `package.json`.

As imagens, os textos e a limpeza feita ao desinstalar ficam em `apps/desktop/src-tauri/installer`. Para mudar as imagens, edite `design/installer/art.html` e rode `design/installer/build.ps1`.

Ele instala só para o usuário atual, sem senha de administrador. Ao desinstalar, os dados e o login ficam no computador, a menos que a pessoa marque a opção de apagá-los.

O instalador ainda não é assinado, então o Windows pode avisar que o editor é desconhecido.

### Login com o GitHub

O login usa um OAuth App do GitHub. Sem o Client ID, o app funciona normalmente, mas não mostra a opção de entrar.

1. No GitHub, abra **Settings > Developer settings > OAuth Apps > New OAuth App**.
2. Preencha o nome, um endereço em *Homepage URL* e `http://localhost` em *Authorization callback URL* (não é usado).
3. Ligue **Enable Device Flow** e desligue **Expire user access tokens**, se aparecer.
4. Copie o **Client ID** para `GITHUB_CLIENT_ID`, em `apps/desktop/src-tauri/src/lib.rs`. Ele é público. Não crie nem guarde um *client secret*.

## Licença

Copyright © 2026 Gabriel Oliveira. O Tensora Launcher é software livre sob a [GPL-3.0](LICENSE), sem garantia. Você pode usar, estudar, modificar e distribuir; versões modificadas que forem distribuídas precisam continuar abertas, sob a mesma licença.

As bibliotecas e fontes incluídas mantêm as próprias licenças, em [apps/desktop/public/licenses](apps/desktop/public/licenses). Depois de mudar dependências, rode `node design/licenses.mjs`.
