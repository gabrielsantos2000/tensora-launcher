<div align="center">

<img src="docs/readme/banner.png" alt="Tensora" width="100%">

# Tensora Launcher

**Explore beyond the code.**

Tensora is a free, open source desktop launcher for discovering GitHub projects,<br>cloning them and opening them in your favorite code agent.

<a href="#features">Features</a> · <a href="#getting-started">Getting started</a> · <a href="SPEC.md">Spec (Portuguese)</a> · <a href="LICENSE">GPL-3.0</a>

<img src="https://img.shields.io/badge/license-GPL--3.0-8b5fd0?labelColor=1c1c1f" alt="License: GPL-3.0">
<img src="https://img.shields.io/badge/platform-Windows-8b5fd0?labelColor=1c1c1f" alt="Platform: Windows">
<img src="https://img.shields.io/badge/status-in%20development-8b5fd0?labelColor=1c1c1f" alt="Status: in development">

<b>English</b> · <a href="README.pt-BR.md">Português</a>

<img src="docs/readme/home-en.png" alt="Tensora home screen, with search, news and popular projects" width="100%">

</div>

<table>
<tr>
<td align="center" valign="top" width="33%">
<img src="docs/readme/discover.png" alt="" width="200"><br>
<b>Discover</b><br>
Search GitHub, see what is trending and read each project's page before downloading anything.
</td>
<td align="center" valign="top" width="33%">
<img src="docs/readme/clone.png" alt="" width="200"><br>
<b>Clone and open</b><br>
Keep projects in the folder you choose and open them in your editor or code agent.
</td>
<td align="center" valign="top" width="33%">
<img src="docs/readme/achievements.png" alt="" width="200"><br>
<b>Level up</b><br>
Earn XP and badges as you explore new projects and languages.
</td>
</tr>
</table>

## Features

- **Agent extensions:** find skills and plugins in a repository and install them in Claude Code, Codex or OpenCode. You see the files and commands before confirming.
- **Assistant:** describe what you need and let the agent you already use search GitHub for it.
- **Explain this project:** get a plain-language summary of any README.
- **Favorites and releases:** organize projects into collections and see when a new version comes out.
- **AI news:** short summaries with a link to the source.
- **Yours:** works without an account. Your library, favorites and progress stay on your computer. English and Portuguese.

> Tensora does not run the projects you clone. AI features use an agent installed on your computer and count toward that agent's usage.

<details>
<summary><b>See more screens</b></summary>
<br>

<img src="docs/readme/project-en.png" alt="Project page" width="100%">

<img src="docs/readme/news-en.png" alt="News" width="100%">

<img src="docs/readme/badges-en.png" alt="Achievements" width="100%">

</details>

## Getting started

There is no public download yet. For now, you can build Tensora from source on Windows. You need Rust, Node.js and Visual Studio Build Tools with C++. From the project folder:

```powershell
cd apps/desktop
npm install
npm run tauri dev
```

Installer, GitHub login and common problems are covered in the [development guide](docs/DESENVOLVIMENTO.md) (in Portuguese).

## Contributing

Found a bug or have an idea? Open an issue. For larger changes, open one before you start coding, so we can agree on the approach.

## Built with

[Rust](https://www.rust-lang.org) · [Tauri 2](https://tauri.app) · [React](https://react.dev) · [SQLite](https://sqlite.org)

## License

Copyright © 2026 Gabriel Oliveira. Tensora Launcher is free software under the [GPL-3.0](LICENSE), with no warranty. Bundled libraries and fonts keep [their own licenses](apps/desktop/public/licenses).
