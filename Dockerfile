FROM node:22-alpine

WORKDIR /app

COPY adapters/chatgpt/mcp-server /app/adapters/chatgpt/mcp-server
COPY registry /app/registry
COPY README.md LICENSE /app/

ENTRYPOINT ["node", "/app/adapters/chatgpt/mcp-server/index.mjs", "--path", "/app"]
