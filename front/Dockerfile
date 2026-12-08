# syntax=docker/dockerfile:1

# ---- dev : serveur Vite avec HMR, code monté depuis l'hôte ----
FROM node:24-alpine AS dev
ARG UID=1000
ARG GID=1000
ENV HOME=/tmp
WORKDIR /app
RUN chown "$UID:$GID" /app
USER $UID:$GID
COPY --chown=$UID:$GID package.json package-lock.json .npmrc ./
RUN npm ci
EXPOSE 3000
CMD ["npm", "run", "dev", "--", "--host", "0.0.0.0"]

# ---- build : compile le front (client + serveur SSR) ----
FROM node:24-alpine AS build
WORKDIR /app
COPY package.json package-lock.json .npmrc ./
RUN npm ci
COPY . .
RUN npm run build

# ---- prod : serveur Node SSR avec les seules dépendances de production ----
FROM node:24-alpine AS prod
ENV NODE_ENV=production HOST=0.0.0.0 PORT=3000
WORKDIR /app
COPY package.json package-lock.json .npmrc ./
RUN npm ci --omit=dev && npm cache clean --force
COPY --from=build /app/dist ./dist
USER node
EXPOSE 3000
CMD ["node", "dist/server/node.js"]
