FROM node:20-alpine

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY . .
RUN npm run build

ENV GTCLOUD_API_URL=http://control-plane:8080

CMD ["npm", "start", "--", "list"]
