# Installs the published npm package, so nothing is copied from this repository.
ARG VERSION=0.1.0

FROM node:22-alpine AS install
ARG VERSION
WORKDIR /app
RUN npm install --omit=dev --no-audit --no-fund injection-site-rotator@${VERSION}

FROM alpine:3.22
ARG VERSION
LABEL org.opencontainers.image.title="injection-site-rotator" \
      org.opencontainers.image.description="Ranks your own injection sites by days since last use, longest-rested first. Not medical advice." \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.url="https://kincurve.com/" \
      org.opencontainers.image.source="https://github.com/kincurve/injection-site-rotator" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.vendor="Kincurve" \
      io.modelcontextprotocol.server.name="com.kincurve/injection-site-rotator"
RUN apk add --no-cache nodejs && adduser -D app
COPY --from=install /app /app
ENV NODE_ENV=production
USER app
ENTRYPOINT ["node", "/app/node_modules/injection-site-rotator/dist/mcp.js"]
