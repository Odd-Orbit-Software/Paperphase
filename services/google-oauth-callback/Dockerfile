FROM node:24-alpine
WORKDIR /app
COPY --chown=node:node package.json server.mjs relay.mjs broker.mjs configuration.mjs public.mjs ./
COPY --chown=node:node public ./public
USER node
ENV PORT=8080 NODE_ENV=production
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s CMD node -e "fetch('http://127.0.0.1:8080/healthz').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"
CMD ["node", "server.mjs"]
