<p align="center"><img src="src-tauri/icons/128x128@2x.png" width="128" alt=""></p>

<h1 align="center">Spotiscraper</h1>

<p align="center">Baixe as capas das playlists do Spotify na maior resolução disponível.<br>
<em>Download Spotify playlist covers in the highest resolution available.</em></p>

---

## Recursos

- **Login com Spotify (OAuth PKCE)**: o app nunca vê sua senha e só lê as suas playlists, inclusive as **privadas**.
- **Três modos:**
  - **Minhas playlists**: tudo da sua biblioteca, com filtro entre *Criadas* e *Seguidas*.
  - **Perfil**: playlists públicas de outra pessoa, pelo link do perfil, `spotify:user:…` ou ID (veja as limitações abaixo).
  - **Links**: cole links de qualquer playlist pública, um por linha.
- **Maior resolução possível**: o app testa as variantes de tamanho no CDN do Spotify e salva a maior. Muitas capas saem em **1280×1280** ou mais, enquanto a API oficial só entrega 640×640.
- Arquivos nomeados `Usuário - Nome da playlist.jpeg`.
- **Grade ou lista compacta**: a lista mostra miniatura, nome, visibilidade e número de músicas.
- **Pública/privada em massa**: selecione várias playlists suas e troque a visibilidade de todas de uma vez.
- Interface escura, animada, inspirada no macOS, em **português e inglês**.
- **Windows** (`.exe` portátil ou instalador) e **macOS** (`.dmg` universal: Intel + Apple Silicon).

## Download

Baixe a versão mais recente na página de [Releases](../../releases).

| Sistema | Arquivo |
| --- | --- |
| Windows | `Spotiscraper_x.y.z_x64_portable.exe`: abre direto, sem instalar |
| Windows (instalador) | `Spotiscraper_x.y.z_x64-setup.exe` |
| macOS | `Spotiscraper_x.y.z_universal.dmg` |

Os apps não têm assinatura paga, então o sistema avisa na primeira vez que você abre:
- **Windows:** SmartScreen → *Mais informações* → *Executar assim mesmo*.
- **macOS:** se for bloqueado, vá em *Ajustes do Sistema → Privacidade e Segurança* → *Abrir Mesmo Assim*.

## Limitações do Spotify

- Em fevereiro de 2026 o Spotify removeu, para apps novos em modo de desenvolvimento, os endpoints que listam playlists de **outros** usuários (`GET /users/{id}/playlists`). Se o modo **Perfil** mostrar o aviso correspondente, use o modo **Links**, que continua funcionando com qualquer playlist pública.
- Playlists privadas de outras pessoas não são acessíveis de nenhuma forma.
- Apps em modo de desenvolvimento (*Personal tier*) funcionam para até **5 contas**, que precisam ser cadastradas em **User Management** no painel do app. O dono do app precisa ter Spotify **Premium**.

## Configurando as credenciais (para quem compila)

1. Acesse <https://developer.spotify.com/dashboard> → **Create app**.
2. Em **Redirect URI**, cadastre exatamente `http://127.0.0.1:43821/callback`.
3. Em **APIs used**, marque **Web API**.
4. Copie o **Client ID** para `CLIENT_ID` em [`src-tauri/src/auth.rs`](src-tauri/src/auth.rs). O Client Secret não é usado.
5. Em **User Management**, adicione o e-mail de cada conta que vai usar o app.

## Compilando

Requisitos: [Node.js](https://nodejs.org) LTS, [Rust](https://rustup.rs) e os [pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev     # modo desenvolvimento
npm run tauri build   # gera o app em src-tauri/target/release
```

### Releases automáticas

O workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) compila no macOS e no Windows e publica a release. Para disparar:

```bash
git tag v1.0.0
git push origin v1.0.0
```

## Tecnologias

[Tauri 2](https://tauri.app) (Rust) · [SvelteKit](https://svelte.dev) + Svelte 5 · TypeScript

---

*Este projeto não tem relação com o Spotify AB. Spotify é marca registrada da Spotify AB.*
