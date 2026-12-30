const WebSocket = require("ws");

const PORT = process.env.PORT || 8080;
const wss = new WebSocket.Server({ port: PORT });
const peers = new Map();

wss.on("connection", (ws) => {
  let registeredId = null;

  ws.on("message", (raw) => {
    try {
      const msg = JSON.parse(raw.toString());
      if (msg.type === "register" && msg.id) {
        registeredId = msg.id;
        peers.set(registeredId, ws);
        ws.send(JSON.stringify({ type: "registered", id: registeredId }));
        return;
      }
      if (msg.to && peers.has(msg.to)) {
        const target = peers.get(msg.to);
        if (target.readyState === WebSocket.OPEN) {
          target.send(JSON.stringify({ ...msg, from: registeredId }));
        }
      }
    } catch (err) {
      console.error("Erro ao processar mensagem:", err.message);
    }
  });

  ws.on("close", () => {
    if (registeredId) peers.delete(registeredId);
  });
});

console.log(`GOGUENVIEWER Signaling Server rodando na porta ${PORT}`);
