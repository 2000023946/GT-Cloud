FROM node:20-alpine

WORKDIR /app

COPY client/package.json client/package-lock.json ./
RUN npm ci

COPY client/ .
RUN npm run build

COPY playground/workloads ./workloads

ENV GTCLOUD_API_URL=http://control-plane:8080

CMD ["npm", "start", "--", "list"]