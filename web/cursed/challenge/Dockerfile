FROM oven/bun:1.1.43-slim

WORKDIR /app
COPY package.json .
RUN bun install --production
COPY src ./src
EXPOSE 8000
CMD ["bun", "run", "start"]
