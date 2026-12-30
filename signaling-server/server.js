const WebSocket = require("ws");
const port = process.env.PORT || 3000;
const wss = new WebSocket.Server({ port });
const clients = new Map();

wss.on("connection", (ws) => {
  let myId = null;

  ws.on("message", (raw) => {
    let msg;
    try {
      msg = JSON.parse(raw.toString());
    } catch {
      return;
    }

    if (msg.type === "register" && msg.id) {
      myId = msg.id.toUpperCase();
      clients.set(myId, ws);
      return;
    }

    if (msg.to) {
      const target = clients.get(msg.to.toUpperCase());
      if (target && target.readyState === WebSocket.OPEN) {
        if (!msg.from && myId) msg.from = myId;
        target.send(JSON.stringify(msg));
      }
    }
  });

  ws.on("close", () => {
    if (myId && clients.get(myId) === ws) {
      clients.delete(myId);
    }
  });
});

console.log(`GOGUENVIEWER Signaling Server rodando na porta ${port}`);
