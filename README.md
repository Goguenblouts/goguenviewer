# GOGUENVIEWER

Aplicação de suporte remoto multiplataforma (**Windows e Android**) focada em simplicidade, **sem limite de tempo** de sessão e com baixa burocracia na conexão.

## Estrutura do Projeto
- `.github/workflows/build.yml` — Build automático de instaladores Windows (`.exe`/`.msi`) e Android (`.apk`)
- `dist/index.html` — Interface principal (Branco e Roxo com painel lateral)
- `signaling-server/package.json` e `server.js` — Servidor WebSocket para conexão automática por ID
- `src-tauri/` — Núcleo nativo em Rust (controle de mouse e teclado)
- `src-tauri/icons/` — Ícones reais (`icon.ico`, `icon.png`, `32x32.png`, `128x128.png`)
