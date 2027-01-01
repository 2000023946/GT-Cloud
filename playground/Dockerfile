FROM node:20-alpine

RUN apk add --no-cache python3 py3-pip docker-cli bash

RUN python3 -m pip install --no-cache-dir --break-system-packages requests

WORKDIR /workspace

COPY . ./playground

ENV GTCLOUD_API_URL=http://host.docker.internal:8080
ENV PYTHONUNBUFFERED=1

CMD ["python3", "-m", "unittest", "discover", "-s", "playground/integrated_tests", "-p", "test_*.py", "-v"]