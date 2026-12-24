<div align="center">

<img src="docs/readme/banner.png" alt="Tensora" width="100%">

# Tensora Launcher

**Explore beyond the code.**

O Tensora é um launcher gratuito e de código aberto para descobrir projetos do GitHub,<br>clonar e abrir no seu agente de código favorito.

<a href="#recursos">Recursos</a> · <a href="#como-começar">Como começar</a> · <a href="SPEC.md">Especificação</a> · <a href="LICENSE">GPL-3.0</a>

<img src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0-8b5fd0?labelColor=1c1c1f" alt="Licença: GPL-3.0">
<img src="https://img.shields.io/badge/plataforma-Windows-8b5fd0?labelColor=1c1c1f" alt="Plataforma: Windows">
<img src="https://img.shields.io/badge/status-em%20desenvolvimento-8b5fd0?labelColor=1c1c1f" alt="Status: em desenvolvimento">

<a href="README.md">English</a> · <b>Português</b>

<img src="docs/readme/home-pt.png" alt="Tela inicial do Tensora, com busca, notícias e projetos populares" width="100%">

</div>

<table>
<tr>
<td align="center" valign="top" width="33%">
<img src="docs/readme/discover.png" alt="" width="200"><br>
<b>Descubra</b><br>
Busque no GitHub, veja o que está em alta e leia a página de cada projeto antes de baixar.
</td>
<td align="center" valign="top" width="33%">
<img src="docs/readme/clone.png" alt="" width="200"><br>
<b>Clone e abra</b><br>
Guarde os projetos na pasta que escolher e abra no seu editor ou agente de código.
</td>
<td align="center" valign="top" width="33%">
<img src="docs/readme/achievements.png" alt="" width="200"><br>
<b>Suba de nível</b><br>
Ganhe XP e insígnias ao explorar projetos e linguagens novas.
</td>
</tr>
</table>

## Recursos

- **Extensões para agentes:** encontre skills e plugins em um repositório e instale no Claude Code, Codex ou OpenCode. Você vê os arquivos e comandos antes de confirmar.
- **Assistente:** descreva o que precisa e deixe o agente que você já usa procurar no GitHub.
- **Me explique este projeto:** receba um resumo de qualquer README em linguagem simples.
- **Favoritos e versões:** organize projetos em coleções e veja quando sai uma versão nova.
- **Notícias de IA:** resumos curtos, com link para a fonte.
- **Do seu jeito:** funciona sem conta. Biblioteca, favoritos e progresso ficam no seu computador. Em português e inglês.

> O Tensora não executa os projetos que você clona. Os recursos de IA usam um agente instalado no seu computador e contam no uso dele.

<details>
<summary><b>Ver mais telas</b></summary>
<br>

<img src="docs/readme/project-pt.png" alt="Página do projeto" width="100%">

<img src="docs/readme/news-pt.png" alt="Notícias" width="100%">

<img src="docs/readme/badges-pt.png" alt="Conquistas" width="100%">

</details>

## Como começar

Ainda não há um download público. Por enquanto, dá para compilar o Tensora no Windows. Você precisa de Rust, Node.js e Build Tools do Visual Studio com C++. Na pasta do projeto:

```powershell
cd apps/desktop
npm install
npm run tauri dev
```

Instalador, login com o GitHub e problemas comuns estão no [guia de desenvolvimento](docs/DESENVOLVIMENTO.md).

## Como contribuir

Achou um erro ou teve uma ideia? Abra uma issue. Para mudanças maiores, abra uma antes de programar, para combinarmos o caminho.

## Feito com

[Rust](https://www.rust-lang.org) · [Tauri 2](https://tauri.app) · [React](https://react.dev) · [SQLite](https://sqlite.org)

## Licença

Copyright © 2026 Gabriel Oliveira. O Tensora Launcher é software livre sob a [GPL-3.0](LICENSE), sem garantia. As bibliotecas e fontes incluídas mantêm [as próprias licenças](apps/desktop/public/licenses).
