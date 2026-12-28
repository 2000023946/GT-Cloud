FROM node:20-alpine

RUN apk add --no-cache python3 py3-pip docker-cli bash
RUN python3 -m pip install --no-cache-dir --break-system-packages requests

WORKDIR /workspace

COPY client/package.json client/package-lock.json ./client/
RUN cd /workspace/client && npm ci

COPY client ./client
RUN cd /workspace/client && npm run build

COPY playground ./playground

ENV GTCLOUD_API_URL=http://control-plane:8080
ENV PYTHONUNBUFFERED=1

WORKDIR /workspace/playground
CMD ["python3", "test_playground.py"]
