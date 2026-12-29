FROM node:22-alpine AS ui
WORKDIR /ui
COPY frontend/package*.json ./
RUN --mount=type=secret,id=ca NODE_EXTRA_CA_CERTS=/run/secrets/ca npm ci --no-audit
COPY frontend/ .
RUN npm run build

FROM python:3.12-slim
WORKDIR /app
COPY api/requirements.txt .
RUN --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt pip install --no-cache-dir -r requirements.txt
COPY --chmod=755 api/ ./api/
COPY --from=ui /ui/dist ./frontend/dist
RUN mkdir /app/data && chown 10001 /app/data
USER 10001
EXPOSE 3000
CMD ["uvicorn", "api.main:app", "--host", "0.0.0.0", "--port", "3000"]
