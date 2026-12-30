# GOGUENVIEWER

Aplicação de suporte remoto multiplataforma (**Windows, macOS, Linux, Android e iOS**) focada em simplicidade, **sem limite de tempo** de sessão e com baixa burocracia na conexão.

## Estrutura do Projeto
- `.github/workflows/build.yml` — Build automático de instaladores (GitHub Actions)
- `dist/index.html` — Interface principal (Branco e Roxo com painel lateral)
- `signaling-server/package.json` e `server.js` — Servidor WebSocket para conexão automática por ID
- `src-tauri/` — Núcleo nativo em Rust (controle de mouse e teclado)
